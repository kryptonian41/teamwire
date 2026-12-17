//! Who may read which "Decisions I made" blocks (ADR 0066). The tool
//! `team_decisions` and the command `teamwire decisions` both ask
//! `sees_decisions`, so a quiet reader gets the same answer from each.
//!
//! A reader in a set must write its findings before it reads another
//! reader's, or the set's readers stop being independent. So a quiet member
//! sees only what was recorded before it launched.

use crate::completion::Completion;
use crate::member::{Member, MemberKind};
use crate::timestamp::Timestamp;

/// Who reads the blocks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum DecisionsReader {
    /// A process with no member identity: the user at a terminal.
    #[default]
    User,
    Lead,
    /// A member, from its row as it stands at the read, so a relaunch that
    /// made it quiet counts at once.
    Member {
        member: Box<Member>,
        /// When the member's first generation began. A reprompt, a wake, a
        /// handoff or a reopen leaves it as it is. `None` when the store has
        /// no record of it, which hides every block from a quiet reader.
        launched_at: Option<Timestamp>,
    },
}

impl DecisionsReader {
    /// Whether this reader sees every block whatever its time, so a caller
    /// may skip reading the completions that `sees_decisions` would weigh.
    pub fn sees_all(&self) -> bool {
        match self {
            Self::User | Self::Lead => true,
            // The closer compares every member's decisions list, as its
            // preset asks; ADR 0063 makes the same exception for facts.
            Self::Member { member, .. } => member.kind == MemberKind::Closer || !member.is_quiet(),
        }
    }
}

/// Whether `reader` may see the blocks in `author`'s report. `completions`
/// holds the completions stored in `author`'s team; those of other roles
/// are passed over.
///
/// The user, the lead, a closer and a member that is not quiet see every
/// block. Any other quiet member sees the blocks only when the report was
/// recorded before that member launched. The report counts as recorded when
/// the completion that delivered it was stored: the author's newest
/// completion, if it is in the author's current generation. A reprompt, a
/// wake or a handoff starts a new generation, and the author may rewrite its
/// report in it, so until that generation has a completion nothing ties the
/// report to a time. teamwire keeps no copy of an older report, so an author
/// that reported before the reader launched and again after shows nothing.
pub fn sees_decisions(
    reader: &DecisionsReader,
    author: &Member,
    completions: &[Completion],
) -> bool {
    if reader.sees_all() {
        return true;
    }
    let DecisionsReader::Member {
        launched_at: Some(launched_at),
        ..
    } = reader
    else {
        return false;
    };
    let newest = completions
        .iter()
        .filter(|c| c.role == author.role)
        .max_by_key(|c| c.n);
    newest.is_some_and(|c| c.generation == author.generation && c.created_at < *launched_at)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::completion::{CompletionStatus, FinalSource, ReportState};
    use crate::member::{MemberState, Mode};
    use crate::names::{HarnessId, HostId, Role, Ulid};

    fn at(secs: i64) -> Timestamp {
        Timestamp::from_unix_millis(1_790_000_000_000 + secs * 1000).unwrap()
    }

    fn member(role: &str, kind: MemberKind, quiet: bool, generation: u32) -> Member {
        Member {
            role: Role::parse(role).unwrap(),
            title: "t".to_owned(),
            kind,
            mode: Mode::Pane,
            harness: HarnessId::from_static("pi"),
            host: HostId::from_static("herdr"),
            place: None,
            session_id: None,
            cwd: PathBuf::from("/r"),
            repo: None,
            branch: None,
            base: None,
            base_sha: None,
            check: None,
            owns: Vec::new(),
            deadline_s: 1800,
            state: MemberState::Started,
            generation,
            gen_started_at: at(0),
            gate_told_generation: None,
            removed_at: None,
            removed_note: None,
            quiet,
            set: None,
        }
    }

    fn completion(role: &str, generation: u32, n: u32, secs: i64) -> Completion {
        Completion {
            ulid: Ulid::from_parts(at(secs), u128::from(n)),
            role: Role::parse(role).unwrap(),
            generation,
            n,
            status: CompletionStatus::Done,
            summary: "s".to_owned(),
            final_message: None,
            final_source: FinalSource::None,
            report_state: ReportState::Delivered,
            route: None,
            reason: None,
            created_at: at(secs),
        }
    }

    /// A member reader that launched at second 100.
    fn reader(kind: MemberKind, quiet: bool) -> DecisionsReader {
        DecisionsReader::Member {
            member: Box::new(member("rev", kind, quiet, 1)),
            launched_at: Some(at(100)),
        }
    }

    /// One author's report: the author's generation now, its completions
    /// as (role, generation, n, second), and whether a quiet reader that
    /// launched at second 100 sees it.
    struct Case {
        name: &'static str,
        generation: u32,
        completions: Vec<(&'static str, u32, u32, i64)>,
        quiet_sees: bool,
    }

    fn cases() -> Vec<Case> {
        let case = |name, generation, completions, quiet_sees| Case {
            name,
            generation,
            completions,
            quiet_sees,
        };
        vec![
            case("no completion yet", 1, vec![], false),
            case("done before the launch", 1, vec![("api", 1, 1, 50)], true),
            case("done after the launch", 1, vec![("api", 1, 1, 150)], false),
            case(
                "done at the launch's own millisecond",
                1,
                vec![("api", 1, 1, 100)],
                false,
            ),
            case(
                "done before, then reprompted and working",
                2,
                vec![("api", 1, 1, 50)],
                false,
            ),
            case(
                "done before, reprompted, done again before",
                2,
                vec![("api", 1, 1, 50), ("api", 2, 2, 80)],
                true,
            ),
            case(
                "done before, reprompted, done again after",
                2,
                vec![("api", 1, 1, 50), ("api", 2, 2, 150)],
                false,
            ),
            case(
                "two results in one generation, the newer after",
                1,
                vec![("api", 1, 1, 50), ("api", 1, 2, 150)],
                false,
            ),
            case(
                "only another member's completion",
                1,
                vec![("web", 1, 1, 50)],
                false,
            ),
        ]
    }

    fn check(reader: &DecisionsReader, quiet: bool) {
        for c in cases() {
            let author = member("api", MemberKind::Implementer, false, c.generation);
            let completions: Vec<Completion> = c
                .completions
                .iter()
                .map(|&(role, generation, n, secs)| completion(role, generation, n, secs))
                .collect();
            let expected = !quiet || c.quiet_sees;
            assert_eq!(
                sees_decisions(reader, &author, &completions),
                expected,
                "{reader:?}: {}",
                c.name
            );
        }
    }

    #[test]
    fn the_user_the_lead_a_closer_and_a_member_that_is_not_quiet_see_every_block() {
        let readers = [
            DecisionsReader::User,
            DecisionsReader::Lead,
            reader(MemberKind::Implementer, false),
            reader(MemberKind::Investigator, false),
            reader(MemberKind::Closer, false),
            reader(MemberKind::Closer, true),
        ];
        for r in &readers {
            assert!(r.sees_all(), "{r:?}");
            check(r, false);
        }
    }

    #[test]
    fn a_quiet_member_sees_only_a_report_recorded_before_it_launched() {
        let readers = [
            reader(MemberKind::Reviewer, false),
            reader(MemberKind::PlanReviewer, false),
            reader(MemberKind::Reconciler, false),
            reader(MemberKind::Implementer, true),
            reader(MemberKind::Investigator, true),
        ];
        for r in &readers {
            assert!(!r.sees_all(), "{r:?}");
            check(r, true);
        }
    }

    #[test]
    fn a_quiet_member_with_no_recorded_launch_sees_no_block() {
        let unknown = DecisionsReader::Member {
            member: Box::new(member("rev", MemberKind::Reviewer, false, 1)),
            launched_at: None,
        };
        let author = member("api", MemberKind::Implementer, false, 1);
        assert!(!sees_decisions(
            &unknown,
            &author,
            &[completion("api", 1, 1, 50)]
        ));
    }
}
