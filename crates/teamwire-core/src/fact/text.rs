//! The text caps (ADR 0063 decision 2): check the length first, then clean,
//! so a text is refused whole and never cut. Only a check's output is cut.

use super::FactRefusal;
use crate::sanitize::one_line;

/// The longest entry text, `command`, `source` or `recheck`, in characters.
pub const TEXT_MAX: usize = 300;

/// How much of a command's output is kept, from its end.
pub const OUTPUT_MAX: usize = 400;

/// The longest idempotency key.
pub const KEY_MAX: usize = 64;

/// The trimmed text, refused when it is empty or longer than `TEXT_MAX`,
/// then made one printable line.
fn capped(
    text: &str,
    refuse: impl Fn(String) -> FactRefusal,
    what: &str,
) -> Result<String, FactRefusal> {
    let trimmed = text.trim();
    let chars = trimmed.chars().count();
    if chars == 0 {
        return Err(refuse(format!("{what} is empty")));
    }
    if chars > TEXT_MAX {
        return Err(refuse(format!(
            "{what} is {chars} characters; the limit is {TEXT_MAX}"
        )));
    }
    let line = one_line(trimmed, TEXT_MAX).into_string();
    if line.is_empty() {
        return Err(refuse(format!("{what} holds no printable character")));
    }
    Ok(line)
}

/// An entry's text, or `invalid.fact_text`.
pub fn clean_text(text: &str) -> Result<String, FactRefusal> {
    capped(text, FactRefusal::Text, "the text")
}

/// A retire, reject or purge reason, or `invalid.fact_text`.
pub fn clean_reason(text: &str) -> Result<String, FactRefusal> {
    capped(text, FactRefusal::Text, "the reason")
}

/// `command`, `source` or `recheck`, or `invalid.fact_evidence`.
pub fn clean_field(name: &str, text: &str) -> Result<String, FactRefusal> {
    capped(text, FactRefusal::Evidence, name)
}

/// The last `OUTPUT_MAX` characters of a command's output, as one line.
pub fn clean_output(text: &str) -> String {
    let chars = text.chars().count();
    let tail: String = text
        .chars()
        .skip(chars.saturating_sub(OUTPUT_MAX))
        .collect();
    one_line(&tail, OUTPUT_MAX).into_string()
}

/// An idempotency key: 1 to `KEY_MAX` characters with no white space.
pub fn check_key(key: &str) -> Result<(), FactRefusal> {
    let chars = key.chars().count();
    if chars == 0 || chars > KEY_MAX || key.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(FactRefusal::Invalid(format!(
            "key must be 1 to {KEY_MAX} characters with no white space"
        )));
    }
    Ok(())
}

/// A `path:line` citation: the path before the last colon, a line of at
/// least 1 after it.
pub fn parse_cite(cite: &str) -> Result<(String, u32), FactRefusal> {
    let bad = || FactRefusal::Evidence(format!("citation {cite:?} is not PATH:LINE"));
    let (path, line) = cite.rsplit_once(':').ok_or_else(bad)?;
    let line: u32 = line.parse().map_err(|_| bad())?;
    if path.is_empty() || line == 0 {
        return Err(bad());
    }
    Ok((path.to_owned(), line))
}
