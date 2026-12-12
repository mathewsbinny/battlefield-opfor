//! The per-page rules: front matter, file and folder names, public-text hygiene and control characters.

use crate::markdown;

/// One finding on a line (0: the file as a whole).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub line: usize,
    pub warning: bool,
    pub message: String,
}

impl Finding {
    pub fn error(line: usize, message: impl Into<String>) -> Finding {
        Finding {
            line,
            warning: false,
            message: message.into(),
        }
    }
    pub fn warning(line: usize, message: impl Into<String>) -> Finding {
        Finding {
            line,
            warning: true,
            message: message.into(),
        }
    }
}

pub const TYPES: [&str; 8] = [
    "tutorial",
    "how-to",
    "reference",
    "explanation",
    "decision",
    "readme",
    "record",
    "generated",
];
pub const AUDIENCES: [&str; 3] = ["player", "modder", "developer"];
const REQUIRED: [&str; 6] = ["title", "type", "audience", "status", "owner", "last-reviewed"];
const OPTIONAL: [&str; 4] = ["applies-to", "superseded-by", "tasks", "decided"];
/// Folders named after a page type: a page inside must be of that type (or a `readme` index).
const TYPE_DIRS: [(&str, &str); 5] = [
    ("tutorials", "tutorial"),
    ("how-to", "how-to"),
    ("reference", "reference"),
    ("explanation", "explanation"),
    ("decisions", "decision"),
];

/// The front matter's keys in order, with their values (quotes and trailing comments removed).
pub struct FrontMatter {
    pub fields: Vec<(String, String, usize)>,
    /// The first line after the closing `---`.
    pub body_start: usize,
}

impl FrontMatter {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(k, _, _)| k == key)
            .map(|(_, v, _)| v.as_str())
    }
    fn line_of(&self, key: &str) -> usize {
        self.fields.iter().find(|(k, _, _)| k == key).map_or(1, |(_, _, l)| *l)
    }
}

/// Reads a YAML front matter block (`---` on line 1 to the next `---`). Only flat `key: value` pairs are allowed.
pub fn front_matter(text: &str) -> Result<Option<FrontMatter>, Finding> {
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return Ok(None);
    }
    let mut fields = Vec::new();
    for (i, line) in lines.enumerate() {
        let number = i + 2;
        if line.trim_end() == "---" {
            return Ok(Some(FrontMatter {
                fields,
                body_start: number + 1,
            }));
        }
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once(':') else {
            return Err(Finding::error(
                number,
                format!("front matter: `{}` is not `key: value`", line.trim()),
            ));
        };
        if k.starts_with([' ', '\t']) {
            return Err(Finding::error(number, "front matter: nested values are not allowed"));
        }
        fields.push((k.trim().to_owned(), yaml_scalar(v), number));
    }
    Err(Finding::error(1, "front matter: no closing `---`"))
}

/// A YAML scalar: quoted ('..' or "..") or plain with an optional ` # comment`.
fn yaml_scalar(v: &str) -> String {
    let v = v.trim();
    for q in ['"', '\''] {
        if v.starts_with(q)
            && let Some(end) = v[1..].find(q)
        {
            return v[1..1 + end].to_owned();
        }
    }
    match v.find(" #") {
        Some(p) => v[..p].trim().to_owned(),
        None => v.to_owned(),
    }
}

/// A date `YYYY-MM-DD` as days since 1970-01-01.
pub fn parse_date(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let y: i64 = s[0..4].parse().ok()?;
    let m: i64 = s[5..7].parse().ok()?;
    let d: i64 = s[8..10].parse().ok()?;
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let mdays = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(1..=12).contains(&m) || d < 1 || d > mdays[(m - 1) as usize] {
        return None;
    }
    Some(days_from_civil(y, m, d))
}

/// Howard Hinnant's days_from_civil.
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The front matter and title rules for a page under the standard. `rel` is the path from the repository root.
pub fn check_front_matter(rel: &str, text: &str, player: bool, today: i64, review_days: i64) -> Vec<Finding> {
    let mut out = Vec::new();
    let fm = match front_matter(text) {
        Ok(Some(fm)) => fm,
        Ok(None) => {
            out.push(Finding::error(
                1,
                "no front matter (a `---` block with title, type, audience, status, owner, last-reviewed)",
            ));
            return out;
        }
        Err(f) => {
            out.push(f);
            return out;
        }
    };
    for (k, _, line) in &fm.fields {
        if !REQUIRED.contains(&k.as_str()) && !OPTIONAL.contains(&k.as_str()) {
            out.push(Finding::error(*line, format!("front matter: unknown key `{k}`")));
        }
        if fm.fields.iter().filter(|(k2, _, _)| k2 == k).count() > 1 {
            out.push(Finding::error(*line, format!("front matter: `{k}` given twice")));
        }
    }
    for k in REQUIRED {
        match fm.get(k) {
            None => out.push(Finding::error(1, format!("front matter: `{k}` is missing"))),
            Some("") => out.push(Finding::error(fm.line_of(k), format!("front matter: `{k}` is empty"))),
            _ => {}
        }
    }
    let ty = fm.get("type").unwrap_or("");
    if !ty.is_empty() && !TYPES.contains(&ty) {
        out.push(Finding::error(
            fm.line_of("type"),
            format!("front matter: type `{ty}` is not one of {}", TYPES.join(", ")),
        ));
    }
    let name = rel.rsplit('/').next().unwrap_or(rel);
    let dirs: Vec<&str> = rel.split('/').collect();
    let dirs = &dirs[..dirs.len() - 1];
    if name != "README.md" {
        for (dir, want) in TYPE_DIRS {
            if dirs.contains(&dir) && !ty.is_empty() && ty != want {
                out.push(Finding::error(
                    fm.line_of("type"),
                    format!("a page in `{dir}/` has type `{want}`, not `{ty}`"),
                ));
            }
        }
        if ty == "decision" && !dirs.contains(&"decisions") {
            out.push(Finding::error(
                fm.line_of("type"),
                "a decision record lives in a `decisions/` folder",
            ));
        }
    } else if !ty.is_empty() && ty != "readme" {
        out.push(Finding::error(fm.line_of("type"), "a folder README has type `readme`"));
    }
    if let Some(aud) = fm.get("audience").filter(|a| !a.is_empty()) {
        let list: Vec<&str> = aud.trim_matches(['[', ']']).split(',').map(str::trim).collect();
        for a in &list {
            if !AUDIENCES.contains(a) {
                out.push(Finding::error(
                    fm.line_of("audience"),
                    format!("front matter: audience `{a}` is not one of {}", AUDIENCES.join(", ")),
                ));
            }
        }
        if player && list != ["player"] {
            out.push(Finding::error(
                fm.line_of("audience"),
                "a player page has `audience: player` only",
            ));
        }
        if !player && list.contains(&"player") && name != "README.md" {
            out.push(Finding::error(
                fm.line_of("audience"),
                "only pages in the player folder have audience `player`",
            ));
        }
    }
    if let Some(st) = fm.get("status").filter(|s| !s.is_empty()) {
        let allowed: &[&str] = if ty == "decision" {
            &["proposed", "accepted", "superseded"]
        } else {
            &["draft", "current", "deprecated"]
        };
        if !allowed.contains(&st) {
            out.push(Finding::error(
                fm.line_of("status"),
                format!("front matter: status `{st}` is not one of {}", allowed.join(", ")),
            ));
        }
        if st == "superseded" && fm.get("superseded-by").is_none() {
            out.push(Finding::error(
                fm.line_of("status"),
                "a superseded decision names `superseded-by`",
            ));
        }
    }
    if let Some(owner) = fm.get("owner").filter(|s| !s.is_empty())
        && !owner
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        out.push(Finding::error(
            fm.line_of("owner"),
            format!("front matter: owner `{owner}` is a code area in lower case (setup, host, bots, docs...)"),
        ));
    }
    for key in ["last-reviewed", "decided"] {
        let Some(v) = fm.get(key).filter(|s| !s.is_empty()) else {
            continue;
        };
        match parse_date(v) {
            None => out.push(Finding::error(
                fm.line_of(key),
                format!("front matter: {key} `{v}` is not a date (YYYY-MM-DD)"),
            )),
            Some(d) if d > today => out.push(Finding::error(
                fm.line_of(key),
                format!("front matter: {key} {v} is in the future"),
            )),
            Some(d) if key == "last-reviewed" && fm.get("status") == Some("current") && today - d > review_days => {
                out.push(Finding::warning(
                    fm.line_of(key),
                    format!("last reviewed {v}, more than {review_days} days ago: check the page and update the date"),
                ));
            }
            _ => {}
        }
    }
    // The H1 equals the title.
    let title = fm.get("title").unwrap_or("");
    let first = text
        .lines()
        .enumerate()
        .skip(fm.body_start - 1)
        .find(|(_, l)| !l.trim().is_empty());
    match first.map(|(i, l)| (i + 1, markdown::atx_heading(l))) {
        Some((n, Some((1, h)))) => {
            if !title.is_empty() && h != title {
                out.push(Finding::error(
                    n,
                    format!("the H1 `{h}` differs from the title `{title}`"),
                ));
            }
        }
        Some((n, _)) => out.push(Finding::error(
            n,
            "the page starts with one `# ` heading equal to the title",
        )),
        None => out.push(Finding::error(fm.body_start, "the page has no body")),
    }
    let h1s = markdown::split(text)
        .0
        .iter()
        .filter(|l| matches!(markdown::atx_heading(l.text), Some((1, _))))
        .count();
    if h1s > 1 {
        out.push(Finding::error(0, format!("{h1s} H1 headings: a page has one")));
    }
    out
}

/// File and folder names for a page under the standard: lower-case kebab case; ADRs `NNNN-title.md` in a
/// `decisions/` folder; no dates; no forbidden folders.
pub fn check_names(rel: &str, forbidden: &[String]) -> Vec<Finding> {
    let mut out = Vec::new();
    let parts: Vec<&str> = rel.split('/').collect();
    let (name, dirs) = parts.split_last().unwrap_or((&"", &[]));
    for d in dirs.iter().skip(1) {
        if forbidden.iter().any(|f| f == d) {
            out.push(Finding::error(0, format!("`{d}/` is not allowed under docs (plans and defects are tasks; research becomes reference or explanation)")));
        }
        if !is_kebab(d) {
            out.push(Finding::error(
                0,
                format!("folder name `{d}` is not lower-case kebab case"),
            ));
        }
    }
    if *name == "README.md" {
        return out;
    }
    let Some(stem) = name.strip_suffix(".md") else {
        return out;
    };
    let in_decisions = dirs.last() == Some(&"decisions");
    let numbered = stem.len() > 5 && stem.as_bytes()[..4].iter().all(u8::is_ascii_digit) && stem.as_bytes()[4] == b'-';
    if in_decisions {
        if !numbered || !is_kebab(&stem[5..]) {
            out.push(Finding::error(
                0,
                format!("decision record `{name}` is named `NNNN-short-title.md`"),
            ));
        }
    } else if numbered {
        out.push(Finding::error(
            0,
            format!("`{name}`: number prefixes are for decision records only"),
        ));
    } else if !is_kebab(stem) {
        out.push(Finding::error(
            0,
            format!("file name `{name}` is not lower-case kebab case (`use-a-controller.md`)"),
        ));
    }
    if has_date(stem) {
        out.push(Finding::error(
            0,
            format!("file name `{name}` holds a date: git keeps the history"),
        ));
    }
    out
}

fn is_kebab(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn has_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.windows(10).any(|w| {
        w[..4].iter().all(u8::is_ascii_digit)
            && w[4] == b'-'
            && w[5..7].iter().all(u8::is_ascii_digit)
            && w[7] == b'-'
            && w[8..10].iter().all(u8::is_ascii_digit)
    })
}

/// Control characters: a form feed or other C0 character anywhere; a tab outside a fenced Makefile or TSV block.
/// A tab or form feed is what a shell turns `\t` / `\f` in a Windows path into.
pub fn check_control(text: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    let (_, fenced) = markdown::split(text);
    let tab_ok: std::collections::HashSet<usize> = fenced
        .iter()
        .filter(|f| matches!(f.info.as_str(), "makefile" | "make" | "tsv"))
        .map(|f| f.number)
        .collect();
    for (i, line) in text.lines().enumerate() {
        let n = i + 1;
        for ch in line.chars() {
            let c = ch as u32;
            if ch == '\t' {
                if !tab_ok.contains(&n) {
                    out.push(Finding::error(
                        n,
                        "tab character (a mangled `\\t` in a path?): use spaces",
                    ));
                    break;
                }
            } else if (c < 0x20 && ch != '\r') || c == 0x7F {
                out.push(Finding::error(
                    n,
                    format!("control character U+{c:04X} (a mangled `\\f` in a path?)"),
                ));
                break;
            }
        }
    }
    out
}

/// Public-text hygiene: no decompiler auto-names, no paths into a user profile, no e-mail addresses.
pub fn check_hygiene(text: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let n = i + 1;
        for m in auto_names(line) {
            out.push(Finding::error(n, format!("decompiler auto-name `{m}`")));
        }
        for m in profile_paths(line) {
            out.push(Finding::error(n, format!("absolute path into a user profile (`{m}`)")));
        }
        for domain in emails(line) {
            out.push(Finding::error(n, format!("e-mail address (`...@{domain}`)")));
        }
    }
    out
}

fn word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// `FUN_`, `DAT_`, `LAB_`, `PTR_`, `SUB_` followed by six or more hex digits; `param_<digit>`; `undefined<digit>`.
fn auto_names(line: &str) -> Vec<String> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let boundary = b[i].is_ascii_alphabetic() && (i == 0 || !b[i - 1].is_ascii_alphanumeric());
        if boundary {
            let rest = &line[i..];
            for p in ["FUN_", "DAT_", "LAB_", "PTR_", "SUB_"] {
                if rest.starts_with(p) {
                    let hex = rest[4..].bytes().take_while(u8::is_ascii_hexdigit).count();
                    if hex >= 6 {
                        out.push(rest[..4 + hex].to_owned());
                    }
                }
            }
            for p in ["param_", "undefined"] {
                if rest.starts_with(p) && rest.as_bytes().get(p.len()).is_some_and(u8::is_ascii_digit) {
                    out.push(rest[..p.len() + 1].to_owned());
                }
            }
        }
        i += 1;
    }
    out
}

/// `X:\Users\`, `X:/Users/`, `/c/Users/`, `/home/` followed by something that is not a placeholder.
fn profile_paths(line: &str) -> Vec<String> {
    let lower = line.to_ascii_lowercase();
    let b = lower.as_bytes();
    let mut out = Vec::new();
    for i in 0..b.len() {
        let mut end = None;
        if i + 9 <= b.len()
            && b[i].is_ascii_alphabetic()
            && b[i + 1] == b':'
            && matches!(b[i + 2], b'\\' | b'/')
            && &b[i + 3..i + 8] == b"users"
            && matches!(b[i + 8], b'\\' | b'/')
        {
            end = Some(i + 9);
        } else if b[i..].starts_with(b"/c/users/") || b[i..].starts_with(b"/home/") {
            end = Some(i + if b[i + 1] == b'c' { 9 } else { 6 });
        }
        if let Some(e) = end
            && let Some(next) = line[e..].chars().next()
            && !"<%$*{".contains(next)
            && !next.is_whitespace()
        {
            let shown: String = line[i..].chars().take(e - i + 1).collect();
            out.push(shown);
        }
    }
    out
}

/// The domains of e-mail-like `local@domain.tld` strings.
fn emails(line: &str) -> Vec<String> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let local = |c: u8| c.is_ascii_alphanumeric() || b"._%+-".contains(&c);
    for (at, _) in line.match_indices('@') {
        if at == 0 || !local(b[at - 1]) {
            continue;
        }
        let start = at + 1;
        let mut end = start;
        while end < b.len() && (b[end].is_ascii_alphanumeric() || b[end] == b'-' || b[end] == b'.') {
            end += 1;
        }
        let domain = &line[start..end];
        let labels: Vec<&str> = domain.split('.').collect();
        // a label after the first, made of two or more letters, ending at a non-word character
        let mut pos = start;
        let mut found = None;
        for (k, label) in labels.iter().enumerate() {
            if label.is_empty() {
                break;
            }
            if k >= 1 {
                let alpha = label.bytes().take_while(u8::is_ascii_alphabetic).count();
                let after = pos + alpha;
                if alpha >= 2 && (after >= b.len() || !word(b[after])) {
                    found = Some(&line[start..after]);
                    break;
                }
            }
            pos += label.len() + 1;
        }
        if let Some(d) = found {
            out.push(d.to_owned());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: &str = "2026-12-11";

    fn today() -> i64 {
        parse_date(TODAY).unwrap()
    }

    fn page(front: &str, body: &str) -> String {
        format!("---\n{front}---\n{body}")
    }

    const GOOD: &str = "title: Add a game\ntype: how-to\naudience: player\nstatus: current   # a comment\nowner: setup\nlast-reviewed: 2026-12-11\n";

    #[test]
    fn a_good_page_passes() {
        let t = page(GOOD, "# Add a game\n\nText.\n");
        assert!(check_front_matter("docs/user/how-to/add-a-game.md", &t, true, today(), 180).is_empty());
    }

    #[test]
    fn missing_and_bad_fields() {
        assert_eq!(check_front_matter("docs/x.md", "# X\n", false, today(), 180).len(), 1);
        let t = page(
            "title: X\ntype: guide\naudience: everyone\nstatus: done\nowner: Some One\nlast-reviewed: 2026-13-01\ncolour: red\n",
            "# X\n",
        );
        let f = check_front_matter("docs/dev/x.md", &t, false, today(), 180);
        let msgs: Vec<&str> = f.iter().map(|x| x.message.as_str()).collect();
        for want in [
            "type `guide`",
            "audience `everyone`",
            "status `done`",
            "owner `Some One`",
            "not a date",
            "unknown key `colour`",
        ] {
            assert!(msgs.iter().any(|m| m.contains(want)), "{want} in {msgs:?}");
        }
    }

    #[test]
    fn title_and_h1_agree() {
        let t = page(GOOD, "\n# Add a game to your install\n");
        let f = check_front_matter("docs/user/how-to/add-a-game.md", &t, true, today(), 180);
        assert!(f[0].message.contains("differs from the title"));
        let t = page(GOOD, "Text first.\n# Add a game\n");
        assert!(!check_front_matter("docs/user/how-to/a.md", &t, true, today(), 180).is_empty());
        let t = page(GOOD, "# Add a game\n# Again\n");
        assert!(!check_front_matter("docs/user/how-to/a.md", &t, true, today(), 180).is_empty());
    }

    #[test]
    fn type_folder_audience_and_status_rules() {
        let t = page(&GOOD.replace("how-to", "reference"), "# Add a game\n");
        assert!(!check_front_matter("docs/user/how-to/a.md", &t, true, today(), 180).is_empty());
        let t = page(GOOD, "# Add a game\n");
        assert!(
            !check_front_matter("docs/dev/how-to/a.md", &t, false, today(), 180).is_empty(),
            "player audience outside the player folder"
        );
        let dec = "title: 0001. Ship it\ntype: decision\naudience: developer\nstatus: superseded\nowner: docs\nlast-reviewed: 2026-12-11\ndecided: 2026-12-04\n";
        let f = check_front_matter(
            "docs/decisions/0001-ship-it.md",
            &page(dec, "# 0001. Ship it\n"),
            false,
            today(),
            180,
        );
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].message.contains("superseded-by"));
        let f = check_front_matter("docs/dev/x.md", &page(dec, "# 0001. Ship it\n"), false, today(), 180);
        assert!(f.iter().any(|x| x.message.contains("decisions/")));
    }

    #[test]
    fn review_age_is_a_warning() {
        let t = page(&GOOD.replace("2026-12-11", "2026-01-02"), "# Add a game\n");
        let f = check_front_matter("docs/user/how-to/a.md", &t, true, today(), 180);
        assert_eq!(f.len(), 1);
        assert!(f[0].warning);
        let t = page(&GOOD.replace("2026-12-11", "2027-01-02"), "# Add a game\n");
        assert!(!check_front_matter("docs/user/how-to/a.md", &t, true, today(), 180)[0].warning);
    }

    #[test]
    fn names() {
        let forbidden = vec!["research".to_owned(), "plans".to_owned()];
        assert!(check_names("docs/user/how-to/use-a-controller.md", &forbidden).is_empty());
        assert!(check_names("docs/decisions/0003-bf1943-vanilla-in-v1.md", &forbidden).is_empty());
        assert!(check_names("docs/dev/README.md", &forbidden).is_empty());
        assert_eq!(check_names("docs/SHADER_DATABASES.md", &forbidden).len(), 1);
        assert_eq!(check_names("docs/dev/0001-x.md", &forbidden).len(), 1);
        assert_eq!(check_names("docs/decisions/ship-it.md", &forbidden).len(), 1);
        assert_eq!(check_names("docs/research/x.md", &forbidden).len(), 1);
        assert_eq!(check_names("docs/dev/render-audit-2026-12-04.md", &forbidden).len(), 1);
        assert_eq!(check_names("docs/Dev/x.md", &forbidden).len(), 1);
    }

    #[test]
    fn control_characters() {
        assert_eq!(check_control("config\tfonts\n").len(), 1);
        assert_eq!(check_control("a\u{0C}b\n").len(), 1);
        assert!(check_control("```makefile\n\tcc x\n```\nline\r\n").is_empty());
        assert_eq!(check_control("```text\n\tx\n```\n").len(), 1);
    }

    #[test]
    fn hygiene() {
        assert_eq!(
            check_hygiene(concat!("FU", "N_00557150 and param_1, undefined4")).len(),
            3
        );
        assert!(
            check_hygiene(concat!(
                "the FUNC_ table, undefined behaviour, `<user-profile>`, XFU",
                "N_00557150"
            ))
            .is_empty()
        );
        assert_eq!(check_hygiene("mail someone@example.com.").len(), 1);
        assert!(check_hygiene("`@name` and crate@1.2 and x@host_name").is_empty());
        assert_eq!(
            check_hygiene("C:\\Users\\someone\\x and /c/Users/x and /home/x").len(),
            3
        );
        assert!(check_hygiene("C:\\Users\\<you> and /home/$USER").is_empty());
    }

    #[test]
    fn dates() {
        assert_eq!(parse_date("1970-01-01"), Some(0));
        assert_eq!(parse_date("2000-03-01"), Some(11_017));
        assert_eq!(
            parse_date("2024-02-29").map(|d| d - parse_date("2024-02-28").unwrap()),
            Some(1)
        );
        assert!(parse_date("2025-02-29").is_none());
        assert!(parse_date("2026-1-01").is_none());
    }
}
