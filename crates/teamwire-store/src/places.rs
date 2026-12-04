//! Where team databases live under `$TEAMWIRE_HOME`: each running team's
//! database under `teams/`, and each complete archive under `archive/`.
//! Readers that look across teams list them here. `reopen --restore` builds
//! its copies under `restoring/`, beside its per-team lock.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use teamwire_core::TeamName;

use crate::Store;

/// The folder under the home where `reopen --restore` builds a copy of an
/// archive, outside `teams/` so no command lists a half-built copy as a
/// team (ADR 0065).
pub fn restoring_dir(home: &Path) -> PathBuf {
    home.join("restoring")
}

/// The per-team restore lock, `restoring/<team>.lock`, for
/// `Platform::lock_file`. A restore holds it from its last look at the
/// team's state through the store write that opens the team. Close holds it
/// from its last check of the archive through the rename that deletes the
/// state folder, so neither acts on a state the other is changing. A team
/// name has no hyphen, so the name never starts a staging folder's
/// `<team>-` name.
pub fn restore_lock_path(home: &Path, team: &TeamName) -> PathBuf {
    restoring_dir(home).join(format!("{team}.lock"))
}

/// `<team>-YYYY-MM-DD`, `<team>-YYYY-MM-DD-HHMMSS` or
/// `<team>-YYYY-MM-DD-HHMMSS-<n>`, the names `close` gives an archive. A
/// team name holds no hyphen, so the prefix is unambiguous. `teamwire events
/// --archive` and `reopen --restore --archive` both take only such a name.
pub fn archive_name_ok(team: &TeamName, name: &str) -> bool {
    let Some(stamp) = name
        .strip_prefix(team.as_str())
        .and_then(|rest| rest.strip_prefix('-'))
    else {
        return false;
    };
    let shape = |text: &str, pattern: &str| {
        text.len() == pattern.len()
            && text.bytes().zip(pattern.bytes()).all(|(c, p)| match p {
                b'9' => c.is_ascii_digit(),
                _ => c == p,
            })
    };
    let numbered = stamp.get(18..).is_some_and(|n| {
        stamp.as_bytes().get(17) == Some(&b'-')
            && !n.is_empty()
            && !n.starts_with('0')
            && n.bytes().all(|c| c.is_ascii_digit())
    });
    shape(stamp, "9999-99-99")
        || shape(stamp, "9999-99-99-999999")
        || (numbered
            && stamp
                .get(..17)
                .is_some_and(|t| shape(t, "9999-99-99-999999")))
}

/// One team database found under the home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamDb {
    pub path: PathBuf,
    /// A running team, not an archive.
    pub live: bool,
    /// For an archive: when its `SHA256SUMS` was written, so the newest of
    /// several archives of one team sorts last.
    pub rank: Option<SystemTime>,
}

/// Every running team's database, then every complete archive, each group
/// sorted by path. An entry that cannot be read goes to `errors` and the
/// rest are still listed.
pub fn team_databases(home: &Path, errors: &mut Vec<String>) -> Vec<TeamDb> {
    let mut list = Vec::new();
    for (dir, live) in [("teams", true), ("archive", false)] {
        let root = home.join(dir);
        let Ok(entries) = std::fs::read_dir(&root) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = Vec::new();
        for entry in entries {
            match entry {
                Ok(entry) => paths.push(entry.path().join("team.db")),
                Err(e) => errors.push(format!("{}: {e}", root.display())),
            }
        }
        paths.sort();
        for path in paths.into_iter().filter(|p| p.is_file()) {
            // An archive without its checksum file is a copy that was cut
            // short; the team it holds is counted from elsewhere.
            let rank = if live {
                None
            } else {
                let sums = path.with_file_name("SHA256SUMS");
                match std::fs::metadata(&sums).and_then(|m| m.modified()) {
                    Ok(time) => Some(time),
                    Err(_) => continue,
                }
            };
            list.push(TeamDb { path, live, rank });
        }
    }
    list
}

/// The newest complete archive of `team`. The team row names the team; the
/// folder name cannot, since `a-2026` is a team and also the start of
/// `a-2026-2026-09-30`.
pub fn newest_archive(home: &Path, team: &TeamName, errors: &mut Vec<String>) -> Option<TeamDb> {
    let named = |db: &TeamDb| {
        Store::open_read_only_at(&db.path)
            .and_then(|store| store.read(|tx| Ok(tx.team()?.map(|t| t.name))))
            .is_ok_and(|name| name.is_some_and(|n| n == *team))
    };
    team_databases(home, errors)
        .into_iter()
        .filter(|db| !db.live && named(db))
        .max_by_key(|db| db.rank)
}
