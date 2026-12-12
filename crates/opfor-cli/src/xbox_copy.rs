//! The player's Xbox 360 copy of a game in its other installed forms (TRAIN8-PREP, Setup's optional BFBC2 Xbox 360
//! input): besides a disc image (XDVDFS ISO, `crate::bfbc1::index_iso`), a Games on Demand / hard-drive copy and an
//! STFS content package. Read only; one file is copied out.
//!
//! - **STFS** (`CON ` / `LIVE` / `PIRS` header whose volume descriptor is STFS, type 0 at 0x3A9): the package's
//!   own file table, through xenolith's reader (`x360_containers::stfs`, as `port-bf1943` / `port-onslaught` read
//!   their packages).
//! - **Games on Demand** (the same header with an SVOD volume, type 1, or content type 0x7000, and the disc's data
//!   in `<header>.data\Data0000`, `Data0001`, ...): each data file is a master hash block, then groups of one hash
//!   block and 0xCC data blocks (0x1000 bytes each; 0xA1C4 data blocks per file), so the data blocks in order are
//!   the disc's game partition. [`SvodImage`] reads them as a plain disc image (the volume descriptor found at the
//!   partition's sector 32 or at the data's start) and xenolith's XDVDFS walker (`x360_containers::xiso`) lists its
//!   files, as for an ISO. The `.data` folder itself may be given too.
//!
//! Proven on synthetic packages only (no BFBC2 Games on Demand copy or STFS package on the dev machine): the SVOD
//! block arithmetic is the one iso2god writes and Xenia reads (0xA290000 bytes per full data file).

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use x360_containers::xiso;

/// The form of an Xbox 360 copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CopyKind {
    /// An STFS content package (one file).
    Stfs,
    /// Games on Demand (SVOD): the data files' folder.
    God(PathBuf),
}

const SVOD_BLOCK: u64 = 0x1000;
const SVOD_BLOCKS_PER_GROUP: u64 = 0xCC;
const SVOD_BLOCKS_PER_FILE: u64 = 0xA1C4;
const XDVDFS_MAGIC: &[u8; 20] = b"MICROSOFT*XBOX*MEDIA";

/// The GoD data folder beside a header file: `<header>.data`.
fn data_dir_of(header: &Path) -> PathBuf {
    let mut s = header.as_os_str().to_owned();
    s.push(".data");
    PathBuf::from(s)
}

/// Whether `dir` holds SVOD data files (`Data0000` ...).
fn is_svod_data_dir(dir: &Path) -> bool {
    dir.join("Data0000").is_file()
}

/// What `path` is, when it is an STFS package, a Games on Demand header (with its `.data` folder) or a GoD `.data`
/// folder; `None` for anything else (a disc image, a bundle, an extracted folder).
#[must_use]
pub fn kind(path: &Path) -> Option<CopyKind> {
    if path.is_dir() {
        return is_svod_data_dir(path).then(|| CopyKind::God(path.to_path_buf()));
    }
    let mut h = [0u8; 0x3AD];
    let mut f = File::open(path).ok()?;
    f.read_exact(&mut h).ok()?;
    if !matches!(&h[..4], b"CON " | b"LIVE" | b"PIRS") {
        return None;
    }
    let content_type = u32::from_be_bytes([h[0x344], h[0x345], h[0x346], h[0x347]]);
    let descriptor = u32::from_be_bytes([h[0x3A9], h[0x3AA], h[0x3AB], h[0x3AC]]);
    if descriptor == 1 || content_type == 0x7000 {
        let data = data_dir_of(path);
        return Some(CopyKind::God(data));
    }
    Some(CopyKind::Stfs)
}

/// Whether a listed path (lower case, `/`) is the file wanted: `rel` itself, or a path ending in `tail`.
fn wanted(path: &str, rel: &str, tail: &str) -> bool {
    path == rel || path == tail || path.ends_with(&format!("/{tail}"))
}

/// Copies the file `rel` (disc path, lower case; or any path ending in `tail`) out of the copy at `path` (of kind
/// `k`) to `out` (written to `out.part`, then renamed). Returns its size.
///
/// # Errors
/// The copy does not read, has no such file, or `out` does not write.
pub fn copy_out(path: &Path, k: &CopyKind, rel: &str, tail: &str, out: &Path) -> Result<u64, String> {
    let bytes = match k {
        CopyKind::Stfs => read_from_stfs(path, rel, tail)?,
        CopyKind::God(data) => read_from_god(data, rel, tail)?,
    };
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    let tmp = out.with_extension("fbrb.part");
    {
        let mut f = File::create(&tmp).map_err(|e| format!("create {}: {e}", tmp.display()))?;
        f.write_all(&bytes)
            .map_err(|e| format!("write {}: {e}", tmp.display()))?;
    }
    fs::rename(&tmp, out).map_err(|e| format!("{} -> {}: {e}", tmp.display(), out.display()))?;
    Ok(bytes.len() as u64)
}

fn read_from_stfs(path: &Path, rel: &str, tail: &str) -> Result<Vec<u8>, String> {
    let f = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut pkg = x360_containers::stfs::Package::open(io::BufReader::new(f))
        .map_err(|e| format!("not a readable Xbox 360 STFS package ({e}): {}", path.display()))?;
    let entry = pkg
        .entries
        .iter()
        .find(|e| !e.dir && wanted(&String::from_utf8_lossy(&e.path).to_ascii_lowercase(), rel, tail))
        .cloned()
        .ok_or_else(|| format!("{} has no {tail}", path.display()))?;
    pkg.read(
        u64::from(entry.start),
        u64::from(entry.count),
        entry.consecutive,
        u64::from(entry.size),
    )
    .map_err(|e| format!("read {} from {}: {e}", entry.size, path.display()))
}

fn read_from_god(data: &Path, rel: &str, tail: &str) -> Result<Vec<u8>, String> {
    let mut img = SvodImage::open(data)?;
    let base = xiso::find_partition(&mut img).map_err(|e| format!("{}: {e}", data.display()))?;
    let (root_sector, root_size) = xiso::root(&mut img, base)
        .map_err(|e| format!("read XDVDFS root: {e}"))?
        .ok_or_else(|| format!("truncated XDVDFS root descriptor: {}", data.display()))?;
    let (entries, _) = xiso::walk(&mut img, base, root_sector, root_size, b"")
        .map_err(|e| format!("walk XDVDFS directory tree: {e}"))?;
    let (_, sector, size) = entries
        .into_iter()
        .find(|(p, _, _)| wanted(&String::from_utf8_lossy(p).to_ascii_lowercase(), rel, tail))
        .ok_or_else(|| format!("{} has no {tail}", data.display()))?;
    img.seek(SeekFrom::Start(base + u64::from(sector) * xiso::SECTOR))
        .map_err(|e| e.to_string())?;
    let mut out = vec![0u8; size as usize];
    img.read_exact(&mut out)
        .map_err(|e| format!("read {size} B from {}: {e}", data.display()))?;
    Ok(out)
}

/// Where data byte `s` of an SVOD volume is: (data file index, offset in that file).
#[must_use]
pub const fn svod_location(s: u64) -> (usize, u64) {
    let block = s / SVOD_BLOCK;
    let file = block / SVOD_BLOCKS_PER_FILE;
    let within = block % SVOD_BLOCKS_PER_FILE;
    let at = 2 * SVOD_BLOCK + (within / SVOD_BLOCKS_PER_GROUP) * SVOD_BLOCK + within * SVOD_BLOCK + s % SVOD_BLOCK;
    (file as usize, at)
}

/// A Games on Demand volume read as a plain disc image whose volume descriptor is at sector 32 (what
/// `xiso::find_partition` looks for): virtual byte `v` is SVOD data byte `v - 0x10000 + anchor`, where `anchor` is
/// where the descriptor is in the data (0x10000 when the data starts at the partition, 0 when at the descriptor);
/// bytes before the data read as zeros.
pub struct SvodImage {
    files: Vec<File>,
    anchor: u64,
    pos: u64,
}

impl SvodImage {
    /// The data files of `dir` (`Data0000` ... in name order) and where the volume descriptor is in them.
    ///
    /// # Errors
    /// No data files, or no XDVDFS volume descriptor at either place.
    pub fn open(dir: &Path) -> Result<Self, String> {
        let mut names: Vec<PathBuf> = fs::read_dir(dir)
            .map_err(|e| format!("{}: {e} (the Games on Demand data folder)", dir.display()))?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                    n.len() == 8 && n.starts_with("Data") && n[4..].bytes().all(|b| b.is_ascii_digit())
                })
            })
            .collect();
        names.sort();
        if names.is_empty() {
            return Err(format!("{} has no Data0000", dir.display()));
        }
        let files = names
            .iter()
            .map(|p| File::open(p).map_err(|e| format!("open {}: {e}", p.display())))
            .collect::<Result<Vec<_>, _>>()?;
        let mut img = Self {
            files,
            anchor: 0,
            pos: 0,
        };
        for anchor in [0x10000, 0] {
            let mut m = [0u8; 20];
            if img.read_data(anchor, &mut m).is_ok_and(|n| n == 20) && &m == XDVDFS_MAGIC {
                img.anchor = anchor;
                return Ok(img);
            }
        }
        Err(format!(
            "{}: no Xbox 360 disc volume in the Games on Demand data",
            dir.display()
        ))
    }

    /// Up to the rest of one data block at data byte `s`; 0 past the end.
    fn read_data(&mut self, s: u64, buf: &mut [u8]) -> io::Result<usize> {
        let (file, at) = svod_location(s);
        let Some(f) = self.files.get_mut(file) else {
            return Ok(0);
        };
        let n = buf.len().min((SVOD_BLOCK - s % SVOD_BLOCK) as usize);
        f.seek(SeekFrom::Start(at))?;
        let mut got = 0;
        while got < n {
            match f.read(&mut buf[got..n])? {
                0 => break,
                k => got += k,
            }
        }
        Ok(got)
    }
}

impl Read for SvodImage {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let shifted = self.pos + self.anchor;
        let n = if shifted < 0x10000 {
            let n = buf.len().min((0x10000 - shifted) as usize);
            buf[..n].fill(0);
            n
        } else {
            self.read_data(shifted - 0x10000, buf)?
        };
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for SvodImage {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let p = match to {
            SeekFrom::Start(p) => Some(p),
            SeekFrom::Current(d) => self.pos.checked_add_signed(d),
            SeekFrom::End(_) => {
                return Err(io::Error::new(io::ErrorKind::Unsupported, "SVOD image: no end"));
            }
        };
        self.pos = p.ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
        Ok(self.pos)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A Games on Demand data file set holding the bytes `data` as its SVOD data (hash blocks zero).
    pub(crate) fn write_svod(dir: &Path, data: &[u8]) {
        fs::create_dir_all(dir).expect("mkdir");
        let blocks = data.len().div_ceil(SVOD_BLOCK as usize) as u64;
        let mut files: Vec<Vec<u8>> = Vec::new();
        for b in 0..blocks {
            let (file, at) = svod_location(b * SVOD_BLOCK);
            if files.len() <= file {
                files.resize(file + 1, Vec::new());
            }
            let f = &mut files[file];
            let end = (at + SVOD_BLOCK) as usize;
            if f.len() < end {
                f.resize(end, 0);
            }
            let src = &data[(b * SVOD_BLOCK) as usize..((b + 1) * SVOD_BLOCK).min(data.len() as u64) as usize];
            f[at as usize..at as usize + src.len()].copy_from_slice(src);
        }
        for (i, f) in files.iter().enumerate() {
            fs::write(dir.join(format!("Data{i:04}")), f).expect("write data file");
        }
    }

    /// A GoD / STFS header of `magic` with volume descriptor type `descriptor`.
    pub(crate) fn header(magic: &[u8; 4], descriptor: u32, content_type: u32) -> Vec<u8> {
        let mut h = vec![0u8; 0x1000];
        h[..4].copy_from_slice(magic);
        h[0x340..0x344].copy_from_slice(&0x1000u32.to_be_bytes());
        h[0x344..0x348].copy_from_slice(&content_type.to_be_bytes());
        h[0x3A9..0x3AD].copy_from_slice(&descriptor.to_be_bytes());
        h
    }

    /// A read-only STFS package (one hash level) holding `files` (`/`-joined paths), each in consecutive blocks.
    pub(crate) fn stfs(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut h = header(b"CON ", 0, 0x0000_0002);
        h[0x37B] = 1; // one copy of each hash table
        h[0x37C..0x37E].copy_from_slice(&1u16.to_le_bytes()); // file table: 1 block
        // file table entries: folders made on the way
        let mut table: Vec<(Vec<u8>, bool, u32, u32, u16, u32)> = Vec::new(); // name, dir, start, count, parent, size
        let mut data: Vec<u8> = Vec::new();
        let mut next_block = 1u32; // block 0: the file table
        for (path, bytes) in files {
            let parts: Vec<&str> = path.split('/').collect();
            let mut parent = 0xFFFFu16;
            for d in &parts[..parts.len() - 1] {
                let found = table
                    .iter()
                    .position(|e| e.1 && e.0 == d.as_bytes() && e.4 == parent)
                    .unwrap_or_else(|| {
                        table.push((d.as_bytes().to_vec(), true, 0, 0, parent, 0));
                        table.len() - 1
                    });
                parent = u16::try_from(found).expect("small");
            }
            let count = u32::try_from(bytes.len().div_ceil(0x1000)).expect("small");
            table.push((
                parts[parts.len() - 1].as_bytes().to_vec(),
                false,
                next_block,
                count,
                parent,
                u32::try_from(bytes.len()).expect("small"),
            ));
            let mut b = bytes.to_vec();
            b.resize(count as usize * 0x1000, 0);
            data.extend_from_slice(&b);
            next_block += count;
        }
        h[0x395..0x399].copy_from_slice(&next_block.to_be_bytes());
        let mut ft = vec![0u8; 0x1000];
        for (i, (name, dir, start, count, parent, size)) in table.iter().enumerate() {
            let e = &mut ft[i * 0x40..(i + 1) * 0x40];
            e[..name.len()].copy_from_slice(name);
            e[0x28] = u8::try_from(name.len()).expect("short") | if *dir { 0x80 } else { 0x40 };
            e[0x29..0x2C].copy_from_slice(&count.to_le_bytes()[..3]);
            e[0x2C..0x2F].copy_from_slice(&count.to_le_bytes()[..3]);
            e[0x2F..0x32].copy_from_slice(&start.to_le_bytes()[..3]);
            e[0x32..0x34].copy_from_slice(&parent.to_be_bytes());
            e[0x34..0x38].copy_from_slice(&size.to_be_bytes());
        }
        // base 0x1000; block b at base + (b + 1) * 0x1000 (block slot 0 is the level-0 hash table)
        let mut out = h;
        out.extend_from_slice(&[0u8; 0x1000]); // level-0 hash table
        out.extend_from_slice(&ft);
        out.extend_from_slice(&data);
        out
    }

    #[test]
    fn svod_blocks_skip_the_hash_blocks_and_span_data_files() {
        assert_eq!(svod_location(0), (0, 0x2000));
        assert_eq!(svod_location(0x1234), (0, 0x3234));
        // block 0xCC opens the second group: one more hash block before it
        assert_eq!(svod_location(0xCC * 0x1000), (0, 0x2000 + 0x1000 + 0xCC * 0x1000));
        // the last block of a data file ends exactly at 0xA290000 (iso2god's full part size)
        let (f, at) = svod_location((SVOD_BLOCKS_PER_FILE - 1) * 0x1000);
        assert_eq!((f, at + 0x1000), (0, 0x0A29_0000));
        assert_eq!(svod_location(SVOD_BLOCKS_PER_FILE * 0x1000), (1, 0x2000));
    }

    #[test]
    fn a_god_header_an_stfs_package_and_a_data_folder_are_told_apart() {
        let tmp = std::env::temp_dir().join(format!("opfor-xbox-copy-kind-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).expect("tmp");
        let god = tmp.join("4D530A1B0123");
        fs::write(&god, header(b"LIVE", 1, 0x7000)).expect("hdr");
        assert_eq!(kind(&god), Some(CopyKind::God(tmp.join("4D530A1B0123.data"))));
        let st = tmp.join("pkg");
        fs::write(&st, stfs(&[("a/b.bin", b"x")])).expect("stfs");
        assert_eq!(kind(&st), Some(CopyKind::Stfs));
        let iso = tmp.join("disc.iso");
        fs::write(&iso, vec![0u8; 0x2000]).expect("iso");
        assert_eq!(kind(&iso), None);
        let data = tmp.join("4D530A1B0123.data");
        write_svod(&data, &[1u8; 10]);
        assert_eq!(kind(&data), Some(CopyKind::God(data.clone())));
        assert_eq!(kind(&tmp), None);
        let _ = fs::remove_dir_all(&tmp);
    }
}
