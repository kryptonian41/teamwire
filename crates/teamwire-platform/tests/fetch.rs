//! `Platform::fetch` on the real platform: a `file://` URL reads the local
//! file, every scheme but `https` and `file` is refused before any read,
//! and the body limit holds. No test here reaches the internet: the one
//! `https` case asks a closed port on this machine.

use std::time::Duration;

use teamwire_core::{Platform, PlatformErrorCode};

fn platform() -> std::sync::Arc<dyn Platform> {
    teamwire_platform::native()
}

const SECOND: Duration = Duration::from_secs(1);

#[test]
fn a_file_url_returns_the_file_s_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("evidence.json");
    platform().write_atomic(&path, b"{\"as_of\":1}").unwrap();
    let url = format!("file://{}", path.display());
    assert_eq!(
        platform().fetch(&url, SECOND, 1024).unwrap(),
        b"{\"as_of\":1}"
    );
}

#[test]
fn a_missing_file_is_not_found_and_names_the_url() {
    let dir = tempfile::tempdir().unwrap();
    let url = format!("file://{}", dir.path().join("none.json").display());
    let err = platform().fetch(&url, SECOND, 1024).unwrap_err();
    assert_eq!(err.code, PlatformErrorCode::NotFound, "{err}");
    assert!(err.detail.contains(&url), "{err}");
}

#[test]
fn a_file_longer_than_the_limit_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("big.json");
    platform().write_atomic(&path, &[b'x'; 11]).unwrap();
    let url = format!("file://{}", path.display());
    let err = platform().fetch(&url, SECOND, 10).unwrap_err();
    assert!(err.detail.contains("10 bytes"), "{err}");
    assert_eq!(platform().fetch(&url, SECOND, 11).unwrap().len(), 11);
}

#[test]
fn a_relative_file_url_is_refused() {
    let err = platform()
        .fetch("file://evidence.json", SECOND, 1024)
        .unwrap_err();
    assert!(err.detail.contains("absolute"), "{err}");
}

#[test]
fn every_other_scheme_is_refused_before_any_read() {
    for url in [
        "http://127.0.0.1:1/e.json",
        "ftp://example.com/e.json",
        "/tmp/e.json",
        "",
    ] {
        let err = platform().fetch(url, SECOND, 1024).unwrap_err();
        assert_eq!(err.code, PlatformErrorCode::Unsupported, "{url}: {err}");
        assert!(err.detail.contains("https:// or file://"), "{url}: {err}");
    }
}

#[test]
fn an_https_request_that_cannot_connect_names_the_url() {
    // Port 1 on this machine: the connection is refused at once, and no
    // packet leaves the machine.
    let url = "https://127.0.0.1:1/e.json";
    let err = platform().fetch(url, SECOND, 1024).unwrap_err();
    assert_ne!(err.code, PlatformErrorCode::Unsupported, "{err}");
    assert!(err.detail.contains(url), "{err}");
}
