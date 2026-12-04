//! Where the evidence a command reads lives, and the one rule that picks
//! it: the user's copy at `$TEAMWIRE_HOME/evidence/evidence.json` wins when
//! it exists, and the copy compiled into the binary is read only when it
//! does not (ADR 0067).
//!
//! Never: fall back to the compiled-in copy when the user's copy exists but
//! is broken. A broken copy is an error that names the file and its first
//! problems, so the user never reads evidence they did not choose. This
//! file names nothing of the crate, so a test can compile it in by
//! `#[path]`.

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use teamwire_core::{Evidence, Platform, check_evidence};

/// The compiled-in evidence, `examples/models/evidence.json` as it was
/// when this binary was built. It is included here and nowhere else.
const BUILTIN: &str = include_str!("../../../../../examples/models/evidence.json");

/// How long a fetch of the upstream copy may take, connect to last byte.
pub(crate) const FETCH_TIMEOUT: Duration = Duration::from_secs(30);

/// The largest upstream copy a fetch accepts. Today's file is under 1 MB.
pub(crate) const FETCH_MAX_BYTES: u64 = 20 * 1024 * 1024;

/// How many problems an error about a broken copy names.
pub(crate) const PROBLEMS_SHOWN: usize = 5;

/// A failure of an evidence step, as the one line a command prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EvidenceError(pub(crate) String);

impl fmt::Display for EvidenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Where the evidence that was read came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EvidenceSource {
    /// The user's copy, at this path.
    User(PathBuf),
    /// The copy compiled into the binary.
    Builtin,
}

impl EvidenceSource {
    /// `user` or `builtin`, as `--json` writes it.
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            Self::User(_) => "user",
            Self::Builtin => "builtin",
        }
    }

    /// The user's file, or `None` for the compiled-in copy.
    pub(crate) fn path(&self) -> Option<&Path> {
        match self {
            Self::User(path) => Some(path),
            Self::Builtin => None,
        }
    }

    /// `your copy at <path>` or `built in`, for a reader.
    pub(crate) fn describe(&self) -> String {
        match self {
            Self::User(path) => format!("your copy at {}", path.display()),
            Self::Builtin => "built in".to_owned(),
        }
    }
}

/// Evidence that was read and passed the rules.
#[derive(Debug, Clone)]
pub(crate) struct Loaded {
    pub(crate) source: EvidenceSource,
    pub(crate) evidence: Evidence,
}

/// The user's evidence folder, `<home>/evidence`.
pub(crate) fn folder(home: &Path) -> PathBuf {
    home.join("evidence")
}

/// The user's evidence file, `<home>/evidence/evidence.json`.
pub(crate) fn user_file(home: &Path) -> PathBuf {
    folder(home).join("evidence.json")
}

/// The bytes of the copy compiled into the binary.
pub(crate) fn builtin_bytes() -> &'static [u8] {
    BUILTIN.as_bytes()
}

/// The copy compiled into the binary. A test proves it parses and keeps
/// the rules, so the error case means a broken build.
pub(crate) fn builtin() -> Result<Loaded, EvidenceError> {
    let evidence = parse_checked(builtin_bytes(), "the built-in evidence")?;
    Ok(Loaded {
        source: EvidenceSource::Builtin,
        evidence,
    })
}

/// Which copy precedence picks under `home`: the user's file when it
/// exists, else the compiled-in copy. Reads nothing but the file's
/// existence. A symlink counts even when its target is missing, at the file
/// or at the folder, such as a link to a drive that is not mounted: it is
/// the user's copy, one that cannot be read, never a reason to fall back.
pub(crate) fn locate(home: &Path) -> EvidenceSource {
    let path = user_file(home);
    let dir = folder(home);
    let dangling_folder = present(&dir) && !dir.exists();
    if present(&path) || dangling_folder {
        EvidenceSource::User(path)
    } else {
        EvidenceSource::Builtin
    }
}

/// True when anything is at `path`, a symlink whose target is missing
/// included. `Path::exists` follows the link and says no for that one.
pub(crate) fn present(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// The evidence precedence picks under `home`, parsed and checked. A user
/// copy that cannot be read, does not parse or breaks a rule is an error
/// naming the file; it never falls back to the compiled-in copy.
pub(crate) fn load(home: &Path) -> Result<Loaded, EvidenceError> {
    match locate(home) {
        EvidenceSource::Builtin => builtin(),
        EvidenceSource::User(path) => {
            let bytes = std::fs::read(&path)
                .map_err(|e| EvidenceError(format!("cannot read {}: {e}", path.display())))?;
            let evidence = parse_checked(&bytes, &path.display().to_string())?;
            Ok(Loaded {
                source: EvidenceSource::User(path),
                evidence,
            })
        }
    }
}

/// `bytes` as `Evidence`, without the rules. `name` says which copy, for
/// the error.
pub(crate) fn parse(bytes: &[u8], name: &str) -> Result<Evidence, EvidenceError> {
    serde_json::from_slice(bytes)
        .map_err(|e| EvidenceError(format!("{name} is not an evidence file: {e}")))
}

/// `bytes` as `Evidence` that keeps every rule of `check_evidence`. The
/// error names `name`, the number of problems and the first five.
pub(crate) fn parse_checked(bytes: &[u8], name: &str) -> Result<Evidence, EvidenceError> {
    let evidence = parse(bytes, name)?;
    let problems = check_evidence(&evidence);
    if problems.is_empty() {
        return Ok(evidence);
    }
    let shown: Vec<String> = problems
        .iter()
        .take(PROBLEMS_SHOWN)
        .map(|p| format!("  {p}"))
        .collect();
    let more = problems.len().saturating_sub(PROBLEMS_SHOWN);
    let tail = if more > 0 {
        format!("\n  and {more} more; run teamwire evidence check to see them all")
    } else {
        String::new()
    };
    Err(EvidenceError(format!(
        "{name} breaks the evidence rules ({} problems):\n{}{tail}",
        problems.len(),
        shown.join("\n")
    )))
}

/// A copy fetched from upstream that keeps every rule.
#[derive(Debug, Clone)]
pub(crate) struct Fetched {
    pub(crate) bytes: Vec<u8>,
    pub(crate) evidence: Evidence,
}

/// The evidence at `url`, fetched through `Platform::fetch` and checked. A
/// failed fetch and a copy that breaks a rule are both errors naming the
/// URL, so a caller writes nothing from either.
pub(crate) fn fetch_upstream(platform: &dyn Platform, url: &str) -> Result<Fetched, EvidenceError> {
    let bytes = platform
        .fetch(url, FETCH_TIMEOUT, FETCH_MAX_BYTES)
        .map_err(|e| {
            EvidenceError(format!(
                "cannot fetch the evidence from {url}: {}",
                e.detail
            ))
        })?;
    let evidence = parse_checked(&bytes, &format!("the upstream copy at {url}"))?;
    Ok(Fetched { bytes, evidence })
}
