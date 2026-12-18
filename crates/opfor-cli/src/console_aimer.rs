//! The aimers of every era (PAD-AIM-ERA, the user's ruling of 2026-12-12): "mouse aim between all three games
//! should be at bfbc2 settings. for controller lets stick with their console original values."
//!
//! - **Pads**: one ini per console game ([`AimerSet`]), written from the player's own discs at Setup (never
//!   shipped): `config/opfor_console_aimer.ini` (BFBC2 Xbox `mp_common`), `..._bf1943.ini` (BF1943's beach
//!   `DefaultHaloAimer` + its knife aimer), `..._onslaught.ini` (title update u3's `mp2_common`), `..._bfbc1.ini`
//!   (BFBC1's own). Each `[aimerN]` section is one PC `DefaultHaloAimer` instance (in the PC partition's order):
//!   the PC sentinel values (`pc_*`) `opfor-host/src/padaimer.rs` checks before it patches the live
//!   `HaloAimerData`, then the console values for that instance, taken from the console instance of the same GUID
//!   (BF1943's knife aimer on [`BF1943_KNIFE_SLOT`]; for a GUID the console game lacks, its primary instance).
//! - **Mouse**: every level of every era stacks over BFBC2 PC's aimer as stock BFBC2 has it on the player's install.
//!   DICE's last PC patch serves `DefaultHaloAimer` with yaw = pitch = 5000 from 42 stock level patch bundles
//!   (`Package/levels/<level>/level-00.fbrb`, SHA-1 59602e7a); [`patch_module_aimers`] puts that same copy in BF1943's
//!   `ww2_common`, every Onslaught level and every BFBC1 level, which have no patch bundle of their own. BFBC1 joined
//!   on the user's ruling of 2026-12-12 ("Mouse on BFBC1 should use BFBC2's setting if it will be read and registered
//!   the same"): BFBC1 runs in the same engine, its weapons point at the same `DefaultHaloAimer` instances (2 of the
//!   7, by GUID), and no BFBC1 bundle carries a copy of its own, so its mouse read BFBC2's retail copy already.
//! - **The BFBC2 Xbox copy** may be a disc image, a Games on Demand / hard-drive copy (its header file or its `.data`
//!   folder) or an STFS package ([`crate::xbox_copy`]): [`extract_set`] copies `mp_common`'s `level-00.fbrb` from it
//!   into `work\bfbc2\extracted` (never shipped) and reads the set from there (Setup's optional BFBC2 Xbox 360 input).
//! - **BFBC1's XM8** (sp_01) carried an inline console aimer of its own; [`patch_module_aimers`] points it at the
//!   shared BFBC2 PC instance as every other BFBC1 rifle ([`share_bfbc1_weapon_aimers`]).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use opfor_vfs::aimer_sets::{AimerSet, BF1943_KNIFE_AIMER, BF1943_KNIFE_SLOT};
use x360_frostbite::dbx::edit::{EditDbx, NodeId};

use crate::bfbc1::read_fbrb;

/// BFBC2's (and every console game's) `DefaultHaloAimer` partition, as a bundle entry name in lower case.
const HALO_AIMER_DBX_SUFFIX: &str = "objects/soldiers/common/defaulthaloaimer.dbx";
/// BF1943's infantry aimer (the copy its weapons use; `objects/soldiers/common/defaulthaloaimer` is a minor one).
const BF1943_BEACH_AIMER_DBX: &str = "objects/soldiers/common/beach/defaulthaloaimer.dbx";
/// BF1943's knife aimer (the bayonets and the Japanese wrench).
const BF1943_KNIFE_AIMER_DBX: &str = "objects/soldiers/common/defaultknifehaloaimer.dbx";

/// The PC speed DICE's last patch gives every instance of `DefaultHaloAimer`.
const DICE_PATCHED_PC_SPEED: &str = "5000";

const PC_CHECK_KEYS: &[&str] = &["YawSpeed", "PitchSpeed", "InputPolynomial"];

const CONSOLE_KEYS: &[&str] = &[
    // Floats
    "AccelerationInputThreshold",
    "AccelerationMultiplier",
    "AccelerationDamping",
    "YawSpeed",
    "PitchSpeed",
    "SuckSoftZone",
    "SuckUserInputMultiplier",
    "SuckOwnSpeedInfluence",
    "SuckTargetSpeedInfluence",
    "SuckOwnRequiredMovementForMaximumSuck",
    "SuckStartInputThreshold",
    "SuckZoomingMultiplier",
    "SuckZoomingPostTime",
    "SuckYaw",
    "SuckPitch",
    // Arrays
    "InputPolynomial",
    "ZoomedInputPolynomial",
    "SuckDistanceFallOff",
    // Bools
    "UseYawAcceleration",
    "UsePitchAcceleration",
];

/// Console fields a game's class may not have: BFBC1's `HaloAimerData` has no `ZoomedInputPolynomial` (the host
/// never writes it; it is recorded for reference only).
const OPTIONAL_CONSOLE_KEYS: &[&str] = &["ZoomedInputPolynomial"];

#[derive(Debug, Clone)]
struct HaloAimerInstance {
    guid: String,
    fields: HashMap<String, String>,
}

/// A decoded aimer partition: its instances in file order and its primary instance's GUID.
#[derive(Debug, Clone, Default)]
struct AimerPartition {
    instances: Vec<HaloAimerInstance>,
    primary: Option<String>,
}

impl AimerPartition {
    fn parse(xml: &str) -> Self {
        let instances = parse_halo_aimer_instances(xml);
        let primary = xml
            .find("<partition ")
            .and_then(|at| {
                let tag = &xml[at..];
                let end = tag.find('>')?;
                extract_attr(&tag[..end], "primaryInstance")
            })
            .or_else(|| instances.first().map(|i| i.guid.clone()));
        Self { instances, primary }
    }

    fn get(&self, guid: &str) -> Option<&HaloAimerInstance> {
        self.instances.iter().find(|i| i.guid.eq_ignore_ascii_case(guid))
    }

    fn primary(&self) -> Option<&HaloAimerInstance> {
        self.primary
            .as_deref()
            .and_then(|g| self.get(g))
            .or_else(|| self.instances.first())
    }
}

/// The console partition(s) a set's values come from.
const fn console_partition(set: AimerSet) -> &'static str {
    match set {
        AimerSet::Bf1943 => BF1943_BEACH_AIMER_DBX,
        AimerSet::Bfbc2 | AimerSet::Onslaught | AimerSet::Bfbc1 => HALO_AIMER_DBX_SUFFIX,
    }
}

/// Whether a set may fill a PC instance the console game lacks from its primary instance (BF1943 has 6 of DICE's 7,
/// BFBC1 2); BFBC2's and Onslaught's must have all 7.
const fn allows_fallback(set: AimerSet) -> bool {
    matches!(set, AimerSet::Bf1943 | AimerSet::Bfbc1)
}

/// `opfor-cli extract-console-aimer --pc <file> --xbox <file> [--set bfbc2|bf1943|onslaught|bfbc1] [--knife <file>]
/// [--out <file>]`
///
/// Accepts `.fbrb` (extracts the set's aimer partition in memory), binary `.dbx`, or decoded `.xml` for `--pc`,
/// `--xbox` and `--knife`. BF1943's knife aimer is read from `--knife`, else from `--xbox` when that is a bundle
/// (`levels-common-00.fbrb` carries both). The default `--out` is `config/<the set's ini>`.
pub fn cmd_extract_console_aimer(root: &Path, args: &[String]) -> Result<(), String> {
    let mut pc_path: Option<PathBuf> = None;
    let mut xbox_path: Option<PathBuf> = None;
    let mut knife_path: Option<PathBuf> = None;
    let mut out_path: Option<PathBuf> = None;
    let mut set = AimerSet::Bfbc2;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--pc" if i + 1 < args.len() => pc_path = Some(PathBuf::from(&args[i + 1])),
            "--xbox" if i + 1 < args.len() => xbox_path = Some(PathBuf::from(&args[i + 1])),
            "--knife" if i + 1 < args.len() => knife_path = Some(PathBuf::from(&args[i + 1])),
            "--out" if i + 1 < args.len() => out_path = Some(PathBuf::from(&args[i + 1])),
            "--set" if i + 1 < args.len() => {
                set = AimerSet::parse(&args[i + 1])
                    .ok_or_else(|| format!("unknown --set `{}` (bfbc2, bf1943, onslaught or bfbc1)", args[i + 1]))?;
            }
            other => return Err(format!("unknown extract-console-aimer arg: {other}")),
        }
        i += 2;
    }

    let pc_path = pc_path.ok_or(
        "usage: opfor-cli extract-console-aimer --pc <level-00.fbrb|DefaultHaloAimer.dbx|.xml> --xbox <level-00.fbrb|DefaultHaloAimer.dbx|.xml> [--set <set>] [--knife <file>] [--out <path>]",
    )?;
    let xbox_path = xbox_path.ok_or("missing --xbox <path>")?;
    let out_path = out_path.unwrap_or_else(|| root.join("config").join(set.ini_name()));
    let n = write_set_ini(set, &pc_path, &xbox_path, knife_path.as_deref(), &out_path)?;
    println!(
        "Wrote {n} console HaloAimerData profiles (set {}) -> {}",
        set.slug(),
        out_path.display()
    );
    Ok(())
}

/// Reads the inputs, writes one set's ini to `out`; returns its profile count.
fn write_set_ini(set: AimerSet, pc: &Path, xbox: &Path, knife: Option<&Path>, out: &Path) -> Result<usize, String> {
    let pc_xml = load_partition_xml(pc, HALO_AIMER_DBX_SUFFIX)?;
    let xbox_xml = load_partition_xml(xbox, console_partition(set))?;
    let knife_xml = match (set, knife) {
        (AimerSet::Bf1943, Some(k)) => Some(load_partition_xml(k, BF1943_KNIFE_AIMER_DBX)?),
        (AimerSet::Bf1943, None) if is_bundle(xbox) => load_partition_xml(xbox, BF1943_KNIFE_AIMER_DBX).ok(),
        _ => None,
    };
    let ini = build_console_aimer_ini(set, &pc_xml, &xbox_xml, knife_xml.as_deref())?;
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    fs::write(out, ini.as_bytes()).map_err(|e| format!("write {}: {e}", out.display()))?;
    Ok(parse_halo_aimer_instances(&pc_xml).len())
}

fn is_bundle(path: &Path) -> bool {
    path.extension()
        .and_then(|s| s.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("fbrb"))
}

/// `opfor-cli extract-console-aimers [--opfor <dir>] [--bfbc2 <PC dir>] [--bfbc2-xbox <p>] [--bf1943-xbox <p>]
/// [--onslaught-xbox <p>] [--bfbc1-xbox <p>]`: every set whose console data it finds, each to `config/<its ini>`.
/// A path may be the bundle, a folder holding the game's extracted levels or (BFBC2) the disc image; without one, the
/// install's `work\`
/// extracts are searched ([`discover_xbox`]). A set named on the command line that fails is an error; a set not
/// found is listed and skipped.
pub fn cmd_extract_console_aimers(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = crate::bfbc1::flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let bfbc2 = crate::bfbc1::flag_val(args, "--bfbc2");
    let mut failed = Vec::new();
    for set in AimerSet::ALL {
        let hint = crate::bfbc1::flag_val(args, &format!("--{}-xbox", set.slug()));
        match extract_set(&opfor, bfbc2.as_deref(), set, hint.as_deref()) {
            Ok(Some(msg)) => println!("[console-aimer] {msg}"),
            Ok(None) => println!(
                "[console-aimer] {}: no Xbox 360 data found (pads keep BFBC2 PC's aimer in that game)",
                set.slug()
            ),
            Err(e) if hint.is_some() => failed.push(format!("{}: {e}", set.slug())),
            Err(e) => println!("[console-aimer] {}: skipped: {e}", set.slug()),
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed.join("; "))
    }
}

/// One set from the install: the PC side from [`discover_pc`], the console side from `hint` or [`discover_xbox`].
/// `Ok(None)`: no console data found.
pub fn extract_set(
    opfor: &Path,
    bfbc2: Option<&Path>,
    set: AimerSet,
    hint: Option<&Path>,
) -> Result<Option<String>, String> {
    let staged = match hint {
        Some(h) if is_disc_image(h) => Some(stage_from_disc(set, opfor, h)?),
        Some(h) => match crate::xbox_copy::kind(h) {
            Some(k) => Some(stage_from_copy(set, opfor, h, &k)?),
            None => None,
        },
        None => None,
    };
    let hint = staged.as_deref().or(hint);
    let Some(xbox) = discover_xbox(set, opfor, hint) else {
        return Ok(None);
    };
    let pc = discover_pc(opfor, bfbc2).ok_or("BFBC2 PC's Dist/win32/levels/mp_common/level-00.fbrb not found")?;
    let out = opfor.join("config").join(set.ini_name());
    let n = write_set_ini(set, &pc, &xbox, None, &out)?;
    Ok(Some(format!(
        "{}: {n} profile(s) from {} -> {}",
        set.slug(),
        xbox.display(),
        out.display()
    )))
}

/// Where a set's console bundle sits on its Xbox 360 disc (`None`: [`extract_set`] does not read that game's disc
/// image; its port step extracts it).
const fn disc_bundle(set: AimerSet) -> Option<&'static str> {
    match set {
        AimerSet::Bfbc2 => Some("dist/xenon/levels/mp_common/level-00.fbrb"),
        AimerSet::Bf1943 | AimerSet::Onslaught | AimerSet::Bfbc1 => None,
    }
}

/// Whether `path` is an Xbox 360 disc image (an XDVDFS ISO), not a bundle, partition or decode.
fn is_disc_image(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    path.is_file()
        && !matches!(ext.as_str(), "fbrb" | "dbx" | "xml")
        && crate::preflight::validate_xiso_magic(path).is_ok()
}

/// Copies the set's console bundle ([`disc_bundle`]) from the player's disc image into the install's
/// `work\<game>\extracted\` (read-only on the image; never shipped), where [`discover_xbox`] finds it again. A copy of
/// the same size already there is kept.
///
/// # Errors
/// The set's disc is not read here, the image does not read, or it has no such file.
fn stage_from_disc(set: AimerSet, opfor: &Path, iso: &Path) -> Result<PathBuf, String> {
    let rel = disc_bundle(set).ok_or_else(|| {
        format!(
            "{}: give the extracted levels folder or the bundle, not a disc image",
            set.slug()
        )
    })?;
    let idx = crate::bfbc1::index_iso(iso)?;
    let &(off, size) = idx.files.get(rel).ok_or_else(|| {
        format!(
            "{} has no {rel}: is it the {} Xbox 360 disc?",
            iso.display(),
            set.slug()
        )
    })?;
    let out = rel
        .split('/')
        .fold(opfor.join("work").join(set.slug()).join("extracted"), |p, s| p.join(s));
    if fs::metadata(&out).is_ok_and(|m| m.len() == size) {
        return Ok(out);
    }
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    let tmp = out.with_extension("fbrb.part");
    {
        let mut fp = fs::File::open(iso).map_err(|e| format!("open {}: {e}", iso.display()))?;
        let mut dst = fs::File::create(&tmp).map_err(|e| format!("create {}: {e}", tmp.display()))?;
        crate::bfbc1::copy_iso_range(&mut fp, off, size, &mut dst)?;
    }
    fs::rename(&tmp, &out).map_err(|e| format!("{} -> {}: {e}", tmp.display(), out.display()))?;
    println!(
        "[console-aimer] {}: copied {rel} from {} ({size} B)",
        set.slug(),
        iso.display()
    );
    Ok(out)
}

/// [`stage_from_disc`] for a Games on Demand / hard-drive copy or an STFS package ([`crate::xbox_copy`]): the set's
/// console bundle copied into the install's `work\<game>\extracted\` (read-only on the copy; never shipped).
///
/// # Errors
/// The set's console copy is not read here, the copy does not read, or it has no such file.
fn stage_from_copy(
    set: AimerSet,
    opfor: &Path,
    copy: &Path,
    k: &crate::xbox_copy::CopyKind,
) -> Result<PathBuf, String> {
    let rel = disc_bundle(set).ok_or_else(|| {
        format!(
            "{}: give the extracted levels folder or the bundle, not a console package",
            set.slug()
        )
    })?;
    let tail = rel.strip_prefix("dist/xenon/").unwrap_or(rel);
    let out = rel
        .split('/')
        .fold(opfor.join("work").join(set.slug()).join("extracted"), |p, s| p.join(s));
    let size = crate::xbox_copy::copy_out(copy, k, rel, tail, &out)
        .map_err(|e| format!("{e} (is it the {} Xbox 360 copy?)", set.slug()))?;
    println!(
        "[console-aimer] {}: copied {tail} from {} ({size} B)",
        set.slug(),
        copy.display()
    );
    Ok(out)
}

/// [`extract_set`] for the port steps: never fails the port, prints what it did.
pub fn extract_set_after_port(opfor: &Path, bfbc2: Option<&Path>, set: AimerSet, hint: Option<&Path>) {
    match extract_set(opfor, bfbc2, set, hint) {
        Ok(Some(msg)) => println!("[console-aimer] {msg}"),
        Ok(None) => println!(
            "[console-aimer] {}: the console aimer was not found in the extracted data (pads keep BFBC2 PC's aimer)",
            set.slug()
        ),
        Err(e) => println!("[console-aimer] {}: warning: {e}", set.slug()),
    }
}

/// BFBC2 PC's retail `mp_common` (the `pc_*` sentinels): the install's staged engine first, then the game folder.
fn discover_pc(opfor: &Path, bfbc2: Option<&Path>) -> Option<PathBuf> {
    let rel = ["Dist", "win32", "levels", "mp_common", "level-00.fbrb"];
    let mut roots = vec![opfor.join("engine")];
    if let Some(b) = bfbc2 {
        roots.push(b.to_path_buf());
    }
    roots
        .into_iter()
        .map(|r| rel.iter().fold(r, |p, s| p.join(s)))
        .find(|p| p.is_file())
}

/// The folders a game's extracted Xbox levels may be in, under `base`.
fn level_roots(base: &Path) -> Vec<PathBuf> {
    vec![
        base.to_path_buf(),
        base.join("levels"),
        base.join("dist").join("xenon").join("levels"),
    ]
}

/// The set's console bundle: `hint` (a bundle, or a folder searched as the install's extracts are), then the
/// install's `work\<game>\extracted`.
/// - BFBC2: `mp_common/level-00.fbrb` (Setup's optional BFBC2 Xbox 360 input copies it there from the disc image,
///   install step `console-aimers`, or give `--bfbc2-xbox`);
/// - BF1943: `levels-common-00.fbrb`;
/// - Onslaught: title update u3's `mp2_common/level-00.fbrb`;
/// - BFBC1: the first level's `level-00.fbrb` that carries the aimer (all 15 carry the same copy).
#[must_use]
pub fn discover_xbox(set: AimerSet, opfor: &Path, hint: Option<&Path>) -> Option<PathBuf> {
    if let Some(h) = hint
        && h.is_file()
    {
        return Some(h.to_path_buf());
    }
    let game = match set {
        AimerSet::Bfbc2 => "bfbc2",
        AimerSet::Bf1943 => "bf1943",
        AimerSet::Onslaught => "onslaught",
        AimerSet::Bfbc1 => "bfbc1",
    };
    let mut bases: Vec<PathBuf> = hint.map(Path::to_path_buf).into_iter().collect();
    bases.push(opfor.join("work").join(game).join("extracted"));
    for base in bases {
        for root in level_roots(&base) {
            let found = match set {
                AimerSet::Bfbc2 => Some(root.join("mp_common").join("level-00.fbrb")),
                AimerSet::Bf1943 => Some(root.join("levels-common-00.fbrb")),
                AimerSet::Onslaught => Some(root.join("mp2_common").join("level-00.fbrb")),
                AimerSet::Bfbc1 => first_bundle_with(&root, HALO_AIMER_DBX_SUFFIX),
            };
            if let Some(p) = found.filter(|p| p.is_file()) {
                return Some(p);
            }
        }
    }
    None
}

/// The first `<root>/<level>/level-00.fbrb` (folders in name order) whose header lists `entry`.
fn first_bundle_with(root: &Path, entry: &str) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(root).ok()?.flatten().map(|e| e.path()).collect();
    dirs.sort();
    dirs.into_iter().map(|d| d.join("level-00.fbrb")).find(|p| {
        p.is_file()
            && x360_frostbite::fbrb::entries_path(p).is_ok_and(|h| h.entries.iter().any(|e| entry_is(&e.name, entry)))
    })
}

/// Whether bundle entry `name` is the partition `entry` (lower case, `/`).
fn entry_is(name: &str, entry: &str) -> bool {
    name.replace('\\', "/").to_ascii_lowercase() == entry
}

fn load_partition_xml(path: &Path, partition: &str) -> Result<String, String> {
    let raw = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    match ext.as_str() {
        "xml" => Ok(String::from_utf8_lossy(&raw).into_owned()),
        "dbx" => crate::dbxio::to_xml(&raw).map_err(|e| format!("dbx parse {}: {e}", path.display())),
        "fbrb" => load_partition_from_fbrb(path, partition),
        _ => {
            // Auto-detect: XML starts with '<', FbRB starts with "FbRB", otherwise try DBX.
            if raw.starts_with(b"<") || raw.starts_with(b"\xEF\xBB\xBF<") {
                Ok(String::from_utf8_lossy(&raw).into_owned())
            } else if raw.starts_with(b"FbRB") {
                load_partition_from_fbrb(path, partition)
            } else {
                crate::dbxio::to_xml(&raw).map_err(|e| format!("dbx parse {}: {e}", path.display()))
            }
        }
    }
}

fn load_partition_from_fbrb(path: &Path, partition: &str) -> Result<String, String> {
    let (_, entries) = read_fbrb(path)?;
    let entry = entries
        .iter()
        .find(|e| entry_is(&e.name, partition))
        .ok_or_else(|| format!("{partition} not found inside {}", path.display()))?;
    crate::dbxio::to_xml(&entry.data).map_err(|e| format!("dbx parse {}: {e}", entry.name))
}

fn parse_halo_aimer_instances(xml: &str) -> Vec<HaloAimerInstance> {
    let mut out = Vec::new();
    let mut cursor = xml;
    while let Some(start) = cursor.find("<instance ") {
        let rest = &cursor[start..];
        let Some(tag_end) = rest.find('>') else {
            break;
        };
        let open_tag = &rest[..tag_end];
        let after_tag = &rest[tag_end + 1..];
        let Some(close_idx) = after_tag.find("</instance>") else {
            break;
        };
        let body = &after_tag[..close_idx];
        if open_tag.contains("type=\"GameSharedResources.HaloAimerData\"")
            && let Some(guid) = extract_attr(open_tag, "guid")
        {
            let mut fields = HashMap::new();
            parse_fields(body, &mut fields);
            out.push(HaloAimerInstance { guid, fields });
        }
        cursor = &after_tag[close_idx + "</instance>".len()..];
    }
    out
}

fn parse_fields(body: &str, fields: &mut HashMap<String, String>) {
    let mut cursor = body;
    while let Some(name_pos) = cursor.find("name=\"") {
        let after_name = &cursor[name_pos + 6..];
        let Some(name_end) = after_name.find('"') else {
            break;
        };
        let key = &after_name[..name_end];
        let after_key = &after_name[name_end + 1..];
        if let Some(gt) = after_key.find('>') {
            let val_rest = &after_key[gt + 1..];
            if let Some(lt) = val_rest.find('<') {
                let val = val_rest[..lt].trim();
                if !val.is_empty() || !fields.contains_key(key) {
                    fields.insert(key.to_string(), val.to_string());
                }
                cursor = &val_rest[lt..];
                continue;
            }
        }
        cursor = after_key;
    }
}

fn extract_attr(tag: &str, name: &str) -> Option<String> {
    let needle = format!(" {name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let end = tag[start..].find('"')?;
    Some(tag[start..start + end].to_string())
}

/// Which console instance gives a PC instance its values, and why.
fn console_source<'a>(
    set: AimerSet,
    pc_guid: &str,
    xbox: &'a AimerPartition,
    knife: Option<&'a AimerPartition>,
) -> Result<(&'a HaloAimerInstance, &'static str), String> {
    if let Some(c) = xbox.get(pc_guid) {
        return Ok((c, "same GUID"));
    }
    if set == AimerSet::Bf1943
        && pc_guid.eq_ignore_ascii_case(BF1943_KNIFE_SLOT)
        && let Some(k) = knife.and_then(|k| k.get(BF1943_KNIFE_AIMER).or_else(|| k.primary()))
    {
        return Ok((k, "BF1943 knife aimer (bayonets, Japanese wrench)"));
    }
    if allows_fallback(set)
        && let Some(p) = xbox.primary()
    {
        return Ok((p, "primary instance (the console game has no instance of this GUID)"));
    }
    Err(format!(
        "the Xbox data has no HaloAimerData {pc_guid} (set {})",
        set.slug()
    ))
}

fn build_console_aimer_ini(
    set: AimerSet,
    pc_xml: &str,
    xbox_xml: &str,
    knife_xml: Option<&str>,
) -> Result<String, String> {
    let pc = parse_halo_aimer_instances(pc_xml);
    let xb = AimerPartition::parse(xbox_xml);
    let knife = knife_xml.map(AimerPartition::parse);
    if pc.is_empty() {
        return Err("no GameSharedResources.HaloAimerData instances found in PC input".to_string());
    }
    if xb.instances.is_empty() {
        return Err("no GameSharedResources.HaloAimerData instances found in Xbox input".to_string());
    }

    let mut lines = vec![
        format!(
            "; OPFOR import: console aimer tuning from your Xbox 360 data (set {}). Generated - do not edit.",
            set.slug()
        ),
        "[aimers]".to_string(),
        format!("count={}", pc.len()),
        format!("set={}", set.slug()),
    ];

    for (idx, p) in pc.iter().enumerate() {
        let (c, why) = console_source(set, &p.guid, &xb, knife.as_ref())?;
        lines.push(String::new());
        lines.push(format!("[aimer{idx}]"));
        lines.push(format!("; {}", p.guid));
        lines.push(format!("; console values: {} ({why})", c.guid));
        for key in PC_CHECK_KEYS {
            let val = p
                .fields
                .get(*key)
                .ok_or_else(|| format!("PC aimer{idx} missing field {key}"))?;
            lines.push(format!("pc_{key}={val}"));
        }
        for key in CONSOLE_KEYS {
            match c.fields.get(*key) {
                Some(val) => lines.push(format!("{key}={val}")),
                None if OPTIONAL_CONSOLE_KEYS.contains(key) => {
                    lines.push(format!("; {key}: not in this game's HaloAimerData"));
                }
                None => return Err(format!("Xbox aimer {} missing field {key}", c.guid)),
            }
        }
    }

    Ok(lines.join("\r\n") + "\r\n")
}

// ---------------------------------------------------------------------------------------------------------------------
// The mouse: BF1943, Onslaught and BFBC1 carry BFBC2 PC's aimer as DICE's last patch has it (FIX-01, PAD-AIM-ERA,
// PAD-AIM-ERA-2)
// ---------------------------------------------------------------------------------------------------------------------

/// The module bundles that stack over `mp_common` with no DICE patch bundle of their own: BF1943's `ww2_common` (every
/// BF1943 level stacks over it), every Onslaught level and every BFBC1 level (its `mp_common` / `sp_common` folders
/// hold only HUD bundles and are left out: a `level-00.fbrb` there would shadow BFBC2's whole `mp_common`).
fn module_level_bundles(opfor: &Path, modules: &[&str]) -> Vec<PathBuf> {
    let mods = opfor.join("modules");
    let mut out = Vec::new();
    if modules.contains(&"bf1943") {
        out.push(
            mods.join("bf1943")
                .join("levels")
                .join("ww2_common")
                .join("level-00.fbrb"),
        );
    }
    for module in ["onslaught", "bfbc1"] {
        if !modules.contains(&module) {
            continue;
        }
        let Ok(rd) = fs::read_dir(mods.join(module).join("levels")) else {
            continue;
        };
        let mut lv: Vec<PathBuf> = rd
            .flatten()
            .filter(|e| {
                !e.file_name()
                    .to_string_lossy()
                    .to_ascii_lowercase()
                    .ends_with("_common")
            })
            .map(|e| e.path().join("level-00.fbrb"))
            .collect();
        lv.sort();
        out.extend(lv);
    }
    out.retain(|p| p.is_file());
    out
}

/// The modules [`module_level_bundles`] knows.
pub const AIMER_MODULES: &[&str] = &["bf1943", "onslaught", "bfbc1"];

/// Whether a `DefaultHaloAimer` partition is DICE's patched PC copy: 7 instances, each yaw = pitch = 5000.
fn is_dice_patched_aimer(dbx: &[u8]) -> bool {
    let Ok(xml) = crate::dbxio::to_xml(dbx) else {
        return false;
    };
    let inst = parse_halo_aimer_instances(&xml);
    inst.len() == 7
        && inst.iter().all(|i| {
            ["YawSpeed", "PitchSpeed"]
                .iter()
                .all(|k| i.fields.get(*k).map(String::as_str) == Some(DICE_PATCHED_PC_SPEED))
        })
}

/// DICE's patched PC `DefaultHaloAimer` from the player's install: the first stock level patch bundle
/// (`<engine or BFBC2>/Package/levels/<level>/level-00.fbrb`, folders in name order) that carries it.
/// `None` when the install has no patch bundle with it: its BFBC2 levels then play mp_common's retail aimer too.
///
/// # Errors
/// A bundle that lists the entry but does not read.
pub fn dice_patched_aimer(opfor: &Path, bfbc2: Option<&Path>) -> Result<Option<(PathBuf, Vec<u8>)>, String> {
    let mut roots = vec![opfor.join("engine")];
    if let Some(b) = bfbc2 {
        roots.push(b.to_path_buf());
    }
    for r in roots {
        let levels = r.join("Package").join("levels");
        let Ok(rd) = fs::read_dir(&levels) else {
            continue;
        };
        let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        dirs.sort();
        for d in dirs {
            let p = d.join("level-00.fbrb");
            let listed = p.is_file()
                && x360_frostbite::fbrb::entries_path(&p)
                    .is_ok_and(|h| h.entries.iter().any(|e| entry_is(&e.name, HALO_AIMER_DBX_SUFFIX)));
            if !listed {
                continue;
            }
            let (_, entries) = read_fbrb(&p)?;
            if let Some(e) = entries.iter().find(|e| entry_is(&e.name, HALO_AIMER_DBX_SUFFIX))
                && is_dice_patched_aimer(&e.data)
            {
                return Ok(Some((p, e.data.clone())));
            }
        }
    }
    Ok(None)
}

/// Makes `path`'s `DefaultHaloAimer` entry `want` (replaced, or added at the end), or drops it when `want` is `None`;
/// every other entry and its order are kept. Only the header is read when nothing changes. Returns whether it changed.
///
/// # Errors
/// The bundle does not read or write.
pub fn set_pc_aimer_entry(path: &Path, want: Option<&[u8]>) -> Result<bool, String> {
    use x360_frostbite::fbrb::{Bundle, BundleEntry, entries_path};
    let header = entries_path(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let listed = header.entries.iter().any(|e| entry_is(&e.name, HALO_AIMER_DBX_SUFFIX));
    if want.is_none() && !listed {
        return Ok(false);
    }
    let raw = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut b = Bundle::parse(&raw).map_err(|e| format!("{}: {e}", path.display()))?;
    drop(raw);
    match want {
        Some(bytes) => {
            let pos = b.entries.iter().position(|e| entry_is(&e.name, HALO_AIMER_DBX_SUFFIX));
            match pos {
                Some(i) if b.entries[i].data == bytes => return Ok(false),
                Some(i) => {
                    let name = b.entries[i].name.clone();
                    b.entries[i] = BundleEntry::new(name, "<non-resource>", bytes.to_vec());
                }
                None => b.entries.push(BundleEntry::new(
                    "Objects/Soldiers/Common/DefaultHaloAimer.dbx",
                    "<non-resource>",
                    bytes.to_vec(),
                )),
            }
        }
        None => b.entries.retain(|e| !entry_is(&e.name, HALO_AIMER_DBX_SUFFIX)),
    }
    let bytes = b.to_bytes().map_err(|e| format!("encode {}: {e}", path.display()))?;
    let tmp = path.with_extension("fbrb.aimertmp");
    fs::write(&tmp, bytes).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("{} -> {}: {e}", tmp.display(), path.display()))?;
    Ok(true)
}

/// BFBC1 hand-held weapons whose aiming data points at an inline `HaloAimerData` of their own (the Xbox stick values,
/// at which a mouse would turn too), each with the BFBC2 PC `DefaultHaloAimer` instance it takes instead, as every
/// other BFBC1 rifle references it (TRAIN8-PREP, within the user's aim ruling: mouse = BFBC2 PC's aimer; a pad then
/// takes the BFBC1 set's values for that instance). Only the XM8 (sp_01_greenacres' level bundle): inline `7050F30D`,
/// YawSpeed 1.4, PitchSpeed 0.5, SuckUserInputMultiplier 0.7. The AI clones (`ai_*`) and the AT mine keep their
/// inline aimers, as in BFBC2.
const BFBC1_OWN_AIMER_WEAPONS: &[(&str, &str)] = &[(
    "objects/weapons/handheld/us_rif_xm8/us_rif_xm8.dbx",
    "objects/soldiers/common/defaulthaloaimer/467d18bb-3bc0-457e-8190-cd5a025a7f6b",
)];

/// The `HaloAimer` references of a weapon partition that point at a `HaloAimerData` instance of the partition itself.
fn inline_halo_aimer_refs(d: &EditDbx) -> Vec<NodeId> {
    let own_aimers: Vec<Vec<u8>> = d
        .instances()
        .into_iter()
        .filter(|&i| d.attr(i, b"type").unwrap_or_default().ends_with(b".HaloAimerData"))
        .filter_map(|i| d.attr(i, b"guid").map(<[u8]>::to_ascii_uppercase))
        .collect();
    d.instances()
        .into_iter()
        .flat_map(|i| d.walk(i))
        .filter(|&n| d.attr(n, b"name") == Some(b"HaloAimer"))
        .filter(|&n| {
            d.attr(n, b"ref")
                .is_some_and(|r| !r.contains(&b'/') && own_aimers.contains(&r.to_ascii_uppercase()))
        })
        .collect()
}

/// `dbx` (a weapon partition) with every `HaloAimer` that points at an inline aimer of its own pointed at `want`
/// instead; `None` when none does (already shared, or not this weapon). The inline instance stays, unreferenced.
///
/// # Errors
/// The partition does not read or write.
fn share_inline_aimer(dbx: &[u8], want: &str) -> Result<Option<Vec<u8>>, String> {
    let mut d = EditDbx::parse(dbx).map_err(|e| format!("dbx: {e}"))?;
    let refs = inline_halo_aimer_refs(&d);
    if refs.is_empty() {
        return Ok(None);
    }
    for n in refs {
        d.set_ref(n, want.as_bytes()).map_err(|e| format!("dbx: {e}"))?;
    }
    d.write().map(Some).map_err(|e| format!("dbx: {e}"))
}

/// Points [`BFBC1_OWN_AIMER_WEAPONS`]' inline aimers in the BFBC1 level bundle `path` at their shared instance; only
/// the header is read when the bundle lists none of them. Returns the weapons changed.
///
/// # Errors
/// The bundle does not read or write.
pub fn share_bfbc1_weapon_aimers(path: &Path) -> Result<Vec<String>, String> {
    use x360_frostbite::fbrb::{Bundle, BundleEntry, entries_path};
    let header = entries_path(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let listed = header
        .entries
        .iter()
        .any(|e| BFBC1_OWN_AIMER_WEAPONS.iter().any(|(w, _)| entry_is(&e.name, w)));
    if !listed {
        return Ok(Vec::new());
    }
    let raw = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut b = Bundle::parse(&raw).map_err(|e| format!("{}: {e}", path.display()))?;
    drop(raw);
    let mut changed = Vec::new();
    for e in &mut b.entries {
        let Some((_, want)) = BFBC1_OWN_AIMER_WEAPONS.iter().find(|(w, _)| entry_is(&e.name, w)) else {
            continue;
        };
        if let Some(bytes) = share_inline_aimer(&e.data, want).map_err(|x| format!("{}: {x}", e.name))? {
            *e = BundleEntry::new(e.name.clone(), e.type_name.clone(), bytes).with_flags(e.flags);
            changed.push(e.name.clone());
        }
    }
    if changed.is_empty() {
        return Ok(changed);
    }
    let bytes = b.to_bytes().map_err(|e| format!("encode {}: {e}", path.display()))?;
    let tmp = path.with_extension("fbrb.aimertmp");
    fs::write(&tmp, bytes).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("{} -> {}: {e}", tmp.display(), path.display()))?;
    Ok(changed)
}

/// The [`BFBC1_OWN_AIMER_WEAPONS`] in `path` that still point at an inline aimer of their own.
fn bfbc1_weapons_with_own_aimer(path: &Path) -> Result<Vec<String>, String> {
    let header = x360_frostbite::fbrb::entries_path(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !header
        .entries
        .iter()
        .any(|e| BFBC1_OWN_AIMER_WEAPONS.iter().any(|(w, _)| entry_is(&e.name, w)))
    {
        return Ok(Vec::new());
    }
    let (_, entries) = read_fbrb(path)?;
    Ok(entries
        .iter()
        .filter(|e| BFBC1_OWN_AIMER_WEAPONS.iter().any(|(w, _)| entry_is(&e.name, w)))
        .filter(|e| EditDbx::parse(&e.data).is_ok_and(|d| !inline_halo_aimer_refs(&d).is_empty()))
        .map(|e| e.name.clone())
        .collect())
}

/// Gives `modules`' level bundles ([`module_level_bundles`]) BFBC2 PC's aimer as the player's BFBC2 has it on its
/// stock levels: DICE's patched copy ([`dice_patched_aimer`]), or none (mp_common's retail one serves, as on BFBC2's
/// levels of an install without the patch). BFBC1's bundles also get [`share_bfbc1_weapon_aimers`]. Prints one line
/// per bundle changed; returns how many changed.
///
/// # Errors
/// A bundle that does not read or write.
pub fn patch_module_aimers(opfor: &Path, modules: &[&str], bfbc2: Option<&Path>) -> Result<usize, String> {
    let src = dice_patched_aimer(opfor, bfbc2)?;
    let what = src.as_ref().map_or_else(
        || "none (no DICE patch bundle carries one: mp_common's retail aimer serves)".to_string(),
        |(p, _)| format!("DICE's patched PC aimer from {}", p.display()),
    );
    let mut changed = 0usize;
    for p in module_level_bundles(opfor, modules) {
        if set_pc_aimer_entry(&p, src.as_ref().map(|(_, d)| d.as_slice()))? {
            println!("[aimer] {}: DefaultHaloAimer = {what}", p.display());
            changed += 1;
        }
    }
    if modules.contains(&"bfbc1") {
        for p in module_level_bundles(opfor, &["bfbc1"]) {
            let weapons = share_bfbc1_weapon_aimers(&p)?;
            if !weapons.is_empty() {
                println!(
                    "[aimer] {}: {} now use(s) BFBC2 PC's shared aimer (their inline console aimer is left unused)",
                    p.display(),
                    weapons.join(", ")
                );
                changed += 1;
            }
        }
    }
    Ok(changed)
}

/// `opfor-cli patch-module-aimers [--opfor <dir>] [--bfbc2 <dir>] [--check]`: [`patch_module_aimers`] on an existing
/// install (idempotent). With `--check`, lists the bundles whose aimer differs from BFBC2's and fails if any does.
pub fn cmd_patch_module_aimers(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = crate::bfbc1::flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let bfbc2 = crate::bfbc1::flag_val(args, "--bfbc2");
    if args.iter().any(|a| a == "--check") {
        let src = dice_patched_aimer(&opfor, bfbc2.as_deref())?;
        let mut off = Vec::new();
        for p in module_level_bundles(&opfor, AIMER_MODULES) {
            let (_, entries) = read_fbrb(&p)?;
            let have = entries.iter().find(|e| entry_is(&e.name, HALO_AIMER_DBX_SUFFIX));
            let ok = match (&src, have) {
                (Some((_, want)), Some(e)) => e.data == *want,
                (None, None) => true,
                _ => false,
            };
            if !ok {
                off.push(p.display().to_string());
            }
        }
        for p in module_level_bundles(&opfor, &["bfbc1"]) {
            for w in bfbc1_weapons_with_own_aimer(&p)? {
                off.push(format!("{} ({w}: its own inline aimer)", p.display()));
            }
        }
        if off.is_empty() {
            println!(
                "[aimer] every BF1943 / Onslaught / BFBC1 module bundle carries BFBC2 PC's aimer ({}); no BFBC1 weapon keeps an inline aimer of its own",
                if src.is_some() {
                    "DICE's patched copy"
                } else {
                    "mp_common's retail copy"
                }
            );
            return Ok(());
        }
        return Err(format!("[aimer] not BFBC2 PC's aimer: {off:?}"));
    }
    let n = patch_module_aimers(&opfor, AIMER_MODULES, bfbc2.as_deref())?;
    println!("[aimer] {n} bundle(s) changed");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PC: &str = r#"
<partition guid="1F8A5AB4-5677-446C-A995-88588A409DBF" primaryInstance="467D18BB-3BC0-457E-8190-CD5A025A7F6B">
  <instance guid="467D18BB-3BC0-457E-8190-CD5A025A7F6B" type="GameSharedResources.HaloAimerData">
    <field name="YawSpeed">50</field>
    <field name="PitchSpeed">50</field>
    <array name="InputPolynomial">0.3/0/0/0.4/0/0/0/0.3</array>
  </instance>
  <instance guid="94577843-4CD7-443D-90EF-9AD70130D778" type="GameSharedResources.HaloAimerData">
    <field name="YawSpeed">105</field>
    <field name="PitchSpeed">60</field>
    <array name="InputPolynomial">0.3/0/0/0.4/0/0/0/0.3</array>
  </instance>
  <instance guid="CE2E9E89-E5BC-4279-BC7E-A7D10B1DE8F1" type="GameSharedResources.HaloAimerData">
    <field name="YawSpeed">105</field>
    <field name="PitchSpeed">60</field>
    <array name="InputPolynomial">0.3/0/0/0.4/0/0/0/0.3</array>
  </instance>
</partition>"#;

    fn console_instance(guid: &str, yaw: &str, pitch: &str, zoomed: bool) -> String {
        let z = if zoomed {
            r#"<array name="ZoomedInputPolynomial">0/1.2/0/0/0/0/0/0</array>"#
        } else {
            ""
        };
        format!(
            r#"<instance guid="{guid}" type="GameSharedResources.HaloAimerData">
    <field name="AccelerationInputThreshold">0.9</field>
    <field name="AccelerationMultiplier">1.5</field>
    <field name="AccelerationDamping">1</field>
    <field name="YawSpeed">{yaw}</field>
    <field name="PitchSpeed">{pitch}</field>
    <field name="SuckSoftZone">1</field>
    <field name="SuckUserInputMultiplier">0.5</field>
    <field name="SuckOwnSpeedInfluence">0.3</field>
    <field name="SuckTargetSpeedInfluence">0.3</field>
    <field name="SuckOwnRequiredMovementForMaximumSuck">0</field>
    <field name="SuckStartInputThreshold">0.1</field>
    <field name="SuckZoomingMultiplier">8</field>
    <field name="SuckZoomingPostTime">0</field>
    <field name="SuckYaw">1</field>
    <field name="SuckPitch">1</field>
    <array name="InputPolynomial">0.1/0.4/0/0/0/0/0/0</array>
    {z}
    <array name="SuckDistanceFallOff">0.5/0.8</array>
    <field name="UseYawAcceleration">true</field>
    <field name="UsePitchAcceleration">true</field>
  </instance>"#
        )
    }

    fn partition(primary: &str, instances: &[String]) -> String {
        format!(
            "<partition guid=\"P\" primaryInstance=\"{primary}\">\n{}\n</partition>",
            instances.join("\n")
        )
    }

    /// The `[aimerN]` section's values (`key=value` lines).
    fn section(ini: &str, idx: usize) -> HashMap<String, String> {
        let head = format!("[aimer{idx}]");
        let body = ini.split(&head).nth(1).unwrap_or("");
        body.lines()
            .take_while(|l| !l.starts_with('['))
            .filter_map(|l| l.split_once('='))
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn bfbc2_and_onslaught_take_each_instance_from_the_same_guid() {
        let xb = partition(
            "467D18BB-3BC0-457E-8190-CD5A025A7F6B",
            &[
                console_instance("CE2E9E89-E5BC-4279-BC7E-A7D10B1DE8F1", "3.5", "2.6", true),
                console_instance("467D18BB-3BC0-457E-8190-CD5A025A7F6B", "3.5", "2.5", true),
                console_instance("94577843-4CD7-443D-90EF-9AD70130D778", "3.5", "2.4", true),
            ],
        );
        for set in [AimerSet::Bfbc2, AimerSet::Onslaught] {
            let ini = build_console_aimer_ini(set, PC, &xb, None).unwrap();
            assert!(ini.contains("[aimers]\r\ncount=3\r\n"));
            assert!(ini.contains(&format!("set={}\r\n", set.slug())));
            // matched by GUID, not by position
            assert_eq!(section(&ini, 0)["PitchSpeed"], "2.5");
            assert_eq!(section(&ini, 1)["PitchSpeed"], "2.4");
            assert_eq!(section(&ini, 2)["PitchSpeed"], "2.6");
            assert_eq!(section(&ini, 0)["pc_YawSpeed"], "50");
            assert_eq!(section(&ini, 0)["UsePitchAcceleration"], "true");
        }
        // BFBC2's and Onslaught's own data must hold every PC instance
        let short = partition(
            "467D18BB-3BC0-457E-8190-CD5A025A7F6B",
            &[console_instance(
                "467D18BB-3BC0-457E-8190-CD5A025A7F6B",
                "3.5",
                "2.5",
                true,
            )],
        );
        assert!(build_console_aimer_ini(AimerSet::Bfbc2, PC, &short, None).is_err());
        assert!(build_console_aimer_ini(AimerSet::Onslaught, PC, &short, None).is_err());
    }

    #[test]
    fn bf1943_puts_its_knife_aimer_on_the_knife_slot() {
        let beach = partition(
            "467D18BB-3BC0-457E-8190-CD5A025A7F6B",
            &[
                console_instance("467D18BB-3BC0-457E-8190-CD5A025A7F6B", "3.5", "1.5", true),
                console_instance("94577843-4CD7-443D-90EF-9AD70130D778", "3.5", "1.5", true),
            ],
        );
        let knife = partition(
            BF1943_KNIFE_AIMER,
            &[
                console_instance(BF1943_KNIFE_AIMER, "4", "1.5", false),
                console_instance("843D4FC5-F2DB-4620-8287-6690761968B3", "4.5", "1.5", false),
            ],
        );
        let ini = build_console_aimer_ini(AimerSet::Bf1943, PC, &beach, Some(&knife)).unwrap();
        assert_eq!(section(&ini, 0)["YawSpeed"], "3.5");
        assert_eq!(section(&ini, 2)["YawSpeed"], "4");
        assert!(ini.contains(&format!("; console values: {BF1943_KNIFE_AIMER} (BF1943 knife aimer")));
        // without the knife partition the slot falls back to the primary instance
        let ini = build_console_aimer_ini(AimerSet::Bf1943, PC, &beach, None).unwrap();
        assert_eq!(section(&ini, 2)["YawSpeed"], "3.5");
        assert!(ini.contains("(primary instance"));
    }

    #[test]
    fn bfbc1_has_no_zoomed_polynomial_and_two_instances() {
        let bc1 = partition(
            "467D18BB-3BC0-457E-8190-CD5A025A7F6B",
            &[
                console_instance("467D18BB-3BC0-457E-8190-CD5A025A7F6B", "4.5", "1.5", false),
                console_instance("BF54914A-F08D-4EE2-BDEB-A06B4C569498", "4.5", "1.5", false),
            ],
        );
        let ini = build_console_aimer_ini(AimerSet::Bfbc1, PC, &bc1, None).unwrap();
        for i in 0..3 {
            assert_eq!(section(&ini, i)["YawSpeed"], "4.5");
            assert!(!section(&ini, i).contains_key("ZoomedInputPolynomial"));
        }
        assert!(ini.contains("; ZoomedInputPolynomial: not in this game's HaloAimerData"));
        // a required field missing is still an error
        let broken = bc1.replace(r#"<field name="SuckYaw">1</field>"#, "");
        assert!(build_console_aimer_ini(AimerSet::Bfbc1, PC, &broken, None).is_err());
    }

    #[test]
    fn every_set_ini_is_a_kept_setting() {
        for p in opfor_vfs::aimer_sets::AIMER_SET_INIS {
            assert!(crate::install::restore::SETTINGS_FILES.contains(&p), "{p}");
        }
    }

    #[test]
    fn discover_finds_each_games_extracted_bundle() {
        let dir = std::env::temp_dir().join(format!("opfor-aimer-disc-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let w = |p: PathBuf| {
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, b"x").unwrap();
            p
        };
        let ons = w(dir.join("work/onslaught/extracted/levels/mp2_common/level-00.fbrb"));
        let bf43 = w(dir.join("work/bf1943/extracted/dist/xenon/levels/levels-common-00.fbrb"));
        assert_eq!(discover_xbox(AimerSet::Onslaught, &dir, None), Some(ons));
        assert_eq!(discover_xbox(AimerSet::Bf1943, &dir, None), Some(bf43));
        assert_eq!(discover_xbox(AimerSet::Bfbc2, &dir, None), None);
        let bc2 = w(dir.join("xbox/dist/xenon/levels/mp_common/level-00.fbrb"));
        assert_eq!(
            discover_xbox(AimerSet::Bfbc2, &dir, Some(dir.join("xbox").as_path())),
            Some(bc2.clone())
        );
        assert_eq!(
            discover_xbox(AimerSet::Bfbc2, &dir, Some(bc2.as_path())),
            Some(bc2.clone())
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// The module bundle gets DICE's patched copy once (replaced or added, every other entry and its order kept);
    /// a second run reads only the header and changes nothing; with no patched copy the entry is dropped.
    #[test]
    fn a_module_bundle_takes_bfbc2s_pc_aimer_once() {
        use x360_frostbite::fbrb::{Bundle, BundleEntry};
        let dir = std::env::temp_dir().join(format!("opfor-aimer-mod-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("level-00.fbrb");
        let names = |p: &Path| -> Vec<(String, Vec<u8>)> {
            Bundle::parse(&fs::read(p).unwrap())
                .unwrap()
                .entries
                .into_iter()
                .map(|e| (e.name, e.data))
                .collect()
        };
        let b = Bundle::new(vec![
            BundleEntry::new("Levels/X/X.dbx", "<non-resource>", vec![1, 2, 3]),
            BundleEntry::new(
                "Objects/Soldiers/Common/DefaultHaloAimer.dbx",
                "<non-resource>",
                vec![4; 64],
            ),
            BundleEntry::new(
                "Objects/Soldiers/Common/DefaultKnifeHaloAimer.dbx",
                "<non-resource>",
                vec![5],
            ),
        ]);
        fs::write(&p, b.to_bytes_zipped(true).unwrap()).unwrap();
        let dice = vec![9u8; 80];
        assert!(set_pc_aimer_entry(&p, Some(&dice)).unwrap());
        let after = fs::read(&p).unwrap();
        let n = names(&p);
        assert_eq!(n[0].0, "Levels/X/X.dbx");
        assert_eq!(
            n[1],
            ("Objects/Soldiers/Common/DefaultHaloAimer.dbx".to_string(), dice.clone())
        );
        assert_eq!(n[2].0, "Objects/Soldiers/Common/DefaultKnifeHaloAimer.dbx");
        assert!(!set_pc_aimer_entry(&p, Some(&dice)).unwrap());
        assert_eq!(fs::read(&p).unwrap(), after);
        // no patched copy on the install: the entry goes, mp_common's serves
        assert!(set_pc_aimer_entry(&p, None).unwrap());
        assert_eq!(names(&p).len(), 2);
        assert!(!set_pc_aimer_entry(&p, None).unwrap());
        // a bundle without one gets it added at the end
        assert!(set_pc_aimer_entry(&p, Some(&dice)).unwrap());
        let n = names(&p);
        assert_eq!(n.last().unwrap().0, "Objects/Soldiers/Common/DefaultHaloAimer.dbx");
        let _ = fs::remove_dir_all(&dir);
    }

    /// PAD-AIM-ERA-2: BFBC1's levels take BFBC2's PC aimer like BF1943's `ww2_common` and Onslaught's levels; its
    /// `mp_common` / `sp_common` folders (HUD bundles only) never get a `level-00.fbrb` of their own.
    #[test]
    fn bfbc1_levels_are_aimer_modules_but_not_their_common_folders() {
        let dir = std::env::temp_dir().join(format!("opfor-aimer-bc1-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let w = |rel: &str| {
            let p = dir.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, b"x").unwrap();
            p
        };
        let sp = w("modules/bfbc1/levels/sp_01_greenacres/level-00.fbrb");
        let mp = w("modules/bfbc1/levels/mp_harbour_day1/level-00.fbrb");
        w("modules/bfbc1/levels/mp_common/level-00.fbrb");
        w("modules/bfbc1/levels/sp_common/level-00.fbrb");
        w("modules/bfbc1/levels/mp_ignition_day1/ingame-00.fbrb");
        let ons = w("modules/onslaught/levels/ons_mp_002/level-00.fbrb");
        let ww2 = w("modules/bf1943/levels/ww2_common/level-00.fbrb");
        assert!(AIMER_MODULES.contains(&"bfbc1"));
        assert_eq!(module_level_bundles(&dir, &["bfbc1"]), [mp.clone(), sp.clone()]);
        assert_eq!(module_level_bundles(&dir, AIMER_MODULES), [ww2, ons, mp, sp]);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A minimal XDVDFS image holding `files` (`/`-separated paths), each directory a chain of one-entry tables.
    fn fake_disc(files: &[(&str, &[u8])]) -> Vec<u8> {
        const S: usize = 2048;
        let mut img = vec![0u8; 33 * S];
        let entry = |sec: u32, size: u32, dir: bool, name: &[u8]| {
            let mut e = vec![0u8, 0, 0, 0];
            e.extend_from_slice(&sec.to_le_bytes());
            e.extend_from_slice(&size.to_le_bytes());
            e.push(if dir { 0x10 } else { 0x20 });
            e.push(u8::try_from(name.len()).unwrap());
            e.extend_from_slice(name);
            e
        };
        // one file per image is enough for these tests
        let (path, data) = files[0];
        let parts: Vec<&str> = path.split('/').collect();
        let first_table = 33u32;
        let n = u32::try_from(parts.len()).unwrap();
        for (k, part) in parts.iter().enumerate() {
            let k = u32::try_from(k).unwrap();
            let last = k + 1 == n;
            let next = first_table + k + 1;
            let e = if last {
                entry(next, u32::try_from(data.len()).unwrap(), false, part.as_bytes())
            } else {
                entry(next, 64, true, part.as_bytes())
            };
            let mut table = e;
            table.resize(64, 0xFF);
            img.extend_from_slice(&table);
            img.resize(img.len().next_multiple_of(S), 0);
        }
        img.extend_from_slice(data);
        img.resize(img.len().next_multiple_of(S), 0);
        img[32 * S..32 * S + 20].copy_from_slice(b"MICROSOFT*XBOX*MEDIA");
        img[32 * S + 20..32 * S + 24].copy_from_slice(&first_table.to_le_bytes());
        img[32 * S + 24..32 * S + 28].copy_from_slice(&64u32.to_le_bytes());
        img
    }

    /// PAD-AIM-ERA-2: Setup's BFBC2 Xbox 360 input may be the disc image: `mp_common`'s bundle is copied into
    /// `work\bfbc2\extracted` (once) and found there; other games' images are refused; bundles are not images.
    #[test]
    fn a_bfbc2_disc_image_stages_mp_common_into_work() {
        let dir = std::env::temp_dir().join(format!("opfor-aimer-iso-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let payload = b"FbRB-not-really-a-bundle".to_vec();
        let iso = dir.join("bfbc2.iso");
        fs::write(
            &iso,
            fake_disc(&[("dist/xenon/levels/mp_common/level-00.fbrb", &payload)]),
        )
        .unwrap();
        assert!(is_disc_image(&iso));
        let opfor = dir.join("opfor");
        let out = stage_from_disc(AimerSet::Bfbc2, &opfor, &iso).unwrap();
        assert_eq!(
            out,
            opfor.join("work/bfbc2/extracted/dist/xenon/levels/mp_common/level-00.fbrb")
        );
        assert_eq!(fs::read(&out).unwrap(), payload);
        assert_eq!(discover_xbox(AimerSet::Bfbc2, &opfor, None), Some(out.clone()));
        // kept the second time (same size), not copied again
        let t0 = fs::metadata(&out).unwrap().modified().unwrap();
        assert_eq!(stage_from_disc(AimerSet::Bfbc2, &opfor, &iso).unwrap(), out);
        assert_eq!(fs::metadata(&out).unwrap().modified().unwrap(), t0);
        // a disc without mp_common, another game's image, and a bundle
        let other = dir.join("other.iso");
        fs::write(&other, fake_disc(&[("dist/xenon/levels/mp_001/level-00.fbrb", b"x")])).unwrap();
        let err = stage_from_disc(AimerSet::Bfbc2, &opfor, &other).unwrap_err();
        assert!(err.contains("is it the bfbc2 Xbox 360 disc"), "{err}");
        assert!(stage_from_disc(AimerSet::Bf1943, &opfor, &iso).is_err());
        assert!(!is_disc_image(&out));
        // extract_set reads the staged copy (it fails later only for the fake bundle / missing PC side)
        assert!(extract_set(&opfor, None, AimerSet::Bfbc2, Some(&iso)).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    /// TRAIN8-PREP: the BFBC2 Xbox 360 input may also be a Games on Demand copy (header file or `.data` folder; the
    /// data starting at the game partition or at its volume descriptor) or an STFS package: `mp_common`'s bundle is
    /// copied into `work\bfbc2\extracted` as from a disc image.
    #[test]
    fn a_games_on_demand_copy_or_stfs_package_stages_mp_common_into_work() {
        use crate::xbox_copy::tests::{header, stfs, write_svod};
        let dir = std::env::temp_dir().join(format!("opfor-aimer-god-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        // larger than one SVOD group (0xCC blocks), so reads cross hash blocks
        let payload: Vec<u8> = (0..0xD0_000u32).map(|i| (i % 251) as u8).collect();
        let disc = fake_disc(&[("dist/xenon/levels/mp_common/level-00.fbrb", &payload)]);
        let want = |opfor: &Path| opfor.join("work/bfbc2/extracted/dist/xenon/levels/mp_common/level-00.fbrb");
        // 1. header + .data, data = the game partition (iso2god)
        let god = dir.join("god1").join("4D5307E6");
        fs::create_dir_all(god.parent().unwrap()).unwrap();
        fs::write(&god, header(b"LIVE", 1, 0x7000)).unwrap();
        write_svod(&dir.join("god1").join("4D5307E6.data"), &disc);
        assert!(!is_disc_image(&god));
        let opfor = dir.join("opfor1");
        assert!(extract_set(&opfor, None, AimerSet::Bfbc2, Some(&god)).is_err()); // fake bundle: fails after staging
        assert_eq!(fs::read(want(&opfor)).unwrap(), payload);
        // 2. the .data folder itself, data starting at the volume descriptor (sector 32)
        let data2 = dir.join("god2.data");
        write_svod(&data2, &disc[32 * 2048..]);
        let opfor = dir.join("opfor2");
        let k = crate::xbox_copy::kind(&data2).unwrap();
        assert_eq!(
            stage_from_copy(AimerSet::Bfbc2, &opfor, &data2, &k).unwrap(),
            want(&opfor)
        );
        assert_eq!(fs::read(want(&opfor)).unwrap(), payload);
        // 3. an STFS package (the test builder lays out under 0xAA blocks: one level-0 hash table; xenolith's reader
        //    has its own tests for the hash-table chains)
        let payload = &payload[..0x20_000];
        let pkg = dir.join("bfbc2-stfs");
        fs::write(
            &pkg,
            stfs(&[
                ("levels/mp_001/level-00.fbrb", b"other"),
                ("levels/mp_common/level-00.fbrb", payload),
            ]),
        )
        .unwrap();
        let opfor = dir.join("opfor3");
        let k = crate::xbox_copy::kind(&pkg).unwrap();
        assert_eq!(
            stage_from_copy(AimerSet::Bfbc2, &opfor, &pkg, &k).unwrap(),
            want(&opfor)
        );
        assert_eq!(fs::read(want(&opfor)).unwrap(), payload);
        // a package without mp_common, and another game's set
        let none = dir.join("none-stfs");
        fs::write(&none, stfs(&[("levels/mp_001/level-00.fbrb", b"x")])).unwrap();
        let k = crate::xbox_copy::kind(&none).unwrap();
        let err = stage_from_copy(AimerSet::Bfbc2, &opfor, &none, &k).unwrap_err();
        assert!(err.contains("is it the bfbc2 Xbox 360 copy"), "{err}");
        assert!(stage_from_copy(AimerSet::Bf1943, &opfor, &pkg, &k).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    /// A BFBC1 weapon partition whose aiming data points at an inline `HaloAimerData` of its own (the XM8's shape).
    fn weapon_with_own_aimer(aimer_ref: &str) -> Vec<u8> {
        use x360_frostbite::dbx::{self, DbxFile, Element};
        let mut f = DbxFile::default();
        let yaw = Element::text(&mut f, "field", &[("name", "YawSpeed")], "1.4");
        let aimer = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "7050F30D-0000-0000-0000-000000000000"),
                ("type", "GameSharedResources.HaloAimerData"),
            ],
            vec![yaw],
        );
        let halo = Element::text(&mut f, "field", &[("name", "HaloAimer"), ("ref", aimer_ref)], "");
        let aiming = Element::container(
            &mut f,
            "complex",
            &[("name", "SoldierAimingSimulationData")],
            vec![halo],
        );
        let weapon = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "11111111-0000-0000-0000-000000000000"),
                ("type", "GameSharedResources.SoldierWeaponData"),
            ],
            vec![aiming],
        );
        let part = Element::container(&mut f, "partition", &[], vec![weapon, aimer]);
        f.roots.push(part);
        dbx::write(&f).unwrap()
    }

    /// TRAIN8-PREP: the XM8's inline console aimer is replaced by BFBC2 PC's shared instance (once; a shared one or
    /// another partition is left alone).
    #[test]
    fn the_bfbc1_xm8_takes_the_shared_bfbc2_aimer() {
        let shared = BFBC1_OWN_AIMER_WEAPONS[0].1;
        let own = weapon_with_own_aimer("7050F30D-0000-0000-0000-000000000000");
        let out = share_inline_aimer(&own, shared).unwrap().expect("changed");
        let d = EditDbx::parse(&out).unwrap();
        assert!(inline_halo_aimer_refs(&d).is_empty());
        let refs: Vec<&[u8]> = d
            .instances()
            .into_iter()
            .flat_map(|i| d.walk(i))
            .filter(|&n| d.attr(n, b"name") == Some(b"HaloAimer"))
            .filter_map(|n| d.attr(n, b"ref"))
            .collect();
        assert_eq!(refs, [shared.as_bytes()]);
        // idempotent, and a weapon already on the shared aimer is not touched
        assert_eq!(share_inline_aimer(&out, shared).unwrap(), None);
        assert_eq!(
            share_inline_aimer(&weapon_with_own_aimer(shared), shared).unwrap(),
            None
        );
        // a reference to another partition's instance with the same GUID is not inline
        let other = weapon_with_own_aimer("objects/x/7050F30D-0000-0000-0000-000000000000");
        assert_eq!(share_inline_aimer(&other, shared).unwrap(), None);

        // in a bundle: changed once, then --check's reader finds nothing left
        use x360_frostbite::fbrb::{Bundle, BundleEntry};
        let dir = std::env::temp_dir().join(format!("opfor-aimer-xm8-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("level-00.fbrb");
        let b = Bundle::new(vec![
            BundleEntry::new(
                "Objects/Weapons/Handheld/US_RIF_XM8/US_RIF_XM8.dbx",
                "<non-resource>",
                own.clone(),
            ),
            BundleEntry::new(
                "Objects/Weapons/Handheld/AI_RIF_XM8/AI_RIF_XM8.dbx",
                "<non-resource>",
                own,
            ),
        ]);
        fs::write(&p, b.to_bytes().unwrap()).unwrap();
        assert_eq!(bfbc1_weapons_with_own_aimer(&p).unwrap().len(), 1);
        assert_eq!(share_bfbc1_weapon_aimers(&p).unwrap().len(), 1);
        assert!(bfbc1_weapons_with_own_aimer(&p).unwrap().is_empty());
        assert!(share_bfbc1_weapon_aimers(&p).unwrap().is_empty());
        // the AI clone keeps its own aimer
        let (_, entries) = read_fbrb(&p).unwrap();
        let ai = entries.iter().find(|e| e.name.contains("AI_RIF")).unwrap();
        assert_eq!(inline_halo_aimer_refs(&EditDbx::parse(&ai.data).unwrap()).len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }
}
