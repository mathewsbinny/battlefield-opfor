//! `opfor-cli verify-module <module>`: a module's installed bundles against the install oracle, entry by entry
//! (round WW2B3).
//!
//! Each bundle is read as a stream: its header gives every entry's name, type, flags, offset and size; the payload
//! (gzip, one or more members, or stored) is decompressed once, front to back, and each entry's bytes are hashed
//! (SHA-1, as the oracle records them) without unpacking anything to disk. Memory stays at about the largest entry.
//!
//! The oracle is OPFOR's `ww2_install_oracle.json` (path -> SHA-1 of every file of the install staging: one folder
//! per bundle, its entries under their header names, plus each packed bundle as `<folder>-00.fbrb`), stored in
//! `assets/ww2/oracles` as byte-exact parts ([`crate::split_store`]). `verify.toml` there maps each module bundle to
//! its oracle folder and lists the allowed differences, each with its reason.
//!
//! Per bundle the report counts entries that match, differ, are missing (the oracle has them, the bundle does not)
//! or are the module's own (the bundle has them, the oracle does not), and says whether the whole bundle is the
//! oracle's byte for byte. A difference outside the allowed list fails the command.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

use flate2::bufread::GzDecoder;

use crate::bfbc1::flag_val;
use crate::split_store::{self, Table};

// ---------------------------------------------------------------------------
// Streamed per-entry hashes of an FbRB bundle
// ---------------------------------------------------------------------------

/// One header entry and the SHA-1 of its bytes (`None` for a `*deleted*` marker, which has none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryHash {
    pub name: String,
    pub type_name: String,
    pub flags: u32,
    pub size: u64,
    pub sha1: Option<String>,
}

/// Every entry of a bundle in header order, whether its payload is gzip-compressed, and the file's own SHA-1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleHashes {
    pub entries: Vec<EntryHash>,
    pub zipped: bool,
    pub file_sha1: String,
}

impl BundleHashes {
    pub fn deleted(&self) -> usize {
        self.entries.iter().filter(|e| e.sha1.is_none()).count()
    }
}

struct HashingReader<R> {
    inner: R,
    h: sha1_smol::Sha1,
}

impl<R: Read> Read for HashingReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.h.update(&buf[..n]);
        Ok(n)
    }
}

fn be(h: &[u8], at: usize) -> Result<u32, String> {
    h.get(at..at + 4)
        .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
        .ok_or_else(|| format!("header truncated at {at}"))
}

fn cstr(strings: &[u8], off: usize) -> Result<String, String> {
    let rest = strings
        .get(off..)
        .ok_or_else(|| format!("string offset {off} outside the string table"))?;
    let end = rest
        .iter()
        .position(|b| *b == 0)
        .ok_or("unterminated header string")?;
    Ok(String::from_utf8_lossy(&rest[..end]).into_owned())
}

struct Record {
    name: String,
    type_name: String,
    flags: u32,
    off: u64,
    size: u64,
}

fn is_deleted(r: &Record) -> bool {
    r.size == 0 && (r.flags == 0 || r.type_name == "*deleted*")
}

fn parse_header(h: &[u8]) -> Result<(Vec<Record>, bool), String> {
    let str_len = be(h, 4)? as usize;
    let strings = h.get(8..8 + str_len).ok_or("string table truncated")?;
    let table = 8 + str_len;
    let n = be(h, table)? as usize;
    let mut recs = Vec::with_capacity(n);
    for i in 0..n {
        let at = table + 4 + 24 * i;
        recs.push(Record {
            name: cstr(strings, be(h, at)? as usize)?,
            flags: be(h, at + 4)?,
            off: u64::from(be(h, at + 8)?),
            size: u64::from(be(h, at + 12)?),
            type_name: cstr(strings, be(h, at + 20)? as usize)?,
        });
    }
    let zipped = *h
        .get(table + 4 + 24 * n)
        .ok_or("header has no payload flag")?
        != 0;
    Ok((recs, zipped))
}

/// Hash each entry's bytes from a payload stream, in payload order (entries may share or overlap bytes).
fn hash_payload<R: Read>(src: &mut R, recs: &[Record]) -> Result<Vec<Option<String>>, String> {
    let mut order: Vec<usize> = (0..recs.len()).collect();
    order.sort_by_key(|&i| (recs[i].off, i));
    let mut out = vec![None; recs.len()];
    let mut buf: Vec<u8> = Vec::new();
    let mut start = 0usize; // buf[start..] begins at stream offset `pos`
    let mut pos = 0u64;
    let mut chunk = vec![0u8; 1 << 20];
    for i in order {
        let r = &recs[i];
        if is_deleted(r) {
            continue;
        }
        if r.off > pos {
            let have = (buf.len() - start) as u64;
            let drop = have.min(r.off - pos);
            start += drop as usize;
            pos += drop;
            if r.off > pos {
                let skip = r.off - pos;
                let got = io::copy(&mut src.by_ref().take(skip), &mut io::sink())
                    .map_err(|e| e.to_string())?;
                if got != skip {
                    return Err(format!(
                        "entry `{}` starts after the end of the payload",
                        r.name
                    ));
                }
                pos = r.off;
            }
        }
        if start > (1 << 22) && start * 2 > buf.len() {
            buf.drain(..start);
            start = 0;
        }
        let need = (r.off + r.size - pos) as usize;
        while buf.len() - start < need {
            let n = src.read(&mut chunk).map_err(|e| format!("payload: {e}"))?;
            if n == 0 {
                return Err(format!(
                    "entry `{}` ends after the end of the payload",
                    r.name
                ));
            }
            buf.extend_from_slice(&chunk[..n]);
        }
        let s = start + (r.off - pos) as usize;
        out[i] = Some(
            sha1_smol::Sha1::from(&buf[s..s + r.size as usize])
                .digest()
                .to_string(),
        );
    }
    Ok(out)
}

/// A gzip stream as the game reads a bundle's header and payload: gzip members back to back, then nothing but zero
/// padding. DICE's stock layout (copied exactly by the BF1943 assembler) pads the header's gzip to 4096 bytes with
/// zeros; a reader that takes those zeros for another member fails on a bundle the game loads (FIX-SMALL,
/// `ondemand_awards-00.fbrb`). Reading stops at the first byte that does not start a member; [`GzMembers::finish`]
/// then checks that the rest is zeros.
struct GzMembers<B: BufRead> {
    dec: Option<GzDecoder<B>>,
    rest: Option<B>,
}

impl<B: BufRead> GzMembers<B> {
    fn new(src: B) -> Self {
        GzMembers {
            dec: Some(GzDecoder::new(src)),
            rest: None,
        }
    }

    /// After the stream is read to its end: every byte after the last member must be zero.
    fn finish(mut self) -> Result<(), String> {
        let mut src = match (self.dec.take(), self.rest.take()) {
            (Some(d), _) => d.into_inner(),
            (None, Some(r)) => r,
            (None, None) => return Ok(()),
        };
        let mut at = 0u64;
        loop {
            let buf = src.fill_buf().map_err(|e| format!("padding: {e}"))?;
            if buf.is_empty() {
                return Ok(());
            }
            if let Some(i) = buf.iter().position(|b| *b != 0) {
                return Err(format!(
                    "a non-zero byte 0x{:02X} {} bytes after the last gzip member",
                    buf[i],
                    at + i as u64
                ));
            }
            let n = buf.len();
            at += n as u64;
            src.consume(n);
        }
    }
}

impl<B: BufRead> Read for GzMembers<B> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        loop {
            let Some(dec) = self.dec.as_mut() else {
                return Ok(0);
            };
            let n = dec.read(buf)?;
            if n > 0 || buf.is_empty() {
                return Ok(n);
            }
            // this member ended: another one only when the next byte starts a gzip magic (padding is zeros)
            let mut src = self.dec.take().expect("decoder present").into_inner();
            let next = src.fill_buf()?;
            if next.first() == Some(&0x1F) {
                self.dec = Some(GzDecoder::new(src));
            } else {
                self.rest = Some(src);
                return Ok(0);
            }
        }
    }
}

/// A bundle's header records and whether its payload is zipped; `r` is left at the payload.
fn read_records<R: Read>(r: &mut R) -> Result<(Vec<Record>, bool), String> {
    let mut head = [0u8; 8];
    r.read_exact(&mut head)
        .map_err(|e| format!("not an FbRB bundle: {e}"))?;
    if &head[..4] != b"FbRB" {
        return Err("not an FbRB bundle (no FbRB magic)".into());
    }
    let cut = u32::from_be_bytes([head[4], head[5], head[6], head[7]]) as usize;
    let mut raw = vec![0u8; cut];
    r.read_exact(&mut raw).map_err(|e| format!("header: {e}"))?;
    let header = if raw.starts_with(&[0x1F, 0x8B]) {
        let mut h = Vec::new();
        let mut dec = GzMembers::new(&raw[..]);
        dec.read_to_end(&mut h)
            .map_err(|e| format!("header gzip: {e}"))?;
        dec.finish().map_err(|e| format!("header: {e}"))?;
        h
    } else {
        raw
    };
    parse_header(&header)
}

/// Every entry's name and type, from the bundle's header alone (the payload is not read).
pub fn entry_types(path: &Path) -> Result<Vec<(String, String)>, String> {
    let f = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (recs, _) = read_records(&mut BufReader::with_capacity(1 << 16, f))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(recs.into_iter().map(|r| (r.name, r.type_name)).collect())
}

fn hash_reader<R: Read>(r: &mut R) -> Result<(Vec<EntryHash>, bool), String> {
    let (recs, zipped) = read_records(r)?;
    let sums = if zipped {
        let mut dec = GzMembers::new(BufReader::with_capacity(1 << 16, r.by_ref()));
        let sums = hash_payload(&mut dec, &recs)?;
        io::copy(&mut dec, &mut io::sink()).map_err(|e| format!("payload gzip: {e}"))?;
        dec.finish().map_err(|e| format!("payload: {e}"))?;
        sums
    } else {
        hash_payload(r, &recs)?
    };
    let entries = recs
        .into_iter()
        .zip(sums)
        .map(|(r, sha1)| EntryHash {
            name: r.name,
            type_name: r.type_name,
            flags: r.flags,
            size: r.size,
            sha1,
        })
        .collect();
    Ok((entries, zipped))
}

/// Stream `path` once: every entry's SHA-1 and the file's.
pub fn hash_bundle(path: &Path) -> Result<BundleHashes, String> {
    let f = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut r = HashingReader {
        inner: BufReader::with_capacity(1 << 20, f),
        h: sha1_smol::Sha1::new(),
    };
    let (entries, zipped) = hash_reader(&mut r).map_err(|e| format!("{}: {e}", path.display()))?;
    io::copy(&mut r, &mut io::sink()).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(BundleHashes {
        entries,
        zipped,
        file_sha1: r.h.digest().to_string(),
    })
}

// ---------------------------------------------------------------------------
// The oracle: a flat JSON object of path -> sha1
// ---------------------------------------------------------------------------

fn json_string(s: &str, at: &mut usize) -> Result<String, String> {
    let b = s.as_bytes();
    if b.get(*at) != Some(&b'"') {
        return Err(format!("oracle JSON: a string expected at byte {at}"));
    }
    *at += 1;
    let mut out = String::new();
    loop {
        let rest = &s[*at..];
        let stop = rest
            .find(['"', '\\'])
            .ok_or("oracle JSON: unterminated string")?;
        out.push_str(&rest[..stop]);
        *at += stop;
        if b[*at] == b'"' {
            *at += 1;
            return Ok(out);
        }
        let esc = *b.get(*at + 1).ok_or("oracle JSON: bad escape")?;
        *at += 2;
        match esc {
            b'"' => out.push('"'),
            b'\\' => out.push('\\'),
            b'/' => out.push('/'),
            b'n' => out.push('\n'),
            b't' => out.push('\t'),
            b'r' => out.push('\r'),
            b'b' => out.push('\u{8}'),
            b'f' => out.push('\u{c}'),
            b'u' => {
                let hex = s.get(*at..*at + 4).ok_or("oracle JSON: short \\u escape")?;
                let mut cp =
                    u32::from_str_radix(hex, 16).map_err(|_| "oracle JSON: bad \\u escape")?;
                *at += 4;
                if (0xD800..0xDC00).contains(&cp) && s.get(*at..*at + 2) == Some("\\u") {
                    let lo = u32::from_str_radix(s.get(*at + 2..*at + 6).unwrap_or("x"), 16)
                        .map_err(|_| "bad surrogate")?;
                    cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                    *at += 6;
                }
                out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
            }
            _ => return Err("oracle JSON: bad escape".into()),
        }
    }
}

/// Parse a flat JSON object whose values are all strings.
pub fn parse_flat_json(s: &str) -> Result<BTreeMap<String, String>, String> {
    let b = s.as_bytes();
    let ws = |at: &mut usize| {
        while b.get(*at).is_some_and(u8::is_ascii_whitespace) {
            *at += 1;
        }
    };
    let mut at = 0;
    let mut out = BTreeMap::new();
    ws(&mut at);
    if b.get(at) != Some(&b'{') {
        return Err("oracle JSON: an object expected".into());
    }
    at += 1;
    ws(&mut at);
    if b.get(at) == Some(&b'}') {
        return Ok(out);
    }
    loop {
        ws(&mut at);
        let k = json_string(s, &mut at)?;
        ws(&mut at);
        if b.get(at) != Some(&b':') {
            return Err(format!("oracle JSON: `:` expected after {k}"));
        }
        at += 1;
        ws(&mut at);
        let v = json_string(s, &mut at)?;
        out.insert(k, v);
        ws(&mut at);
        match b.get(at) {
            Some(b',') => at += 1,
            Some(b'}') => return Ok(out),
            _ => return Err(format!("oracle JSON: `,` or `}}` expected at byte {at}")),
        }
    }
}

fn json_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// A flat path -> sha1 object in the oracle's own layout (sorted keys, one per line).
pub fn flat_json(map: &BTreeMap<String, String>) -> String {
    let rows: Vec<String> = map
        .iter()
        .map(|(k, v)| format!("{}: {}", json_escape(k), json_escape(v)))
        .collect();
    format!("{{\n{}\n}}", rows.join(",\n"))
}

// ---------------------------------------------------------------------------
// verify.toml
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Both have the entry; its bytes differ.
    Differs,
    /// Only the module's bundle has the entry.
    ModuleOnly,
    /// Only the oracle has the entry.
    Missing,
}

impl Kind {
    fn parse(s: &str) -> Result<Self, String> {
        match s {
            "differs" => Ok(Self::Differs),
            "module_only" => Ok(Self::ModuleOnly),
            "missing" => Ok(Self::Missing),
            o => Err(format!(
                "unknown kind `{o}` (differs, module_only or missing)"
            )),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Differs => "differs",
            Self::ModuleOnly => "module_only",
            Self::Missing => "missing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleSpec {
    /// Relative to the module folder, or `cache:<file>` for the shared cache folder.
    pub path: String,
    /// The oracle folder holding this bundle's entries (`<oracle_root>/<entry name>`).
    pub oracle_root: String,
    /// A named extra check (`ww2_common_ingame`: era-parity's WW2 HUD entries).
    pub check: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allow {
    pub bundle: String,
    /// An entry name, or a prefix ending in `*`.
    pub entry: String,
    pub kind: Kind,
    /// If given, the module's entry must have exactly these bytes.
    pub module_sha1: Option<String>,
    pub reason: String,
}

impl Allow {
    fn covers(&self, bundle: &str, row: &Row) -> bool {
        self.bundle == bundle
            && self.kind == row.kind
            && match self.entry.strip_suffix('*') {
                Some(p) => row.name.starts_with(p),
                None => row.name == self.entry,
            }
            && self
                .module_sha1
                .as_ref()
                .is_none_or(|h| row.module_sha1.as_deref() == Some(h.as_str()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub module: String,
    /// Asset ids in the store's `manifest.toml` whose JSON objects together form the oracle.
    pub oracles: Vec<String>,
    pub bundles: Vec<BundleSpec>,
    pub allows: Vec<Allow>,
}

pub fn parse_config(text: &str) -> Result<Config, String> {
    let tables = split_store::parse_tables(text)?;
    let top = &tables[0];
    let mut c = Config {
        module: top.req_str("module")?.to_string(),
        oracles: top.list("oracles"),
        bundles: Vec::new(),
        allows: Vec::new(),
    };
    if c.oracles.is_empty() {
        return Err("verify.toml: `oracles = [...]` is required".into());
    }
    for t in &tables[1..] {
        match t.name.as_str() {
            "bundle" => c.bundles.push(BundleSpec {
                path: t.req_str("path")?.to_string(),
                oracle_root: t.req_str("oracle_root")?.trim_end_matches('/').to_string(),
                check: t.str("check").map(str::to_string),
            }),
            "allow" => c.allows.push(allow_of(t)?),
            o => {
                return Err(format!(
                    "verify.toml line {}: unknown table [[{o}]]",
                    t.line
                ));
            }
        }
    }
    for a in &c.allows {
        if !c.bundles.iter().any(|b| b.path == a.bundle) {
            return Err(format!(
                "verify.toml: allowance for `{}` names no [[bundle]]",
                a.bundle
            ));
        }
    }
    Ok(c)
}

fn allow_of(t: &Table) -> Result<Allow, String> {
    let reason = t.req_str("reason")?.trim().to_string();
    if reason.is_empty() {
        return Err(format!(
            "verify.toml line {}: an allowance needs its reason",
            t.line
        ));
    }
    Ok(Allow {
        bundle: t.req_str("bundle")?.to_string(),
        entry: t.req_str("entry")?.to_string(),
        kind: Kind::parse(t.req_str("kind")?)
            .map_err(|e| format!("verify.toml line {}: {e}", t.line))?,
        module_sha1: t.str("module_sha1").map(str::to_ascii_lowercase),
        reason,
    })
}

// ---------------------------------------------------------------------------
// The comparison
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub type_name: String,
    pub kind: Kind,
    pub module_sha1: Option<String>,
    pub oracle_sha1: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BundleReport {
    pub path: String,
    pub oracle_root: String,
    pub present: bool,
    pub entries: usize,
    pub deleted: usize,
    pub matched: usize,
    /// Matched by name only when case is ignored.
    pub case_only: usize,
    /// Differences outside the allowed list.
    pub failures: Vec<Row>,
    /// Allowed differences and the index of the allowance that covers each.
    pub allowed: Vec<(Row, usize)>,
    pub file_sha1: Option<String>,
    pub oracle_file_sha1: Option<String>,
    pub check: Option<Result<String, String>>,
}

impl BundleReport {
    fn count(&self, k: Kind) -> (usize, usize) {
        (
            self.failures.iter().filter(|r| r.kind == k).count(),
            self.allowed.iter().filter(|(r, _)| r.kind == k).count(),
        )
    }

    pub fn identical_file(&self) -> bool {
        self.file_sha1.is_some() && self.file_sha1 == self.oracle_file_sha1
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub bundles: Vec<BundleReport>,
    /// Allowances no difference used (the difference they describe is gone).
    pub unused: Vec<usize>,
}

impl Report {
    pub fn failures(&self) -> usize {
        self.bundles
            .iter()
            .map(|b| b.failures.len() + usize::from(matches!(b.check, Some(Err(_)))))
            .sum()
    }
}

/// Compare one bundle's hashes with the oracle entries under `spec.oracle_root`.
pub fn compare_bundle(
    spec: &BundleSpec,
    hashes: Option<&BundleHashes>,
    oracle: &BTreeMap<String, String>,
    allows: &[Allow],
    used: &mut HashSet<usize>,
) -> BundleReport {
    let prefix = format!("{}/", spec.oracle_root);
    let want: BTreeMap<&str, &str> = oracle
        .range(prefix.clone()..)
        .take_while(|(k, _)| k.starts_with(&prefix))
        .map(|(k, v)| (&k[prefix.len()..], v.as_str()))
        .filter(|(k, _)| *k != "fbrb.manifest")
        .collect();
    let lower: HashMap<String, &str> = want.keys().map(|k| (k.to_ascii_lowercase(), *k)).collect();
    let mut rep = BundleReport {
        path: spec.path.clone(),
        oracle_root: spec.oracle_root.clone(),
        present: hashes.is_some(),
        oracle_file_sha1: oracle
            .get(&format!("{}-00.fbrb", spec.oracle_root))
            .cloned(),
        ..BundleReport::default()
    };
    let mut rows = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    if let Some(h) = hashes {
        rep.entries = h.entries.len();
        rep.deleted = h.deleted();
        rep.file_sha1 = Some(h.file_sha1.clone());
        for e in &h.entries {
            let Some(sum) = &e.sha1 else { continue };
            let key = if want.contains_key(e.name.as_str()) {
                Some(e.name.as_str())
            } else {
                let k = lower.get(&e.name.to_ascii_lowercase()).copied();
                if k.is_some() {
                    rep.case_only += 1;
                }
                k
            };
            match key {
                Some(k) => {
                    seen.insert(k);
                    if want[k] == sum {
                        rep.matched += 1;
                    } else {
                        rows.push(Row {
                            name: e.name.clone(),
                            type_name: e.type_name.clone(),
                            kind: Kind::Differs,
                            module_sha1: Some(sum.clone()),
                            oracle_sha1: Some(want[k].to_string()),
                        });
                    }
                }
                None => rows.push(Row {
                    name: e.name.clone(),
                    type_name: e.type_name.clone(),
                    kind: Kind::ModuleOnly,
                    module_sha1: Some(sum.clone()),
                    oracle_sha1: None,
                }),
            }
        }
    }
    for (k, v) in &want {
        if !seen.contains(k) {
            rows.push(Row {
                name: (*k).to_string(),
                type_name: String::new(),
                kind: Kind::Missing,
                module_sha1: None,
                oracle_sha1: Some((*v).to_string()),
            });
        }
    }
    for row in rows {
        match allows.iter().position(|a| a.covers(&spec.path, &row)) {
            Some(i) => {
                used.insert(i);
                rep.allowed.push((row, i));
            }
            None => rep.failures.push(row),
        }
    }
    rep
}

/// Run the extra check a bundle names.
fn run_check(name: &str, hashes: &BundleHashes) -> Result<String, String> {
    match name {
        "ww2_common_ingame" => {
            let names: Vec<String> = hashes
                .entries
                .iter()
                .map(|e| e.name.to_ascii_lowercase())
                .collect();
            let missing = crate::era_parity::ww2_common_missing(&names);
            if missing.is_empty() {
                Ok("era-parity: the WW2 HUD config, tips and icon sets are present".into())
            } else {
                Err(format!(
                    "era-parity: lacks {missing:?} - not a WW2 ingame base"
                ))
            }
        }
        o => Err(format!("unknown check `{o}`")),
    }
}

/// The oracle store: `manifest.toml`, `verify.toml` and the oracle files they name.
pub fn load_store(store: &Path) -> Result<(Config, BTreeMap<String, String>), String> {
    let read = |n: &str| {
        fs::read_to_string(store.join(n)).map_err(|e| format!("{}: {e}", store.join(n).display()))
    };
    let cfg = parse_config(&read("verify.toml")?)?;
    let assets = split_store::parse_manifest(&read("manifest.toml")?)?;
    let mut oracle = BTreeMap::new();
    for id in &cfg.oracles {
        let a = assets
            .iter()
            .find(|a| &a.id == id)
            .ok_or_else(|| format!("manifest.toml has no asset `{id}`"))?;
        let bytes = split_store::read_asset(store, a)?;
        let text = String::from_utf8(bytes).map_err(|_| format!("{id}: not UTF-8"))?;
        for (k, v) in parse_flat_json(&text).map_err(|e| format!("{id}: {e}"))? {
            if let Some(old) = oracle.insert(k.clone(), v.clone())
                && old != v
            {
                return Err(format!("{id}: `{k}` contradicts an earlier oracle"));
            }
        }
    }
    Ok((cfg, oracle))
}

fn resolve(spec_path: &str, module_dir: &Path, cache_dir: &Path) -> PathBuf {
    match spec_path.strip_prefix("cache:") {
        Some(rest) => cache_dir.join(rest),
        None => module_dir.join(spec_path),
    }
}

/// Verify every bundle of the config.
pub fn verify(
    cfg: &Config,
    oracle: &BTreeMap<String, String>,
    module_dir: &Path,
    cache_dir: &Path,
) -> Result<Report, String> {
    let mut used = HashSet::new();
    let mut report = Report::default();
    for spec in &cfg.bundles {
        let p = resolve(&spec.path, module_dir, cache_dir);
        let hashes = if p.is_file() {
            Some(hash_bundle(&p)?)
        } else {
            None
        };
        let mut rep = compare_bundle(spec, hashes.as_ref(), oracle, &cfg.allows, &mut used);
        if let (Some(c), Some(h)) = (&spec.check, &hashes) {
            rep.check = Some(run_check(c, h));
        }
        report.bundles.push(rep);
    }
    report.unused = (0..cfg.allows.len())
        .filter(|i| !used.contains(i))
        .collect();
    Ok(report)
}

fn by_type(rows: &[&Row]) -> String {
    let mut c: BTreeMap<&str, usize> = BTreeMap::new();
    for r in rows {
        *c.entry(if r.type_name.is_empty() {
            "?"
        } else {
            r.type_name.as_str()
        })
        .or_default() += 1;
    }
    c.iter()
        .map(|(t, n)| format!("{n} {t}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The report as text (`detail`: list every failing entry, else the first ten per bundle).
pub fn render(cfg: &Config, r: &Report, detail: bool) -> String {
    let mut o = String::new();
    let (mut tm, mut te) = (0, 0);
    for b in &r.bundles {
        tm += b.matched;
        te += b.entries - b.deleted;
        if !b.present {
            let _ = writeln!(
                o,
                "{}: MISSING BUNDLE ({} oracle entries under {})",
                b.path,
                b.failures.len(),
                b.oracle_root
            );
            continue;
        }
        let (fd, ad) = b.count(Kind::Differs);
        let (fm, am) = b.count(Kind::Missing);
        let (fo, ao) = b.count(Kind::ModuleOnly);
        let _ = writeln!(
            o,
            "{}: {} entries{}: {} match, differ {} (+{} allowed), missing {} (+{}), module-only {} (+{}){}; bundle {}",
            b.path,
            b.entries,
            if b.deleted > 0 {
                format!(" ({} deleted markers)", b.deleted)
            } else {
                String::new()
            },
            b.matched,
            fd,
            ad,
            fm,
            am,
            fo,
            ao,
            if b.case_only > 0 {
                format!(", {} by name case only", b.case_only)
            } else {
                String::new()
            },
            match (&b.oracle_file_sha1, b.identical_file()) {
                (None, _) => "has no oracle hash".to_string(),
                (Some(_), true) => "identical to the oracle's".to_string(),
                (Some(_), false) => "differs from the oracle's".to_string(),
            }
        );
        if !b.failures.is_empty() {
            let d: Vec<&Row> = b
                .failures
                .iter()
                .filter(|r| r.kind == Kind::Differs)
                .collect();
            if !d.is_empty() {
                let _ = writeln!(o, "    differ by type: {}", by_type(&d));
            }
            let n = if detail {
                b.failures.len()
            } else {
                b.failures.len().min(10)
            };
            for row in &b.failures[..n] {
                let _ = writeln!(
                    o,
                    "    {:<11} {} ({})",
                    row.kind.label(),
                    row.name,
                    row.type_name
                );
            }
            if n < b.failures.len() {
                let _ = writeln!(
                    o,
                    "    ... {} more (--detail or --json lists them)",
                    b.failures.len() - n
                );
            }
        }
        if let Some(c) = &b.check {
            let _ = writeln!(
                o,
                "    {}",
                match c {
                    Ok(m) => format!("check ok: {m}"),
                    Err(e) => format!("CHECK FAILED: {e}"),
                }
            );
        }
    }
    for i in &r.unused {
        let a = &cfg.allows[*i];
        let _ = writeln!(
            o,
            "note: allowance unused (its difference is gone): {} {} {}",
            a.bundle,
            a.kind.label(),
            a.entry
        );
    }
    let allowed: usize = r.bundles.iter().map(|b| b.allowed.len()).sum();
    let _ = writeln!(
        o,
        "{}: {} bundles, {tm} of {te} entries match the oracle, {allowed} allowed differences, {} outside the allowed list",
        cfg.module,
        r.bundles.len(),
        r.failures()
    );
    o
}

/// The report as JSON.
pub fn render_json(cfg: &Config, r: &Report) -> String {
    let row = |x: &Row, reason: Option<&str>| {
        let opt = |v: &Option<String>| v.as_deref().map_or("null".to_string(), json_escape);
        format!(
            "{{\"entry\": {}, \"type\": {}, \"kind\": \"{}\", \"module_sha1\": {}, \"oracle_sha1\": {}{}}}",
            json_escape(&x.name),
            json_escape(&x.type_name),
            x.kind.label(),
            opt(&x.module_sha1),
            opt(&x.oracle_sha1),
            reason.map_or(String::new(), |s| format!(
                ", \"reason\": {}",
                json_escape(s)
            ))
        )
    };
    let mut bundles = Vec::new();
    for b in &r.bundles {
        let fails: Vec<String> = b.failures.iter().map(|x| row(x, None)).collect();
        let allowed: Vec<String> = b
            .allowed
            .iter()
            .map(|(x, i)| row(x, Some(&cfg.allows[*i].reason)))
            .collect();
        bundles.push(format!(
            "  {{\"bundle\": {}, \"oracle_root\": {}, \"present\": {}, \"entries\": {}, \"deleted\": {}, \"matched\": {}, \
             \"case_only\": {}, \"identical_file\": {}, \"check\": {},\n   \"failures\": [{}],\n   \"allowed\": [{}]}}",
            json_escape(&b.path),
            json_escape(&b.oracle_root),
            b.present,
            b.entries,
            b.deleted,
            b.matched,
            b.case_only,
            b.identical_file(),
            match &b.check {
                None => "null".to_string(),
                Some(Ok(m)) => format!("{{\"ok\": true, \"message\": {}}}", json_escape(m)),
                Some(Err(m)) => format!("{{\"ok\": false, \"message\": {}}}", json_escape(m)),
            },
            fails.join(",\n    "),
            allowed.join(",\n    ")
        ));
    }
    let unused: Vec<String> = r
        .unused
        .iter()
        .map(|i| {
            let a = &cfg.allows[*i];
            format!(
                "{{\"bundle\": {}, \"entry\": {}, \"kind\": \"{}\"}}",
                json_escape(&a.bundle),
                json_escape(&a.entry),
                a.kind.label()
            )
        })
        .collect();
    format!(
        "{{\"module\": {}, \"failures\": {},\n \"bundles\": [\n{}\n ],\n \"unused_allowances\": [{}]}}\n",
        json_escape(&cfg.module),
        r.failures(),
        bundles.join(",\n"),
        unused.join(", ")
    )
}

/// The oracle store of a module (`SETUP-V1`: supports bf1943, bfbc1, onslaught).
pub(crate) fn default_store(root: &Path, module: &str) -> Result<PathBuf, String> {
    match module {
        "bf1943" => Ok(root.join("assets").join("ww2").join("oracles")),
        "bfbc1" => Ok(root.join("assets").join("bfbc1").join("oracles")),
        "onslaught" => Ok(root.join("assets").join("onslaught").join("oracles")),
        o => Err(format!(
            "no install oracle is recorded for module `{o}` (expected bf1943, bfbc1, or onslaught)"
        )),
    }
}

/// Capture a per-entry SHA-1 baseline oracle store (`manifest.toml`, `verify.toml`, and split JSON parts)
/// from all `.fbrb` bundles currently installed under `module_dir` (`SETUP-V1`).
pub fn capture_baseline(
    module: &str,
    module_dir: &Path,
    out_store: &Path,
) -> Result<(usize, usize), String> {
    if !module_dir.is_dir() {
        return Err(format!(
            "module directory not found: {}",
            module_dir.display()
        ));
    }
    let mut fbrbs = Vec::new();
    let mut stack = vec![module_dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let rd = fs::read_dir(&d).map_err(|e| format!("readdir {}: {e}", d.display()))?;
        for ent in rd.flatten() {
            let p = ent.path();
            if p.is_dir() {
                stack.push(p);
            } else if p
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("fbrb"))
            {
                fbrbs.push(p);
            }
        }
    }
    fbrbs.sort();
    if fbrbs.is_empty() {
        return Err(format!(
            "no .fbrb bundles found under {}",
            module_dir.display()
        ));
    }

    let mut oracle: BTreeMap<String, String> = BTreeMap::new();
    let mut bundle_specs: Vec<(String, String)> = Vec::new();
    for p in &fbrbs {
        let rel = p
            .strip_prefix(module_dir)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        let root_prefix = rel
            .strip_suffix("-00.fbrb")
            .or_else(|| rel.strip_suffix(".fbrb"))
            .unwrap_or(&rel)
            .to_string();
        let h = hash_bundle(p)?;
        for e in &h.entries {
            if let Some(ref s) = e.sha1 {
                let k = format!("{root_prefix}/{}", e.name);
                oracle.insert(k, s.clone());
            }
        }
        oracle.insert(format!("{root_prefix}-00.fbrb"), h.file_sha1);
        bundle_specs.push((rel, root_prefix));
    }

    fs::create_dir_all(out_store).map_err(|e| format!("mkdir {}: {e}", out_store.display()))?;
    let oracle_id = format!("{module}_baseline_oracle");
    let oracle_file = format!("{oracle_id}.json");
    let json_text = flat_json(&oracle);
    let json_bytes = json_text.as_bytes();
    let full_sha256 = xenolith_ledger::sha256::hex(json_bytes);

    const PART_SIZE: usize = 999_999;
    let mut manifest = String::new();
    let _ = writeln!(
        manifest,
        "# Generated baseline oracle for `{module}` (SETUP-V1)"
    );
    let _ = writeln!(manifest, "format = 1");
    let _ = writeln!(manifest, "part_size = {PART_SIZE}\n");
    let _ = writeln!(manifest, "[[asset]]");
    let _ = writeln!(manifest, "id = \"{oracle_id}\"");
    let _ = writeln!(manifest, "path = \"{oracle_file}\"");
    let _ = writeln!(manifest, "source = \"captured from modules/{module}\"");
    let _ = writeln!(manifest, "bytes = {}", json_bytes.len());
    let _ = writeln!(manifest, "sha256 = \"{full_sha256}\"");

    if json_bytes.len() <= PART_SIZE {
        let _ = writeln!(manifest, "parts = 0\n");
        xenolith_ledger::atomic::write(&out_store.join(&oracle_file), &[json_bytes])
            .map_err(|e| format!("write {oracle_file}: {e}"))?;
    } else {
        let chunks: Vec<&[u8]> = json_bytes.chunks(PART_SIZE).collect();
        let _ = writeln!(manifest, "parts = {}\n", chunks.len());
        for (i, ch) in chunks.iter().enumerate() {
            let part_name = format!("{oracle_file}.part{:02}", i + 1);
            let psha = xenolith_ledger::sha256::hex(ch);
            xenolith_ledger::atomic::write(&out_store.join(&part_name), &[ch])
                .map_err(|e| format!("write {part_name}: {e}"))?;
            let _ = writeln!(manifest, "[[asset.part]]");
            let _ = writeln!(manifest, "file = \"{part_name}\"");
            let _ = writeln!(manifest, "bytes = {}", ch.len());
            let _ = writeln!(manifest, "sha256 = \"{psha}\"\n");
        }
    }
    xenolith_ledger::atomic::write(&out_store.join("manifest.toml"), &[manifest.as_bytes()])
        .map_err(|e| format!("write manifest.toml: {e}"))?;

    let mut verify_toml = String::new();
    let _ = writeln!(
        verify_toml,
        "# Generated verify.toml for `{module}` (SETUP-V1)"
    );
    let _ = writeln!(verify_toml, "module = \"{module}\"");
    let _ = writeln!(verify_toml, "oracles = [\"{oracle_id}\"]\n");
    for (rel, root_prefix) in &bundle_specs {
        let _ = writeln!(verify_toml, "[[bundle]]");
        let _ = writeln!(verify_toml, "path = \"{rel}\"");
        let _ = writeln!(verify_toml, "oracle_root = \"{root_prefix}\"\n");
    }
    xenolith_ledger::atomic::write(&out_store.join("verify.toml"), &[verify_toml.as_bytes()])
        .map_err(|e| format!("write verify.toml: {e}"))?;

    Ok((bundle_specs.len(), oracle.len()))
}

/// `opfor-cli capture-baseline <module> [--module-dir <dir>] [--out <oracles_dir>]`
pub fn cmd_capture_baseline(root: &Path, args: &[String]) -> Result<(), String> {
    let module = args
        .first()
        .filter(|a| !a.starts_with("--"))
        .ok_or("usage: opfor-cli capture-baseline <module> [--module-dir <dir>] [--out <dir>]")?;
    let module_dir =
        flag_val(args, "--module-dir").unwrap_or_else(|| root.join("modules").join(module));
    let out_store = match flag_val(args, "--out") {
        Some(p) => p,
        None => default_store(root, module)?,
    };
    let (bundles, entries) = capture_baseline(module, &module_dir, &out_store)?;
    println!(
        "[capture-baseline] {module}: {bundles} bundles, {entries} hashed entries -> {}",
        out_store.display()
    );
    Ok(())
}

/// `opfor-cli verify-module <module> [--module-dir D] [--cache-dir D] [--oracles D] [--json F] [--detail]`
pub fn cmd_verify_module(root: &Path, args: &[String]) -> Result<(), String> {
    let module = args
        .first()
        .filter(|a| !a.starts_with("--"))
        .ok_or("usage: opfor-cli verify-module <module> [--module-dir <dir>] [--cache-dir <dir>] [--oracles <dir>] [--json <file>] [--detail]")?;
    let store = match flag_val(args, "--oracles") {
        Some(p) => p,
        None => default_store(root, module)?,
    };
    let module_dir =
        flag_val(args, "--module-dir").unwrap_or_else(|| root.join("modules").join(module));
    let cache_dir = flag_val(args, "--cache-dir").unwrap_or_else(|| root.join("cache"));
    let (cfg, oracle) = load_store(&store)?;
    if &cfg.module != module {
        return Err(format!(
            "{} is the oracle store of `{}`, not `{module}`",
            store.display(),
            cfg.module
        ));
    }
    let report = verify(&cfg, &oracle, &module_dir, &cache_dir)?;
    print!(
        "{}",
        render(&cfg, &report, args.iter().any(|a| a == "--detail"))
    );
    if let Some(j) = flag_val(args, "--json") {
        fs::write(&j, render_json(&cfg, &report)).map_err(|e| format!("{}: {e}", j.display()))?;
        println!("report written to {}", j.display());
    }
    match report.failures() {
        0 => Ok(()),
        n => Err(format!(
            "{module}: {n} differences outside the allowed list"
        )),
    }
}

/// `opfor-cli bundle-hashes <bundle.fbrb> [--prefix <oracle folder>] [--out <file.json>]`: every entry's SHA-1 as a flat
/// JSON object in the oracle's layout (`<prefix>/<entry>`), and the bundle's own SHA-1 as `<prefix>-00.fbrb`.
pub fn cmd_bundle_hashes(args: &[String]) -> Result<(), String> {
    let bundle = args
        .first()
        .filter(|a| !a.starts_with("--"))
        .ok_or("usage: opfor-cli bundle-hashes <bundle.fbrb> [--prefix <oracle folder>] [--out <file.json>]")?;
    let h = hash_bundle(Path::new(bundle))?;
    let prefix = flag_val(args, "--prefix").map(|p| p.to_string_lossy().replace('\\', "/"));
    let mut map = BTreeMap::new();
    for e in &h.entries {
        if let Some(s) = &e.sha1 {
            let k = prefix
                .as_ref()
                .map_or_else(|| e.name.clone(), |p| format!("{p}/{}", e.name));
            if map.insert(k.clone(), s.clone()).is_some() {
                return Err(format!("{bundle}: entry `{}` is listed twice", e.name));
            }
        }
    }
    if let Some(p) = &prefix {
        map.insert(format!("{p}-00.fbrb"), h.file_sha1.clone());
    }
    let text = flat_json(&map);
    match flag_val(args, "--out") {
        Some(o) => {
            fs::write(&o, &text).map_err(|e| format!("{}: {e}", o.display()))?;
            println!(
                "{bundle}: {} entries ({} deleted markers), sha1 {} -> {}",
                h.entries.len(),
                h.deleted(),
                h.file_sha1,
                o.display()
            );
        }
        None => println!("{text}"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use x360_frostbite::fbrb::{Bundle, BundleEntry};

    fn sha1(b: &[u8]) -> String {
        sha1_smol::Sha1::from(b).digest().to_string()
    }

    fn entry(name: &str, type_name: &str, data: &[u8]) -> BundleEntry {
        BundleEntry::new(name, type_name, data.to_vec())
    }

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("opfor-verify-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn big(n: usize, seed: u32) -> Vec<u8> {
        let mut x = seed;
        (0..n)
            .map(|_| {
                x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                (x >> 16) as u8
            })
            .collect()
    }

    fn sample() -> Bundle {
        Bundle {
            version: 2,
            entries: vec![
                entry("levels/x/level.dbx", "<non-resource>", b"<partition/>"),
                entry("sound/a_wave.res", "Wave", &big(3 << 20, 7)),
                entry("textures/t.res", "ITexture", &big(70_000, 9)),
                BundleEntry::marker("gone.dbx"),
                entry("Shaders/Dx9_Single.res", "ShaderDatabase", b"ours"),
                entry("empty.res", "RawFileData", b""),
            ],
            ..Bundle::default()
        }
    }

    #[test]
    fn streamed_hashes_match_the_archive_zipped_and_stored() {
        let dir = scratch("stream");
        let arc = sample();
        for zipped in [true, false] {
            let bytes = arc.to_bytes_zipped(zipped).unwrap();
            let p = dir.join(format!("b{zipped}.fbrb"));
            fs::write(&p, &bytes).unwrap();
            let h = hash_bundle(&p).unwrap();
            assert_eq!(h.zipped, zipped);
            assert_eq!(h.file_sha1, sha1(&bytes));
            assert_eq!(h.entries.len(), arc.entries.len());
            assert_eq!(h.deleted(), 1);
            for (e, a) in h.entries.iter().zip(&arc.entries) {
                assert_eq!(e.name, a.name);
                assert_eq!(e.type_name, a.type_name);
                if a.flags == 0 {
                    assert_eq!(e.sha1, None);
                } else {
                    assert_eq!(
                        e.sha1.as_deref(),
                        Some(sha1(&a.data).as_str()),
                        "{}",
                        a.name
                    );
                }
            }
        }
        let _ = fs::remove_dir_all(&dir);
    }

    /// DICE's stock layout: the header's gzip padded with zeros to 4096 bytes, then a stored payload (FIX-SMALL:
    /// every fresh BF1943 install stopped at `ondemand_awards-00.fbrb`). The zeros are padding, not a second member;
    /// a non-zero byte after the member is still an error.
    fn stock_layout(arc: &Bundle, pad_byte: u8) -> Vec<u8> {
        let plain = arc.to_bytes_zipped(false).unwrap();
        let cut = u32::from_be_bytes([plain[4], plain[5], plain[6], plain[7]]) as usize;
        let mut header = Vec::new();
        flate2::read::MultiGzDecoder::new(&plain[8..8 + cut])
            .read_to_end(&mut header)
            .unwrap();
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(&header).unwrap();
        let mut region = gz.finish().unwrap();
        assert!(region.len() < 4096);
        region.resize(4096, 0);
        if pad_byte != 0 {
            region[4000] = pad_byte;
        }
        let mut out = b"FbRB".to_vec();
        out.extend_from_slice(&4096u32.to_be_bytes());
        out.extend_from_slice(&region);
        out.extend_from_slice(&plain[8 + cut..]);
        out
    }

    #[test]
    fn stock_layout_header_padding_reads_as_the_game_does() {
        let dir = scratch("stockpad");
        let arc = sample();
        let bytes = stock_layout(&arc, 0);
        let p = dir.join("stock.fbrb");
        fs::write(&p, &bytes).unwrap();
        let h = hash_bundle(&p).unwrap();
        assert!(!h.zipped);
        assert_eq!(h.file_sha1, sha1(&bytes));
        assert_eq!(h.entries.len(), arc.entries.len());
        for (e, a) in h.entries.iter().zip(&arc.entries) {
            if a.flags != 0 {
                assert_eq!(e.sha1.as_deref(), Some(sha1(&a.data).as_str()), "{}", a.name);
            }
        }
        assert_eq!(entry_types(&p).unwrap().len(), arc.entries.len());
        let bad = dir.join("bad.fbrb");
        fs::write(&bad, stock_layout(&arc, 0x55)).unwrap();
        let err = hash_bundle(&bad).unwrap_err();
        assert!(err.contains("non-zero byte 0x55"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn zipped_payload_followed_by_zero_padding() {
        let dir = scratch("zpad");
        let arc = sample();
        let mut bytes = arc.to_bytes_zipped(true).unwrap();
        bytes.extend_from_slice(&[0u8; 777]);
        let p = dir.join("z.fbrb");
        fs::write(&p, &bytes).unwrap();
        let h = hash_bundle(&p).unwrap();
        assert!(h.zipped);
        assert_eq!(h.file_sha1, sha1(&bytes));
        let _ = fs::remove_dir_all(&dir);
    }

    /// A payload in two gzip members, entries listed out of payload order and sharing bytes.
    #[test]
    fn two_gzip_members_and_overlapping_entries() {
        let payload = big(300_000, 3);
        let mut strings = Vec::new();
        let mut off = |s: &str| {
            let o = strings.len() as u32;
            strings.extend_from_slice(s.as_bytes());
            strings.push(0);
            o
        };
        let recs = [
            ("b", 100_000u32, 150_000u32),
            ("a", 0, 120_000),
            ("c", 100_000, 50_000),
            ("d", 299_999, 1),
        ];
        let mut table = Vec::new();
        let t = off("RawFileData");
        for (n, o, s) in recs {
            let no = off(n);
            for v in [no, 0x0001_0000, o, s, s, t] {
                table.extend_from_slice(&v.to_be_bytes());
            }
        }
        let mut h = Vec::new();
        h.extend_from_slice(&2u32.to_be_bytes());
        h.extend_from_slice(&(strings.len() as u32).to_be_bytes());
        h.extend_from_slice(&strings);
        h.extend_from_slice(&(recs.len() as u32).to_be_bytes());
        h.extend_from_slice(&table);
        h.push(1);
        h.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        let gz = |b: &[u8]| {
            let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
            e.write_all(b).unwrap();
            e.finish().unwrap()
        };
        let hz = gz(&h);
        let mut file = b"FbRB".to_vec();
        file.extend_from_slice(&(hz.len() as u32).to_be_bytes());
        file.extend_from_slice(&hz);
        file.extend_from_slice(&gz(&payload[..123_457]));
        file.extend_from_slice(&gz(&payload[123_457..]));
        let (entries, zipped) = hash_reader(&mut &file[..]).unwrap();
        assert!(zipped);
        for (e, (n, o, s)) in entries.iter().zip(recs) {
            assert_eq!(e.name, n);
            assert_eq!(
                e.sha1.as_deref(),
                Some(sha1(&payload[o as usize..(o + s) as usize]).as_str()),
                "{n}"
            );
        }
        // a payload cut short is an error, not a silent short hash
        let cut = &file[..file.len() - 2000];
        assert!(hash_reader(&mut &cut[..]).is_err());
    }

    #[test]
    fn flat_json_round_trips_with_escapes() {
        let src = "{\n\"install/a b.dbx\": \"01\",\n\"x\\\"y\\\\z\\u00e9\": \"02\"\n}";
        let m = parse_flat_json(src).unwrap();
        assert_eq!(m["install/a b.dbx"], "01");
        assert_eq!(m["x\"y\\z\u{e9}"], "02");
        assert_eq!(parse_flat_json(&flat_json(&m)).unwrap(), m);
        assert!(parse_flat_json("{\"a\": 1}").is_err());
        assert!(parse_flat_json("[]").is_err());
        assert!(parse_flat_json("{}").unwrap().is_empty());
    }

    /// The whole command on a synthetic module: a stale entry, an allowed (pinned) one, a module-only and a
    /// missing one, a bundle the oracle has byte for byte, and a bundle missing from the module.
    #[test]
    fn verify_module_on_a_synthetic_bundle() {
        let dir = scratch("module");
        let module = dir.join("modules").join("m");
        let cache = dir.join("cache");
        let store = dir.join("oracles");
        fs::create_dir_all(module.join("levels").join("l")).unwrap();
        fs::create_dir_all(&cache).unwrap();

        // the oracle's (staged) bundle and the module's: one wave re-recorded since, our shader database,
        // one entry only the module has, one only the oracle has
        let mut staged = sample();
        staged.entries.retain(|e| e.type_name != "*deleted*");
        staged
            .entries
            .push(entry("ui/new.dbx", "<non-resource>", b"new"));
        let mut ours = sample();
        ours.entries[1].data = big(3 << 20, 8);
        ours.entries[4].data = b"bfo-newer".to_vec();
        ours.entries
            .push(entry("bfbc1/extra.dbx", "<non-resource>", b"bc1"));
        fs::write(
            module.join("levels/l/level-00.fbrb"),
            ours.to_bytes_zipped(true).unwrap(),
        )
        .unwrap();
        let same = Bundle {
            version: 2,
            entries: vec![entry("t.res", "ITexture", b"tex")],
            ..Bundle::default()
        };
        let same_bytes = same.to_bytes_zipped(true).unwrap();
        fs::write(cache.join("startup-00.fbrb"), &same_bytes).unwrap();

        let mut oracle = BTreeMap::new();
        for e in &staged.entries {
            oracle.insert(format!("install/level/{}", e.name), sha1(&e.data));
        }
        oracle.insert("install/level/fbrb.manifest".into(), "00".into());
        oracle.insert("install/startup/t.res".into(), sha1(b"tex"));
        oracle.insert("install/startup-00.fbrb".into(), sha1(&same_bytes));
        oracle.insert("install/terrain/x.res".into(), sha1(b"x"));
        let mut manifest = String::from("format = 1\npart_size = 999999\n\n");
        manifest += &split_store::write_split(
            &store,
            "oracle",
            "install_oracle.json",
            flat_json(&oracle).as_bytes(),
            "",
        )
        .unwrap();
        fs::write(store.join("manifest.toml"), &manifest).unwrap();

        let verify_toml = format!(
            "module = \"m\"\noracles = [\"oracle\"]\n\n\
             [[bundle]]\npath = \"levels/l/level-00.fbrb\"\noracle_root = \"install/level\"\n\n\
             [[bundle]]\npath = \"cache:startup-00.fbrb\"\noracle_root = \"install/startup\"\n\n\
             [[bundle]]\npath = \"levels/l/terrain-00.fbrb\"\noracle_root = \"install/terrain\"\n\n\
             [[allow]]\nbundle = \"levels/l/level-00.fbrb\"\nentry = \"Shaders/Dx9_Single.res\"\nkind = \"differs\"\n\
             module_sha1 = \"{}\"\nreason = \"bfo's newer shader database\"\n\n\
             [[allow]]\nbundle = \"levels/l/level-00.fbrb\"\nentry = \"bfbc1/*\"\nkind = \"module_only\"\nreason = \"BFBC1 merge\"\n\n\
             [[allow]]\nbundle = \"cache:startup-00.fbrb\"\nentry = \"gone.dbx\"\nkind = \"missing\"\nreason = \"unused\"\n",
            sha1(b"bfo-newer")
        );
        fs::write(store.join("verify.toml"), &verify_toml).unwrap();

        let (cfg, oracle) = load_store(&store).unwrap();
        assert_eq!(cfg.bundles.len(), 3);
        let r = verify(&cfg, &oracle, &module, &cache).unwrap();
        let level = &r.bundles[0];
        assert_eq!(level.entries, 7);
        assert_eq!(level.deleted, 1);
        assert_eq!(level.matched, 3, "level.dbx, the texture, empty.res");
        let kinds: Vec<(Kind, &str)> = level
            .failures
            .iter()
            .map(|x| (x.kind, x.name.as_str()))
            .collect();
        assert_eq!(
            kinds,
            [
                (Kind::Differs, "sound/a_wave.res"),
                (Kind::Missing, "ui/new.dbx")
            ]
        );
        let allowed: Vec<&str> = level.allowed.iter().map(|(x, _)| x.name.as_str()).collect();
        assert_eq!(allowed, ["Shaders/Dx9_Single.res", "bfbc1/extra.dbx"]);
        assert!(!level.identical_file());
        let startup = &r.bundles[1];
        assert!(startup.identical_file() && startup.failures.is_empty() && startup.matched == 1);
        let terrain = &r.bundles[2];
        assert!(!terrain.present);
        assert_eq!(terrain.failures.len(), 1);
        assert_eq!(r.unused, [2]);
        assert_eq!(r.failures(), 3);
        let text = render(&cfg, &r, false);
        assert!(text.contains("differ by type: 1 Wave"), "{text}");
        assert!(text.contains("MISSING BUNDLE"), "{text}");
        assert!(text.contains("allowance unused"), "{text}");
        let j = render_json(&cfg, &r);
        assert!(
            j.contains("\"failures\": 3") && j.contains("bfo's newer shader database"),
            "{j}"
        );

        // a pinned allowance stops covering an entry whose bytes change again
        ours.entries[4].data = b"something else".to_vec();
        fs::write(
            module.join("levels/l/level-00.fbrb"),
            ours.to_bytes_zipped(false).unwrap(),
        )
        .unwrap();
        let r = verify(&cfg, &oracle, &module, &cache).unwrap();
        assert!(
            r.bundles[0]
                .failures
                .iter()
                .any(|x| x.name == "Shaders/Dx9_Single.res")
        );

        // the command itself fails while differences remain
        let args = |m: &str| {
            vec![
                m.to_string(),
                "--oracles".into(),
                store.display().to_string(),
                "--module-dir".into(),
                module.display().to_string(),
                "--cache-dir".into(),
                cache.display().to_string(),
            ]
        };
        let err = cmd_verify_module(&dir, &args("m")).unwrap_err();
        assert!(err.contains("outside the allowed list"), "{err}");
        assert!(
            cmd_verify_module(&dir, &args("other"))
                .unwrap_err()
                .contains("not `other`")
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn config_rejects_unknown_kinds_and_reasonless_allowances() {
        let base =
            "module = \"m\"\noracles = [\"o\"]\n[[bundle]]\npath = \"b\"\noracle_root = \"r/\"\n";
        let c = parse_config(base).unwrap();
        assert_eq!(c.bundles[0].oracle_root, "r");
        let bad = format!(
            "{base}[[allow]]\nbundle = \"b\"\nentry = \"e\"\nkind = \"other\"\nreason = \"x\"\n"
        );
        assert!(parse_config(&bad).unwrap_err().contains("unknown kind"));
        let bad = format!(
            "{base}[[allow]]\nbundle = \"b\"\nentry = \"e\"\nkind = \"differs\"\nreason = \" \"\n"
        );
        assert!(parse_config(&bad).unwrap_err().contains("reason"));
        let bad = format!(
            "{base}[[allow]]\nbundle = \"c\"\nentry = \"e\"\nkind = \"differs\"\nreason = \"r\"\n"
        );
        assert!(
            parse_config(&bad)
                .unwrap_err()
                .contains("names no [[bundle]]")
        );
        assert!(
            parse_config("module = \"m\"\n")
                .unwrap_err()
                .contains("oracles")
        );
    }

    #[test]
    fn the_ww2_common_check_runs_era_paritys_rule() {
        let h = |names: &[&str]| BundleHashes {
            entries: names
                .iter()
                .map(|n| EntryHash {
                    name: (*n).into(),
                    type_name: String::new(),
                    flags: 0x10000,
                    size: 0,
                    sha1: Some(String::new()),
                })
                .collect(),
            zipped: true,
            file_sha1: String::new(),
        };
        assert!(run_check("ww2_common_ingame", &h(&["Menu/hud_root.dbx"])).is_err());
        let ok = h(&[
            "Menu/nam_hudConfig.dbx",
            "Menu/GameTips/pacific_GameTips.dbx",
            "menu/minimap/icons_nam/a.dbx",
        ]);
        assert!(run_check("ww2_common_ingame", &ok).is_ok());
    }

    #[test]
    fn capture_baseline_and_verify_round_trip() {
        let dir = scratch("capture-v1");
        let mod_dir = dir.join("modules").join("bfbc1");
        let cache_dir = dir.join("cache");
        let store_dir = dir.join("oracles");
        fs::create_dir_all(mod_dir.join("levels").join("mp_ignition_day1")).unwrap();
        fs::create_dir_all(&cache_dir).unwrap();

        let bundle_path = mod_dir
            .join("levels")
            .join("mp_ignition_day1")
            .join("level-00.fbrb");
        let arc = sample();
        fs::write(&bundle_path, arc.to_bytes_zipped(true).unwrap()).unwrap();

        let (bundles, entries) = capture_baseline("bfbc1", &mod_dir, &store_dir).unwrap();
        assert_eq!(bundles, 1);
        assert!(entries >= 5);

        let (cfg, oracle) = load_store(&store_dir).unwrap();
        let rep = verify(&cfg, &oracle, &mod_dir, &cache_dir).unwrap();
        assert_eq!(rep.failures(), 0);
        assert!(rep.bundles[0].identical_file());

        // Mutating an entry must fail verification
        let mut mutated = sample();
        mutated.entries[0].data = b"<partition changed/>".to_vec();
        fs::write(&bundle_path, mutated.to_bytes_zipped(true).unwrap()).unwrap();
        let rep2 = verify(&cfg, &oracle, &mod_dir, &cache_dir).unwrap();
        assert_eq!(rep2.failures(), 1);

        let _ = fs::remove_dir_all(&dir);
    }
}
