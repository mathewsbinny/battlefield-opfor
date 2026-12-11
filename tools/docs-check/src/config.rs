//! `.docs-check.toml`: which files the documentation standard applies to, and the exceptions.
//!
//! The file is a small subset of TOML, read without a TOML library so the checker has no dependencies:
//! top-level `key = ["a", "b"]` arrays (one line or several), `[section]` headers, and `"key" = "value"` string
//! pairs inside a section. `#` starts a comment outside strings.
//!
//! ```toml
//! standard = ["docs"]                  # Markdown files that need front matter, names and folder rules
//! player = ["docs/user"]               # player pages: audience player, links only inside these folders
//! forbidden-dirs = ["research", "plans"]
//! exempt = ["docs/some/record.md"]     # no standard rules (records, frozen evidence)
//! [generated]                          # file = banner text that must stay in its first lines
//! "docs/tasks/TASKS.md" = "**Generated**"
//! [pending]                            # file or folder/ = the round that brings it under the standard
//! "docs/engine/" = "DOCS-STD1b"
//! ```

use std::collections::BTreeMap;

#[derive(Debug, Default, Clone)]
pub struct Config {
    pub standard: Vec<String>,
    pub player: Vec<String>,
    pub forbidden_dirs: Vec<String>,
    pub exempt: Vec<String>,
    pub generated: BTreeMap<String, String>,
    pub pending: BTreeMap<String, String>,
    /// Days after `last-reviewed` before a `status: current` page gets a warning.
    pub review_days: i64,
}

impl Config {
    /// The defaults when a repository has no config file: the standard's layout.
    pub fn standard_layout() -> Config {
        Config {
            standard: vec!["docs".into()],
            player: vec!["docs/user".into()],
            forbidden_dirs: [
                "research",
                "plans",
                "goals",
                "issues",
                "archive",
                "rounds",
                "procedures",
                "deliverables",
            ]
            .map(String::from)
            .to_vec(),
            review_days: 180,
            ..Config::default()
        }
    }

    pub fn parse(text: &str) -> Result<Config, String> {
        let mut c = Config::standard_layout();
        let mut section = String::new();
        let mut pending_key: Option<String> = None;
        let mut buf = String::new();
        for (i, raw) in text.lines().enumerate() {
            let line = strip_comment(raw);
            let line = line.trim();
            if let Some(key) = &pending_key {
                buf.push(' ');
                buf.push_str(line);
                if line.ends_with(']') {
                    let key = key.clone();
                    pending_key = None;
                    let v = parse_array(&buf).map_err(|e| format!("line {}: {e}", i + 1))?;
                    c.set_array(&key, v).map_err(|e| format!("line {}: {e}", i + 1))?;
                }
                continue;
            }
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') && !line.contains('=') {
                section = line[1..line.len() - 1].trim().to_owned();
                if !matches!(section.as_str(), "generated" | "pending") {
                    return Err(format!("line {}: unknown section [{section}]", i + 1));
                }
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                return Err(format!("line {}: expected key = value", i + 1));
            };
            let k = unquote(k.trim()).ok_or_else(|| format!("line {}: bad key", i + 1))?;
            let v = v.trim();
            if section.is_empty() {
                if k == "review-days" {
                    c.review_days = v
                        .parse()
                        .map_err(|_| format!("line {}: review-days is a number", i + 1))?;
                } else if v.starts_with('[') && !v.ends_with(']') {
                    pending_key = Some(k);
                    buf = v.to_owned();
                } else {
                    let arr = parse_array(v).map_err(|e| format!("line {}: {e}", i + 1))?;
                    c.set_array(&k, arr).map_err(|e| format!("line {}: {e}", i + 1))?;
                }
            } else {
                let v = unquote(v).ok_or_else(|| format!("line {}: the value is a quoted string", i + 1))?;
                if section == "generated" {
                    c.generated.insert(k, v);
                } else {
                    c.pending.insert(k, v);
                }
            }
        }
        if pending_key.is_some() {
            return Err("an array is not closed".into());
        }
        Ok(c)
    }

    fn set_array(&mut self, key: &str, v: Vec<String>) -> Result<(), String> {
        match key {
            "standard" => self.standard = v,
            "player" => self.player = v,
            "forbidden-dirs" => self.forbidden_dirs = v,
            "exempt" => self.exempt = v,
            _ => return Err(format!("unknown key {key}")),
        }
        Ok(())
    }

    /// The round a pending file waits for, if it is pending (an entry ending in `/` covers a folder).
    pub fn pending_round(&self, rel: &str) -> Option<&str> {
        self.pending
            .iter()
            .find(|(p, _)| covers(p, rel))
            .map(|(_, r)| r.as_str())
    }

    pub fn is_exempt(&self, rel: &str) -> bool {
        self.exempt.iter().any(|p| covers(p, rel))
    }

    pub fn under_standard(&self, rel: &str) -> bool {
        self.standard.iter().any(|p| covers(p, rel))
    }

    pub fn is_player(&self, rel: &str) -> bool {
        self.player.iter().any(|p| covers(p, rel))
    }
}

/// `p` names `rel` itself, or a folder that holds it.
pub fn covers(p: &str, rel: &str) -> bool {
    let p = p.trim_end_matches('/');
    rel == p || (rel.len() > p.len() && rel.starts_with(p) && rel.as_bytes()[p.len()] == b'/')
}

fn strip_comment(line: &str) -> String {
    let mut out = String::new();
    let mut quote: Option<char> = None;
    for ch in line.chars() {
        match quote {
            Some(q) if ch == q => quote = None,
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch == '#' => break,
            _ => {}
        }
        out.push(ch);
    }
    out
}

fn unquote(s: &str) -> Option<String> {
    let s = s.trim();
    for q in ['"', '\''] {
        if s.len() >= 2 && s.starts_with(q) && s.ends_with(q) {
            return Some(s[1..s.len() - 1].to_owned());
        }
    }
    if !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Some(s.to_owned());
    }
    None
}

fn parse_array(v: &str) -> Result<Vec<String>, String> {
    let inner = v
        .trim()
        .strip_prefix('[')
        .and_then(|x| x.strip_suffix(']'))
        .ok_or("expected an array of strings")?;
    inner
        .split(',')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(|x| unquote(x).ok_or_else(|| format!("{x} is not a quoted string")))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_subset() {
        let c = Config::parse(
            "# comment\nstandard = [\"docs\", \"tools/x/README.md\"]  # trailing\nexempt = [\n  \"a.md\",\n  \"b/\",\n]\nreview-days = 90\n[generated]\n\"docs/tasks/TASKS.md\" = \"**Generated** # not a comment\"\n[pending]\n\"docs/engine/\" = \"DOCS-STD1b\"\n",
        )
        .unwrap();
        assert_eq!(c.standard, ["docs", "tools/x/README.md"]);
        assert_eq!(c.exempt, ["a.md", "b/"]);
        assert_eq!(c.review_days, 90);
        assert_eq!(c.generated["docs/tasks/TASKS.md"], "**Generated** # not a comment");
        assert_eq!(c.pending_round("docs/engine/bots.md"), Some("DOCS-STD1b"));
        assert_eq!(c.pending_round("docs/engineering.md"), None);
        assert!(c.is_exempt("b/c.md"));
        assert_eq!(c.player, ["docs/user"]);
    }

    #[test]
    fn rejects_unknown_keys_and_sections() {
        assert!(Config::parse("standards = [\"docs\"]\n").is_err());
        assert!(Config::parse("[other]\n").is_err());
        assert!(Config::parse("standard = [\"docs\"\n").is_err());
    }
}
