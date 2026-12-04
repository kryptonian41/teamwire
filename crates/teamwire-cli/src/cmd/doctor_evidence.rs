//! The `evidence` lines of `teamwire doctor` (ADR 0067, ADR 0068): which
//! copy of the model evidence `teamwire models --for` reads, and whether the
//! user's folder has changes a refresh team would not see.
//!
//! Never: FAIL. A broken copy or an uncommitted folder is a warning, so the
//! evidence never blocks `teamwire afk start`, which refuses on a FAIL. Never
//! change a file; git is only asked about the folder's state.

use crate::cmd::doctor::{Check, Inputs};
use crate::cmd::evidence::git::git_state;
use crate::cmd::evidence::store::{self, EvidenceSource};

/// The line's name.
const NAME: &str = "evidence";

/// The evidence in use, and a warning when the user's folder is a git
/// repository with uncommitted changes.
pub(crate) fn evidence_checks(inputs: &Inputs<'_>) -> Vec<Check> {
    let mut checks = vec![match store::load(&inputs.home) {
        Ok(loaded) => {
            let date = &loaded.evidence.as_of;
            let n = loaded.evidence.entries.len();
            match &loaded.source {
                EvidenceSource::User(path) => Check::pass(
                    NAME,
                    format!("your copy at {}, as of {date}, {n} entries", path.display()),
                ),
                EvidenceSource::Builtin => Check::pass(
                    NAME,
                    format!(
                        "built in, as of {date} (run teamwire install or teamwire evidence \
                         pull for your own copy)"
                    ),
                ),
            }
        }
        // Doctor prints one line per check, so the problems are joined.
        Err(e) => Check::warn(
            NAME,
            format!(
                "{}; teamwire models --for refuses until it is fixed: run teamwire evidence \
                 check, or teamwire evidence pull to replace it",
                e.to_string().replace("\n  ", "; ").replace(":;", ":")
            ),
        ),
    }];
    let folder = store::folder(&inputs.home);
    let uncommitted =
        folder.is_dir() && git_state(inputs.git, &folder).is_some_and(|git| git.uncommitted);
    if uncommitted {
        checks.push(Check::warn(
            "evidence folder",
            format!(
                "{} has uncommitted changes; commit them, or a refresh team's \
                 worktree starts without them",
                folder.display()
            ),
        ));
    }
    checks
}
