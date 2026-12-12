//! BF1943 bundle recipes (round BF43-SETUP-01): the BF1943 module's WW2-built bundles described entry by entry as
//! where each entry's bytes come from on the player's own machine, so Setup assembles them on a fresh install
//! instead of needing a copy of an earlier install.
//!
//! A recipe is an FbrbTool manifest (`name|type|flags|size2|size`, the layout of the bundle) with, per entry, its
//! source and SHA-1:
//! - an entry of the stock BFBC2 PC folder (`src stock <path under the BFBC2 folder>`), byte for byte;
//! - an entry of xenolith's `port-fbrb` conversion of the player's BF1943 XBLA package (`src ported <path under
//!   modules/bf1943/ported>`), byte for byte;
//! - a *made* entry (`m:<group>`): an entry only the old WW2 rebuild (OPFOR's retired Python) produced. Its bytes come
//!   from the made store (`work/bf1943/made/<sha1[..2]>/<sha1>`, content-addressed: the four levels' copies of one
//!   name differ), which the producers ported to Rust fill ([`made_path`]); the group names
//!   the producer family for the report (`pictures`, `vo`, `weapons` ...);
//! - a *deleted* marker (`x`).
//!
//! No bytes of EA's are in a recipe: names, types, sizes and SHA-1s only. Each entry is checked against its SHA-1 as
//! it is staged, and the assembled bundle against the file's SHA-1, so a recipe is also the byte-identity proof of
//! every producer that fills the made store.
//!
//! Text form (LF, one item per line):
//! ```text
//! # bf1943-recipe 1
//! target levels/wake_island_s/level-00.fbrb.ww2base
//! file <sha1> <length>
//! layout zipped=1
//! src stock Package/levels/nam_common/level-00.fbrb
//! src ported dist/xenon/levels/levels-common-00.fbrb
//! e 0|<sha1>|<name>|<type>|<flags hex>|<size2>|<size>
//! e 1=<name in the source>|<sha1>|<name>|...
//! e m:pictures|<sha1>|<name>|...
//! e x||<name>|*deleted*|00000000|0|0
//! ```

use std::cell::RefCell;
use std::collections::hash_map::Entry as MapEntry;
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use x360_frostbite::fbrb::stream::{CHUNK, Member, StreamError, pack_rows_stream, read_full};
use x360_frostbite::fbrb::{
    DELETED, Entry, Header, Layout, Manifest, ManifestLine, Padding, SourceRow, read_header,
};

/// The recipe format's first line.
pub const MAGIC_LINE: &str = "# bf1943-recipe 1";

/// The bundles of `modules/bf1943` the old WW2 rebuild made that no later bfo step rebuilds from scratch, as the
/// module's relative paths. A `.ww2base` is the rebuild's own output, kept beside the bundle that later steps edit
/// (the level shaders, era-parity's ww2_common HUD).
pub const TARGETS: &[&str] = &[
    "levels/coral_sea/level-00.fbrb.ww2base",
    "levels/coral_sea/ingame-00.fbrb",
    "levels/coral_sea/loader-00.fbrb",
    "levels/coral_sea/terrain-00.fbrb",
    "levels/coral_sea/vo/en-00.fbrb",
    "levels/guadal_canal/level-00.fbrb.ww2base",
    "levels/guadal_canal/ingame-00.fbrb",
    "levels/guadal_canal/loader-00.fbrb",
    "levels/guadal_canal/terrain-00.fbrb",
    "levels/guadal_canal/vo/en-00.fbrb",
    "levels/iwo_jima_s/level-00.fbrb.ww2base",
    "levels/iwo_jima_s/ingame-00.fbrb",
    "levels/iwo_jima_s/loader-00.fbrb",
    "levels/iwo_jima_s/terrain-00.fbrb",
    "levels/iwo_jima_s/vo/en-00.fbrb",
    "levels/wake_island_s/level-00.fbrb.ww2base",
    "levels/wake_island_s/ingame-00.fbrb",
    "levels/wake_island_s/loader-00.fbrb",
    "levels/wake_island_s/terrain-00.fbrb",
    "levels/wake_island_s/vo/en-00.fbrb",
    "levels/ww2_common/level-00.fbrb",
    "levels/ww2_common/ingame-00.fbrb.ww2base",
    "levels/ww2_common/loader-00.fbrb",
    "async/ondemand_awards-00.fbrb",
];

/// The layout of DICE's on-demand bundles (`async/ondemand_awards`, `async/ondemand_sounds`, Dist and Package alike):
/// stored, not zipped; the header padded to 4096 bytes, each entry at a 4096-byte boundary, the payload length the
/// last entry's offset + size2, every size2 the size less 64 (spec FBRB-HDR-10, FBRB-LAY-2). The engine mounts the
/// awards bundle as a resource path (`/async/awards/`, STRM-MNT-1 / -3) and streams the pictures out of it; the WW2
/// rebuild had repacked BF1943's copy zipped, and every picture it holds (Vietnam's items and weapons, BF1943's
/// loading and level pictures) drew as a white box (BF43-UI-02). BF1943's recipe of it keeps this layout.
#[must_use]
pub const fn ondemand_layout() -> Layout {
    Layout {
        zipped: false,
        padding: Some(Padding::Align4096),
        header_align: 4096,
        plen_size2: true,
        size2_minus64: true,
    }
}

/// Where a source bundle lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SrcKind {
    /// Under the stock BFBC2 PC folder.
    Stock,
    /// Under `modules/bf1943/ported` (xenolith `port-fbrb` of the player's XBLA package).
    Ported,
}

impl SrcKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Stock => "stock",
            Self::Ported => "ported",
        }
    }
}

/// One source bundle of a recipe.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Source {
    /// The root it is under.
    pub kind: SrcKind,
    /// Its path under that root, with forward slashes.
    pub rel: String,
}

/// Where an entry's bytes come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum From {
    /// Source `idx`'s entry of this name (`None`: the entry's own name).
    Src(usize, Option<String>),
    /// The made store; the producer group.
    Made(String),
    /// A *deleted* marker.
    Marker,
}

/// One entry of a recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Its source.
    pub from: From,
    /// The SHA-1 of its bytes (lower-case hex; empty for a marker).
    pub sha1: String,
    /// Its manifest fields (`size` always present).
    pub m: ManifestLine,
}

/// A bundle's recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    /// The bundle's path under `modules/bf1943`.
    pub target: String,
    /// The SHA-1 and length of the bundle the recipe was read from.
    pub file_sha1: String,
    /// The length of that bundle.
    pub file_len: u64,
    /// The bundle's layout.
    pub layout: Layout,
    /// The source bundles.
    pub sources: Vec<Source>,
    /// The entries in archive order.
    pub lines: Vec<Line>,
}

fn layout_text(l: &Layout) -> String {
    let mut t = vec![format!("zipped={}", u8::from(l.zipped))];
    match l.padding {
        Some(Padding::Align4096) => t.push("layout=align4096".into()),
        Some(Padding::Gap64) => t.push("layout=gap64".into()),
        None => {}
    }
    if l.header_align != 1 {
        t.push(format!("hdr={}", l.header_align));
    }
    if l.plen_size2 {
        t.push("plen=size2".into());
    }
    if l.size2_minus64 {
        t.push("size2=minus64".into());
    }
    t.join(" ")
}

fn parse_layout(s: &str) -> Result<Layout, String> {
    let mut l = Layout {
        zipped: false,
        padding: None,
        header_align: 1,
        plen_size2: false,
        size2_minus64: false,
    };
    for tok in s.split_whitespace() {
        match tok.split_once('=') {
            Some(("zipped", v)) => l.zipped = v == "1",
            Some(("layout", "align4096")) => l.padding = Some(Padding::Align4096),
            Some(("layout", "gap64")) => l.padding = Some(Padding::Gap64),
            Some(("hdr", v)) => {
                l.header_align = v.parse().map_err(|_| format!("layout hdr={v}"))?
            }
            Some(("plen", "size2")) => l.plen_size2 = true,
            Some(("size2", "minus64")) => l.size2_minus64 = true,
            _ => return Err(format!("layout token `{tok}`")),
        }
    }
    Ok(l)
}

impl Recipe {
    /// The recipe's text.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        s.push_str(MAGIC_LINE);
        s.push('\n');
        s.push_str(&format!("target {}\n", self.target));
        s.push_str(&format!("file {} {}\n", self.file_sha1, self.file_len));
        s.push_str(&format!("layout {}\n", layout_text(&self.layout)));
        for src in &self.sources {
            s.push_str(&format!("src {} {}\n", src.kind.as_str(), src.rel));
        }
        for l in &self.lines {
            let from = match &l.from {
                From::Src(i, None) => i.to_string(),
                From::Src(i, Some(n)) => format!("{i}={n}"),
                From::Made(g) => format!("m:{g}"),
                From::Marker => "x".into(),
            };
            s.push_str(&format!(
                "e {from}|{}|{}|{}|{:08X}|{}|{}\n",
                l.sha1,
                l.m.name,
                l.m.type_name,
                l.m.flags,
                l.m.size2,
                l.m.size.unwrap_or(0)
            ));
        }
        s
    }

    /// Parses a recipe's text.
    ///
    /// # Errors
    /// A line that is not of the format, with its number.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut r = Recipe {
            target: String::new(),
            file_sha1: String::new(),
            file_len: 0,
            layout: Layout::default(),
            sources: Vec::new(),
            lines: Vec::new(),
        };
        let mut seen_magic = false;
        for (i, raw) in text.lines().enumerate() {
            let n = i + 1;
            let bad = |what: &str| format!("recipe line {n}: {what}");
            if raw == MAGIC_LINE {
                seen_magic = true;
                continue;
            }
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            let (key, rest) = raw.split_once(' ').ok_or_else(|| bad("no value"))?;
            match key {
                "target" => r.target = rest.to_owned(),
                "file" => {
                    let (h, len) = rest
                        .split_once(' ')
                        .ok_or_else(|| bad("file <sha1> <length>"))?;
                    r.file_sha1 = h.to_owned();
                    r.file_len = len.parse().map_err(|_| bad("file length"))?;
                }
                "layout" => r.layout = parse_layout(rest).map_err(|e| bad(&e))?,
                "src" => {
                    let (kind, rel) = rest
                        .split_once(' ')
                        .ok_or_else(|| bad("src <kind> <path>"))?;
                    let kind = match kind {
                        "stock" => SrcKind::Stock,
                        "ported" => SrcKind::Ported,
                        other => return Err(bad(&format!("source kind `{other}`"))),
                    };
                    r.sources.push(Source {
                        kind,
                        rel: rel.to_owned(),
                    });
                }
                "e" => {
                    let p: Vec<&str> = rest.split('|').collect();
                    let [from, sha1, name, type_name, flags, size2, size] = p.as_slice() else {
                        return Err(bad("entry: from|sha1|name|type|flags|size2|size"));
                    };
                    let from = if *from == "x" {
                        From::Marker
                    } else if let Some(g) = from.strip_prefix("m:") {
                        From::Made(g.to_owned())
                    } else {
                        let (idx, other) = match from.split_once('=') {
                            Some((i, n)) => (i, Some(n.to_owned())),
                            None => (*from, None),
                        };
                        let idx: usize = idx.parse().map_err(|_| bad("source index"))?;
                        if idx >= r.sources.len() {
                            return Err(bad("source index past the sources"));
                        }
                        From::Src(idx, other)
                    };
                    r.lines.push(Line {
                        from,
                        sha1: (*sha1).to_owned(),
                        m: ManifestLine {
                            name: (*name).to_owned(),
                            type_name: (*type_name).to_owned(),
                            flags: u32::from_str_radix(flags, 16).map_err(|_| bad("flags"))?,
                            size2: size2.parse().map_err(|_| bad("size2"))?,
                            size: Some(size.parse().map_err(|_| bad("size"))?),
                        },
                    });
                }
                other => return Err(bad(&format!("unknown key `{other}`"))),
            }
        }
        if !seen_magic {
            return Err(format!("not a recipe (no `{MAGIC_LINE}` line)"));
        }
        if r.target.is_empty() {
            return Err("recipe without a target".into());
        }
        Ok(r)
    }

    /// The made entries' counts by producer group.
    #[must_use]
    pub fn made_groups(&self) -> BTreeMap<String, usize> {
        let mut out = BTreeMap::new();
        for l in &self.lines {
            if let From::Made(g) = &l.from {
                *out.entry(g.clone()).or_insert(0) += 1;
            }
        }
        out
    }
}

/// The file name of a target's recipe (`levels/wake_island_s/vo/en-00.fbrb` -> `levels__wake_island_s__vo__en-00.fbrb.recipe`).
#[must_use]
pub fn recipe_file_name(target: &str) -> String {
    format!("{}.recipe", target.replace('/', "__"))
}

/// The producer family of a made entry, from its name (for the report; the old rebuild's producers by the folders
/// they wrote).
#[must_use]
pub fn made_group(name: &str) -> &'static str {
    let n = name.to_ascii_lowercase().replace('\\', "/");
    let has = |p: &str| n.starts_with(p);
    if has("awards/images/weapons")
        || has("awards/images/items")
        || has("awards/images/kitselection")
    {
        "pictures"
    } else if has("awards/images/loadingscreens") || has("awards/images/levels") {
        "loading-pictures"
    } else if has("awards/") {
        "award-pictures"
    } else if has("menu/gametips/") {
        "gametips"
    } else if has("sound/vo/") {
        "vo"
    } else if has("sound/beach_music/bmus_menu") || has("sound/music/vietnam/menu_and_loading") {
        "menu-music"
    } else if has("sound/beach_music/bmus_jploading") {
        "loading-music"
    } else if has("sound/beach_music/") {
        "stings"
    } else if has("terrains/") {
        "terrain"
    } else if n.starts_with("levels/") && n.contains("/shaders/") {
        "shaders"
    } else if has("menu/") || has("textures/ui/") {
        "ui"
    } else if has("objects/weapons/") || has("animations/weapons/") {
        "weapons"
    } else if has("objects/vehicles/") || has("animations/vehicles/") {
        "vehicles"
    } else if has("characters/") || has("objects/soldiers/") || has("animations/characters/") {
        "soldiers"
    } else if has("sound/") {
        "sounds"
    } else if has("fx/") || has("emitters/") {
        "fx"
    } else if has("weather/") {
        "weather"
    } else if has("levels/") {
        "level"
    } else {
        "objects"
    }
}

/// Takes an entry's bytes as they stream past (entry index, bytes).
type ByteSink<'a> = dyn FnMut(usize, &[u8]) -> Result<(), String> + 'a;
/// Told when an entry's last byte has streamed past.
type DoneSink<'a> = dyn FnMut(usize) -> Result<(), String> + 'a;

/// Streams the payload of the bundle `r` (its `header` read), giving the bytes of each wanted entry (indexes into
/// `header.entries`) to `sink` in order; `done(i)` once an entry's last byte was given. Holds about one chunk.
fn stream_entries<R: Read + Seek>(
    r: &mut R,
    header: &Header,
    wanted: &[usize],
    sink: &mut ByteSink<'_>,
    done: &mut DoneSink<'_>,
) -> Result<(), String> {
    let mut order: Vec<usize> = wanted
        .iter()
        .copied()
        .filter(|&i| header.entries.get(i).is_some_and(|e| e.size > 0))
        .collect();
    order.sort_by_key(|&i| header.entries.get(i).map_or(0, |e| e.offset));
    for &i in wanted {
        if header.entries.get(i).is_some_and(|e| e.size == 0) {
            done(i)?;
        }
    }
    let end = order
        .iter()
        .filter_map(|&i| header.entries.get(i))
        .map(Entry::end)
        .max()
        .unwrap_or(0);
    if end == 0 {
        return Ok(());
    }
    let mut next = 0usize;
    let mut active: Vec<usize> = Vec::new();
    let mut pos: u64 = 0;
    let mut err: Option<String> = None;
    let mut take = |d: &[u8],
                    pos: &mut u64,
                    next: &mut usize,
                    active: &mut Vec<usize>|
     -> Result<(), String> {
        let start = *pos;
        let stop = start + d.len() as u64;
        while let Some(&i) = order.get(*next) {
            let e = header.entries.get(i).ok_or("entry index")?;
            if u64::from(e.offset) >= stop {
                break;
            }
            active.push(i);
            *next += 1;
        }
        let mut finished = Vec::new();
        for &i in active.iter() {
            let e = header.entries.get(i).ok_or("entry index")?;
            let (a, b) = (u64::from(e.offset).max(start), e.end().min(stop));
            if a < b {
                let s = d
                    .get(
                        usize::try_from(a - start).unwrap_or(0)
                            ..usize::try_from(b - start).unwrap_or(0),
                    )
                    .ok_or("slice")?;
                sink(i, s)?;
            }
            if e.end() <= stop {
                finished.push(i);
            }
        }
        if !finished.is_empty() {
            active.retain(|i| !finished.contains(i));
            for i in finished {
                done(i)?;
            }
        }
        *pos = stop;
        Ok(())
    };
    r.seek(SeekFrom::Start(header.payload_start))
        .map_err(|e| e.to_string())?;
    let mut member = header.zipped.then(Member::new);
    let mut buf = vec![0u8; CHUNK];
    while pos < end {
        let n = read_full(r, &mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        let chunk = buf.get(..n).unwrap_or_default();
        match member.as_mut() {
            Some(m) => {
                m.feed(chunk, &mut |d: &[u8]| {
                    if err.is_none()
                        && let Err(e) = take(d, &mut pos, &mut next, &mut active)
                    {
                        err = Some(e);
                    }
                })
                .map_err(|e| e.to_string())?;
                if let Some(e) = err.take() {
                    return Err(e);
                }
                if m.done() {
                    break;
                }
            }
            None => take(chunk, &mut pos, &mut next, &mut active)?,
        }
    }
    if next < order.len() || !active.is_empty() {
        return Err(format!(
            "payload ended at {pos} before the entries' last bytes ({end})"
        ));
    }
    Ok(())
}

fn hex(d: &sha1_smol::Digest) -> String {
    d.to_string()
}

/// Every live entry of the bundle at `path` with its SHA-1, in archive order; *deleted* markers with an empty hash.
///
/// # Errors
/// The bundle cannot be read.
pub fn entry_hashes(path: &Path) -> Result<(Header, Vec<String>), String> {
    let mut f = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let header = read_header(&mut f).map_err(|e| format!("{}: {e}", path.display()))?;
    let n = header.entries.len();
    let hashers: RefCell<Vec<Option<sha1_smol::Sha1>>> =
        RefCell::new((0..n).map(|_| Some(sha1_smol::Sha1::new())).collect());
    let mut out = vec![String::new(); n];
    let wanted: Vec<usize> = (0..n)
        .filter(|&i| header.entries.get(i).is_some_and(|e| !e.is_deleted()))
        .collect();
    {
        let mut sink = |i: usize, d: &[u8]| -> Result<(), String> {
            if let Some(Some(h)) = hashers.borrow_mut().get_mut(i) {
                h.update(d);
            }
            Ok(())
        };
        let mut done = |i: usize| -> Result<(), String> {
            if let (Some(slot), Some(o)) = (hashers.borrow_mut().get_mut(i), out.get_mut(i)) {
                *o = slot.take().map(|h| hex(&h.digest())).unwrap_or_default();
            }
            Ok(())
        };
        stream_entries(&mut f, &header, &wanted, &mut sink, &mut done)
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok((header, out))
}

/// The SHA-1 of a whole file, streamed.
///
/// # Errors
/// The file cannot be read.
pub fn file_sha1(path: &Path) -> Result<(String, u64), String> {
    let mut f = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut h = sha1_smol::Sha1::new();
    let mut buf = vec![0u8; CHUNK];
    let mut len = 0u64;
    loop {
        let n = f
            .read(&mut buf)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        len += n as u64;
        h.update(buf.get(..n).unwrap_or_default());
    }
    Ok((hex(&h.digest()), len))
}

/// The hash index the derivation reads its sources from: each candidate source bundle's entries.
#[derive(Default)]
pub struct SourceIndex {
    /// The candidate bundles.
    pub sources: Vec<Source>,
    /// (lower-case name, sha1) -> the sources holding that entry.
    by_name: HashMap<(String, String), Vec<usize>>,
    /// sha1 -> (source, the entry's name there), the first seen.
    by_hash: HashMap<String, Vec<(usize, String)>>,
}

impl SourceIndex {
    /// Adds every readable `.fbrb` under `root` as sources of `kind` (unreadable ones - the on-demand wrappers - are
    /// skipped and listed in the returned report).
    pub fn add_tree(&mut self, root: &Path, kind: SrcKind, report: &mut Vec<String>) {
        let mut files = Vec::new();
        walk(root, &mut files);
        files.sort();
        for f in files {
            if !f
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("fbrb"))
            {
                continue;
            }
            let rel = f
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_default();
            match entry_hashes(&f) {
                Ok((header, hashes)) => {
                    let idx = self.sources.len();
                    self.sources.push(Source { kind, rel });
                    for (e, h) in header.entries.iter().zip(hashes) {
                        if h.is_empty() {
                            continue;
                        }
                        self.by_name
                            .entry((e.name.to_ascii_lowercase(), h.clone()))
                            .or_default()
                            .push(idx);
                        self.by_hash
                            .entry(h)
                            .or_default()
                            .push((idx, e.name.clone()));
                    }
                }
                Err(e) => report.push(format!("skipped {}: {e}", f.display())),
            }
        }
    }
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

/// The recipe of the bundle at `reference` (`target` under `modules/bf1943`): each entry from the source that holds
/// it under its own name (the source supplying most of the bundle first), else under another name, else made.
///
/// # Errors
/// The reference cannot be read.
pub fn derive(reference: &Path, target: &str, index: &SourceIndex) -> Result<Recipe, String> {
    let (header, hashes) = entry_hashes(reference)?;
    // the layout as the bundle has it (a stored bundle's padding found as FbrbTool's unpack finds it)
    let raw_layout = if header.zipped {
        Layout::default()
    } else {
        let raw = fs::read(reference).map_err(|e| format!("{}: {e}", reference.display()))?;
        let start = usize::try_from(header.payload_start).unwrap_or(usize::MAX);
        x360_frostbite::fbrb::detect_layout(
            &header.entries,
            raw.get(start..).unwrap_or_default(),
            header.payload_start,
            header.payload_len,
        )
    };
    // the sources by how many entries they hold under the same name
    let mut cover: HashMap<usize, usize> = HashMap::new();
    for (e, h) in header.entries.iter().zip(&hashes) {
        if let Some(v) = index.by_name.get(&(e.name.to_ascii_lowercase(), h.clone())) {
            let mut seen = v.clone();
            seen.sort_unstable();
            seen.dedup();
            for s in seen {
                *cover.entry(s).or_insert(0) += 1;
            }
        }
    }
    let rank = |s: usize| (std::cmp::Reverse(cover.get(&s).copied().unwrap_or(0)), s);
    let mut used: Vec<usize> = Vec::new();
    let mut lines = Vec::with_capacity(header.entries.len());
    let pick = |s: usize, used: &mut Vec<usize>| -> usize {
        match used.iter().position(|&u| u == s) {
            Some(p) => p,
            None => {
                used.push(s);
                used.len() - 1
            }
        }
    };
    for (e, h) in header.entries.iter().zip(&hashes) {
        let m = ManifestLine {
            name: e.name.clone(),
            type_name: e.type_name.clone(),
            flags: e.flags,
            size2: e.size2,
            size: Some(e.size),
        };
        let from = if e.is_deleted() {
            From::Marker
        } else if let Some(v) = index.by_name.get(&(e.name.to_ascii_lowercase(), h.clone())) {
            let best = v.iter().copied().min_by_key(|&s| rank(s)).unwrap_or(0);
            let p = pick(best, &mut used);
            // the source's own spelling of the name may differ in case: the reader finds it either way
            From::Src(p, None)
        } else if let Some(v) = index.by_hash.get(h) {
            let (best, name) = v
                .iter()
                .min_by_key(|(s, _)| rank(*s))
                .cloned()
                .unwrap_or((0, String::new()));
            let p = pick(best, &mut used);
            From::Src(p, Some(name))
        } else {
            From::Made(made_group(&e.name).to_owned())
        };
        lines.push(Line {
            from,
            sha1: if e.is_deleted() {
                String::new()
            } else {
                h.clone()
            },
            m,
        });
    }
    let sources = used
        .iter()
        .filter_map(|&s| index.sources.get(s).cloned())
        .collect();
    let (file_sha1, file_len) = file_sha1(reference)?;
    Ok(Recipe {
        target: target.to_owned(),
        file_sha1,
        file_len,
        layout: raw_layout,
        sources,
        lines,
    })
}

/// Where the assembly reads from.
pub struct Roots<'a> {
    /// The stock BFBC2 PC folder.
    pub stock: &'a Path,
    /// `modules/bf1943/ported`.
    pub ported: &'a Path,
    /// The made store (`work/bf1943/made`).
    pub made: &'a Path,
    /// A scratch folder for the staged entries (emptied before and after).
    pub stage: &'a Path,
}

/// What [`assemble`] found.
#[derive(Debug, Default)]
pub struct Outcome {
    /// Entries staged from stock / ported / made.
    pub from_stock: usize,
    /// Entries staged from xenolith's port of the XBLA package.
    pub from_ported: usize,
    /// Entries staged from the made store.
    pub from_made: usize,
    /// Made entries the store does not have (by group).
    pub missing_made: BTreeMap<String, usize>,
    /// Entries whose bytes were not the recipe's (name, what).
    pub mismatched: Vec<(String, String)>,
    /// Whether the bundle was written.
    pub written: bool,
    /// Whether the written file is byte for byte the bundle the recipe was read from.
    pub file_identical: bool,
}

/// A made entry's file in the store: `<store>/<first two hex digits>/<sha1>`.
#[must_use]
pub fn made_path(made: &Path, sha1: &str) -> PathBuf {
    made.join(sha1.get(..2).unwrap_or("00")).join(sha1)
}

/// Checks a made entry in the store: its path when its bytes are the recipe's.
fn made_file(made: &Path, l: &Line) -> Result<Option<PathBuf>, String> {
    let p = made_path(made, &l.sha1);
    if !p.is_file() {
        return Ok(None);
    }
    let (h, _) = file_sha1(&p)?;
    if h != l.sha1 {
        return Err(format!(
            "made store {}: sha1 {h}, the recipe's {}",
            p.display(),
            l.sha1
        ));
    }
    Ok(Some(p))
}

/// Assembles `recipe` into `out` from `roots`: every entry staged and checked against its SHA-1, then the bundle
/// packed as a stream (FbrbTool's packer, in the recipe's layout). Nothing is written when an entry is missing or
/// differs; the outcome says which.
///
/// # Errors
/// A source that cannot be read, a write error.
pub fn assemble(recipe: &Recipe, roots: &Roots<'_>, out: &Path) -> Result<Outcome, String> {
    if recipe.target.starts_with("async/ondemand_") && recipe.layout != ondemand_layout() {
        return Err(format!(
            "{}: an on-demand bundle is streamed by the engine and must have DICE's on-demand layout ({}), not {}",
            recipe.target,
            layout_text(&ondemand_layout()),
            layout_text(&recipe.layout)
        ));
    }
    let mut o = Outcome::default();
    let mut staged: Vec<Option<PathBuf>> = vec![None; recipe.lines.len()];
    // the made entries first: a store that lacks some stops the assembly before any source is read
    for (i, l) in recipe.lines.iter().enumerate() {
        if let From::Made(g) = &l.from {
            match made_file(roots.made, l) {
                Ok(Some(p)) => {
                    if let Some(s) = staged.get_mut(i) {
                        *s = Some(p);
                    }
                    o.from_made += 1;
                }
                Ok(None) => *o.missing_made.entry(g.clone()).or_insert(0) += 1,
                Err(e) => o.mismatched.push((l.m.name.clone(), e)),
            }
        }
    }
    if !o.missing_made.is_empty() || !o.mismatched.is_empty() {
        return Ok(o);
    }
    let _ = fs::remove_dir_all(roots.stage);
    fs::create_dir_all(roots.stage).map_err(|e| format!("{}: {e}", roots.stage.display()))?;
    // each source read once, its wanted entries streamed to the stage and hashed on the way
    for (si, src) in recipe.sources.iter().enumerate() {
        let path = match src.kind {
            SrcKind::Stock => roots.stock.join(&src.rel),
            SrcKind::Ported => roots.ported.join(&src.rel),
        };
        let mut f = File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let header = read_header(&mut f).map_err(|e| format!("{}: {e}", path.display()))?;
        let names = header.names();
        // header entry index -> the recipe lines it supplies
        let mut want: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (li, l) in recipe.lines.iter().enumerate() {
            if let From::Src(s, other) = &l.from
                && *s == si
            {
                let n = other.as_deref().unwrap_or(&l.m.name).to_ascii_lowercase();
                let e = names
                    .get(&n)
                    .ok_or_else(|| format!("{}: no entry {n}", path.display()))?;
                let ei = header
                    .entries
                    .iter()
                    .position(|x| std::ptr::eq(x, *e))
                    .ok_or("entry index")?;
                want.entry(ei).or_default().push(li);
            }
        }
        let wanted: Vec<usize> = want.keys().copied().collect();
        let writers: RefCell<HashMap<usize, (BufWriter<File>, sha1_smol::Sha1)>> =
            RefCell::new(HashMap::new());
        let mut finished: Vec<(usize, String)> = Vec::new();
        {
            let stage = roots.stage;
            let mut sink = |ei: usize, d: &[u8]| -> Result<(), String> {
                let mut writers = writers.borrow_mut();
                if let MapEntry::Vacant(v) = writers.entry(ei) {
                    let p = stage.join(format!("{si}_{ei}.bin"));
                    let w = BufWriter::new(
                        File::create(&p).map_err(|e| format!("{}: {e}", p.display()))?,
                    );
                    v.insert((w, sha1_smol::Sha1::new()));
                }
                if let Some((w, h)) = writers.get_mut(&ei) {
                    w.write_all(d).map_err(|e| e.to_string())?;
                    h.update(d);
                }
                Ok(())
            };
            let mut done = |ei: usize| -> Result<(), String> {
                let taken = writers.borrow_mut().remove(&ei);
                let h = match taken {
                    Some((mut w, h)) => {
                        w.flush().map_err(|e| e.to_string())?;
                        hex(&h.digest())
                    }
                    None => {
                        // an empty entry: its file made empty
                        let p = stage.join(format!("{si}_{ei}.bin"));
                        File::create(&p).map_err(|e| format!("{}: {e}", p.display()))?;
                        hex(&sha1_smol::Sha1::new().digest())
                    }
                };
                finished.push((ei, h));
                Ok(())
            };
            stream_entries(&mut f, &header, &wanted, &mut sink, &mut done)
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
        for (ei, h) in finished {
            let p = roots.stage.join(format!("{si}_{ei}.bin"));
            for &li in want.get(&ei).map(Vec::as_slice).unwrap_or_default() {
                let Some(l) = recipe.lines.get(li) else {
                    continue;
                };
                if h != l.sha1 {
                    o.mismatched.push((
                        l.m.name.clone(),
                        format!(
                            "{} {}: sha1 {h}, the recipe's {}",
                            src.kind.as_str(),
                            src.rel,
                            l.sha1
                        ),
                    ));
                    continue;
                }
                if let Some(s) = staged.get_mut(li) {
                    *s = Some(p.clone());
                }
                match src.kind {
                    SrcKind::Stock => o.from_stock += 1,
                    SrcKind::Ported => o.from_ported += 1,
                }
            }
        }
    }
    if !o.mismatched.is_empty() {
        let _ = fs::remove_dir_all(roots.stage);
        return Ok(o);
    }
    let mut rows = Vec::with_capacity(recipe.lines.len());
    for (l, s) in recipe.lines.iter().zip(&staged) {
        let row = match (&l.from, s) {
            (From::Marker, _) => SourceRow {
                src: None,
                len: 0,
                size2: l.m.size2,
            },
            (_, Some(p)) => {
                let len = usize::try_from(fs::metadata(p).map_err(|e| e.to_string())?.len())
                    .map_err(|_| "entry too large")?;
                SourceRow {
                    src: Some(p.clone()),
                    len,
                    size2: l
                        .m
                        .size2_for(len, &recipe.layout)
                        .map_err(|e| e.to_string())?,
                }
            }
            (_, None) => return Err(format!("{}: not staged", l.m.name)),
        };
        rows.push(row);
    }
    let manifest = Manifest {
        layout: recipe.layout,
        lines: recipe
            .lines
            .iter()
            .map(|l| {
                let mut m = l.m.clone();
                if l.from == From::Marker {
                    m.type_name = DELETED.to_owned();
                }
                m
            })
            .collect(),
    };
    if let Some(p) = out.parent() {
        fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    let tmp = out.with_extension("assembling");
    {
        let mut w =
            BufWriter::new(File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?);
        pack_rows_stream(&manifest, &rows, &mut w).map_err(|e| match e {
            StreamError::Pack(e) => format!("{}: {e}", tmp.display()),
            StreamError::Write(e) => format!("{}: {e}", tmp.display()),
        })?;
        w.flush().map_err(|e| e.to_string())?;
    }
    let _ = fs::remove_dir_all(roots.stage);
    fs::rename(&tmp, out).map_err(|e| format!("{} -> {}: {e}", tmp.display(), out.display()))?;
    o.written = true;
    let (h, len) = file_sha1(out)?;
    o.file_identical = h == recipe.file_sha1 && len == recipe.file_len;
    Ok(o)
}

/// Copies a recipe's made entries out of an installed bundle into the made store (the proof's stand-in for the
/// producers not yet ported, and a way to keep an earlier install's WW2 content).
///
/// # Errors
/// The bundle cannot be read or an entry differs from the recipe.
pub fn extract_made(recipe: &Recipe, installed: &Path, made: &Path) -> Result<usize, String> {
    let mut f = File::open(installed).map_err(|e| format!("{}: {e}", installed.display()))?;
    let header = read_header(&mut f).map_err(|e| format!("{}: {e}", installed.display()))?;
    let names = header.names();
    let mut want: HashMap<usize, &Line> = HashMap::new();
    for l in &recipe.lines {
        if matches!(l.from, From::Made(_)) {
            let e = names
                .get(&l.m.name.to_ascii_lowercase())
                .ok_or_else(|| format!("{}: no entry {}", installed.display(), l.m.name))?;
            let ei = header
                .entries
                .iter()
                .position(|x| std::ptr::eq(x, *e))
                .ok_or("entry index")?;
            want.insert(ei, l);
        }
    }
    let wanted: Vec<usize> = want.keys().copied().collect();
    let mut writers: HashMap<usize, (BufWriter<File>, sha1_smol::Sha1, PathBuf)> = HashMap::new();
    let mut n = 0usize;
    let mut sink = |ei: usize, d: &[u8]| -> Result<(), String> {
        if let MapEntry::Vacant(v) = writers.entry(ei) {
            let l = want.get(&ei).ok_or("entry")?;
            let p = made_path(made, &l.sha1);
            if let Some(d) = p.parent() {
                fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
            }
            let w = BufWriter::new(File::create(&p).map_err(|e| format!("{}: {e}", p.display()))?);
            v.insert((w, sha1_smol::Sha1::new(), p));
        }
        if let Some((w, h, _)) = writers.get_mut(&ei) {
            w.write_all(d).map_err(|e| e.to_string())?;
            h.update(d);
        }
        Ok(())
    };
    let mut checks: Vec<(usize, String, PathBuf)> = Vec::new();
    let mut done_list: Vec<usize> = Vec::new();
    let mut done = |ei: usize| -> Result<(), String> {
        done_list.push(ei);
        Ok(())
    };
    stream_entries(&mut f, &header, &wanted, &mut sink, &mut done)?;
    for ei in done_list {
        if let Some((mut w, h, p)) = writers.remove(&ei) {
            w.flush().map_err(|e| e.to_string())?;
            checks.push((ei, hex(&h.digest()), p));
        } else if let Some(l) = want.get(&ei) {
            let p = made_path(made, &l.sha1);
            if let Some(d) = p.parent() {
                fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
            }
            File::create(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            checks.push((ei, hex(&sha1_smol::Sha1::new().digest()), p));
        }
    }
    for (ei, h, p) in checks {
        let l = want.get(&ei).ok_or("entry")?;
        if h != l.sha1 {
            return Err(format!(
                "{}: sha1 {h}, the recipe's {}",
                p.display(),
                l.sha1
            ));
        }
        n += 1;
    }
    Ok(n)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use x360_frostbite::fbrb;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bf43-recipe-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn sha(d: &[u8]) -> String {
        sha1_smol::Sha1::from(d).digest().to_string()
    }

    #[test]
    fn text_round_trips() {
        let r = Recipe {
            target: "levels/x/level-00.fbrb".into(),
            file_sha1: "ab".into(),
            file_len: 12,
            layout: Layout {
                zipped: false,
                padding: Some(Padding::Gap64),
                header_align: 16,
                plen_size2: true,
                size2_minus64: false,
            },
            sources: vec![Source {
                kind: SrcKind::Stock,
                rel: "Package/a.fbrb".into(),
            }],
            lines: vec![
                Line {
                    from: From::Src(0, Some("Other/Name.dbx".into())),
                    sha1: "cd".into(),
                    m: ManifestLine {
                        name: "A/B.dbx".into(),
                        type_name: "<non-resource>".into(),
                        flags: 0x10000,
                        size2: 3,
                        size: Some(3),
                    },
                },
                Line {
                    from: From::Made("vo".into()),
                    sha1: "ef".into(),
                    m: ManifestLine {
                        name: "Sound/VO/x.res".into(),
                        type_name: "Wave".into(),
                        flags: 0x10000,
                        size2: 2,
                        size: Some(2),
                    },
                },
                Line {
                    from: From::Marker,
                    sha1: String::new(),
                    m: ManifestLine {
                        name: "Gone".into(),
                        type_name: DELETED.into(),
                        flags: 0,
                        size2: 0,
                        size: Some(0),
                    },
                },
            ],
        };
        assert_eq!(Recipe::parse(&r.to_text()).unwrap(), r);
    }

    #[test]
    fn made_groups_follow_the_folders() {
        assert_eq!(
            made_group("Awards/images/weapons/WW2/size1/K98.dbx"),
            "pictures"
        );
        assert_eq!(made_group("Sound/VO/EN/x.res"), "vo");
        assert_eq!(
            made_group("Levels/Wake_Island_s/Shaders/Dx9_Single.res"),
            "shaders"
        );
        assert_eq!(
            made_group("sound/beach_music/bmus_jploadingloop_wave.dbx"),
            "loading-music"
        );
        assert_eq!(
            made_group("Objects/Weapons/Handheld/Beach/K98/k98.dbx"),
            "weapons"
        );
    }

    /// A bundle derived from two sources and a made entry is assembled back byte for byte; a store without the
    /// made entry stops the assembly before anything is written.
    #[test]
    fn derive_then_assemble_is_identical() {
        let d = temp("roundtrip");
        let stock = d.join("stock");
        let ported = d.join("ported");
        let made = d.join("made");
        fs::create_dir_all(stock.join("Package")).unwrap();
        fs::create_dir_all(ported.join("dist")).unwrap();
        let a = fbrb::build(
            &[
                ("A/one.dbx", "<non-resource>", b"one bytes"),
                ("A/two.res", "ITexture", b"two"),
            ],
            true,
        );
        fs::write(stock.join("Package").join("a.fbrb"), &a).unwrap();
        let b = fbrb::build(&[("X/renamed.res", "Mesh", b"ported mesh bytes")], false);
        fs::write(ported.join("dist").join("b.fbrb"), &b).unwrap();
        let reference = fbrb::build(
            &[
                ("A/two.res", "ITexture", b"two"),
                ("Sound/VO/EN/new.res", "Wave", b"made by a producer"),
                ("Objects/mesh.res", "Mesh", b"ported mesh bytes"),
                ("Gone", fbrb::DELETED, b""),
                ("A/one.dbx", "<non-resource>", b"one bytes"),
            ],
            true,
        );
        // the reference as the packer writes it (fbrb::build's gzip member is another deflater's)
        let reference = fbrb::Bundle::parse(&reference).unwrap().to_bytes().unwrap();
        let refp = d.join("ref.fbrb");
        fs::write(&refp, &reference).unwrap();
        let mut ix = SourceIndex::default();
        let mut rep = Vec::new();
        ix.add_tree(&stock, SrcKind::Stock, &mut rep);
        ix.add_tree(&ported, SrcKind::Ported, &mut rep);
        let r = derive(&refp, "levels/x/ingame-00.fbrb", &ix).unwrap();
        assert_eq!(r.lines[0].from, From::Src(0, None));
        assert_eq!(r.lines[1].from, From::Made("vo".into()));
        assert_eq!(r.lines[2].from, From::Src(1, Some("X/renamed.res".into())));
        assert_eq!(r.lines[3].from, From::Marker);
        assert_eq!(r.lines[1].sha1, sha(b"made by a producer"));
        let r = Recipe::parse(&r.to_text()).unwrap();
        let out = d.join("out.fbrb");
        let roots = Roots {
            stock: &stock,
            ported: &ported,
            made: &made,
            stage: &d.join("stage"),
        };
        let o = assemble(&r, &roots, &out).unwrap();
        assert!(!o.written);
        assert_eq!(o.missing_made.get("vo"), Some(&1));
        assert!(!out.exists());
        assert_eq!(extract_made(&r, &refp, &made).unwrap(), 1);
        let o = assemble(&r, &roots, &out).unwrap();
        assert!(o.written && o.mismatched.is_empty());
        assert_eq!((o.from_stock, o.from_ported, o.from_made), (2, 1, 1));
        let got = fbrb::Bundle::parse(&fs::read(&out).unwrap()).unwrap();
        let want = fbrb::Bundle::parse(&reference).unwrap();
        assert_eq!(got.entries, want.entries);
        assert!(o.file_identical);
        // a made entry with other bytes is refused
        fs::write(made_path(&made, &r.lines[1].sha1), b"other").unwrap();
        let o = assemble(&r, &roots, &out).unwrap();
        assert_eq!(o.mismatched.len(), 1);
        let _ = fs::remove_dir_all(&d);
    }

    /// BF43-UI-02: the shipped recipe of BF1943's on-demand awards bundle has DICE's on-demand layout (stored,
    /// 4096-aligned, size2 = size - 64 for every entry), not the WW2 rebuild's zipped repack, whose pictures the
    /// engine never drew.
    #[test]
    fn the_ondemand_awards_recipe_has_dices_ondemand_layout() {
        let text = include_str!(
            "../../../../../assets/bf1943/recipes/async__ondemand_awards-00.fbrb.recipe"
        );
        let r = Recipe::parse(text).unwrap();
        assert_eq!(r.target, "async/ondemand_awards-00.fbrb");
        assert!(TARGETS.contains(&r.target.as_str()));
        assert_eq!(r.layout, ondemand_layout());
        assert!(
            text.contains("\nlayout zipped=0 layout=align4096 hdr=4096 plen=size2 size2=minus64\n")
        );
        for l in r.lines.iter().filter(|l| l.from != From::Marker) {
            let size = l.m.size.unwrap();
            assert_eq!(l.m.size2 + 64, size, "{}", l.m.name);
        }
        // every on-demand target of the recipes keeps that layout
        for t in TARGETS.iter().filter(|t| t.starts_with("async/ondemand_")) {
            assert_eq!(*t, "async/ondemand_awards-00.fbrb");
        }
    }

    /// A stored on-demand bundle assembled from a recipe in that layout reads back with its entries at 4096-byte
    /// boundaries and the header's zipped byte clear.
    #[test]
    fn an_ondemand_recipe_assembles_stored_and_aligned() {
        let d = temp("ondemand");
        let stock = d.join("stock");
        let made = d.join("made");
        fs::create_dir_all(stock.join("Package")).unwrap();
        let src = fbrb::build(
            &[
                ("a/one.res", "ITexture", &[7u8; 100]),
                ("a/two.res", "ITexture", &[9u8; 80]),
            ],
            true,
        );
        fs::write(stock.join("Package").join("od.fbrb"), &src).unwrap();
        let text = format!(
            "{MAGIC_LINE}\ntarget async/ondemand_awards-00.fbrb\nfile 00 0\nlayout zipped=0 layout=align4096 hdr=4096 \
             plen=size2 size2=minus64\nsrc stock Package/od.fbrb\ne 0|{}|a/one.res|ITexture|00010000|36|100\n\
             e 0|{}|a/two.res|ITexture|00010000|16|80\n",
            sha(&[7u8; 100]),
            sha(&[9u8; 80])
        );
        let r = Recipe::parse(&text).unwrap();
        assert_eq!(r.layout, ondemand_layout());
        let out = d.join("out.fbrb");
        // the WW2 rebuild's zipped repack is refused for an on-demand target
        let zipped = Recipe::parse(&text.replace(
            "layout zipped=0 layout=align4096 hdr=4096 plen=size2 size2=minus64",
            "layout zipped=1",
        ))
        .unwrap();
        let roots_z = Roots {
            stock: &stock,
            ported: &d.join("ported"),
            made: &made,
            stage: &d.join("stage"),
        };
        assert!(assemble(&zipped, &roots_z, &out).is_err());
        assert!(!out.exists());
        let roots = Roots {
            stock: &stock,
            ported: &d.join("ported"),
            made: &made,
            stage: &d.join("stage"),
        };
        let o = assemble(&r, &roots, &out).unwrap();
        assert!(o.written && o.mismatched.is_empty());
        let mut f = File::open(&out).unwrap();
        let h = read_header(&mut f).unwrap();
        assert!(!h.zipped);
        assert_eq!(h.payload_start % 4096, 0);
        assert_eq!(h.entries.len(), 2);
        assert!(h.entries.iter().all(|e| e.offset % 4096 == 0));
        assert!(h.entries.iter().all(|e| e.size2 + 64 == e.size));
        // the bytes are the entries' own, stored
        let raw = fs::read(&out).unwrap();
        let at = usize::try_from(h.payload_start).unwrap()
            + usize::try_from(h.entries[1].offset).unwrap();
        assert_eq!(raw[at..at + 80], [9u8; 80]);
        let _ = fs::remove_dir_all(&d);
    }
}
