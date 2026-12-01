//! `status_at` (ADR 0063 decision 4): the status of an entry for a reader,
//! worked out at every read and never stored. `status_with` holds the rule
//! and asks a closure for blobs; `StatusReader` answers that closure with
//! git, at the reader's commit or at HEAD of the entry's own checkout.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;
use teamwire_core::fact::{Entry, Kind, OLD_AFTER_DAYS, State, Status};
use teamwire_core::{Platform, Timestamp};

use crate::git::{Git, RepoAt};

/// An entry's status, the anchored paths that changed, and why when git
/// could not answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatusOf {
    pub status: Status,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub changed: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl StatusOf {
    fn plain(status: Status) -> Self {
        Self {
            status,
            changed: Vec::new(),
            reason: None,
        }
    }
}

/// The rule, in the order of ADR 0063 decision 4. `blob_at(path)` gives
/// the blob of an anchored path where the reader reads, `Ok(None)` when no
/// file has that path, `Err` with the reason when git failed.
pub fn status_with(
    entry: &Entry,
    now: Timestamp,
    blob_at: &mut dyn FnMut(&str) -> Result<Option<String>, String>,
) -> StatusOf {
    match entry.state {
        State::Purged => return StatusOf::plain(Status::Purged),
        State::Retired => return StatusOf::plain(Status::Retired),
        State::Rejected => return StatusOf::plain(Status::Rejected),
        State::Proposed => return StatusOf::plain(Status::Proposed),
        State::Active => {}
    }
    if entry.kind == Kind::Decision {
        return StatusOf::plain(Status::Current);
    }
    if entry.check_of_newest().is_some_and(|c| !c.passed()) {
        return StatusOf::plain(Status::Contradicted);
    }
    let anchors = entry.live_anchors();
    if !anchors.is_empty() {
        let mut changed = Vec::new();
        let mut reasons = Vec::new();
        for (path, blob) in &anchors {
            match blob_at(path) {
                Ok(Some(now_blob)) if now_blob == *blob => {}
                // A check stores a file missing at its commit as "", so a
                // passing check after a deletion clears it.
                Ok(None) if blob.is_empty() => {}
                Ok(_) => changed.push(path.clone()),
                Err(why) => {
                    changed.push(path.clone());
                    reasons.push(why);
                }
            }
        }
        if changed.is_empty() {
            return StatusOf::plain(Status::Current);
        }
        return StatusOf {
            status: Status::Suspect,
            changed,
            reason: (!reasons.is_empty()).then(|| reasons.join("; ")),
        };
    }
    let limit = Duration::from_secs(OLD_AFTER_DAYS * 24 * 60 * 60);
    let older = |at: Timestamp| now.saturating_since(at) > limit;
    let revision_old = entry.newest().is_none_or(|r| older(r.written_at));
    let check_old = entry.newest_passing_check().is_none_or(|c| older(c.at));
    if revision_old && check_old {
        StatusOf::plain(Status::Old)
    } else {
        StatusOf::plain(Status::Current)
    }
}

/// Where a reader compares anchors: its checkout and the commit it reads
/// at. With no checkout, every anchored fact of a repository reads at HEAD
/// of that repository's own checkout, or is `suspect`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadAt {
    pub repo: Option<RepoAt>,
    pub dir: Option<PathBuf>,
    pub commit: Option<String>,
}

impl ReadAt {
    /// The checkout of `dir`, at `at` resolved there, else at its HEAD. A
    /// `dir` in no repository reads with no checkout. An `at` that names no
    /// commit is an error.
    pub fn resolve(
        platform: &dyn Platform,
        dir: Option<&Path>,
        at: Option<&str>,
    ) -> Result<Self, String> {
        let Some(dir) = dir else {
            return Ok(Self::default());
        };
        let git = Git::new(platform, dir);
        let Some(repo) = git.repo() else {
            if let Some(at) = at {
                return Err(format!(
                    "--at {at}: {} is in no git repository",
                    dir.display()
                ));
            }
            return Ok(Self::default());
        };
        let commit = match at {
            Some(at) => Some(git.commit(at)?),
            None => git.head().ok(),
        };
        Ok(Self {
            repo: Some(repo),
            dir: Some(dir.to_path_buf()),
            commit,
        })
    }

    pub fn key(&self) -> Option<&str> {
        self.repo.as_ref().map(|r| r.key.as_str())
    }
}

/// Status with git, for many entries: each checkout's HEAD and each blob
/// is read once.
pub struct StatusReader<'a> {
    platform: &'a dyn Platform,
    reader: &'a ReadAt,
    heads: HashMap<PathBuf, Result<(String, String), String>>,
    blobs: HashMap<(PathBuf, String, String), Result<Option<String>, String>>,
}

impl std::fmt::Debug for StatusReader<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StatusReader")
            .field("reader", &self.reader)
            .finish_non_exhaustive()
    }
}

impl<'a> StatusReader<'a> {
    pub fn new(platform: &'a dyn Platform, reader: &'a ReadAt) -> Self {
        Self {
            platform,
            reader,
            heads: HashMap::new(),
            blobs: HashMap::new(),
        }
    }

    /// The checkout and commit an entry's anchors are compared at.
    fn place_of(&mut self, entry: &Entry) -> Result<(PathBuf, String), String> {
        let Some(key) = entry.repo_key.as_deref() else {
            return Err("the entry has no repository".to_owned());
        };
        if self.reader.key() == Some(key) {
            return match (&self.reader.dir, &self.reader.commit) {
                (Some(dir), Some(commit)) => Ok((dir.clone(), commit.clone())),
                _ => Err("the reader's checkout has no HEAD".to_owned()),
            };
        }
        let Some(root) = entry.repo_root.clone() else {
            return Err(format!("no checkout of {key} is recorded"));
        };
        let platform = self.platform;
        let found = self
            .heads
            .entry(root.clone())
            .or_insert_with(|| {
                let git = Git::new(platform, &root);
                let repo = git
                    .repo()
                    .ok_or_else(|| format!("{} is no git checkout", root.display()))?;
                Ok((repo.key, git.head()?))
            })
            .clone()?;
        if found.0 != key {
            return Err(format!(
                "{} is a checkout of another repository",
                root.display()
            ));
        }
        Ok((root, found.1))
    }

    /// The status of `entry` for this reader at `now`.
    pub fn status(&mut self, entry: &Entry, now: Timestamp) -> StatusOf {
        let place = if entry.live_anchors().is_empty() {
            Err(String::new())
        } else {
            self.place_of(entry)
        };
        let platform = self.platform;
        let blobs = &mut self.blobs;
        let mut blob_at = |path: &str| -> Result<Option<String>, String> {
            let (dir, commit) = place.clone()?;
            blobs
                .entry((dir.clone(), commit.clone(), path.to_owned()))
                .or_insert_with(|| Git::new(platform, &dir).blob(&commit, path))
                .clone()
        };
        status_with(entry, now, &mut blob_at)
    }
}
