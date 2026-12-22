//! The tools that only read: `team_status`, `team_members`, `team_log`,
//! `team_teams` and `team_decisions`. The caller is proven in its own team first; a look at
//! another team opens that team's store read-only.

use rmcp::model::JsonObject;
use serde_json::json;
use teamwire_core::{Actor, DecisionsReader, TeamName};
use teamwire_msg::{LogFilter, log_party, roster, roster_of, teams};
use teamwire_report::{
    DecisionsError, DecisionsQuery, RepoScope, decisions_reader, read_decisions,
};
use teamwire_store::Ctx;

use crate::failure::ToolFailure;
use crate::inputs::{DecisionsInput, LogInput, MembersInput};
use crate::tools::{Reply, parse, to_value};

/// Rows `team_log` returns when the caller gives no limit.
const DEFAULT_LOG_LIMIT: usize = 50;
/// Blocks `team_decisions` returns when the caller gives no limit.
const DEFAULT_DECISIONS_LIMIT: usize = 50;

pub(crate) fn run(
    ctx: &mut Ctx<'_>,
    team: &TeamName,
    actor: &Actor,
    tool: &str,
    args: JsonObject,
) -> Result<Reply, ToolFailure> {
    match tool {
        "team_status" => {
            let mut view = teamwire_watch::status_with(ctx, None);
            // The lead session id is what a member would need to speak as the
            // lead, and the progress update is the lead's view of members'
            // work (ADR 0072), so a member's view leaves both out.
            if matches!(actor, Actor::Member(_)) {
                view.lead = None;
                view.progress = None;
            }
            // The text names each member, as the structured view does: a
            // model that reads only the text must see who is in which
            // generation and state before it acts (ADR 0059).
            let each: Vec<String> = view
                .members
                .iter()
                .map(|m| format!("{}: {}, generation {}", m.role, m.state, m.generation))
                .collect();
            Ok(Reply {
                summary: listed(
                    &format!("team {team}: {} member(s)", view.members.len()),
                    &each,
                ),
                value: to_value(&view)?,
            })
        }
        "team_members" => {
            let input: MembersInput = parse(args)?;
            let of = input
                .of
                .as_deref()
                .map(|t| TeamName::parse(t).map_err(|e| ToolFailure::invalid(format!("of: {e}"))))
                .transpose()?;
            let entries = match &of {
                Some(other) if other != team => roster_of(ctx, other)?,
                _ => roster(ctx)?,
            };
            let each: Vec<String> = entries
                .iter()
                .map(|e| {
                    format!(
                        "{} ({}, {}, generation {})",
                        e.role, e.kind, e.lifecycle, e.generation
                    )
                })
                .collect();
            Ok(Reply {
                summary: listed(
                    &format!(
                        "team {}: {} member(s)",
                        of.as_ref().unwrap_or(team),
                        entries.len()
                    ),
                    &each,
                ),
                value: json!({ "members": to_value(&entries)? }),
            })
        }
        "team_log" => {
            let input: LogInput = parse(args)?;
            let role = input
                .role
                .as_deref()
                .map(|r| log_party(r, team).map_err(|e| ToolFailure::invalid(e.to_string())))
                .transpose()?;
            let rows = teamwire_msg::log(
                ctx,
                LogFilter {
                    viewer: actor.clone(),
                    role,
                    limit: Some(input.limit.unwrap_or(DEFAULT_LOG_LIMIT)),
                },
            )?;
            Ok(Reply {
                summary: format!("{} message(s)", rows.len()),
                value: json!({ "messages": to_value(&rows)? }),
            })
        }
        "team_teams" => {
            let entries = teams(ctx)?;
            Ok(Reply {
                summary: format!("{} team(s)", entries.len()),
                value: json!({ "teams": to_value(&entries)? }),
            })
        }
        "team_decisions" => {
            let input: DecisionsInput = parse(args)?;
            let of = input
                .of
                .as_deref()
                .map(|t| TeamName::parse(t).map_err(|e| ToolFailure::invalid(format!("of: {e}"))))
                .transpose()?;
            // With no `of`, no ref and no search, the caller reads its own team.
            let named = match (of, input.grep.is_some() || input.reference.is_some()) {
                (None, false) => Some(team.clone()),
                (of, _) => of,
            };
            // The tool reads only teams that worked in a repository the
            // caller's team works in; an archive may hold another company's work.
            let (own, members, reader) = ctx.store.read(|tx| {
                let reader = match actor {
                    Actor::Member(role) => decisions_reader(tx, role)?,
                    Actor::Lead => Some(DecisionsReader::Lead),
                    Actor::User => Some(DecisionsReader::User),
                    Actor::Relay | Actor::Other(_) => None,
                };
                Ok((tx.team()?, tx.members()?.items, reader))
            })?;
            let own =
                own.ok_or_else(|| ToolFailure::new("internal", "the team has no team row"))?;
            let reader = reader.ok_or_else(|| {
                ToolFailure::identity("a caller reads only as a member of its own team or its lead")
            })?;
            let scope = Some(RepoScope::new(
                own.ulid,
                &members,
                std::env::var_os("HOME").map(Into::into),
            ));
            let query = DecisionsQuery {
                team: named,
                role: input.role,
                grep: input.grep,
                reference: input.reference,
                scope,
                reader,
            };
            let mut view = read_decisions(ctx.home, &query).map_err(|e| match e {
                DecisionsError::NoSuchTeam(_) => {
                    ToolFailure::new("refused.unknown_team", e.to_string())
                }
                DecisionsError::OtherRepo(_) => {
                    ToolFailure::new("refused.other_repo", e.to_string())
                }
                DecisionsError::NoFilter => ToolFailure::invalid(e.to_string()),
            })?;
            let truncated = view.limit_blocks(input.limit.unwrap_or(DEFAULT_DECISIONS_LIMIT));
            let blocks: usize = view
                .teams
                .iter()
                .flat_map(|t| &t.members)
                .map(|m| m.blocks.len())
                .sum();
            let mut value = to_value(&view)?;
            if let (true, Some(map)) = (truncated, value.as_object_mut()) {
                map.insert("truncated".to_owned(), json!(true));
            }
            Ok(Reply {
                summary: format!("{blocks} block(s) in {} team(s)", view.teams.len()),
                value,
            })
        }
        other => Err(ToolFailure::invalid(format!("no tool named {other}"))),
    }
}

/// `head`, then each part after a colon, comma-separated.
fn listed(head: &str, parts: &[String]) -> String {
    if parts.is_empty() {
        head.to_owned()
    } else {
        format!("{head}: {}", parts.join(", "))
    }
}
