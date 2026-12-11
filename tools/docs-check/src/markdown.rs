//! The Markdown this checker needs: fenced blocks, code spans, link targets, headings and GitHub's anchor slugs.

use std::collections::{HashMap, HashSet};

/// One line outside a fenced code block, with its 1-based number.
pub struct Line<'a> {
    pub number: usize,
    pub text: &'a str,
}

/// A fenced code block's lines, with the fence's info string (its language tag, lower case).
pub struct Fenced<'a> {
    pub number: usize,
    pub text: &'a str,
    pub info: String,
}

/// Splits a page into prose lines and fenced-block lines. A fence opens with three or more backticks or tildes and
/// closes with a run of the same character at least as long and nothing after it.
pub fn split(text: &str) -> (Vec<Line<'_>>, Vec<Fenced<'_>>) {
    let mut prose = Vec::new();
    let mut fenced = Vec::new();
    let mut fence: Option<(char, usize, String)> = None;
    for (i, line) in text.lines().enumerate() {
        let number = i + 1;
        let t = line.trim_start();
        let run_char = t.chars().next().filter(|c| *c == '`' || *c == '~');
        if let Some(c) = run_char {
            let run = t.chars().take_while(|x| *x == c).count();
            if run >= 3 {
                match &fence {
                    None => {
                        let info = t[run..].split_whitespace().next().unwrap_or("").to_lowercase();
                        fence = Some((c, run, info));
                        continue;
                    }
                    Some((fc, frun, _)) if *fc == c && run >= *frun && t[run..].trim().is_empty() => {
                        fence = None;
                        continue;
                    }
                    _ => {}
                }
            }
        }
        match &fence {
            None => prose.push(Line { number, text: line }),
            Some((_, _, info)) => fenced.push(Fenced {
                number,
                text: line,
                info: info.clone(),
            }),
        }
    }
    (prose, fenced)
}

/// The line with inline code spans blanked (same length in bytes), so nothing inside a span counts as a link.
pub fn strip_code_spans(line: &str) -> String {
    let b = line.as_bytes();
    let mut out = b.to_vec();
    let n = b.len();
    let mut i = 0;
    while i < n {
        match b[i] {
            b'\\' => i += 2,
            b'`' => {
                let run = b[i..].iter().take_while(|c| **c == b'`').count();
                let mut j = i + run;
                let mut close = None;
                while j < n {
                    if b[j] == b'`' {
                        let r2 = b[j..].iter().take_while(|c| **c == b'`').count();
                        if r2 == run {
                            close = Some(j);
                            break;
                        }
                        j += r2;
                    } else {
                        j += 1;
                    }
                }
                if let Some(c) = close {
                    for x in &mut out[i..c + run] {
                        *x = b' ';
                    }
                    i = c + run;
                } else {
                    i += run;
                }
            }
            _ => i += 1,
        }
    }
    // Only ASCII bytes were replaced by ASCII spaces, but a span may have held multi-byte characters: blanking
    // all of their bytes keeps the string valid UTF-8.
    String::from_utf8(out).unwrap_or_default()
}

/// The link targets on a prose line: inline links and images `[text](target)` and reference definitions
/// `[id]: target`. Code spans hold no links.
pub fn link_targets(line: &str) -> Vec<String> {
    let s = strip_code_spans(line);
    if let Some(t) = reference_definition(&s) {
        return vec![t];
    }
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(p) = s[i..].find("](").map(|p| p + i) {
        let mut j = p + 2;
        let mut depth = 1;
        while j < b.len() {
            match b[j] {
                b'(' => depth += 1,
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            j += 1;
        }
        if j >= b.len() {
            break;
        }
        let inner = s[p + 2..j].trim();
        let target = if let Some(rest) = inner.strip_prefix('<') {
            rest.split('>').next().unwrap_or("")
        } else {
            inner.split_whitespace().next().unwrap_or("")
        };
        if !target.is_empty() {
            out.push(target.to_owned());
        }
        i = j;
    }
    out
}

/// `[id]: target` with up to three spaces of indent.
fn reference_definition(s: &str) -> Option<String> {
    let indent = s.len() - s.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let rest = s[indent..].strip_prefix('[')?;
    let close = rest.find(']')?;
    if close == 0 {
        return None;
    }
    let after = rest[close + 1..].strip_prefix(':')?.trim_start();
    let after = after.strip_prefix('<').unwrap_or(after);
    let t: String = after.chars().take_while(|c| !c.is_whitespace() && *c != '>').collect();
    if t.is_empty() { None } else { Some(t) }
}

/// A target with a URL scheme (`https:`, `mailto:`) or protocol-relative `//`. A one-letter "scheme" is a drive
/// letter, which the caller reports as an absolute path.
pub fn has_scheme(t: &str) -> bool {
    if t.starts_with("//") {
        return true;
    }
    let Some(colon) = t.find(':') else { return false };
    let scheme = &t[..colon];
    scheme.len() >= 2
        && scheme.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
}

/// Decodes `%XX` escapes in a link target.
pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() && b[i + 1].is_ascii_hexdigit() && b[i + 2].is_ascii_hexdigit() {
            let hex = |c: u8| (c as char).to_digit(16).unwrap_or(0) as u8;
            out.push(hex(b[i + 1]) * 16 + hex(b[i + 2]));
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A heading's text as GitHub renders it: links and images reduced to their text, HTML tags and backticks
/// dropped, backslash escapes resolved.
fn render_plain(h: &str) -> String {
    let mut s = String::new();
    let c: Vec<char> = h.chars().collect();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch == '!' && c.get(i + 1) == Some(&'[') {
            i += 1;
            continue;
        }
        if ch == ']' && matches!(c.get(i + 1), Some('(') | Some('[')) {
            let (open, close) = if c[i + 1] == '(' { ('(', ')') } else { ('[', ']') };
            let mut depth = 0;
            let mut j = i + 1;
            while j < c.len() {
                if c[j] == open {
                    depth += 1;
                } else if c[j] == close {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                j += 1;
            }
            i = j + 1;
            continue;
        }
        if ch == '[' {
            i += 1;
            continue;
        }
        if ch == '<'
            && c.get(i + 1).is_some_and(|x| x.is_ascii_alphabetic() || *x == '/')
            && let Some(end) = c[i..].iter().position(|x| *x == '>')
        {
            i += end + 1;
            continue;
        }
        if ch == '`' {
            i += 1;
            continue;
        }
        if ch == '\\' && c.get(i + 1).is_some_and(|x| x.is_ascii_punctuation()) {
            s.push(c[i + 1]);
            i += 2;
            continue;
        }
        s.push(ch);
        i += 1;
    }
    s
}

/// GitHub's heading anchor: lower case; letters, digits, marks, `_` and `-` kept; spaces become hyphens; the rest
/// is dropped.
pub fn slug(h: &str) -> String {
    render_plain(h)
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|ch| {
            if ch.is_alphanumeric() || ch == '_' || ch == '-' || is_mark(ch) {
                Some(ch)
            } else if ch == ' ' {
                Some('-')
            } else {
                None
            }
        })
        .collect()
}

/// Combining marks in the common blocks (enough for European text).
fn is_mark(ch: char) -> bool {
    matches!(ch as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}

/// An ATX heading's text (`## Text ##`), if the line is one.
pub fn atx_heading(line: &str) -> Option<(usize, String)> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let t = &line[indent..];
    let level = t.chars().take_while(|c| *c == '#').count();
    if level == 0 || level > 6 {
        return None;
    }
    let rest = &t[level..];
    if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
        return None;
    }
    let mut h = rest.trim();
    // a closing run of #s, when separated by a space (or the whole text)
    let trimmed = h.trim_end_matches('#');
    if trimmed.len() != h.len() && (trimmed.is_empty() || trimmed.ends_with([' ', '\t'])) {
        h = trimmed.trim_end();
    }
    Some((level, h.to_owned()))
}

/// Every anchor a page offers: its headings' slugs (with -1, -2 for repeats) and explicit `<a id>` / `<a name>`.
pub fn anchors(text: &str) -> HashSet<String> {
    let mut found = HashSet::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let (prose, _) = split(text);
    let mut prev: Option<(usize, &str)> = None;
    for l in &prose {
        explicit_anchors(l.text, &mut found);
        let mut heading = atx_heading(l.text).map(|(_, h)| h);
        if heading.is_none()
            && let Some((pn, pt)) = prev
        {
            let u = l.text.trim_end();
            let ul = u.trim_start_matches(' ');
            let is_underline = u.len() - ul.len() <= 3
                && ((ul.chars().all(|c| c == '=') && !ul.is_empty())
                    || (ul.len() >= 2 && ul.chars().all(|c| c == '-')));
            let pt = pt.trim();
            let starts_block = pt.starts_with(['#', '|', '>'])
                || pt.starts_with("- ")
                || pt.starts_with("* ")
                || pt.starts_with("+ ")
                || ordered_item(pt);
            if pn + 1 == l.number && is_underline && !pt.is_empty() && !starts_block {
                heading = Some(pt.to_owned());
            }
        }
        if let Some(h) = heading {
            let base = slug(&h);
            let n = seen.entry(base.clone()).or_insert(0);
            found.insert(if *n == 0 { base.clone() } else { format!("{base}-{n}") });
            *n += 1;
        }
        prev = Some((l.number, l.text));
    }
    found
}

fn ordered_item(t: &str) -> bool {
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && t[digits..].starts_with(". ")
}

fn explicit_anchors(line: &str, out: &mut HashSet<String>) {
    let lower = line.to_ascii_lowercase();
    let mut i = 0;
    while let Some(p) = lower[i..].find("<a ").map(|p| p + i) {
        let end = lower[p..].find('>').map_or(lower.len(), |e| p + e);
        let tag = &line[p..end];
        let tl = &lower[p..end];
        for attr in ["id=\"", "name=\""] {
            if let Some(a) = tl.find(attr) {
                let v = &tag[a + attr.len()..];
                if let Some(q) = v.find('"') {
                    out.insert(v[..q].to_owned());
                }
            }
        }
        i = end.max(p + 1);
        if i >= lower.len() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_match_github() {
        assert_eq!(
            slug("Round reports (2026-11-27, static research for battlefield-opfor)"),
            "round-reports-2026-11-27-static-research-for-battlefield-opfor"
        );
        assert_eq!(slug("The `ww2` profile: what's in it?"), "the-ww2-profile-whats-in-it");
        assert_eq!(slug("[Link](x.md) and **bold**"), "link-and-bold");
        assert_eq!(slug("A / B"), "a--b");
        assert_eq!(slug("Diátaxis types"), "diátaxis-types");
    }

    #[test]
    fn repeated_and_setext_headings() {
        let a = anchors("# A\n## A\n### A\n");
        assert!(a.contains("a") && a.contains("a-1") && a.contains("a-2"));
        assert_eq!(anchors("Title\n=====\n"), HashSet::from(["title".to_owned()]));
        assert!(anchors("- item\n---\n").is_empty());
        assert!(anchors("<a id=\"here\"></a>\n").contains("here"));
        assert!(anchors("## Closed ##\n").contains("closed"));
    }

    #[test]
    fn links_outside_code_only() {
        assert_eq!(link_targets("`[x](y.md)` and [z](w.md)"), vec!["w.md"]);
        assert_eq!(link_targets("![alt](img.png) [a](<b c.md>)"), vec!["img.png", "b c.md"]);
        assert_eq!(link_targets("[a](x.md \"title\")"), vec!["x.md"]);
        assert_eq!(link_targets("[id]: ../ref.md"), vec!["../ref.md"]);
        assert_eq!(link_targets("[a](f(1).md)"), vec!["f(1).md"]);
        let (prose, fenced) = split("```\n[x](y.md)\n```\n[a](b.md)\n");
        assert_eq!(prose.len(), 1);
        assert_eq!(fenced.len(), 1);
    }

    #[test]
    fn fences_need_a_matching_close() {
        let (prose, fenced) = split("````md\n```\ninside\n```\n````\nout\n");
        assert_eq!(fenced.len(), 3);
        assert_eq!(fenced[0].info, "md");
        assert_eq!(prose.len(), 1);
    }

    #[test]
    fn schemes_and_escapes() {
        assert!(has_scheme("https://x"));
        assert!(has_scheme("mailto:a"));
        assert!(!has_scheme("C:/x"));
        assert!(!has_scheme("a.md#b:c"));
        assert_eq!(percent_decode("a%20b.md"), "a b.md");
        assert_eq!(percent_decode("100%"), "100%");
    }
}
