//! What a reader is told about one copy of the evidence: its date, its
//! entry count, when its file changed, and its git state. `status` and the
//! comparison before a replace both print these.
//!
//! Times are UTC, written `2026-12-04 00:12Z`, with no zone name.

use std::path::Path;
use std::time::UNIX_EPOCH;

use teamwire_core::Timestamp;

/// `t` as `YYYY-MM-DD HH:MMZ`, in UTC.
pub(crate) fn utc_minute(t: Timestamp) -> String {
    let d = t.as_datetime();
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}Z",
        d.year(),
        u8::from(d.month()),
        d.day(),
        d.hour(),
        d.minute()
    )
}

/// `t` as `YYYYMMDDTHHMMSSZ`, in UTC, for a file name.
pub(crate) fn utc_stamp(t: Timestamp) -> String {
    let d = t.as_datetime();
    format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}Z",
        d.year(),
        u8::from(d.month()),
        d.day(),
        d.hour(),
        d.minute(),
        d.second()
    )
}

/// When the file at `path` was last modified, as its metadata says.
pub(crate) fn modified(path: &Path) -> Option<Timestamp> {
    let since = std::fs::metadata(path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?;
    Timestamp::from_unix_millis(i64::try_from(since.as_millis()).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_utc_to_the_minute_or_to_the_second_for_a_name() {
        // 2026-12-04T00:12:34.5Z
        let t = Timestamp::from_unix_millis(1_796_343_154_500).unwrap();
        assert_eq!(utc_minute(t), "2026-12-04 00:12Z");
        assert_eq!(utc_stamp(t), "20261204T001234Z");
    }
}
