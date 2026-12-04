//! `Platform::fetch`: one GET over `https`, or one read of a `file://` URL.
//! The local form serves a mirror on disk and the tests, which never reach
//! the internet.

use std::fs::File;
use std::io::Read as _;
use std::path::Path;
use std::time::Duration;

use teamwire_core::{PlatformError, PlatformErrorCode};

use crate::io_error;

/// The body of `url`, as `Platform::fetch` describes.
pub(crate) fn fetch(
    url: &str,
    timeout: Duration,
    max_bytes: u64,
) -> Result<Vec<u8>, PlatformError> {
    if let Some(path) = url.strip_prefix("file://") {
        return read_file(url, Path::new(path), max_bytes);
    }
    if url.starts_with("https://") {
        return get(url, timeout, max_bytes);
    }
    Err(PlatformError::new(
        PlatformErrorCode::Unsupported,
        format!("{url:?}: only https:// or file:// URLs are fetched"),
    ))
}

/// The file at `path`, read up to one byte past `max_bytes` so a longer
/// file is caught without reading all of it.
fn read_file(url: &str, path: &Path, max_bytes: u64) -> Result<Vec<u8>, PlatformError> {
    if !path.is_absolute() {
        return Err(PlatformError::new(
            PlatformErrorCode::Other,
            format!("{url}: a file:// URL needs an absolute path"),
        ));
    }
    let file = File::open(path).map_err(|e| io_error(url, &e))?;
    let mut body = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut body)
        .map_err(|e| io_error(url, &e))?;
    if u64::try_from(body.len()).map_or(true, |n| n > max_bytes) {
        return Err(too_long(url, max_bytes));
    }
    Ok(body)
}

fn too_long(url: &str, max_bytes: u64) -> PlatformError {
    PlatformError::new(
        PlatformErrorCode::Other,
        format!("{url}: the body is longer than {max_bytes} bytes"),
    )
}

/// One GET, connect to last byte bounded by `timeout`. Redirects are
/// followed, as a raw file host such as GitHub's sends them; `ureq` refuses
/// a redirect from `https` to plain `http`.
fn get(url: &str, timeout: Duration, max_bytes: u64) -> Result<Vec<u8>, PlatformError> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .https_only(true)
        .build()
        .into();
    let mut response = agent
        .get(url)
        .call()
        .map_err(|e| http_error(url, max_bytes, &e))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(PlatformError::new(
            PlatformErrorCode::Other,
            format!("{url}: status {status}"),
        ));
    }
    response
        .body_mut()
        .with_config()
        .limit(max_bytes)
        .read_to_vec()
        .map_err(|e| http_error(url, max_bytes, &e))
}

fn http_error(url: &str, max_bytes: u64, err: &ureq::Error) -> PlatformError {
    if let ureq::Error::Io(io) = err {
        return io_error(url, io);
    }
    if matches!(err, ureq::Error::BodyExceedsLimit(_)) {
        return too_long(url, max_bytes);
    }
    let code = if matches!(err, ureq::Error::Timeout(_)) {
        PlatformErrorCode::TimedOut
    } else {
        PlatformErrorCode::Other
    };
    PlatformError::new(code, format!("{url}: {err}"))
}
