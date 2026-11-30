//! Byte-exact split files with a manifest (round WW2B3), in the format of round WW2B1's `assets/ww2/manifest.toml`.
//!
//! A `manifest.toml` lists each stored file as `[[asset]]` (`id`, `path`, `bytes`, `sha256`, `parts`). A file over
//! 999,999 bytes is stored as parts (`[[asset.part]]`: `file`, `bytes`, `sha256`, in order) whose concatenation is the
//! file, so that no tracked file reaches 1,000,000 bytes. [`read_asset`] checks every part and the whole file.
//!
//! The same subset of TOML also carries `verify-module`'s `verify.toml` ([`parse_tables`]): `key = "string"`,
//! `key = 123`, `key = true`, one-line arrays of strings, `[[table]]` and `[[table.sub]]` headers, `#` comments.
//! WW2B1's `ww2_assets` reads the same manifest layout; the two can share one reader once both are merged.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::engine_stage::sha256_hex;

/// The largest size a tracked file may have (one byte under 1,000,000).
#[allow(dead_code)]
pub const MAX_PART_BYTES: usize = 999_999;

/// One value of the TOML subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Str(String),
    Int(u64),
    Bool(bool),
    List(Vec<String>),
}

/// One table: its header (`""` for the top level, else the name inside `[[...]]`), its keys and the 1-based line of
/// its header.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Table {
    pub name: String,
    pub line: usize,
    pub keys: BTreeMap<String, Value>,
}

impl Table {
    pub fn str(&self, k: &str) -> Option<&str> {
        match self.keys.get(k) {
            Some(Value::Str(s)) => Some(s),
            _ => None,
        }
    }

    pub fn req_str(&self, k: &str) -> Result<&str, String> {
        self.str(k).ok_or_else(|| {
            format!(
                "line {}: [[{}]] needs `{k} = \"...\"`",
                self.line, self.name
            )
        })
    }

    pub fn int(&self, k: &str) -> Option<u64> {
        match self.keys.get(k) {
            Some(Value::Int(n)) => Some(*n),
            _ => None,
        }
    }

    pub fn list(&self, k: &str) -> Vec<String> {
        match self.keys.get(k) {
            Some(Value::List(v)) => v.clone(),
            Some(Value::Str(s)) => vec![s.clone()],
            _ => Vec::new(),
        }
    }
}

fn parse_string(v: &str, ln: usize) -> Result<(String, &str), String> {
    let rest = v
        .strip_prefix('"')
        .ok_or_else(|| format!("line {ln}: expected a string, got `{v}`"))?;
    let mut out = String::new();
    let mut chars = rest.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Ok((out, &rest[i + 1..])),
            '\\' => match chars.next() {
                Some((_, '"')) => out.push('"'),
                Some((_, '\\')) => out.push('\\'),
                Some((_, 'n')) => out.push('\n'),
                Some((_, 't')) => out.push('\t'),
                other => return Err(format!("line {ln}: unsupported escape {other:?}")),
            },
            c => out.push(c),
        }
    }
    Err(format!("line {ln}: unterminated string"))
}

fn strip_comment(s: &str) -> &str {
    let s = s.trim();
    if s.is_empty() || s.starts_with('#') {
        ""
    } else {
        s
    }
}

fn parse_value(v: &str, ln: usize) -> Result<Value, String> {
    let v = v.trim();
    if v.starts_with('"') {
        let (s, rest) = parse_string(v, ln)?;
        if !strip_comment(rest).is_empty() {
            return Err(format!(
                "line {ln}: text after the string: `{}`",
                rest.trim()
            ));
        }
        return Ok(Value::Str(s));
    }
    if let Some(mut rest) = v.strip_prefix('[') {
        let mut items = Vec::new();
        loop {
            rest = rest.trim_start().trim_start_matches(',').trim_start();
            if let Some(after) = rest.strip_prefix(']') {
                if !strip_comment(after).is_empty() {
                    return Err(format!("line {ln}: text after the array"));
                }
                return Ok(Value::List(items));
            }
            if rest.is_empty() {
                return Err(format!("line {ln}: arrays must close on their line"));
            }
            let (s, r) = parse_string(rest, ln)?;
            items.push(s);
            rest = r;
        }
    }
    let word = v.split('#').next().unwrap_or_default().trim();
    match word {
        "true" => Ok(Value::Bool(true)),
        "false" => Ok(Value::Bool(false)),
        _ => word.replace('_', "").parse().map(Value::Int).map_err(|_| {
            format!("line {ln}: expected a string, number, boolean or array, got `{word}`")
        }),
    }
}

/// Parse the TOML subset into tables in file order; the first table is the top level (name `""`).
pub fn parse_tables(text: &str) -> Result<Vec<Table>, String> {
    let mut tables = vec![Table::default()];
    for (i, raw) in text.lines().enumerate() {
        let ln = i + 1;
        let line = strip_comment(raw);
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix("[[").and_then(|s| s.split("]]").next()) {
            tables.push(Table {
                name: name.trim().to_string(),
                line: ln,
                keys: BTreeMap::new(),
            });
            continue;
        }
        if line.starts_with('[') {
            return Err(format!(
                "line {ln}: only [[array]] tables are supported: `{line}`"
            ));
        }
        let (k, v) = line
            .split_once('=')
            .ok_or_else(|| format!("line {ln}: expected `key = value`"))?;
        let value = parse_value(v, ln)?;
        let t = tables
            .last_mut()
            .expect("the top-level table is always present");
        if t.keys.insert(k.trim().to_string(), value).is_some() {
            return Err(format!("line {ln}: `{}` given twice", k.trim()));
        }
    }
    Ok(tables)
}

/// One part of a stored file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Part {
    pub file: String,
    pub bytes: u64,
    pub sha256: String,
}

/// One stored file of a split store.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Asset {
    pub id: String,
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
    /// Empty for a file stored whole.
    pub parts: Vec<Part>,
}

/// The `[[asset]]` / `[[asset.part]]` tables of a store's `manifest.toml` (other tables are ignored).
pub fn parse_manifest(text: &str) -> Result<Vec<Asset>, String> {
    let mut assets: Vec<Asset> = Vec::new();
    let mut declared: Vec<u64> = Vec::new();
    for t in parse_tables(text)? {
        match t.name.as_str() {
            "asset" => {
                let a = Asset {
                    id: t.req_str("id")?.to_string(),
                    path: t.req_str("path")?.to_string(),
                    bytes: t
                        .int("bytes")
                        .ok_or_else(|| format!("line {}: asset needs `bytes`", t.line))?,
                    sha256: t.req_str("sha256")?.to_ascii_lowercase(),
                    parts: Vec::new(),
                };
                if a.sha256.len() != 64 {
                    return Err(format!("asset `{}`: sha256 must have 64 digits", a.id));
                }
                declared.push(t.int("parts").unwrap_or(0));
                assets.push(a);
            }
            "asset.part" => {
                let a = assets
                    .last_mut()
                    .ok_or_else(|| format!("line {}: a part before any asset", t.line))?;
                a.parts.push(Part {
                    file: t.req_str("file")?.to_string(),
                    bytes: t
                        .int("bytes")
                        .ok_or_else(|| format!("line {}: part needs `bytes`", t.line))?,
                    sha256: t.req_str("sha256")?.to_ascii_lowercase(),
                });
            }
            _ => {}
        }
    }
    for (a, n) in assets.iter().zip(&declared) {
        if a.parts.len() as u64 != *n {
            return Err(format!(
                "asset `{}`: {n} parts declared, {} listed",
                a.id,
                a.parts.len()
            ));
        }
    }
    Ok(assets)
}

fn read_part(root: &Path, p: &Part) -> Result<Vec<u8>, String> {
    let data = fs::read(root.join(&p.file)).map_err(|e| format!("{}: {e}", p.file))?;
    if data.len() as u64 != p.bytes {
        return Err(format!(
            "{}: {} bytes, the manifest says {}",
            p.file,
            data.len(),
            p.bytes
        ));
    }
    let h = sha256_hex(&data);
    if h != p.sha256 {
        return Err(format!(
            "{}: sha256 {h}, the manifest says {}",
            p.file, p.sha256
        ));
    }
    Ok(data)
}

/// Reassemble a stored file (or read it whole) and check each part and the whole file's size and sha256.
pub fn read_asset(root: &Path, a: &Asset) -> Result<Vec<u8>, String> {
    let data = if a.parts.is_empty() {
        fs::read(root.join(&a.path)).map_err(|e| format!("{}: {e}", a.path))?
    } else {
        let mut out = Vec::with_capacity(a.bytes as usize);
        for p in &a.parts {
            out.extend_from_slice(&read_part(root, p)?);
        }
        out
    };
    if data.len() as u64 != a.bytes {
        return Err(format!(
            "{}: {} bytes, the manifest says {}",
            a.id,
            data.len(),
            a.bytes
        ));
    }
    let h = sha256_hex(&data);
    if h != a.sha256 {
        return Err(format!(
            "{}: sha256 {h}, the manifest says {}",
            a.id, a.sha256
        ));
    }
    Ok(data)
}

/// Split `data` into parts of at most [`MAX_PART_BYTES`] under `root` (`<path>.partNN`, or `<path>` itself when it
/// fits) and return the manifest text of its `[[asset]]` table.
#[allow(dead_code)]
pub fn write_split(
    root: &Path,
    id: &str,
    path: &str,
    data: &[u8],
    extra: &str,
) -> Result<String, String> {
    let dest = root.join(path);
    if let Some(p) = dest.parent() {
        fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    let chunks: Vec<&[u8]> = if data.len() <= MAX_PART_BYTES {
        Vec::new()
    } else {
        data.chunks(MAX_PART_BYTES).collect()
    };
    let mut text = format!(
        "[[asset]]\nid = \"{id}\"\npath = \"{path}\"\n{extra}bytes = {}\nsha256 = \"{}\"\nparts = {}\n",
        data.len(),
        sha256_hex(data),
        chunks.len()
    );
    if chunks.is_empty() {
        fs::write(&dest, data).map_err(|e| format!("{}: {e}", dest.display()))?;
    }
    for (n, c) in chunks.iter().enumerate() {
        let file = format!("{path}.part{:02}", n + 1);
        fs::write(root.join(&file), c).map_err(|e| format!("{file}: {e}"))?;
        text += &format!(
            "\n[[asset.part]]\nfile = \"{file}\"\nbytes = {}\nsha256 = \"{}\"\n",
            c.len(),
            sha256_hex(c)
        );
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("opfor-split-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn tables_values_and_errors() {
        let t = parse_tables(
            "format = 1\nname = \"a \\\"b\\\"\" # note\n[[x]]\nl = [\"p\", \"q\"]\nok = true\n",
        )
        .unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].int("format"), Some(1));
        assert_eq!(t[0].str("name"), Some("a \"b\""));
        assert_eq!(t[1].name, "x");
        assert_eq!(t[1].list("l"), ["p", "q"]);
        assert_eq!(t[1].keys.get("ok"), Some(&Value::Bool(true)));
        assert!(
            parse_tables("[x]\n")
                .unwrap_err()
                .contains("only [[array]]")
        );
        assert!(
            parse_tables("a = 1\na = 2\n")
                .unwrap_err()
                .contains("twice")
        );
        assert!(
            parse_tables("a = \"x\n")
                .unwrap_err()
                .contains("unterminated")
        );
    }

    #[test]
    fn a_split_file_round_trips_and_a_changed_part_fails() {
        let dir = scratch("rt");
        let whole: Vec<u8> = (0..(MAX_PART_BYTES * 2 + 17))
            .map(|i| (i * 7 % 251) as u8)
            .collect();
        let small = b"{\"k\": \"v\"}".to_vec();
        let mut text = String::from("format = 1\npart_size = 999999\n\n");
        text += &write_split(&dir, "big", "o/big.json", &whole, "").unwrap();
        text += "\n";
        text += &write_split(&dir, "small", "o/small.json", &small, "source = \"test\"\n").unwrap();
        fs::write(dir.join("manifest.toml"), &text).unwrap();
        let assets = parse_manifest(&text).unwrap();
        assert_eq!(assets.len(), 2);
        assert_eq!(assets[0].parts.len(), 3);
        assert!(
            assets[0]
                .parts
                .iter()
                .all(|p| p.bytes as usize <= MAX_PART_BYTES)
        );
        assert!(assets[1].parts.is_empty());
        assert_eq!(read_asset(&dir, &assets[0]).unwrap(), whole);
        assert_eq!(read_asset(&dir, &assets[1]).unwrap(), small);

        let p2 = dir.join("o/big.json.part02");
        let mut b = fs::read(&p2).unwrap();
        b[5] ^= 1;
        fs::write(&p2, &b).unwrap();
        let err = read_asset(&dir, &assets[0]).unwrap_err();
        assert!(
            err.contains("big.json.part02") && err.contains("sha256"),
            "{err}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_wrong_part_count_is_rejected() {
        let t = format!(
            "[[asset]]\nid = \"x\"\npath = \"x\"\nbytes = 1\nsha256 = \"{}\"\nparts = 2\n",
            "0".repeat(64)
        );
        assert!(
            parse_manifest(&t)
                .unwrap_err()
                .contains("2 parts declared, 0 listed")
        );
    }
}
