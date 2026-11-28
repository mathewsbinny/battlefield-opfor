//! The host's reader for `config/*.ini` and the profile's `.ini` files.
//!
//! One reader so every file gets the same treatment: a UTF-8 byte-order mark (Notepad writes one) is stripped
//! before the first section header is parsed, as OPFOR's `ini_bom.h` does, sections and keys match in any case,
//! `;` / `#` lines are comments and a value may be quoted (`key = "value"`).

use std::path::Path;

/// The text of an ini file without its UTF-8 byte-order mark ("" when the file can't be read).
#[must_use]
pub fn read(path: &Path) -> String {
    std::fs::read(path).map(|b| decode(&b)).unwrap_or_default()
}

/// Bytes of an ini file as text, the UTF-8 BOM stripped (invalid UTF-8 is replaced, not rejected).
#[must_use]
pub fn decode(bytes: &[u8]) -> String {
    let body = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(bytes);
    String::from_utf8_lossy(body).into_owned()
}

/// Strip a leading U+FEFF from text that was read some other way.
#[must_use]
pub fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{FEFF}').unwrap_or(text)
}

/// The value of `key` in `[section]` (the first one; quotes and surrounding spaces removed).
#[must_use]
pub fn get(text: &str, section: &str, key: &str) -> Option<String> {
    let mut sec = String::new();
    for raw in strip_bom(text).lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            sec = line[1..line.len() - 1].trim().to_ascii_lowercase();
            continue;
        }
        if !sec.eq_ignore_ascii_case(section) {
            continue;
        }
        if let Some((k, v)) = line.split_once('=')
            && k.trim().eq_ignore_ascii_case(key)
        {
            return Some(v.trim().trim_matches('"').trim().to_string());
        }
    }
    None
}

/// A boolean value: 1 / true / yes / on and 0 / false / no / off; `default` when the key is missing or unknown.
#[must_use]
pub fn get_bool(text: &str, section: &str, key: &str, default: bool) -> bool {
    match get(text, section, key).map(|v| v.to_ascii_lowercase()) {
        Some(v) if matches!(v.as_str(), "1" | "true" | "yes" | "on") => true,
        Some(v) if matches!(v.as_str(), "0" | "false" | "no" | "off") => false,
        _ => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bom_is_stripped_before_the_first_section() {
        let bytes = b"\xEF\xBB\xBF[patches]\r\noffline_network_guard = false\r\n";
        let text = decode(bytes);
        assert!(text.starts_with('['));
        assert!(!get_bool(&text, "patches", "offline_network_guard", true));
        // read as text with the BOM kept (U+FEFF), the first header still parses
        let kept = "\u{FEFF}[profile]\nname=Ann\n";
        assert_eq!(get(kept, "profile", "name").as_deref(), Some("Ann"));
    }

    #[test]
    fn sections_keys_quotes_and_defaults() {
        let t = "; comment\n[Paths]\nuserdata = \"D:\\Saves\"\n[patches]\n# x\nA=1\n";
        assert_eq!(get(t, "paths", "USERDATA").as_deref(), Some("D:\\Saves"));
        assert!(get_bool(t, "patches", "a", false));
        assert!(get_bool(t, "patches", "missing", true));
        assert!(!get_bool(t, "patches", "missing", false));
        assert_eq!(get(t, "other", "a"), None);
    }
}
