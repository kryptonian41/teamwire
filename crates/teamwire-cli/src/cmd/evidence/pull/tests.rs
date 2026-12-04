//! The paths only a terminal reaches: the questions and their answers. The
//! binary tests cover the paths without one.

use std::path::Path;

use teamwire_fakes::{FakeClock, FakePlatform};

use super::*;

const URL: &str = "https://example.com/evidence.json";

fn upstream() -> Vec<u8> {
    store::builtin_bytes().to_vec()
}

fn args() -> EvidencePullArgs {
    EvidencePullArgs {
        replace: false,
        dry_run: false,
        git: None,
    }
}

/// Runs `pull` with a terminal that answers `answer` to every question,
/// and returns the questions asked.
fn pull(
    platform: &FakePlatform,
    home: &Path,
    answer: &str,
    args: &EvidencePullArgs,
) -> Vec<String> {
    let mut asked = Vec::new();
    let mut reply = |question: &str| {
        asked.push(question.to_owned());
        answer.to_owned()
    };
    let mut ask = Ask {
        terminal: true,
        answer: &mut reply,
    };
    run(platform, &FakeClock::new(), home, URL, args, &mut ask);
    asked
}

/// The commands `run` was given, as `program arg arg ...`.
fn commands(platform: &FakePlatform) -> Vec<String> {
    platform
        .runs()
        .iter()
        .map(|(c, _)| format!("{} {}", c.program, c.args.join(" ")))
        .collect()
}

#[test]
fn with_a_terminal_and_no_copy_the_git_question_decides() {
    for (answer, git_init) in [("n\n", false), ("\n", true), ("yes\n", true)] {
        let home = tempfile::tempdir().unwrap();
        let platform = FakePlatform::new();
        platform.set_fetch(URL, Ok(upstream()));
        let asked = pull(&platform, home.path(), answer, &args());
        assert_eq!(asked, [GIT_QUESTION], "{answer:?}");
        let inits = commands(&platform)
            .iter()
            .filter(|c| c.ends_with(" init -q"))
            .count();
        assert_eq!(
            inits,
            usize::from(git_init),
            "{answer:?}: {:?}",
            commands(&platform)
        );
        assert!(store::user_file(home.path()).is_file());
    }
}

#[test]
fn a_git_flag_is_not_asked_again() {
    let home = tempfile::tempdir().unwrap();
    let platform = FakePlatform::new();
    platform.set_fetch(URL, Ok(upstream()));
    let flagged = EvidencePullArgs {
        git: Some("no".to_owned()),
        ..args()
    };
    assert!(pull(&platform, home.path(), "y", &flagged).is_empty());
    assert!(commands(&platform).is_empty(), "{:?}", commands(&platform));
}

#[test]
fn with_a_terminal_and_a_copy_enter_keeps_and_y_starts_the_backup() {
    let home = tempfile::tempdir().unwrap();
    let mine = br#"{"as_of":"2026-01-01","entries":[]}"#;
    let file = store::user_file(home.path());
    let platform = FakePlatform::new();
    platform.set_fetch(URL, Ok(upstream()));
    platform
        .create_dir_all(&store::folder(home.path()))
        .unwrap();
    platform.write_atomic(&file, mine).unwrap();

    let asked = pull(&platform, home.path(), "\n", &args());
    assert_eq!(asked, [REPLACE_QUESTION]);
    assert!(!commands(&platform).iter().any(|c| c.starts_with("zip ")));
    assert_eq!(std::fs::read(&file).unwrap(), mine);

    let asked = pull(&platform, home.path(), "y\n", &args());
    assert_eq!(asked, [REPLACE_QUESTION]);
    // The fake's zip makes no file, so the replace stops after it ran.
    assert!(
        commands(&platform)
            .iter()
            .any(|c| c.starts_with("zip -q -r -y "))
    );
    assert_eq!(std::fs::read(&file).unwrap(), mine);
}

#[test]
fn replace_asks_nothing() {
    let home = tempfile::tempdir().unwrap();
    let file = store::user_file(home.path());
    let platform = FakePlatform::new();
    platform.set_fetch(URL, Ok(upstream()));
    platform
        .create_dir_all(&store::folder(home.path()))
        .unwrap();
    platform.write_atomic(&file, b"{}").unwrap();
    let replace = EvidencePullArgs {
        replace: true,
        ..args()
    };
    assert!(pull(&platform, home.path(), "n", &replace).is_empty());
    assert!(commands(&platform).iter().any(|c| c.starts_with("zip ")));
}
