//! The `rmcp` handler: lists the twelve tools (two for the facts-only
//! server) and runs each call on a
//! blocking thread, because the service functions and the store are
//! synchronous.

use std::sync::Arc;

use rmcp::model::{
    CacheScope, CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock,
    Implementation, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig,
    Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};

use crate::failure::ToolFailure;
use crate::tools::{self, Reply, TOOLS};
use crate::{McpCaller, ServerEnv};

/// The MCP server for one caller. It holds no state between calls beyond
/// who it speaks for and where the state directory is.
#[derive(Debug, Clone)]
pub struct McpServer {
    env: Arc<ServerEnv>,
    caller: Arc<McpCaller>,
}

impl McpServer {
    pub fn new(env: ServerEnv, caller: McpCaller) -> Self {
        Self {
            env: Arc::new(env),
            caller: Arc::new(caller),
        }
    }
}

fn success(reply: Reply) -> CallToolResult {
    let mut result = CallToolResult::success(vec![ContentBlock::text(reply.summary)]);
    result.structured_content = Some(reply.value);
    result
}

/// The text of a refused call. A refused send says first that nothing was
/// sent: a lead once read the last error of a refused send as a receipt and
/// went on to close the team (ADR 0059).
///
/// A refused resend names a message that may well exist and be delivered
/// already, so its text says nothing was retried and tells the lead to look
/// before sending: a fresh send of the same work is a second message, and a
/// second reprompt starts a second generation. `resend_id` is the call's id.
fn refusal(failure: &ToolFailure, tool: &str, resend_id: Option<&str>) -> CallToolResult {
    let text = match tool {
        "team_send" => format!(
            "NOT SENT: {}: {}. No message was stored, no generation started, and there is no \
             message id. Fix the call and send again; only a reply that names a message id and \
             its recipient is a receipt.",
            failure.code, failure.message
        ),
        "team_resend" => {
            let stored = match resend_id {
                Some(id) if failure.code == "refused.not_resendable" => format!(
                    " {id} is stored as it was: read each recipient's state with team_status \
                     before you send anything new, because a new send is a second message."
                ),
                _ => String::new(),
            };
            format!(
                "NOT RESENT: {}: {}. Nothing was retried and no generation started.{stored}",
                failure.code, failure.message
            )
        }
        _ => format!("{}: {}", failure.code, failure.message),
    };
    let mut result = CallToolResult::error(vec![ContentBlock::text(text)]);
    result.structured_content = Some(failure.to_json());
    result
}

impl ServerHandler for McpServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("teamwire", env!("CARGO_PKG_VERSION")))
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let listed = TOOLS
            .iter()
            .filter(|(name, _)| tools::serves(&self.caller, name))
            .filter_map(|(name, description)| {
                let schema = crate::inputs::input_schema(name)?;
                Some(Tool::new(*name, *description, Arc::new(schema)))
            })
            .collect();
        // A client on protocol 2026-07-28 (Claude Code is one) rejects a
        // listing that carries `resultType` but no cache fields, and `rmcp`
        // adds `resultType` whenever the request carries the 2026 envelope.
        // So the listing always says: do not cache, and only for this user.
        Ok(ListToolsResult {
            tools: listed,
            ..ListToolsResult::default()
        }
        .with_ttl_ms(0)
        .with_cache_scope(CacheScope::Private))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let env = Arc::clone(&self.env);
        let caller = Arc::clone(&self.caller);
        let name = request.name.to_string();
        let tool_name = name.clone();
        let args = request.arguments.unwrap_or_default();
        let resend_id = args
            .get("id")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        let outcome =
            tokio::task::spawn_blocking(move || tools::call(&env, &caller, &name, args)).await;
        let result = match outcome {
            Ok(Ok(reply)) => success(reply),
            Ok(Err(failure)) => refusal(&failure, &tool_name, resend_id.as_deref()),
            Err(e) => refusal(
                &ToolFailure::new("internal", format!("the call did not finish: {e}")),
                &tool_name,
                resend_id.as_deref(),
            ),
        };
        Ok(result.into())
    }
}
