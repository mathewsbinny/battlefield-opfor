//! `assets/ww2`: reassemble and verify the Pacific War's own source files (round WW2B1).
//!
//! `assets/ww2/manifest.toml` lists each source file (`[[asset]]`) with its size and sha256. A file over
//! 999,999 bytes is stored as byte-exact parts (`[[asset.part]]`, in order) so that no tracked file reaches
//! 1,000,000 bytes. Licence files (`[[licence]]`) carry their own size and sha256.
//!
//! `opfor-cli ww2-assets [--assets <dir>] [--out <dir>]` checks every part, licence and whole file, and with
//! `--out` writes the reassembled files under `<dir>/<asset path>`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::engine_stage::sha256_hex;

/// The largest size a tracked file may have (one byte under 1,000,000).
pub const MAX_TRACKED_BYTES: u64 = 999_999;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Part {
    pub file: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Asset {
    pub id: String,
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
    pub licence: String,
    pub author: String,
    pub source_url: String,
    /// The declared part count (`0` for a file stored whole).
    pub parts_declared: usize,
    pub parts: Vec<Part>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest {
    pub assets: Vec<Asset>,
    pub licences: Vec<Part>,
}

enum Section {
    Top,
    Asset,
    AssetPart,
    Licence,
}

fn unquote(v: &str, line: usize) -> Result<String, String> {
    let v = v.trim();
    let inner = v
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .ok_or_else(|| format!("manifest line {line}: expected a string, got `{v}`"))?;
    Ok(inner.replace("\\\"", "\"").replace("\\\\", "\\"))
}

fn number(v: &str, line: usize) -> Result<u64, String> {
    v.trim().parse().map_err(|_| {
        format!(
            "manifest line {line}: expected a number, got `{}`",
            v.trim()
        )
    })
}

/// Parse the subset of TOML `manifest.toml` uses: `[[asset]]`, `[[asset.part]]`, `[[licence]]` tables of
/// `key = "string"`, `key = 123` and one-line arrays (arrays and unknown keys are skipped).
pub fn parse_manifest(text: &str) -> Result<Manifest, String> {
    let mut m = Manifest::default();
    let mut sec = Section::Top;
    for (i, raw) in text.lines().enumerate() {
        let ln = i + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match line {
            "[[asset]]" => {
                m.assets.push(Asset::default());
                sec = Section::Asset;
                continue;
            }
            "[[asset.part]]" => {
                let a = m
                    .assets
                    .last_mut()
                    .ok_or_else(|| format!("manifest line {ln}: part before any asset"))?;
                a.parts.push(Part::default());
                sec = Section::AssetPart;
                continue;
            }
            "[[licence]]" => {
                m.licences.push(Part::default());
                sec = Section::Licence;
                continue;
            }
            _ if line.starts_with('[') => {
                return Err(format!("manifest line {ln}: unknown table `{line}`"));
            }
            _ => {}
        }
        let (k, v) = line
            .split_once('=')
            .ok_or_else(|| format!("manifest line {ln}: expected `key = value`"))?;
        let k = k.trim();
        if v.trim().starts_with('[') {
            continue;
        }
        match sec {
            Section::Top => {}
            Section::Asset => {
                let a = m.assets.last_mut().expect("an asset table is open");
                match k {
                    "id" => a.id = unquote(v, ln)?,
                    "path" => a.path = unquote(v, ln)?,
                    "bytes" => a.bytes = number(v, ln)?,
                    "sha256" => a.sha256 = unquote(v, ln)?,
                    "licence" => a.licence = unquote(v, ln)?,
                    "author" => a.author = unquote(v, ln)?,
                    "source_url" => a.source_url = unquote(v, ln)?,
                    "parts" => a.parts_declared = number(v, ln)? as usize,
                    _ => {}
                }
            }
            Section::AssetPart | Section::Licence => {
                let p = if matches!(sec, Section::Licence) {
                    m.licences.last_mut()
                } else {
                    m.assets.last_mut().and_then(|a| a.parts.last_mut())
                }
                .expect("a part or licence table is open");
                match k {
                    "file" => p.file = unquote(v, ln)?,
                    "bytes" => p.bytes = number(v, ln)?,
                    "sha256" => p.sha256 = unquote(v, ln)?,
                    _ => {}
                }
            }
        }
    }
    for a in &m.assets {
        if a.id.is_empty() || a.path.is_empty() || a.sha256.len() != 64 {
            return Err(format!(
                "asset `{}`: id, path and a 64-digit sha256 are required",
                a.id
            ));
        }
        if a.parts.len() != a.parts_declared {
            return Err(format!(
                "asset `{}`: {} parts declared, {} listed",
                a.id,
                a.parts_declared,
                a.parts.len()
            ));
        }
        if let Some(p) = a.parts.iter().find(|p| p.bytes > MAX_TRACKED_BYTES) {
            return Err(format!(
                "{}: {} bytes, over the {MAX_TRACKED_BYTES}-byte part limit",
                p.file, p.bytes
            ));
        }
    }
    Ok(m)
}

/// Read one stored file and check its size and sha256.
fn read_checked(root: &Path, p: &Part) -> Result<Vec<u8>, String> {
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

/// Reassemble one asset from its parts (or read it whole) and check every part and the whole file.
pub fn reassemble(root: &Path, a: &Asset) -> Result<Vec<u8>, String> {
    let data = if a.parts.is_empty() {
        fs::read(root.join(&a.path)).map_err(|e| format!("{}: {e}", a.path))?
    } else {
        let mut out = Vec::with_capacity(a.bytes as usize);
        for p in &a.parts {
            out.extend_from_slice(&read_checked(root, p)?);
        }
        out
    };
    if data.len() as u64 != a.bytes {
        return Err(format!(
            "{}: {} bytes reassembled, the manifest says {}",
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

/// Verify every licence file and asset under `root`; with `out`, write each reassembled asset there.
/// Returns (asset id, bytes) for each asset.
pub fn verify_all(root: &Path, out: Option<&Path>) -> Result<Vec<(String, u64)>, String> {
    let text = fs::read_to_string(root.join("manifest.toml"))
        .map_err(|e| format!("manifest.toml: {e}"))?;
    let m = parse_manifest(&text)?;
    for l in &m.licences {
        read_checked(root, l)?;
    }
    let mut done = Vec::new();
    for a in &m.assets {
        let data = reassemble(root, a)?;
        if let Some(dir) = out {
            let dest = dir.join(&a.path);
            if let Some(p) = dest.parent() {
                fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
            }
            fs::write(&dest, &data).map_err(|e| format!("{}: {e}", dest.display()))?;
        }
        done.push((a.id.clone(), a.bytes));
    }
    Ok(done)
}

pub fn cmd_ww2_assets(root: &Path, args: &[String]) -> Result<(), String> {
    let flag = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .map(PathBuf::from)
    };
    let assets = flag("--assets").unwrap_or_else(|| root.join("assets").join("ww2"));
    let out = flag("--out");
    let done = verify_all(&assets, out.as_deref())?;
    for (id, bytes) in &done {
        println!("  {id:18} {bytes:>10} bytes  ok");
    }
    println!(
        "{}: {} assets verified against manifest.toml",
        assets.display(),
        done.len()
    );
    if let Some(o) = out {
        println!("reassembled into {}", o.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
    }

    /// The committed store: every part set reassembles to the recorded file (A1-A5 of WW2B0's inventory).
    #[test]
    fn committed_ww2_assets_reassemble_and_match_their_hashes() {
        let root = repo_root().join("assets").join("ww2");
        let done = verify_all(&root, None).expect("assets/ww2 verifies");
        let ids: Vec<&str> = done.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "type38",
                "type30",
                "m1897",
                "permanent_marker",
                "lcvp_photo"
            ]
        );
        let m = parse_manifest(&fs::read_to_string(root.join("manifest.toml")).unwrap()).unwrap();
        let parts: Vec<usize> = m.assets.iter().map(|a| a.parts.len()).collect();
        assert_eq!(parts, [7, 0, 9, 0, 3]);
        let type38 = &m.assets[0];
        assert_eq!(
            type38.sha256,
            "ba7f778431783b02e31b2acad18823676b243c1b7fa3340c4f63b4263187d7ad"
        );
        assert_eq!(type38.bytes, 6_825_056);
        for a in &m.assets {
            assert!(
                !a.author.is_empty()
                    && !a.licence.is_empty()
                    && a.source_url.starts_with("https://"),
                "{}",
                a.id
            );
            for p in &a.parts {
                assert!(p.bytes <= MAX_TRACKED_BYTES, "{}", p.file);
            }
        }
        assert!(m.licences.len() >= 6);
    }

    /// A split round trip in a temp folder, and a changed byte caught by the part hash.
    #[test]
    fn a_split_file_reassembles_and_a_changed_part_fails() {
        let dir = std::env::temp_dir().join(format!("opfor-ww2-assets-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let whole: Vec<u8> = (0..25u32).flat_map(|i| i.to_le_bytes()).collect();
        let mut text = format!(
            "format = 1\n[[asset]]\nid = \"x\"\npath = \"x.bin\"\nbytes = {}\nsha256 = \"{}\"\nparts = 3\n",
            whole.len(),
            sha256_hex(&whole)
        );
        for (n, c) in whole.chunks(40).enumerate() {
            let f = format!("x.bin.part{:02}", n + 1);
            fs::write(dir.join(&f), c).unwrap();
            text += &format!(
                "[[asset.part]]\nfile = \"{f}\"\nbytes = {}\nsha256 = \"{}\"\n",
                c.len(),
                sha256_hex(c)
            );
        }
        fs::write(dir.join("manifest.toml"), &text).unwrap();
        let out = dir.join("out");
        verify_all(&dir, Some(&out)).unwrap();
        assert_eq!(fs::read(out.join("x.bin")).unwrap(), whole);

        let mut p2 = fs::read(dir.join("x.bin.part02")).unwrap();
        p2[0] ^= 1;
        fs::write(dir.join("x.bin.part02"), &p2).unwrap();
        let err = verify_all(&dir, None).unwrap_err();
        assert!(
            err.contains("x.bin.part02") && err.contains("sha256"),
            "{err}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_wrong_part_count_is_rejected() {
        let t = "[[asset]]\nid = \"x\"\npath = \"x\"\nbytes = 1\nsha256 = \"".to_string()
            + &"0".repeat(64)
            + "\"\nparts = 2\n";
        assert!(
            parse_manifest(&t)
                .unwrap_err()
                .contains("2 parts declared, 0 listed")
        );
    }

    /// The repository's size rule: no tracked file reaches 1,000,000 bytes (split it as assets/ww2 does).
    #[test]
    fn no_tracked_file_reaches_one_million_bytes() {
        let root = repo_root();
        let out = match Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(["ls-files", "-z"])
            .output()
        {
            Ok(o) if o.status.success() => o.stdout,
            _ => {
                eprintln!("git ls-files unavailable; size check skipped");
                return;
            }
        };
        let mut checked = 0usize;
        let mut too_big = Vec::new();
        for name in out.split(|b| *b == 0).filter(|n| !n.is_empty()) {
            let rel = String::from_utf8_lossy(name);
            // a file deleted in the working tree but still in the index is not checked
            if let Ok(md) = fs::metadata(root.join(rel.as_ref())) {
                checked += 1;
                if md.len() > MAX_TRACKED_BYTES {
                    too_big.push(format!("{rel} ({} bytes)", md.len()));
                }
            }
        }
        assert!(checked > 0);
        assert!(
            too_big.is_empty(),
            "tracked files of 1,000,000 bytes or more: {too_big:?}"
        );
    }
}
