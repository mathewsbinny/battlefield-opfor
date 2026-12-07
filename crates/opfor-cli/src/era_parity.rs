//! Pure-Rust Era UI, Minimap, Icon, APT & Dual KBM/Gamepad Input Parity Pipeline for `opfor-cli`.
//!
//! Zero Python or external repo dependencies — runs identically on any clean user PC via
//! `Setup.exe` -> `utility/opfor-cli.exe era-ui-input-parity --era <bfbc1|bf1943> --opfor <dir>`.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use opfor_apt::{bigf, mouse_hittest};

use crate::bfbc1::{FbrbEntry, flag_val, read_fbrb, write_fbrb};
use crate::era_kit_minimap::{
    patch_bf1943_kit_portraits, validate_bf1943_hud_parity, validate_bfbc1_3d_minimap_bundle,
};

const BF43_ICON_REMAP: &[(&str, &str)] = &[
    (
        "UIHudIcon_BombRaidEnemy",
        "UIHudIcon_ArtilleryStrikeMinimap",
    ),
    (
        "UIHudIcon_BombRaidFriendly",
        "UIHudIcon_ArtilleryStrikeNametag",
    ),
    ("UIHudIcon_BombRaidNeutral", "UIHudIcon_ArtilleryTarget"),
    ("UIHudIcon_BombRaidSquad", "UIHudIcon_RadioOrderHighlight"),
    ("UIHudIcon_BunkerEnemy", "UIHudIcon_UAVEnemy"),
    ("UIHudIcon_BunkerFriendly", "UIHudIcon_UAVFriendly"),
    ("UIHudIcon_BunkerNeutral", "UIHudIcon_UAVNeutral"),
    ("UIHudIcon_BunkerSquad", "UIHudIcon_UAVSquad"),
    ("UIHudIcon_StationaryNeutral", "UIHudIcon_Stationary"),
    ("UIHudIcon_StationaryFriendly", "UIHudIcon_StationaryWeapon"),
    ("UIHudIcon_StationaryEnemy", "UIHudIcon_StationaryUAV"),
    ("UIHudIcon_StationarySquad", "UIHudIcon_SecondaryObjective"),
    ("UIHudIcon_StrategicNeutral", "UIHudIcon_Strategic"),
    ("UIHudIcon_StrategicFriendly", "UIHudIcon_ObjectiveDefender"),
    ("UIHudIcon_StrategicEnemy", "UIHudIcon_ObjectiveAttacker"),
    ("UIHudIcon_StrategicSquad", "UIHudIcon_ObjectiveDefend"),
    (
        "UIHudIcon_ConquestFlagHotzone",
        "UIHudIcon_EnemyFlagUnderAttack",
    ),
    (
        "UIHudIcon_ConquestFlagHotzoneSmall",
        "UIHudIcon_FriendlyFlagUnderAttack",
    ),
    ("UIHudIcon_ConquestFlagEnemySmall", "UIHudIcon_EnemyFlag"),
    (
        "UIHudIcon_ConquestFlagFriendlySmall",
        "UIHudIcon_FriendlyFlag",
    ),
    (
        "UIHudIcon_ConquestFlagNeutralSmall",
        "UIHudIcon_NeutralFlag",
    ),
    (
        "UIHudIcon_ConquestFlagEnemyUncapSmall",
        "UIHudIcon_EnemyFlagLit",
    ),
    (
        "UIHudIcon_ConquestFlagFriendlyUncapSmall",
        "UIHudIcon_FriendlyFlagLit",
    ),
    ("UIHudIcon_OrderAttackSmall", "UIHudIcon_ObjectiveDestroy"),
    ("UIHudIcon_OrderDefendSmall", "UIHudIcon_ObjectiveGoto"),
];

/// Deterministic FNV-1a-derived UUIDv4-formatted GUID string (uppercase).
pub fn deterministic_guid(seed: &str) -> String {
    let mut h1: u64 = 0xcbf2_9ce4_8422_2325;
    let mut h2: u64 = 0x8422_2325_cbf2_9ce4;
    for &b in seed.as_bytes() {
        h1 ^= b as u64;
        h1 = h1.wrapping_mul(0x0000_0100_0000_01b3);
        h2 = h2.wrapping_mul(0x0000_0100_0000_01b3) ^ (b as u64);
    }
    let b1 = h1.to_be_bytes();
    let b2 = h2.to_be_bytes();
    format!(
        "{:02X}{:02X}{:02X}{:02X}-{:02X}{:02X}-4{:01X}{:02X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
        b1[0],
        b1[1],
        b1[2],
        b1[3],
        b1[4],
        b1[5],
        b1[6] & 0x0F,
        b1[7],
        (b2[0] & 0x3F) | 0x80,
        b2[1],
        b2[2],
        b2[3],
        b2[4],
        b2[5],
        b2[6],
        b2[7],
    )
}

fn dbx_to_xml(_xenolith: &Path, dbx_bytes: &[u8]) -> Result<String, String> {
    crate::dbxio::to_xml(dbx_bytes)
}

/// `xml` (the XML of `original`, edited) back to binary, typed by `original`.
fn xml_to_dbx(_xenolith: &Path, xml: &str, original: &[u8]) -> Result<Vec<u8>, String> {
    crate::dbxio::reimport(xml, original)
}

fn rename_xenon_to_win32_str(s: &str) -> String {
    let lower = s.to_ascii_lowercase();
    if let Some(pos) = lower.find("_textures_xenon") {
        let mut out = String::with_capacity(s.len());
        out.push_str(&s[..pos]);
        out.push_str("_textures_Win32");
        out.push_str(&s[pos + 15..]);
        out
    } else {
        s.to_string()
    }
}

fn patch_xenon_to_win32_bytes(data: &mut [u8]) {
    let needle = b"_textures_xenon";
    let repl = b"_textures_Win32";
    if data.len() < needle.len() {
        return;
    }
    let mut i = 0;
    while i + needle.len() <= data.len() {
        if data[i..i + needle.len()].eq_ignore_ascii_case(needle) {
            data[i..i + repl.len()].copy_from_slice(repl);
            i += repl.len();
        } else {
            i += 1;
        }
    }
}

pub(crate) fn upsert_fbrb(entries: &mut Vec<FbrbEntry>, name: String, ext: String, flags: u32, data: Vec<u8>) {
    let key = name.to_ascii_lowercase();
    if let Some(e) = entries
        .iter_mut()
        .find(|e| e.name.to_ascii_lowercase() == key)
    {
        e.data = data;
        if !ext.is_empty() {
            e.type_name = ext;
        }
        e.flags = flags;
    } else {
        entries.push(FbrbEntry::new(name, ext, data).with_flags(flags));
    }
}

// --- Pure-Rust EA BIGF / APT binary helpers (delegating BIGF I/O to `opfor_apt::bigf`) ---

fn read_u32_le(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

fn write_u32_le(b: &mut [u8], off: usize, v: u32) {
    b[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

fn read_cstr(b: &[u8], off: usize) -> String {
    if off >= b.len() {
        return String::new();
    }
    let nul = b[off..].iter().position(|&x| x == 0).unwrap_or(0);
    String::from_utf8_lossy(&b[off..off + nul]).into_owned()
}

/// Tint BFBC2 `Menu/platform_buttons.res` `ButtonsHolder` (char 67) `aText`/`bText`/`yText`
/// dynamic PC keycap boxes in-place, leaving Xbox 360 ('Xenon') & PS3 ('Ps3') sprites untouched.
pub fn tint_platform_buttons_res(res_bytes: &[u8], argb_tint: u32) -> Result<Vec<u8>, String> {
    let mut members = bigf::parse(res_bytes)?;
    let apt_idx = members
        .iter()
        .position(|e| e.name.to_ascii_lowercase().ends_with(".apt"))
        .ok_or("no .apt")?;
    let const_idx = members
        .iter()
        .position(|e| e.name.to_ascii_lowercase().ends_with(".const"))
        .ok_or("no .const")?;
    if members[const_idx].data.len() < 24 {
        return Ok(res_bytes.to_vec());
    }
    let mv_off = read_u32_le(&members[const_idx].data, 20) as usize;
    let a = &mut members[apt_idx].data;
    if mv_off.checked_add(28).is_none_or(|end| end > a.len()) {
        return Ok(res_bytes.to_vec());
    }
    let n_chars = read_u32_le(a, mv_off + 20) as usize;
    let ctab_off = read_u32_le(a, mv_off + 24) as usize;
    if n_chars
        .checked_mul(4)
        .and_then(|sz| ctab_off.checked_add(sz))
        .is_none_or(|end| end > a.len())
    {
        return Ok(res_bytes.to_vec());
    }
    if 67 >= n_chars {
        return Err("platform_buttons missing char 67 (ButtonsHolder)".into());
    }
    let ch67 = read_u32_le(a, ctab_off + 67 * 4) as usize;
    let frames_ptr = read_u32_le(a, ch67 + 12) as usize;
    let item_cnt = read_u32_le(a, frames_ptr) as usize;
    let items_ptr = read_u32_le(a, frames_ptr + 4) as usize;
    let mut tinted = 0usize;
    for k in 0..item_cnt {
        let it_off = read_u32_le(a, items_ptr + k * 4) as usize;
        if it_off + 64 <= a.len() && read_u32_le(a, it_off) == 3 {
            let name_ptr = read_u32_le(a, it_off + 52) as usize;
            let nm = read_cstr(a, name_ptr);
            if matches!(nm.as_str(), "aText" | "bText" | "yText") {
                let flags = read_u32_le(a, it_off + 4) | 0x08; // PlaceFlagHasColorTransform
                write_u32_le(a, it_off + 4, flags);
                write_u32_le(a, it_off + 40, argb_tint);
                tinted += 1;
            }
        }
    }
    if tinted != 3 {
        return Err(format!(
            "expected 3 PC keycap boxes in platform_buttons, tinted {tinted}"
        ));
    }
    Ok(bigf::write(&members))
}

/// Inject (or repair) the Frame-0 ActionScript 2 `Mouse.addListener` hover/click hit-test in a
/// console-ported EA APT `SwfMovie` `.res` (`opfor_apt::mouse_hittest`), then gate the result on the
/// suite's `aptcheck check` when one is configured ([`aptcheck_gate`]).
///
/// `Ok(None)`: the resource is not a movie the injection applies to. `Err`: the injection failed its
/// checks and nothing must be written.
pub fn inject_apt_mouse_hittest(res_bytes: &[u8], label: &str) -> Result<Option<Vec<u8>>, String> {
    match mouse_hittest::inject(res_bytes) {
        Ok((bytes, outcome)) => {
            if outcome != mouse_hittest::Outcome::Unchanged {
                aptcheck_gate(&bytes, label)?;
            }
            Ok(Some(bytes))
        }
        Err(mouse_hittest::InjectError::NotApplicable(_)) => Ok(None),
        Err(e @ mouse_hittest::InjectError::Invalid(_)) => Err(format!("{label}: {e}")),
    }
}

/// The suite's checker: `OPFOR_APTCHECK` names its `bfbc2.exe` (the `aptcheck check` tool).
fn aptcheck_exe() -> Option<PathBuf> {
    std::env::var_os("OPFOR_APTCHECK")
        .map(PathBuf::from)
        .filter(|p| p.is_file())
}

/// Run the suite's `bfbc2.exe aptcheck check` on a movie (written to a temporary `.res`) and refuse
/// it unless it reports 0 errors. Without `OPFOR_APTCHECK` the movie has passed
/// `opfor_apt::avm::check_stream` only (the injected stream's APT-CODE-1 - 7 rules).
pub fn aptcheck_gate(res_bytes: &[u8], label: &str) -> Result<(), String> {
    let Some(exe) = aptcheck_exe() else {
        return Ok(());
    };
    aptcheck_run(&exe, res_bytes, label)
}

pub(crate) fn aptcheck_run(exe: &Path, res_bytes: &[u8], label: &str) -> Result<(), String> {
    static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("opfor-aptcheck-{}-{n}.res", std::process::id()));
    fs::write(&tmp, res_bytes).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    let out = std::process::Command::new(exe)
        .arg("aptcheck")
        .arg("check")
        .arg(&tmp)
        .output();
    let _ = fs::remove_file(&tmp);
    let out = out.map_err(|e| format!("run {}: {e}", exe.display()))?;
    let text = String::from_utf8_lossy(&out.stdout);
    if out.status.success() && !text.contains("error:") {
        Ok(())
    } else {
        Err(format!(
            "{label}: aptcheck check reported errors:\n{text}{}",
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

/// `opfor-cli bfbc1-menu-fix --in <mainmenu-00.fbrb> --out <file> [--no-mouse] [--pristine <xbox mainmenu-00.fbrb>]`
///
/// - Guards every count-down loop of DICE's `dice.EventManager` (`opfor_apt::loop_guard`) in each
///   movie, so a NaN listener count exits instead of spinning (the BFBC1 menu hang).
/// - `--no-mouse`: takes the Frame-0 mouse hit-test out of every movie (`mouse_hittest::remove`).
/// - `--pristine`: checks each changed movie against DICE's Xbox 360 original (byte order swapped
///   by xenolith's converter): every guarded site holds DICE's `59 48 12 12 9D` there, and with
///   `--no-mouse` no injection is left; the `.apt` sizes and differing bytes are reported.
///
/// Every changed movie passes the aptcheck gate ([`aptcheck_gate`]).
pub fn cmd_bfbc1_menu_fix(args: &[String]) -> Result<(), String> {
    let usage = "usage: opfor-cli bfbc1-menu-fix --in <mainmenu-00.fbrb> --out <file> [--no-mouse] [--pristine <xbox mainmenu-00.fbrb>]";
    let src = flag_val(args, "--in").ok_or(usage)?;
    let dst = flag_val(args, "--out").ok_or(usage)?;
    if src == dst {
        return Err("bfbc1-menu-fix writes a new bundle: --out must differ from --in".into());
    }
    let no_mouse = args.iter().any(|a| a == "--no-mouse");
    let pristine: Option<Vec<FbrbEntry>> = match flag_val(args, "--pristine") {
        Some(p) => Some(read_fbrb(&p)?.1),
        None => None,
    };
    let (ver, mut entries) = read_fbrb(&src)?;
    let mut changed = 0usize;
    for e in &mut entries {
        if e.type_name != "SwfMovie" {
            continue;
        }
        let label = format!("{}:{}", src.display(), e.name);
        let mut data = e.data.clone();
        let mut removed = false;
        if no_mouse {
            match mouse_hittest::remove(&data) {
                Ok(Some(d)) => {
                    data = d;
                    removed = true;
                }
                Ok(None) | Err(mouse_hittest::InjectError::NotApplicable(_)) => {}
                Err(err) => return Err(format!("{label}: {err}")),
            }
        }
        let (guarded, sites) = opfor_apt::loop_guard::patch(&data)?;
        data = guarded;
        if data == e.data {
            continue;
        }
        if let Some(pr) = &pristine {
            check_against_pristine(pr, &e.name, &data, &sites, removed)?;
        }
        aptcheck_gate(&data, &label)?;
        println!(
            "[bfbc1-menu-fix] {}: {} loop(s) guarded at .apt {}{}",
            e.name,
            sites.len(),
            sites
                .iter()
                .map(|s| format!("{s:#X}"))
                .collect::<Vec<_>>()
                .join(", "),
            if removed {
                "; mouse hit-test removed"
            } else {
                ""
            }
        );
        e.data = data;
        changed += 1;
    }
    write_fbrb(&dst, ver, &entries, true)?;
    println!(
        "[bfbc1-menu-fix] {} -> {} ({changed} movies changed)",
        src.display(),
        dst.display()
    );
    Ok(())
}

fn apt_member(res: &[u8]) -> Result<Vec<u8>, String> {
    bigf::parse(res)?
        .into_iter()
        .find(|m| m.name.to_ascii_lowercase().ends_with(".apt"))
        .map(|m| m.data)
        .ok_or_else(|| "no .apt".to_string())
}

/// The changed movie against DICE's pristine Xbox 360 movie of the same name, byte order swapped.
fn check_against_pristine(
    pristine: &[FbrbEntry],
    name: &str,
    ours: &[u8],
    sites: &[usize],
    removed: bool,
) -> Result<(), String> {
    let Some(p) = pristine
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(name) && p.type_name == "SwfMovie")
    else {
        println!("[bfbc1-menu-fix] {name}: not in the pristine bundle, not compared");
        return Ok(());
    };
    let le = x360_frostbite::apt::convert_bigf_be_to_le(&p.data)
        .map_err(|e| format!("{name}: pristine conversion: {e}"))?;
    let pa = apt_member(&le)?;
    let oa = apt_member(ours)?;
    for &at in sites {
        if pa.get(at..at + 5) != Some([0x59u8, 0x48, 0x12, 0x12, 0x9D].as_slice()) {
            return Err(format!(
                "{name}: .apt {at:#X} is not DICE's count-down loop in the pristine movie"
            ));
        }
    }
    if removed && matches!(mouse_hittest::remove(ours), Ok(Some(_))) {
        return Err(format!(
            "{name}: a mouse hit-test injection is still in the movie"
        ));
    }
    let common = oa.len().min(pa.len());
    let differ = (0..common).filter(|&k| oa[k] != pa[k]).count();
    println!(
        "[bfbc1-menu-fix] {name}: against DICE's movie: {} guarded site(s) are DICE's loops; .apt {} vs {} bytes, {differ} differing bytes in the common part",
        sites.len(),
        oa.len(),
        pa.len()
    );
    Ok(())
}

/// `opfor-cli apt-mouse-fix <in.fbrb> <out.fbrb>`: rewrite every earlier Frame-0 mouse hit-test
/// injection of a bundle's movies (`__opforMouseInit` in their `.const`) with the checked one, and
/// write the bundle to `out` (never in place). Every rewritten movie passes the gate.
pub fn cmd_apt_mouse_fix(args: &[String]) -> Result<(), String> {
    let (Some(src), Some(dst)) = (args.first(), args.get(1)) else {
        return Err("usage: opfor-cli apt-mouse-fix <in.fbrb> <out.fbrb>".into());
    };
    let (src, dst) = (PathBuf::from(src), PathBuf::from(dst));
    if src == dst {
        return Err("apt-mouse-fix writes a new bundle: <out> must differ from <in>".into());
    }
    let (ver, mut entries) = read_fbrb(&src)?;
    let mut fixed = 0usize;
    for e in &mut entries {
        if !e.name.to_ascii_lowercase().ends_with(".res")
            || !e.data.windows(17).any(|w| w == b"__opforMouseInit\0")
        {
            continue;
        }
        let label = format!("{}:{}", src.display(), e.name);
        if let Some(bytes) = inject_apt_mouse_hittest(&e.data, &label)?
            && bytes != e.data
        {
            e.data = bytes;
            fixed += 1;
            println!("[apt-mouse-fix] rewrote {}", e.name);
        }
    }
    write_fbrb(&dst, ver, &entries, true)?;
    println!(
        "[apt-mouse-fix] {} -> {} ({fixed} movies rewritten)",
        src.display(),
        dst.display()
    );
    Ok(())
}

/// Rename an era bundle's Xbox atlases to the PC names (CA0 #10): the APT atlas lookup is platform-suffixed, so a
/// PC build looks `menu/<movie>_textures_Win32/...` up, while the ported bundles carry
/// `menu/<movie>_textures_xenon/...`. Every entry name is renamed, and the names inside the atlases' `.dbx`
/// partitions are patched in place (the two suffixes have the same length, so no offset moves). An entry whose
/// PC name is in the bundle already keeps the PC one. Returns (renamed, dropped duplicates).
pub fn rename_xenon_atlases(entries: &mut Vec<FbrbEntry>) -> (usize, usize) {
    let mut renamed = 0usize;
    let pc_names: std::collections::HashSet<String> = entries
        .iter()
        .filter(|e| !e.name.to_ascii_lowercase().contains("_textures_xenon"))
        .map(|e| e.name.to_ascii_lowercase())
        .collect();
    let before = entries.len();
    entries.retain(|e| {
        let n = rename_xenon_to_win32_str(&e.name);
        n == e.name || !pc_names.contains(&n.to_ascii_lowercase())
    });
    let dropped = before - entries.len();
    for e in entries.iter_mut() {
        let n = rename_xenon_to_win32_str(&e.name);
        if n != e.name {
            e.name = n;
            renamed += 1;
        }
        if e.name.to_ascii_lowercase().ends_with(".dbx") {
            patch_xenon_to_win32_bytes(&mut e.data);
        }
    }
    (renamed, dropped)
}

/// `opfor-cli rename-xenon-atlases <in.fbrb> <out.fbrb>`
pub fn cmd_rename_xenon_atlases(args: &[String]) -> Result<(), String> {
    let (Some(src), Some(dst)) = (args.first(), args.get(1)) else {
        return Err("usage: opfor-cli rename-xenon-atlases <in.fbrb> <out.fbrb>".into());
    };
    let (src, dst) = (PathBuf::from(src), PathBuf::from(dst));
    if src == dst {
        return Err("rename-xenon-atlases writes a new bundle: <out> must differ from <in>".into());
    }
    let (ver, mut entries) = read_fbrb(&src)?;
    let (renamed, dropped) = rename_xenon_atlases(&mut entries);
    if let Some(p) = dst.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    write_fbrb(&dst, ver, &entries, true)?;
    println!(
        "[rename-xenon-atlases] {} -> {} ({renamed} entries renamed to _textures_Win32, {dropped} Xbox duplicates of PC entries dropped)",
        src.display(),
        dst.display()
    );
    Ok(())
}

// --- XML/DBX Parity Transformations ---

/// The `ref` attribute's value on an XML line, if it has one.
fn ref_of(line: &str) -> Option<&str> {
    let s = line.find("ref=\"")? + 5;
    let e = line[s..].find('"')?;
    Some(&line[s..s + e])
}

/// HOST-13 / BC1-PORT-04 for BFBC1 levels ported before xenolith did it: every seat still on one of BFBC1's console
/// input partitions (the field `InputConceptDefinition`, or `InputActionMaps` where an older converter left the
/// `SoldierEntryComponentData` / `RemoteEntryComponentData` field unrenamed) is pointed at BFBC2's PC concept
/// partition with the mapping DICE's seats of that kind use. The table is xenolith's
/// ([`x360_frostbite::bfbc1::bfbc1_seat_input`]); a seat's existing `InputMapping` is repointed, a missing one written
/// right after the concept. Those console partitions carry console button names and no `ConceptIdentifier`, and the
/// game applies a user input map only to the partition object it was saved for (the user-map lookup 0x59F5E0, from
/// the seat input set-up 0x5AEA90 / 0x7E5CE0), so a seat left on one has neither the player's keyboard rows nor the
/// era's pad rows (a pad enters a BFBC1 Humvee but cannot drive it).
///
/// A level ported by a xenolith with BC1-PORT-04 has nothing left to change: the pass is then a no-op, and a second
/// pass over its own output changes nothing. Returns the XML and the number of seats repointed.
fn upgrade_input_xml(xml: &str) -> (String, usize) {
    let lines: Vec<&str> = xml.lines().collect();
    let mut out = String::with_capacity(xml.len() + 256);
    let mut up = 0usize;
    // per line index: the mapping that replaces that line's `InputMapping` ref
    let mut remap: std::collections::HashMap<usize, &'static str> =
        std::collections::HashMap::new();
    for (i, line) in lines.iter().enumerate() {
        if let Some(m) = remap.remove(&i) {
            let r = ref_of(line).unwrap_or_default();
            out.push_str(&line.replacen(&format!("ref=\"{r}\""), &format!("ref=\"{m}\""), 1));
            out.push('\n');
            continue;
        }
        let is_concept = line.contains("name=\"InputConceptDefinition\"")
            || line.contains("name=\"InputActionMaps\"");
        if is_concept
            && let Some((concept, mapping)) =
                ref_of(line).and_then(x360_frostbite::bfbc1::bfbc1_seat_input)
        {
            let indent = &line[..line.len() - line.trim_start().len()];
            out.push_str(&format!(
                "{indent}<field ref=\"{concept}\" name=\"InputConceptDefinition\" />\n"
            ));
            up += 1;
            // the seat's own mapping line, if it has one before its instance ends
            let own = lines[i + 1..]
                .iter()
                .take_while(|l| !l.trim_start().starts_with("</instance>"))
                .position(|l| l.contains("name=\"InputMapping\""));
            match own {
                Some(k) if ref_of(lines[i + 1 + k]) == Some(mapping) => {}
                Some(k) => {
                    remap.insert(i + 1 + k, mapping);
                }
                None => out.push_str(&format!(
                    "{indent}<field ref=\"{mapping}\" name=\"InputMapping\" />\n"
                )),
            }
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    (out, up)
}

/// DICE's `BFBC2UAVInputMapping` partition: in `mp_common` only, so DICE's SP level with a UAV (`sp_005`) carries its
/// own byte-identical copy (`sp_common` lacks it). xenolith points BFBC1's steered projectiles (laser-guided bomb,
/// cruise missile, artillery shell) at it (BC1-PORT-04), and a BFBC1 SP level stacks on `sp_common`.
const UAV_MAPPING_ENTRY: &str = "Input/InputMappings/BFBC2UAVInputMapping.dbx";

/// The UAV mapping a BFBC1 SP level needs as DICE's `sp_005` has it: `Some(entry data)` to add when a seat of the
/// level names it and the level lacks it (read from the BFBC2 install's `mp_common`), `None` when nothing is needed.
fn uav_mapping_for_sp_level(
    lv: &str,
    entries: &[FbrbEntry],
    bc2_dist: &Path,
) -> Result<Option<Vec<u8>>, String> {
    if !lv.to_ascii_lowercase().starts_with("sp_") {
        return Ok(None);
    }
    let needle = x360_frostbite::bfbc1::UAV_MAP.as_bytes();
    let wants = entries.iter().any(|e| {
        e.name.to_ascii_lowercase().ends_with(".dbx")
            && e.data.windows(needle.len()).any(|w| w == needle)
    });
    let has = entries
        .iter()
        .any(|e| e.name.eq_ignore_ascii_case(UAV_MAPPING_ENTRY) && !e.data.is_empty());
    if !wants || has {
        return Ok(None);
    }
    let src = bc2_dist
        .join("levels")
        .join("mp_common")
        .join("level-00.fbrb");
    let mut data = x360_frostbite::fbrb::read_path_uncached(&src, &[UAV_MAPPING_ENTRY])
        .map_err(|e| format!("{}: {UAV_MAPPING_ENTRY}: {e}", src.display()))?;
    Ok(data.pop())
}

fn expand_healthbars_xml(xml: &str, era_tag: &str) -> String {
    if !xml.contains(">UIHudIcon_Healthbar<") && !xml.contains(">UIHudIcon_HealthbarBackground<") {
        return xml.to_string();
    }
    let mut remove_guids = HashSet::new();
    let mut extra_instances = String::new();
    let mut extra_refs = Vec::new();
    let mut out = String::with_capacity(xml.len() + 4096);
    let mut cur_inst: Option<String> = None;

    for line in xml.lines() {
        if line.trim_start().starts_with("<instance ") {
            cur_inst = Some(format!("{line}\n"));
            if !line.trim_end().ends_with("</instance>") {
                continue;
            }
        } else if let Some(ref mut buf) = cur_inst {
            buf.push_str(line);
            buf.push('\n');
        }
        if cur_inst.is_some() {
            if line.trim_end().ends_with("</instance>") {
                let inst = cur_inst.take().unwrap();
                let target_base = if inst.contains(">UIHudIcon_Healthbar<") {
                    Some("UIHudIcon_Healthbar")
                } else if inst.contains(">UIHudIcon_HealthbarBackground<") {
                    Some("UIHudIcon_HealthbarBackground")
                } else {
                    None
                };
                if let Some(base) = target_base {
                    if let Some(gs) = inst.find("guid=\"") {
                        let r = &inst[gs + 6..];
                        if let Some(ge) = r.find('"') {
                            let orig_guid = r[..ge].to_string();
                            remove_guids.insert(orig_guid.to_ascii_lowercase());
                            for col in ["White", "Blue", "Green", "Red"] {
                                let ng = deterministic_guid(&format!("{era_tag}:{base}:{col}"));
                                let cloned = inst
                                    .replace(&orig_guid, &ng)
                                    .replace(&format!(">{base}<"), &format!(">{base}{col}<"));
                                extra_instances.push_str(&cloned);
                                extra_refs.push(ng);
                            }
                        }
                    }
                } else {
                    out.push_str(&inst);
                }
            }
            continue;
        }
        if line.trim() == "</partition>" {
            out.push_str(&extra_instances);
        }
        out.push_str(line);
        out.push('\n');
    }

    // Update <item ref="..." /> entries referencing removed generic Healthbar GUIDs
    let mut final_xml = String::with_capacity(out.len() + 512);
    let mut inserted_refs = false;
    for line in out.lines() {
        let lower = line.to_ascii_lowercase();
        if remove_guids
            .iter()
            .any(|g| lower.contains(&format!("ref=\"{g}\"")))
        {
            if !inserted_refs {
                let indent = &line[..line.len() - line.trim_start().len()];
                for ng in &extra_refs {
                    final_xml.push_str(&format!("{indent}<item ref=\"{ng}\" />\n"));
                }
                inserted_refs = true;
            }
            continue;
        }
        final_xml.push_str(line);
        final_xml.push('\n');
    }
    final_xml
}

fn remap_bf43_icons_xml(xml: &str) -> String {
    let mut s = xml.to_string();
    for &(from, to) in BF43_ICON_REMAP {
        s = s.replace(&format!(">{from}<"), &format!(">{to}<"));
    }
    s
}

fn make_minimap_texture_xml(lv: &str, part_g: &str, inst_g: &str) -> String {
    format!(
        "<?xml version=\"1.0\"?>\n\
         <partition guid=\"{part_g}\" primaryInstance=\"{inst_g}\" exportMode=\"All\">\n\
         \t<instance guid=\"{inst_g}\" type=\"Render.TextureAsset\" id=\"minimapTexture\">\n\
         \t\t<field name=\"Name\">Levels/{lv}/UI/minimapTexture</field>\n\
         \t\t<field name=\"MemoryReportGroup\">MemoryReportGroup_default</field>\n\
         \t\t<field name=\"OutputFormat\">TofDXT1</field>\n\
         \t\t<complex name=\"NormalMapGeneration\">\n\
         \t\t\t<field name=\"NormalMapConversionEnabled\">false</field>\n\
         \t\t\t<field name=\"MinZ\">0</field>\n\
         \t\t\t<field name=\"Scale\">1</field>\n\
         \t\t\t<field name=\"FilterKernel\">Nmf3x3</field>\n\
         \t\t\t<field name=\"HeightConversionMethod\">HcmAverageRGB</field>\n\
         \t\t\t<field name=\"AlphaResult\">ArtUnchanged</field>\n\
         \t\t\t<field name=\"Wrap\">false</field>\n\
         \t\t\t<field name=\"InvertX\">false</field>\n\
         \t\t\t<field name=\"InvertY\">true</field>\n\
         \t\t\t<field name=\"InvertZ\">false</field>\n\
         \t\t\t<field name=\"AddHeightMap\">false</field>\n\
         \t\t\t<field name=\"NormalMapSwapRGB\">false</field>\n\
         \t\t</complex>\n\
         \t\t<field name=\"Gamma\">TagDefault</field>\n\
         \t\t<field name=\"Usage\">TuDefault</field>\n\
         \t\t<field name=\"SkipMipmaps\">666</field>\n\
         \t\t<field name=\"SkipMipmapsPs3\">666</field>\n\
         \t\t<field name=\"SkipMipmapsXenon\">666</field>\n\
         \t\t<field name=\"ResourceName\" />\n\
         \t\t<field name=\"SharpenMipmapsAlpha\">false</field>\n\
         \t\t<field name=\"GenerateMipmaps\">false</field>\n\
         \t\t<field name=\"ResizeToPowerOf2\">true</field>\n\
         \t\t<field name=\"Ps3MemoryType\">PmtDefault</field>\n\
         \t</instance>\n\
         </partition>\n"
    )
}

#[allow(clippy::too_many_arguments)]
fn build_era_ingame(
    xenolith: &Path,
    base_fbrb: &Path,
    hud_fbrb: &Path,
    dst_fbrb: &Path,
    era_tag: &str,
    keycap_tint: u32,
    aliases: &[(&str, &str)],
    bfbc1_minimap: bool,
    remap_bf43: bool,
    dice_icons: Option<&std::collections::HashMap<String, (Vec<u32>, u32)>>,
) -> Result<(), String> {
    let (ver, mut entries) = read_fbrb(base_fbrb)?;
    let (_, hud_entries) = read_fbrb(hud_fbrb)?;

    // Preserve BFBC2 hud_root.dbx XML before overlaying era HUD
    let bc2_hud_xml = if bfbc1_minimap {
        entries
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case("menu/hud_root.dbx"))
            .map(|e| dbx_to_xml(xenolith, &e.data))
            .transpose()?
    } else {
        None
    };

    for mut he in hud_entries {
        let dst_name = rename_xenon_to_win32_str(&he.name);
        if dst_name.to_ascii_lowercase().ends_with(".dbx") {
            patch_xenon_to_win32_bytes(&mut he.data);
        }
        if matches!(
            dst_name.to_ascii_lowercase().as_str(),
            "menu/igm_sp.res"
                | "menu/igm_mp.res"
                | "menu/igm_mp_cq.res"
                | "menu/settings.res"
                | "menu/common_screens.res"
        ) && let Some(injected) =
            inject_apt_mouse_hittest(&he.data, &format!("{}:{dst_name}", hud_fbrb.display()))?
        {
            he.data = injected;
        }
        upsert_fbrb(&mut entries, dst_name, he.type_name, he.flags, he.data);
    }

    for &(src, dst) in aliases {
        for ext in [".res", ".dbx"] {
            let s_key = format!("{src}{ext}").to_ascii_lowercase();
            if let Some(found) = entries
                .iter()
                .find(|e| e.name.to_ascii_lowercase() == s_key)
                .cloned()
            {
                // a movie's members carry its name: the engine looks up `<name>.geo` in the archive (0xF90CE0)
                let data = if ext == ".res" {
                    renamed_movie_members(&found.data, dst)?.unwrap_or(found.data)
                } else {
                    found.data
                };
                upsert_fbrb(
                    &mut entries,
                    format!("{dst}{ext}"),
                    found.type_name,
                    found.flags,
                    data,
                );
            }
        }
        // BF43-FIX-08: and its image atlas, under the name the engine looks it up by
        alias_atlas(&mut entries, src, dst)?;
    }

    // Upgrade BFBC1 hud_root.dbx: circular minimap + ZoomConversion + merge BFBC2 UINametags
    if bfbc1_minimap
        && let (Some(bc2_xml), Some(hr)) = (
            bc2_hud_xml,
            entries
                .iter_mut()
                .find(|e| e.name.eq_ignore_ascii_case("menu/hud_root.dbx")),
        )
    {
        let mut xml = dbx_to_xml(xenolith, &hr.data)?;
        if let (Some(s1), Some(s2)) = (
            xml.find("<complex name=\"Minimap\">"),
            bc2_xml.find("<complex name=\"Minimap\">"),
        ) && let (Some(e1_rel), Some(e2_rel)) = (
            xml[s1..].find("\t\t</complex>"),
            bc2_xml[s2..].find("\t\t</complex>"),
        ) {
            let mut bc2_mm = bc2_xml[s2..s2 + e2_rel + 12].to_string();
            // Apply BFBC1 authentic Default position/size + Circular radar mask
            bc2_mm = bc2_mm
                .replacen(
                    "<complex name=\"Position\">111/609</complex>",
                    "<complex name=\"Position\">178/583</complex>",
                    1,
                )
                .replacen(
                    "<complex name=\"Size\">162/162</complex>",
                    "<complex name=\"Size\">174/174</complex>",
                    1,
                )
                .replacen(
                    "<field name=\"ShapeType\">UIMinimapShapeType_Square</field>",
                    "<field name=\"ShapeType\">UIMinimapShapeType_Circle</field>",
                    1,
                )
                .replacen(
                    "textures/ui/minimap/minimapoverlaysquare/d052db87-ead1-480a-8e70-4de2bcc138fb",
                    "textures/ui/minimap/minimapoverlay/62512178-e7c0-4530-a548-9688173eda6c",
                    1,
                );
            xml.replace_range(s1..s1 + e1_rel + 12, &bc2_mm);
        }
        hr.data = xml_to_dbx(xenolith, &xml, &hr.data)?;
    }

    // Healthbar 4-color cloning + BF1943 icon remapping
    if let Some(ic) = entries
        .iter_mut()
        .find(|e| e.name.eq_ignore_ascii_case("menu/minimap/icons_data.dbx"))
    {
        let mut xml = dbx_to_xml(xenolith, &ic.data)?;
        xml = expand_healthbars_xml(&xml, era_tag);
        if remap_bf43 {
            xml = remap_bf43_icons_xml(&xml);
        }
        ic.data = xml_to_dbx(xenolith, &xml, &ic.data)?;
        // BF1943's icon classes, which BFBC2Game.exe does not have, as DICE's PC ones (VR2's V3: a null group)
        if let Some(dice) = dice_icons {
            let mut d =
                x360_frostbite::dbx::parse(&ic.data).map_err(|e| format!("icons_data: {e}"))?;
            let r = crate::icons1943::translate(&mut d, dice)?;
            if crate::icons1943::leftover_bf43_classes(&d) != 0 {
                return Err(format!(
                    "{}: icons_data still holds BF1943 icon classes",
                    dst_fbrb.display()
                ));
            }
            println!(
                "[era-parity] icons_data: {} BF1943 groups and {} infos as DICE's UIAnimatedTextureGroup / Frame ({} with DICE's IconColor / RotationSpeed for the icon, {} fields with no PC field dropped)",
                r.groups, r.frames, r.from_dice, r.dropped
            );
            ic.data = x360_frostbite::dbx::write(&d).map_err(|e| format!("icons_data: {e}"))?;
        }
    }
    if remap_bf43
        && let Some(hr) = entries
            .iter_mut()
            .find(|e| e.name.eq_ignore_ascii_case("menu/hud_root.dbx"))
    {
        let xml = remap_bf43_icons_xml(&dbx_to_xml(xenolith, &hr.data)?);
        hr.data = xml_to_dbx(xenolith, &xml, &hr.data)?;
    }

    // Tint BFBC2 Menu/platform_buttons.res dynamic PC keycap boxes
    if let Some(pb) = entries
        .iter_mut()
        .find(|e| e.name.eq_ignore_ascii_case("menu/platform_buttons.res"))
    {
        pb.data = tint_platform_buttons_res(&pb.data, keycap_tint)?;
    }

    if let Some(parent) = dst_fbrb.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    write_fbrb(dst_fbrb, ver, &entries, true)?;
    println!(
        "[era-parity] Built {} ({} entries)",
        dst_fbrb.display(),
        entries.len()
    );
    Ok(())
}

/// Enforce authentic BFBC1 health behavior (`RegenerateHealth = 0.0f`) on `SoldierEntityData`
/// instances so Frostbite 1.5's BFBC2 auto-regeneration default does not override Auto-Injector.
fn disable_soldier_regen_xml(xml: &str) -> (String, usize) {
    if !xml.contains("GameSharedResources.SoldierEntityData") {
        return (xml.to_string(), 0);
    }
    let mut out = String::with_capacity(xml.len() + 64);
    let mut in_soldier = false;
    let mut saw_regen = false;
    let mut changes = 0usize;
    for line in xml.split_inclusive('\n') {
        if line.contains("<instance ") {
            in_soldier = line.contains("GameSharedResources.SoldierEntityData");
            saw_regen = false;
        } else if line.contains("</instance>") {
            in_soldier = false;
        }
        if in_soldier && line.contains("name=\"RegenerateHealth\"") {
            saw_regen = true;
            if !line.contains(">0</field>") {
                let indent: String = line
                    .chars()
                    .take_while(|c| *c == '\t' || *c == ' ')
                    .collect();
                out.push_str(&format!(
                    "{indent}<field name=\"RegenerateHealth\">0</field>\n"
                ));
                changes += 1;
                continue;
            }
        }
        out.push_str(line);
        if in_soldier
            && !saw_regen
            && line.contains("<field name=\"MaxHealth\">")
            && !xml.contains("name=\"RegenerateHealth\"")
        {
            let indent: String = line
                .chars()
                .take_while(|c| *c == '\t' || *c == ' ')
                .collect();
            out.push_str(&format!(
                "{indent}<field name=\"RegenerateHealth\">0</field>\n"
            ));
            saw_regen = true;
            changes += 1;
        }
    }
    (out, changes)
}

/// A level description's `MinimapTexture` reference pointed at `ref_s` (the level's own
/// `Levels/<lv>/UI/minimapTexture`); `None` when it is already, or the description has none.
pub(crate) fn point_description_minimap(xml: &str, ref_s: &str) -> Option<String> {
    if xml.to_ascii_lowercase().contains(ref_s) {
        return None;
    }
    let pos = xml.find("name=\"MinimapTexture\"")?;
    let rs = xml[..pos].rfind("ref=\"")?;
    let re_end = rs + 5 + xml[rs + 5..].find('"')?;
    let mut out = xml.to_string();
    out.replace_range(rs + 5..re_end, ref_s);
    Some(out)
}

/// The BFBC1 level descriptions in `cache/startup-00.fbrb` (the copies the menus read) get the same
/// `MinimapTexture` as their level-00's (CA0 #15: they still named BFBC2's donor `minimap_final`).
fn patch_bfbc1_startup_descriptions(
    xenolith: &Path,
    opfor: &Path,
    levels: &[String],
) -> Result<usize, String> {
    let startup = opfor.join("cache").join("startup-00.fbrb");
    if !startup.is_file() {
        return Ok(0);
    }
    let (ver, mut entries) = read_fbrb(&startup)?;
    let mut n = 0usize;
    for lv in levels {
        let inst_g =
            deterministic_guid(&format!("{}:minimapTexture:inst", lv.to_ascii_lowercase()));
        let ref_s = format!(
            "levels/{}/ui/minimaptexture/{}",
            lv.to_ascii_lowercase(),
            inst_g.to_ascii_lowercase()
        );
        let desc_key = format!("levels/{}_description.dbx", lv.to_ascii_lowercase());
        for e in entries
            .iter_mut()
            .filter(|e| e.name.eq_ignore_ascii_case(&desc_key))
        {
            let xml = dbx_to_xml(xenolith, &e.data)?;
            if let Some(patched) = point_description_minimap(&xml, &ref_s) {
                e.data = xml_to_dbx(xenolith, &patched, &e.data)?;
                n += 1;
            }
        }
    }
    if n > 0 {
        write_fbrb(&startup, ver, &entries, true)?;
        println!(
            "[era-parity] {}: {n} BFBC1 level descriptions point at their own minimapTexture",
            startup.display()
        );
    }
    Ok(n)
}

fn patch_bfbc1_levels(xenolith: &Path, opfor: &Path) -> Result<(), String> {
    let lv_root = opfor.join("modules").join("bfbc1").join("levels");
    let Ok(rd) = fs::read_dir(&lv_root) else {
        return Ok(());
    };
    let mut dirs: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    let mut patched_levels = Vec::new();
    for lvdir in dirs {
        let lv = lvdir
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if lv.eq_ignore_ascii_case("sp_common") || lv.eq_ignore_ascii_case("mp_common") {
            continue;
        }
        let l0 = lvdir.join("level-00.fbrb");
        let ig = lvdir.join("ingame-00.fbrb");
        if !l0.is_file() || !ig.is_file() {
            continue;
        }

        let part_g =
            deterministic_guid(&format!("{}:minimapTexture:part", lv.to_ascii_lowercase()));
        let inst_g =
            deterministic_guid(&format!("{}:minimapTexture:inst", lv.to_ascii_lowercase()));
        let ref_s = format!(
            "levels/{}/ui/minimaptexture/{}",
            lv.to_ascii_lowercase(),
            inst_g.to_ascii_lowercase()
        );

        // 1. ingame-00.fbrb: copy *_minimap.res -> Levels/<lv>/UI/minimapTexture.res
        let (ig_ver, mut ig_entries) = read_fbrb(&ig)?;
        let tex_key = format!("levels/{}/ui/minimaptexture.res", lv.to_ascii_lowercase());
        if !ig_entries
            .iter()
            .any(|e| e.name.eq_ignore_ascii_case(&tex_key))
            && let Some(src) = ig_entries
                .iter()
                .find(|e| e.name.to_ascii_lowercase().ends_with("_minimap.res"))
                .cloned()
        {
            upsert_fbrb(
                &mut ig_entries,
                format!("Levels/{lv}/UI/minimapTexture.res"),
                src.type_name,
                src.flags,
                src.data,
            );
            write_fbrb(&ig, ig_ver, &ig_entries, true)?;
        }

        // 2. level-00.fbrb: MinimapTexture DBX + LevelData/Description refs + dual KBM/Gamepad inputs
        let (l0_ver, mut l0_entries) = read_fbrb(&l0)?;
        let mut changed = false;
        let dbx_key = format!("levels/{}/ui/minimaptexture.dbx", lv.to_ascii_lowercase());
        if !l0_entries
            .iter()
            .any(|e| e.name.eq_ignore_ascii_case(&dbx_key))
        {
            // a new partition: its values typed by the level's own texture assets
            let types: Vec<&[u8]> = l0_entries
                .iter()
                .filter(|e| {
                    e.name.to_ascii_lowercase().ends_with(".dbx")
                        && e.data.windows(19).any(|w| w == b"Render.TextureAsset")
                })
                .take(8)
                .map(|e| e.data.as_slice())
                .collect();
            let mm_bin =
                crate::dbxio::import_new(&make_minimap_texture_xml(&lv, &part_g, &inst_g), &types)?;
            upsert_fbrb(
                &mut l0_entries,
                format!("Levels/{lv}/UI/minimapTexture.dbx"),
                "<non-resource>".into(),
                0,
                mm_bin,
            );
            changed = true;
        }

        let lv_key = format!("levels/{}.dbx", lv.to_ascii_lowercase());
        let desc_key = format!("levels/{}_description.dbx", lv.to_ascii_lowercase());
        let mut up_total = 0usize;
        let mut regen_total = 0usize;
        for e in &mut l0_entries {
            let nl = e.name.to_ascii_lowercase();
            if !nl.ends_with(".dbx") {
                continue;
            }
            let has_input = e.data.windows(15).any(|w| w == b"InputActionMaps")
                || e.data.windows(22).any(|w| w == b"InputConceptDefinition");
            let is_soldier = nl.starts_with("objects/soldiers/")
                && e.data.windows(17).any(|w| w == b"SoldierEntityData");
            if nl == desc_key || nl == lv_key || has_input || is_soldier {
                let mut xml = dbx_to_xml(xenolith, &e.data)?;
                let mut e_mod = false;
                if nl == desc_key {
                    if let Some(patched) = point_description_minimap(&xml, &ref_s) {
                        xml = patched;
                        e_mod = true;
                    }
                } else if nl == lv_key
                    && !xml.to_ascii_lowercase().contains(&ref_s)
                    && let Some(pos) = xml.find("<complex name=\"MinimapCameraOffset\">")
                {
                    let ins = format!("\t\t\t<field ref=\"{ref_s}\" name=\"MinimapTexture\" />\n");
                    xml.insert_str(pos, &ins);
                    e_mod = true;
                }
                if has_input {
                    let (uxml, u) = upgrade_input_xml(&xml);
                    if u > 0 {
                        xml = uxml;
                        up_total += u;
                        e_mod = true;
                    }
                }
                if is_soldier {
                    let (rxml, rc) = disable_soldier_regen_xml(&xml);
                    if rc > 0 {
                        xml = rxml;
                        regen_total += rc;
                        e_mod = true;
                    }
                }
                if e_mod {
                    e.data = xml_to_dbx(xenolith, &xml, &e.data)?;
                    changed = true;
                }
            }
        }
        // BC1-PORT-04: a steered projectile's seat names BFBC2's UAV mapping, which sp_common lacks
        let bc2_dist = opfor.join("engine").join("Dist").join("win32");
        if let Some(uav) = uav_mapping_for_sp_level(&lv, &l0_entries, &bc2_dist)? {
            upsert_fbrb(
                &mut l0_entries,
                UAV_MAPPING_ENTRY.into(),
                "<non-resource>".into(),
                x360_frostbite::fbrb::LIVE_FLAGS,
                uav,
            );
            println!(
                "[era-parity] {lv}: {UAV_MAPPING_ENTRY} added from mp_common (as DICE's sp_005)"
            );
            changed = true;
        }
        if let Ok(mm_meshes) = validate_bfbc1_3d_minimap_bundle(&l0_entries) {
            println!("[era-parity] {lv}: 3D minimap scene verified ({mm_meshes} mesh resources)");
        }
        if changed {
            write_fbrb(&l0, l0_ver, &l0_entries, true)?;
            println!(
                "[era-parity] Patched {lv} (minimap + {up_total} dual KBM/Gamepad inputs + {regen_total} no-regen soldiers)"
            );
        } else {
            println!("[era-parity] {lv} already up to date");
        }
        patched_levels.push(lv);
    }
    patch_bfbc1_startup_descriptions(xenolith, opfor, &patched_levels)?;
    Ok(())
}

/// Patch BFBC1 `mainmenu-00.fbrb` in-place (`XBM6`): strip any
/// legacy injected Frame-0 ActionScript mouse hit-test (replaced by `XBM7` host pad translation),
/// run the `XBM1` console-call rewrite + `DefineFunction2` repair pass, guard `dice.EventManager`
/// NaN countdown loops, and tint `platform_buttons.res` PC keycaps if present.
fn patch_bfbc1_mainmenu(mainmenu_fbrb: &Path) -> Result<(), String> {
    if !mainmenu_fbrb.is_file() {
        return Ok(());
    }
    let (ver, mut entries) = read_fbrb(mainmenu_fbrb)?;
    let before_len = entries.len();
    entries.retain(|e| {
        !matches!(
            e.type_name.as_str(),
            "XenonVertexShader" | "XenonPixelShader" | "ShaderDatabase"
        )
    });
    let stripped_xenon = before_len - entries.len();
    let (renamed_entries, patched_refs) = rename_xenon_atlases(&mut entries);
    let mut modified = stripped_xenon + renamed_entries + patched_refs;
    let route_table = crate::console_menus::table("bfbc1")?;
    for e in &mut entries {
        let nl = e.name.to_ascii_lowercase();
        if matches!(
            nl.as_str(),
            "menu/main_root.res" | "menu/main_nav.res" | "menu/settings.res"
        ) {
            let orig = e.data.clone();
            // XBM6 / XBM7: remove any legacy injected AS2 mouse hit-test (host translates KBM -> pad)
            if let Ok(Some(stripped)) = mouse_hittest::remove(&e.data) {
                e.data = stripped;
            }
            if e.data != orig {
                modified += 1;
            }
        } else if nl == "menu/platform_buttons.res" {
            let orig = e.data.clone();
            if let Ok(tinted) = tint_platform_buttons_res(&e.data, 0xFFE8_C868) {
                e.data = tinted;
                if e.data != orig {
                    modified += 1;
                }
            }
        }
        // XBM6 + SETUP-G3: run XBM1 console-menu rewrite + NaN countdown loop guard on every SwfMovie
        if e.type_name == "SwfMovie" {
            let label = format!("{}:{}", mainmenu_fbrb.display(), e.name);
            let mut data = e.data.clone();
            if let Ok(Some(stripped)) = mouse_hittest::remove(&data) {
                data = stripped;
            }
            if let Ok(rewritten) = crate::console_menus::run_movie(&e.name, &data, &route_table)
                && rewritten.findings.is_empty()
            {
                data = rewritten.res;
            }
            let (guarded, sites) = opfor_apt::loop_guard::patch(&data)?;
            if !sites.is_empty() {
                data = guarded;
            }
            if data != e.data {
                aptcheck_gate(&data, &label)?;
                e.data = data;
                modified += 1;
            }
        }
    }
    if modified > 0 {
        write_fbrb(mainmenu_fbrb, ver, &entries, true)?;
        println!(
            "[era-parity] Patched {} ({modified} XBM6 APT movies: XBM1 rewrite + NaN loop guard, no injected mouse code)",
            mainmenu_fbrb.display()
        );
    } else {
        println!(
            "[era-parity] {} already up to date",
            mainmenu_fbrb.display()
        );
    }
    Ok(())
}

/// An FbRB tombstone: an entry that deletes a lower bundle's entry of the same name (no payload).
const FBRB_DELETED: &str = "*deleted*";

/// Drop the `*deleted*` tombstones from a bundle that every era loads (`cache/startup-00.fbrb`, the
/// Package startup overlay): a tombstone there deletes the stock entry of that name in every era (CA0 #13: one hid
/// the stock MinimapOverlay everywhere). An era that needs an entry gone does it in its own routed bundles.
/// Returns the names dropped.
pub fn strip_tombstones(entries: &mut Vec<FbrbEntry>) -> Vec<String> {
    let dropped: Vec<String> = entries
        .iter()
        .filter(|e| e.type_name == FBRB_DELETED)
        .map(|e| e.name.clone())
        .collect();
    entries.retain(|e| e.type_name != FBRB_DELETED);
    dropped
}

/// `opfor-cli startup-strip-tombstones <in.fbrb> <out.fbrb>` (`sync-cache` runs it on `cache/startup-00.fbrb`).
pub fn cmd_strip_tombstones(args: &[String]) -> Result<(), String> {
    let (Some(src), Some(dst)) = (args.first(), args.get(1)) else {
        return Err("usage: opfor-cli startup-strip-tombstones <in.fbrb> <out.fbrb>".into());
    };
    let n = strip_tombstones_file(&PathBuf::from(src), &PathBuf::from(dst))?;
    println!("[startup] {src} -> {dst}: {n} tombstones dropped");
    Ok(())
}

/// [`strip_tombstones`] on a file (`src` may be `dst`; nothing is written when there is no tombstone).
pub fn strip_tombstones_file(src: &Path, dst: &Path) -> Result<usize, String> {
    let (ver, mut entries) = read_fbrb(src)?;
    let dropped = strip_tombstones(&mut entries);
    for d in &dropped {
        println!("[startup] dropped the tombstone of {d}");
    }
    if !dropped.is_empty() || src != dst {
        if let Some(p) = dst.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        write_fbrb(dst, ver, &entries, true)?;
    }
    Ok(dropped.len())
}

/// Remove duplicate names from a bundle's entries (names compare case-insensitively).
///
/// The ported BF1943 Xbox 360 main menu lists `Menu/images/mainNav/controllerPs3.res` and
/// `controllerXbox.res` twice: a `*deleted*` tombstone (0 bytes) and the `ITexture` with the
/// texture itself. The tombstone only deletes a lower bundle's copy, which the texture replaces
/// anyway, so the entry with content is kept. Two entries that both carry content are refused:
/// nothing says which one the game would use. Returns the names de-duplicated.
pub(crate) fn dedupe_fbrb_entries(entries: &mut Vec<FbrbEntry>) -> Result<Vec<String>, String> {
    let mut keep = vec![true; entries.len()];
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut deduped = Vec::new();
    for i in 0..entries.len() {
        let key = entries[i].name.to_ascii_lowercase();
        let Some(&j) = seen.get(&key) else {
            seen.insert(key, i);
            continue;
        };
        let (a_del, b_del) = (
            entries[j].type_name == FBRB_DELETED,
            entries[i].type_name == FBRB_DELETED,
        );
        match (a_del, b_del) {
            (true, false) => {
                keep[j] = false;
                seen.insert(key, i);
            }
            (false, true) | (true, true) => keep[i] = false,
            (false, false) => {
                if entries[i].data == entries[j].data
                    && entries[i].type_name == entries[j].type_name
                {
                    keep[i] = false;
                } else {
                    return Err(format!(
                        "{}: two different entries of this name; refusing to choose",
                        entries[i].name
                    ));
                }
            }
        }
        deduped.push(entries[i].name.clone());
    }
    let mut k = keep.into_iter();
    entries.retain(|_| k.next().unwrap_or(true));
    Ok(deduped)
}

/// The menu config the host points BF1943's engine-mode-1 picker at (`opfor_vfs::modes`).
const PACIFIC_MENU_CONFIG: &str = "Menu/pacific_menuConfig.dbx";

/// `opfor-cli bf1943-native-menu --in <mainmenu-bf1943-x360.fbrb> --out <file> [--config-from <fallback mainmenu-00.fbrb>]`:
/// the ported BF1943 Xbox 360 main menu for the router's native-menu route
/// (`opfor_vfs::router::BF1943_NATIVE_MENU_REL`):
/// - de-duplicated ([`dedupe_fbrb_entries`]);
/// - with `Menu/pacific_menuConfig.dbx`, the config the host names for BF1943, carried from the
///   fallback menu when the native bundle lacks it (audit CA0: it did, so the picker resolved
///   nothing). The config's references are to stock movies, persistence and awards partitions,
///   none to the fallback menu's own movies.
///
/// `--out` may equal `--in`.
pub fn cmd_bf1943_native_menu(args: &[String]) -> Result<(), String> {
    let usage = "usage: opfor-cli bf1943-native-menu --in <mainmenu-bf1943-x360.fbrb> --out <file> [--config-from <mainmenu-00.fbrb>]";
    let src = flag_val(args, "--in").ok_or(usage)?;
    let dst = flag_val(args, "--out").ok_or(usage)?;
    let config_from = flag_val(args, "--config-from");
    prepare_bf1943_native_menu(&src, &dst, config_from.as_deref()).map(|_| ())
}

/// Carry the entry `name` from `from` into `entries` when they lack it; returns whether it was added.
pub(crate) fn carry_entry(
    entries: &mut Vec<FbrbEntry>,
    from: &[FbrbEntry],
    name: &str,
) -> Result<bool, String> {
    if entries
        .iter()
        .any(|e| e.name.eq_ignore_ascii_case(name) && e.type_name != FBRB_DELETED)
    {
        return Ok(false);
    }
    let e = from
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case(name) && e.type_name != FBRB_DELETED)
        .ok_or_else(|| format!("{name} is not in the source bundle either"))?;
    entries.retain(|x| !x.name.eq_ignore_ascii_case(name));
    entries.push(e.clone());
    Ok(true)
}

/// Prepare the native menu from `src` into `dst`; returns whether anything changed.
pub(crate) fn prepare_bf1943_native_menu(
    src: &Path,
    dst: &Path,
    config_from: Option<&Path>,
) -> Result<bool, String> {
    let (ver, mut entries) = read_fbrb(src)?;
    let deduped = dedupe_fbrb_entries(&mut entries)?;
    for n in &deduped {
        println!("[bf1943-menu] {n}: kept the entry with content, dropped its *deleted* tombstone");
    }
    // SETUP-G3: fold `rename-xenon-atlases` into BF1943 native menu preparation
    let (renamed_atlases, patched_atlas_refs) = rename_xenon_atlases(&mut entries);
    let atlases_changed = renamed_atlases > 0 || patched_atlas_refs > 0;
    if atlases_changed {
        println!(
            "[bf1943-menu] renamed {renamed_atlases} Xenon atlas(es), patched {patched_atlas_refs} ref(s)"
        );
    }
    let mut carried = false;
    if let Some(from) = config_from {
        let (_, fe) = read_fbrb(from)?;
        carried = carry_entry(&mut entries, &fe, PACIFIC_MENU_CONFIG)?;
        if carried {
            println!(
                "[bf1943-menu] {PACIFIC_MENU_CONFIG}: carried from {}",
                from.display()
            );
        }
    } else if !entries
        .iter()
        .any(|e| e.name.eq_ignore_ascii_case(PACIFIC_MENU_CONFIG))
    {
        println!(
            "[bf1943-menu] warning: no {PACIFIC_MENU_CONFIG} (pass --config-from <mainmenu-00.fbrb>)"
        );
    }
    // battlefield-opfor's own patches of the native menu's movies (row texts, purchase row, sub-heading; FIX7a)
    // (a movie this build has not converted yet keeps its bytes: reported, then bf1943-menu-fix after the conversion)
    let patched = match crate::bf1943_menu::patch_entries(&mut entries, &src.display().to_string())
    {
        Ok(n) => n > 0,
        Err(e) => {
            println!(
                "[bf1943-menu] warning: menu patches not applied ({e}); run opfor-cli bf1943-menu-fix after the conversion"
            );
            false
        }
    };
    if deduped.is_empty() && !atlases_changed && !carried && !patched && src == dst {
        println!("[bf1943-menu] {} needs no change", src.display());
        return Ok(false);
    }
    write_fbrb(dst, ver, &entries, true)?;
    println!(
        "[bf1943-menu] Wrote {} ({} entries)",
        dst.display(),
        entries.len()
    );
    Ok(true)
}

/// A movie `.res` (BIGF) whose `.apt` / `.const` / `.geo` members are named for another movie, with them renamed to
/// `entry`'s movie name (`Menu/hud_root` -> `hud_root.*`); `None` when the names already fit or it is no movie
/// archive. Round FIX7a (VR3's C1, live session e4): the BF1943 HUD's `Menu/hud_root_cq` copied to `Menu/hud_root`
/// kept its `hud_root_cq.*` members, so the movie part lookup (0xF90CE0, `<name>.geo`) found nothing and the loader
/// read its header through null at 0xF90DD4. DICE's movies name their members after their own entry.
pub fn renamed_movie_members(res: &[u8], entry: &str) -> Result<Option<Vec<u8>>, String> {
    let Ok(mut members) = opfor_apt::bigf::parse(res) else {
        return Ok(None);
    };
    let base = entry.rsplit(['/', '\\']).next().unwrap_or(entry);
    let mut changed = false;
    for m in &mut members {
        let Some((stem, ext)) = m.name.rsplit_once('.') else {
            continue;
        };
        if matches!(ext.to_ascii_lowercase().as_str(), "apt" | "const" | "geo")
            && !stem.eq_ignore_ascii_case(base)
        {
            m.name = format!("{base}.{ext}");
            changed = true;
        }
    }
    Ok(changed.then(|| opfor_apt::bigf::write(&members)))
}

/// A movie's image atlas folder (`Menu/hud_root_cq` -> `Menu/hud_root_cq_textures_Win32`).
fn atlas_dir(movie: &str) -> String {
    format!("{movie}_textures_Win32")
}

/// An atlas partition (`atlasN.dbx`) with its `TextureAsset.Name` moved from `from` (an atlas folder) to `to`;
/// `None` for any other partition or one already named for `to`.
fn renamed_atlas_partition(dbx: &[u8], from: &str, to: &str) -> Result<Option<Vec<u8>>, String> {
    use x360_frostbite::dbx::edit::EditDbx;
    if !x360_frostbite::dbx::is_binary(dbx) {
        return Ok(None);
    }
    let mut d = EditDbx::parse(dbx).map_err(|e| format!("atlas partition: {e}"))?;
    let mut changed = false;
    for inst in d.of_type(b".TextureAsset") {
        let Some(f) = d.child(inst, b"Name") else {
            continue;
        };
        let Some(name) = d.text(f).map(|t| String::from_utf8_lossy(t).into_owned()) else {
            continue;
        };
        let (Some(head), Some(rest)) = (name.get(..from.len()), name.get(from.len()..)) else {
            continue;
        };
        if head.eq_ignore_ascii_case(from) {
            d.set_text(f, format!("{to}{rest}").as_bytes())
                .map_err(|e| format!("atlas partition: {e}"))?;
            changed = true;
        }
    }
    if !changed {
        return Ok(None);
    }
    d.write()
        .map(Some)
        .map_err(|e| format!("atlas partition: {e}"))
}

/// BF43-FIX-08: a movie aliased under another name takes its image atlas along. The engine looks a movie's atlas up
/// by the name it loaded the movie under (`<name>_textures_Win32/atlas*`, 0xF97590 / 0xF9FBA0, loader 0xFA2AE0), so
/// BF1943's `Menu/hud_root_cq` laid over `Menu/hud_root` drew its bitmaps (the ticket bars, the button, the vehicle
/// art in the enter prompt) as flat grey quads: `hud_root`'s atlas was missing (`mp_common`) or another movie's
/// (`ww2_common`, 6 images).
///
/// Writes `src`'s atlas entries under `dst`'s folder (each `atlasN.dbx` renamed inside: `TextureAsset.Name`; the
/// texture and `atlas_meta` as they are) in place of any atlas `dst` had, right after `src`'s own entries, so the
/// order is the same whatever was there before. Returns whether the entries changed; nothing when `src` has no
/// atlas.
///
/// # Errors
/// An atlas partition that does not parse or write.
pub fn alias_atlas(entries: &mut Vec<FbrbEntry>, src: &str, dst: &str) -> Result<bool, String> {
    let (from, to) = (atlas_dir(src), atlas_dir(dst));
    let (src_l, dst_l) = (
        format!("{}/", from.to_ascii_lowercase()),
        format!("{}/", to.to_ascii_lowercase()),
    );
    let mut wanted = Vec::new();
    for e in entries.iter() {
        let lower = e.name.to_ascii_lowercase();
        if !lower.starts_with(&src_l) {
            continue;
        }
        let rest = e.name.get(src_l.len()..).unwrap_or_default();
        let data = if lower.ends_with(".dbx") {
            renamed_atlas_partition(&e.data, &from, &to)?.unwrap_or_else(|| e.data.clone())
        } else {
            e.data.clone()
        };
        wanted.push(
            FbrbEntry::new(format!("{to}/{rest}"), e.type_name.clone(), data).with_flags(e.flags),
        );
    }
    if wanted.is_empty() {
        return Ok(false);
    }
    let before = entries.clone();
    entries.retain(|e| !e.name.to_ascii_lowercase().starts_with(&dst_l));
    let at = entries
        .iter()
        .rposition(|e| e.name.to_ascii_lowercase().starts_with(&src_l))
        .map_or(entries.len(), |k| k + 1);
    entries.splice(at..at, wanted);
    Ok(!same_entries(entries, &before))
}

/// Whether two entry lists write the same bundle: names, types, flags and data in order. `FbrbEntry`'s own `==`
/// also compares the sizes an entry was read with, which a made entry has not.
#[must_use]
pub fn same_entries(a: &[FbrbEntry], b: &[FbrbEntry]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.name == y.name && x.type_name == y.type_name && x.flags == y.flags && x.data == y.data
        })
}

/// The entries of `dst`'s atlas removed (a movie that has none: BFBC2's own `Menu/hud_root`); whether any were.
pub fn drop_atlas(entries: &mut Vec<FbrbEntry>, dst: &str) -> bool {
    let dst_l = format!("{}/", atlas_dir(dst).to_ascii_lowercase());
    let n = entries.len();
    entries.retain(|e| !e.name.to_ascii_lowercase().starts_with(&dst_l));
    entries.len() != n
}

/// Whether `dst` is an alias of `src` in a bundle: both `.dbx` partitions there and the same bytes.
#[must_use]
pub fn aliased(entries: &[FbrbEntry], src: &str, dst: &str) -> bool {
    let get = |m: &str| {
        let want = format!("{m}.dbx");
        entries
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case(&want))
            .map(|e| &e.data)
    };
    matches!((get(src), get(dst)), (Some(a), Some(b)) if a == b)
}

/// The HUD movie aliases of the BF1943 ingame bundles (BF1943's own movie, the name the engine loads).
pub const BF1943_HUD_ALIASES: [(&str, &str); 2] = [
    ("Menu/hud_root_cq", "Menu/hud_root"),
    ("Menu/igm_mp_cq", "Menu/igm_mp"),
];

/// `opfor-cli bf1943-hud-fix [--check] [--opfor <dir>]`: the BF1943 ingame bundles' aliased HUD movies
/// (`Menu/hud_root`, `Menu/igm_mp`, copies of the `_cq` movies) with their members renamed to their entry
/// ([`renamed_movie_members`]), for installs built before FIX7a. Idempotent.
pub fn cmd_bf1943_hud_fix(default_root: &Path, args: &[String]) -> Result<(), String> {
    let check = args.iter().any(|a| a == "--check");
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    for common in ["mp_common", "ww2_common"] {
        let path = opfor
            .join("modules")
            .join("bf1943")
            .join("levels")
            .join(common)
            .join("ingame-00.fbrb");
        if !path.is_file() {
            println!("[bf1943-hud-fix] {}: not installed", path.display());
            continue;
        }
        let (ver, mut entries) = read_fbrb(&path)?;
        let mut n = 0;
        // BF43-FIX-08: an aliased movie (its `.dbx` the same bytes as its source's) carries its source's atlas
        for (src, dst) in BF1943_HUD_ALIASES {
            if aliased(&entries, src, dst) && alias_atlas(&mut entries, src, dst)? {
                println!(
                    "[bf1943-hud-fix] {}: {dst} takes {src}'s atlas ({})",
                    path.display(),
                    atlas_dir(dst)
                );
                n += 1;
            }
        }
        for e in entries.iter_mut().filter(|e| e.type_name == "SwfMovie") {
            let entry = e.name.strip_suffix(".res").unwrap_or(&e.name).to_string();
            if let Some(res) = renamed_movie_members(&e.data, &entry)? {
                println!(
                    "[bf1943-hud-fix] {}:{}: members renamed to {}.*",
                    path.display(),
                    e.name,
                    entry.rsplit('/').next().unwrap_or(&entry)
                );
                e.data = res;
                n += 1;
            }
        }
        if n == 0 {
            println!(
                "[bf1943-hud-fix] {}: every movie's members fit its name",
                path.display()
            );
        } else if check {
            println!(
                "[bf1943-hud-fix] {}: {n} movie(s) - --check: not written",
                path.display()
            );
        } else {
            write_fbrb(&path, ver, &entries, true)?;
        }
    }
    Ok(())
}

/// Refuse a rebuilt ww2_common ingame that lost the WW2 HUD entries.
fn check_ww2_common_ingame(path: &Path) -> Result<(), String> {
    let (_, entries) = read_fbrb(path)?;
    let names: Vec<String> = entries
        .iter()
        .map(|e| e.name.to_ascii_lowercase())
        .collect();
    let missing = ww2_common_missing(&names);
    if missing.is_empty() {
        println!(
            "[era-parity] {}: the WW2 HUD config, tips and icon sets are present",
            path.display()
        );
        Ok(())
    } else {
        Err(format!(
            "{} lacks {missing:?} - not a WW2 ingame base",
            path.display()
        ))
    }
}

/// The required ww2_common entries a bundle's (lower-case) names lack: `nam_hudConfig`, the Pacific tips and
/// the nam icon sets (any entry under each prefix counts).
#[must_use]
pub fn ww2_common_missing(names: &[String]) -> Vec<&'static str> {
    let has = |p: &str| names.iter().any(|n| n.starts_with(p) || n.contains(p));
    let mut out = Vec::new();
    if !has("nam_hudconfig") {
        out.push("nam_hudConfig");
    }
    if !has("menu/gametips/pacific_gametips") {
        out.push("Menu/GameTips/pacific_GameTips");
    }
    if !has("menu/minimap/icons_nam") {
        out.push("menu/minimap/icons_nam*");
    }
    out
}

pub fn cmd_era_ui_input_parity(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let era = flag_val(args, "--era")
        .map(|p| p.to_string_lossy().to_ascii_lowercase())
        .ok_or("usage: opfor-cli era-ui-input-parity --era <bfbc1|bf1943> --opfor <dir> [--check-only] [--ww2-common-base <fbrb>] [--ww2-common-out <fbrb>]")?;
    let check_only = args.iter().any(|a| a == "--check-only");
    let xenolith = opfor.join("utility").join("xenolith.exe");
    if !xenolith.is_file() {
        return Err(format!("missing {}", xenolith.display()));
    }
    if check_only {
        println!(
            "[CHECK] pure-rust era-ui-input-parity era={era} opfor={} xenolith=OK",
            opfor.display()
        );
        return Ok(());
    }

    let bc2_dist = opfor.join("engine").join("Dist").join("win32");
    match era.as_str() {
        "bfbc1" => {
            let mod_dir = opfor.join("modules").join("bfbc1");
            let hud_sp = mod_dir
                .join("menu")
                .join("hud")
                .join("hud_singleplayer-00.fbrb");
            let hud_mp = mod_dir
                .join("menu")
                .join("hud")
                .join("hud_multiplayer-00.fbrb");
            if hud_sp.is_file() {
                build_era_ingame(
                    &xenolith,
                    &bc2_dist
                        .join("levels")
                        .join("sp_common")
                        .join("ingame-00.fbrb"),
                    &hud_sp,
                    &mod_dir
                        .join("levels")
                        .join("sp_common")
                        .join("ingame-00.fbrb"),
                    "bfbc1_sp_common",
                    0xFFE8_C868,
                    &[],
                    true,
                    false,
                    None,
                )?;
            }
            if hud_mp.is_file() {
                build_era_ingame(
                    &xenolith,
                    &bc2_dist
                        .join("levels")
                        .join("mp_common")
                        .join("ingame-00.fbrb"),
                    &hud_mp,
                    &mod_dir
                        .join("levels")
                        .join("mp_common")
                        .join("ingame-00.fbrb"),
                    "bfbc1_mp_common",
                    0xFFE8_C868,
                    &[],
                    true,
                    false,
                    None,
                )?;
            }
            patch_bfbc1_levels(&xenolith, &opfor)?;
            // BC1-UI-01: the loading movies join the main menu before its pass below; the era startup and the era
            // localization overlay are rebuilt from the cache copies the steps above repaired
            crate::bfbc1_ui::run(&opfor, false)?;
            patch_bfbc1_mainmenu(&mod_dir.join("menu").join("main").join("mainmenu-00.fbrb"))?;
        }
        "bf1943" => {
            let mod_dir = opfor.join("modules").join("bf1943");
            // `--ww2-common-out`: only ww2_common's ingame is built (to that file; nothing else is written)
            let ww2_only = flag_val(args, "--ww2-common-out").is_some();
            // The native (ported Xbox 360) main menu the router serves for BF1943: de-duplicated in place.
            let native_menu =
                mod_dir.join(opfor_vfs::router::BF1943_NATIVE_MENU_REL.replace('/', "\\"));
            if ww2_only {
            } else if native_menu.is_file() {
                let fallback = mod_dir.join("menu").join("main").join("mainmenu-00.fbrb");
                let from = fallback.is_file().then_some(fallback.as_path());
                prepare_bf1943_native_menu(&native_menu, &native_menu, from)?;
            } else {
                println!(
                    "[era-parity] no native BF1943 menu at {} (the router falls back to mainmenu-00.fbrb)",
                    native_menu.display()
                );
            }
            let hud_cq = mod_dir
                .join("menu")
                .join("hud")
                .join("hud_multiplayer_cq-00.fbrb");
            if hud_cq.is_file() {
                // mp_common's ingame is stock BFBC2's with the BF1943 HUD laid over it; ww2_common's is the WW2
                // conversion's own (its HUD config, icon sets, compass, tips and tdm atlas under engine mode 1's
                // nam_* names), with the HUD laid over that. Built from stock mp_common, ww2_common lost them
                // (CA0 #4), so it is rebuilt only from its own base: `--ww2-common-base` (the conversion's
                // ww2_common/ingame-00.fbrb), written to `--ww2-common-out` (default: the module's).
                let ww2_out = flag_val(args, "--ww2-common-out").unwrap_or_else(|| {
                    mod_dir
                        .join("levels")
                        .join("ww2_common")
                        .join("ingame-00.fbrb")
                });
                // SETUP-G3: if `--ww2-common-base` is not explicitly passed, auto-detect an existing
                // WW2 `ww2_common/ingame-00.fbrb` and preserve a `.ww2base` copy beside it so reruns
                // are idempotent and never rebuild from stock `mp_common`.
                let ww2_base = flag_val(args, "--ww2-common-base").or_else(|| {
                    let saved_base = ww2_out.with_extension("fbrb.ww2base");
                    if saved_base.is_file() && check_ww2_common_ingame(&saved_base).is_ok() {
                        Some(saved_base)
                    } else if ww2_out.is_file() && check_ww2_common_ingame(&ww2_out).is_ok() {
                        if fs::copy(&ww2_out, &saved_base).is_ok() {
                            Some(saved_base)
                        } else {
                            Some(ww2_out.clone())
                        }
                    } else {
                        None
                    }
                });
                let stock_mp = bc2_dist
                    .join("levels")
                    .join("mp_common")
                    .join("ingame-00.fbrb");
                // DICE's own icons_data: the IconColor / RotationSpeed of each icon BF1943's groups share
                let dice_icons = {
                    let (_, stock) = read_fbrb(&stock_mp)?;
                    let e = stock
                        .iter()
                        .find(|e| e.name.eq_ignore_ascii_case("menu/minimap/icons_data.dbx"))
                        .ok_or_else(|| {
                            format!("{}: no Menu/minimap/icons_data.dbx", stock_mp.display())
                        })?;
                    let d = x360_frostbite::dbx::parse(&e.data)
                        .map_err(|e| format!("stock icons_data: {e}"))?;
                    crate::icons1943::dice_icon_extras(&d)
                };
                let mut targets = Vec::new();
                if !ww2_only {
                    targets.push((
                        stock_mp,
                        mod_dir
                            .join("levels")
                            .join("mp_common")
                            .join("ingame-00.fbrb"),
                        "mp_common",
                    ));
                }
                match ww2_base {
                    Some(base) if base.is_file() => targets.push((base, ww2_out, "ww2_common")),
                    _ => println!(
                        "[era-parity] ww2_common/ingame-00 not rebuilt: no --ww2-common-base (stock mp_common would drop its WW2 entries)"
                    ),
                }
                for (base, out, common) in targets {
                    build_era_ingame(
                        &xenolith,
                        &base,
                        &hud_cq,
                        &out,
                        &format!("bf1943_{common}"),
                        0xFFF2_E6C8,
                        &[
                            ("Menu/hud_root_cq", "Menu/hud_root"),
                            ("Menu/igm_mp_cq", "Menu/igm_mp"),
                        ],
                        false,
                        true,
                        Some(&dice_icons),
                    )?;
                    if common == "ww2_common" {
                        // one icon set per session: mp_common's (crate::icons1943::ERA_COMMON_DUPLICATES; FIX7a)
                        let (ver, mut entries) = read_fbrb(&out)?;
                        let gone = crate::icons1943::drop_era_common_icon_set(&mut entries);
                        if !gone.is_empty() {
                            write_fbrb(&out, ver, &entries, true)?;
                            println!("[era-parity] {}: {gone:?} left to mp_common", out.display());
                        }
                        check_ww2_common_ingame(&out)?;
                    } else if common == "mp_common" {
                        let (_, entries) = read_fbrb(&out)?;
                        validate_bf1943_hud_parity(&entries).map_err(|errs| {
                            format!("CV10c HUD parity check failed on {}: {errs:?}", out.display())
                        })?;
                    }
                }
            }
            if !ww2_only {
                // one weapon icon set per session, BF1943's, in mp_common and the main menus (BF43-UI-02b)
                crate::icons1943::report_weaponicon_set(
                    crate::weaponicon1943::apply_one_weaponicon_set(&opfor, false)?,
                    false,
                    "[era-parity]",
                );
                patch_bf1943_kit_portraits(&mod_dir)?;
                // the deploy screen of the installed kit set: the overlay above lays BF1943's own over
                // `Menu/igm_mp`; the Pacific War's set takes BFBC2's 4-card screen back (BF43-SETUP-03)
                let kit_set = opfor_vfs::kitsets::installed_bf1943(&opfor);
                let d = crate::deploy1943::apply_deploy_screens(&opfor, kit_set, false)?;
                println!(
                    "[era-parity] deploy screen of kit set {kit_set}: {} ingame bundle(s) updated",
                    d.updated
                );
                // FIX-01: ww2_common leaves the DefaultHaloAimer to BFBC2 PC's mp_common
                crate::console_aimer::drop_module_aimers(&opfor, &["bf1943"])?;
            }
        }
        other => {
            return Err(format!(
                "unknown --era `{other}` (expected bfbc1 or bf1943)"
            ));
        }
    }
    println!("[era-parity] Pure-Rust era-ui-input-parity ({era}) complete!");
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// An atlas page partition: one `Render.TextureAsset` named `name`.
    pub(crate) fn atlas_dbx(name: &str) -> Vec<u8> {
        use x360_frostbite::dbx::{self, DbxFile, Element};
        let mut f = DbxFile::default();
        let n = Element::text(&mut f, "field", &[("name", "Name")], name);
        let fmt = Element::text(&mut f, "field", &[("name", "OutputFormat")], "TofARGB8888");
        let inst = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "DA9727F6-550A-5E3E-54BF-FA2F0AF5468F"),
                ("type", "Render.TextureAsset"),
            ],
            vec![n, fmt],
        );
        let p = Element::container(
            &mut f,
            "partition",
            &[("guid", "DA9727F6-550A-5E3E-54BF-FA2F0AF5468F")],
            vec![inst],
        );
        f.roots.push(p);
        dbx::write(&f).unwrap()
    }

    fn texture_name(dbx: &[u8]) -> String {
        let d = x360_frostbite::dbx::edit::EditDbx::parse(dbx).unwrap();
        let inst = d.of_type(b".TextureAsset")[0];
        String::from_utf8_lossy(d.text(d.child(inst, b"Name").unwrap()).unwrap()).into_owned()
    }

    /// BF43-FIX-08: the aliased HUD movie takes its atlas along, renamed inside, in place of a stale one, at a fixed
    /// place; again changes nothing, and a movie without an atlas leaves the bundle alone.
    #[test]
    fn an_aliased_movie_takes_its_atlas() {
        let e = |n: &str, t: &str, d: Vec<u8>| FbrbEntry::new(n, t, d);
        let mut b = vec![
            e("Menu/hud_root.res", "SwfMovie", vec![1]),
            e(
                "Menu/hud_root_textures_Win32/atlas_meta.dbx",
                "<non-resource>",
                b"stale 6-image meta".to_vec(),
            ),
            e(
                "Menu/hud_root_cq_textures_Win32/atlas0.dbx",
                "<non-resource>",
                atlas_dbx("Menu/hud_root_cq_textures_Win32/atlas0"),
            ),
            e(
                "Menu/hud_root_cq_textures_Win32/atlas0.res",
                "ITexture",
                vec![7; 8],
            ),
            e(
                "Menu/hud_root_cq_textures_Win32/atlas_meta.dbx",
                "<non-resource>",
                b"bf1943 meta".to_vec(),
            ),
            e("Menu/other.res", "SwfMovie", vec![2]),
        ];
        assert!(alias_atlas(&mut b, "Menu/hud_root_cq", "Menu/hud_root").unwrap());
        let names: Vec<&str> = b.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Menu/hud_root.res",
                "Menu/hud_root_cq_textures_Win32/atlas0.dbx",
                "Menu/hud_root_cq_textures_Win32/atlas0.res",
                "Menu/hud_root_cq_textures_Win32/atlas_meta.dbx",
                "Menu/hud_root_textures_Win32/atlas0.dbx",
                "Menu/hud_root_textures_Win32/atlas0.res",
                "Menu/hud_root_textures_Win32/atlas_meta.dbx",
                "Menu/other.res",
            ]
        );
        assert_eq!(
            texture_name(&b[4].data),
            "Menu/hud_root_textures_Win32/atlas0"
        );
        assert_eq!(
            texture_name(&b[1].data),
            "Menu/hud_root_cq_textures_Win32/atlas0"
        );
        assert_eq!(b[5].data, b[2].data);
        assert_eq!(b[5].type_name, "ITexture");
        assert_eq!(b[6].data, b"bf1943 meta");
        let again = b.clone();
        assert!(!alias_atlas(&mut b, "Menu/hud_root_cq", "Menu/hud_root").unwrap());
        assert_eq!(b, again);
        // a movie without an atlas: nothing
        assert!(!alias_atlas(&mut b, "Menu/other", "Menu/other2").unwrap());
        // dropping an atlas (BFBC2's own hud_root has none)
        assert!(drop_atlas(&mut b, "Menu/hud_root"));
        assert_eq!(b.len(), 5);
        assert!(!drop_atlas(&mut b, "Menu/hud_root"));
    }

    #[test]
    fn an_alias_is_a_byte_copy_of_its_source_partition() {
        let e = |n: &str, d: &[u8]| FbrbEntry::new(n, "<non-resource>", d.to_vec());
        let b = vec![
            e("Menu/hud_root.dbx", b"x"),
            e("menu/hud_root_cq.dbx", b"x"),
        ];
        assert!(aliased(&b, "Menu/hud_root_cq", "Menu/hud_root"));
        let c = vec![
            e("Menu/hud_root.dbx", b"stock"),
            e("menu/hud_root_cq.dbx", b"x"),
        ];
        assert!(!aliased(&c, "Menu/hud_root_cq", "Menu/hud_root"));
        assert!(!aliased(&c[..1], "Menu/hud_root_cq", "Menu/hud_root"));
    }

    /// FIX7a: an aliased movie's members take the entry's name; a fitting movie and a non-archive are left.
    #[test]
    fn aliased_movie_members_take_the_entry_name() {
        let m = |n: &str| opfor_apt::bigf::BigfEntry {
            name: n.to_string(),
            data: vec![1, 2, 3],
        };
        let res = opfor_apt::bigf::write(&[
            m("hud_root_cq.apt"),
            m("hud_root_cq.const"),
            m("hud_root_cq.geo"),
        ]);
        let out = renamed_movie_members(&res, "Menu/hud_root")
            .unwrap()
            .unwrap();
        let names: Vec<String> = opfor_apt::bigf::parse(&out)
            .unwrap()
            .into_iter()
            .map(|e| e.name)
            .collect();
        assert_eq!(names, ["hud_root.apt", "hud_root.const", "hud_root.geo"]);
        assert!(
            renamed_movie_members(&out, "Menu/hud_root")
                .unwrap()
                .is_none(),
            "idempotent"
        );
        assert!(
            renamed_movie_members(&out, "menu\\HUD_ROOT")
                .unwrap()
                .is_none(),
            "names match without case"
        );
        assert!(
            renamed_movie_members(b"not a bigf", "Menu/x")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn ww2_common_keeps_its_hud_entries() {
        let stock: Vec<String> = ["menu/hud_root.dbx", "menu/minimap/icons/compass_n.png"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            ww2_common_missing(&stock),
            [
                "nam_hudConfig",
                "Menu/GameTips/pacific_GameTips",
                "menu/minimap/icons_nam*"
            ]
        );
        let ww2: Vec<String> = [
            "menu/nam_hudconfig.dbx",
            "menu/gametips/pacific_gametips.dbx",
            "menu/minimap/icons_nam/mepda/me_pda_01.png",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        assert!(ww2_common_missing(&ww2).is_empty());
    }

    #[test]
    fn tombstones_stay_out_of_the_shared_startup() {
        let e = |n: &str, x: &str| FbrbEntry::new(n, x, Vec::new()).with_flags(0);
        let mut v = vec![
            e("UI/MinimapOverlay.dbx", FBRB_DELETED),
            e("levels/mp_001_description.dbx", "<non-resource>"),
        ];
        assert_eq!(strip_tombstones(&mut v), ["UI/MinimapOverlay.dbx"]);
        assert_eq!(v.len(), 1);
        assert!(strip_tombstones(&mut v).is_empty());
    }

    #[test]
    fn descriptions_point_at_the_levels_minimap() {
        let xml = "<instance>\n\t<field ref=\"levels/mp_005/ui/minimap_final/abc\" name=\"MinimapTexture\" />\n</instance>\n";
        let r = "levels/mp_harbour_day1/ui/minimaptexture/0123";
        let out = point_description_minimap(xml, r).expect("patched");
        assert!(out.contains(
            "ref=\"levels/mp_harbour_day1/ui/minimaptexture/0123\" name=\"MinimapTexture\""
        ));
        assert!(!out.contains("minimap_final"));
        assert_eq!(point_description_minimap(&out, r), None, "already pointed");
        assert_eq!(
            point_description_minimap("<instance />", r),
            None,
            "no MinimapTexture"
        );
    }

    #[test]
    fn xenon_atlases_get_the_pc_names() {
        let e = |n: &str, d: &[u8]| FbrbEntry::new(n, "x", d.to_vec()).with_flags(0);
        let mut v = vec![
            e(
                "menu/hud_root_textures_xenon/atlas0.dbx",
                b"..menu/hud_root_textures_xenon/atlas0..",
            ),
            e("menu/hud_root_textures_xenon/atlas0.res", b"pixels"),
            e("menu/igm_mp_textures_xenon/atlas_meta.dbx", b"x"),
            e("menu/igm_mp_textures_Win32/atlas_meta.dbx", b"pc"),
            e("menu/hud_root.res", b"movie"),
        ];
        let (renamed, dropped) = rename_xenon_atlases(&mut v);
        assert_eq!((renamed, dropped), (2, 1));
        let names: Vec<&str> = v.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "menu/hud_root_textures_Win32/atlas0.dbx",
                "menu/hud_root_textures_Win32/atlas0.res",
                "menu/igm_mp_textures_Win32/atlas_meta.dbx",
                "menu/hud_root.res"
            ]
        );
        assert_eq!(
            v[0].data,
            b"..menu/hud_root_textures_Win32/atlas0..".to_vec(),
            "patched in place, same length"
        );
        assert_eq!(v[1].data, b"pixels".to_vec(), "textures are not patched");
        assert_eq!(v[2].data, b"pc".to_vec(), "the PC entry kept");
    }
    use opfor_apt::bigf::BigfEntry;

    #[test]
    fn bigf_roundtrip_preserves_members() {
        let orig = vec![
            BigfEntry {
                name: "test.apt".to_string(),
                data: b"Apt Data:74\x1A\0\0\0\0".to_vec(),
            },
            BigfEntry {
                name: "test.const".to_string(),
                data: b"Apt constant file\x1A\0\0".to_vec(),
            },
        ];
        let packed = bigf::write(&orig);
        let unpacked = bigf::parse(&packed).unwrap();
        assert_eq!(unpacked, orig);
    }

    fn ent(name: &str, ext: &str, data: &[u8]) -> FbrbEntry {
        FbrbEntry::new(name, ext, data.to_vec()).with_flags(0)
    }

    #[test]
    fn carries_the_pacific_menu_config_once() {
        let fallback = vec![
            ent("Menu/pacific_menuConfig.dbx", "<non-resource>", b"cfg"),
            ent("Menu/main_root.res", "SwfMovie", b"reskin"),
        ];
        let mut native = vec![
            ent("Menu/main_root.res", "SwfMovie", b"pc"),
            ent("menu/pacific_menuconfig.dbx", FBRB_DELETED, b""),
        ];
        assert!(carry_entry(&mut native, &fallback, PACIFIC_MENU_CONFIG).unwrap());
        assert_eq!(native.len(), 2, "the tombstone of that name is replaced");
        assert_eq!(
            native[0].data, b"pc",
            "nothing else is taken from the fallback"
        );
        assert_eq!(native[1].data, b"cfg");
        assert!(
            !carry_entry(&mut native, &fallback, PACIFIC_MENU_CONFIG).unwrap(),
            "already there"
        );
        assert!(carry_entry(&mut native, &[], "Menu/other.dbx").is_err());
    }

    #[test]
    fn dedupes_tombstone_and_texture_keeping_content() {
        let mut v = vec![
            ent("Menu/images/mainNav/controllerPs3.res", FBRB_DELETED, b""),
            ent("Menu/images/mainNav/controllerXbox.res", FBRB_DELETED, b""),
            ent("Textures/UI/Minimap/MinimapOverlay.dbx", FBRB_DELETED, b""),
            ent("Menu/main_nav.res", "SwfMovie", b"nav"),
            ent("menu/images/mainnav/controllerps3.res", "ITexture", b"ps3"),
            ent(
                "Menu/images/mainNav/controllerXbox.res",
                "ITexture",
                b"xbox",
            ),
        ];
        let d = dedupe_fbrb_entries(&mut v).unwrap();
        assert_eq!(d.len(), 2);
        let names: Vec<(&str, &str)> = v
            .iter()
            .map(|e| (e.name.as_str(), e.type_name.as_str()))
            .collect();
        assert_eq!(
            names,
            [
                ("Textures/UI/Minimap/MinimapOverlay.dbx", FBRB_DELETED),
                ("Menu/main_nav.res", "SwfMovie"),
                ("menu/images/mainnav/controllerps3.res", "ITexture"),
                ("Menu/images/mainNav/controllerXbox.res", "ITexture"),
            ]
        );
        // a second pass changes nothing
        assert!(dedupe_fbrb_entries(&mut v).unwrap().is_empty());
        // two different payloads under one name are refused
        let mut bad = vec![
            ent("a.res", "ITexture", b"1"),
            ent("A.res", "ITexture", b"2"),
        ];
        assert!(dedupe_fbrb_entries(&mut bad).is_err());
    }

    #[test]
    fn mouse_hittest_injection_is_applied_and_refused_when_not_a_movie() {
        let movie = mouse_hittest::sample_movie();
        let out = inject_apt_mouse_hittest(&movie, "sample").unwrap().unwrap();
        assert_ne!(out, movie);
        // idempotent: a second pass gives the same bytes
        assert_eq!(
            inject_apt_mouse_hittest(&out, "sample").unwrap().unwrap(),
            out
        );
        assert_eq!(inject_apt_mouse_hittest(b"not a movie", "x").unwrap(), None);
    }

    /// With `OPFOR_APTCHECK` naming the suite's `bfbc2.exe`, the suite's `aptcheck check` must report
    /// 0 errors on an injected movie (skipped without it).
    #[test]
    fn suite_aptcheck_passes_injected_movie() {
        let Some(exe) = aptcheck_exe() else {
            eprintln!("OPFOR_APTCHECK not set: suite aptcheck test skipped");
            return;
        };
        let out = inject_apt_mouse_hittest(&mouse_hittest::sample_movie(), "sample")
            .unwrap()
            .unwrap();
        aptcheck_run(&exe, &out, "sample").unwrap();
    }

    /// BC1-PORT-04 / HOST-13 on a level ported before xenolith did it: Harbour-shaped seats (the Humvee driver on
    /// `carvehicleinput` with the old injected mapping, a firing passenger and a laser-guided bomb left on
    /// `InputActionMaps` with no mapping, an artillery seat with a wrong mapping) all take xenolith's table, the
    /// mapping right after the concept where it was missing; the old `EiaCycleSecondaryInventory` rename is gone; a
    /// second pass changes nothing.
    #[test]
    fn repoints_bfbc1_console_concepts_to_bfbc2_pc_partitions() {
        use x360_frostbite::bfbc1::{
            AIR_CONCEPTS, AIR_MAP, GUNNER_MAP, SOLDIER_CONCEPTS, SOLDIER_MAP, UAV_MAP,
            VEHICLE_CONCEPTS, VEHICLE_MAP,
        };
        let seat = |ty: &str, rows: &[(&str, &str)]| {
            let mut s = format!("\t<instance guid=\"G\" type=\"GameSharedResources.{ty}\">\n");
            for (r, n) in rows {
                s.push_str(&format!("\t\t<field ref=\"{r}\" name=\"{n}\" />\n"));
            }
            s.push_str(
                "\t\t<field name=\"Action\">EiaCycleSecondaryInventory</field>\n\t</instance>\n",
            );
            s
        };
        let xml = [
            seat(
                "PlayerEntryComponentData",
                &[
                    ("objects/vehicles/common/input/carvehicleinput/b17e0f3b-bd37-4248-ae7c-b45a7de55e88", "InputConceptDefinition"),
                    (VEHICLE_MAP, "InputMapping"),
                ],
            ),
            seat(
                "SoldierEntryComponentData",
                &[("objects/vehicles/common/input/soldiervehicleinput/41c7e49a-a882-4705-a35e-66a818c43749", "InputActionMaps")],
            ),
            seat(
                "RemoteEntryComponentData",
                &[("objects/weapons/common/input/laserguidedbombinput/d4eba4c2-1aca-4187-bc7d-f3cba9cc4ebf", "InputActionMaps")],
            ),
            seat(
                "PlayerEntryComponentData",
                &[
                    ("objects/vehicles/common/input/artilleryvehicleinput/0b9c4e1a-1111-2222-3333-444455556667", "InputConceptDefinition"),
                    (VEHICLE_MAP, "InputMapping"),
                ],
            ),
            seat(
                "PlayerEntryComponentData",
                &[
                    ("objects/vehicles/common/input/sp_helivehicleinput/0b9c4e1a-1111-2222-3333-444455556668", "InputConceptDefinition"),
                    (AIR_MAP, "InputMapping"),
                ],
            ),
            seat("PlayerEntryComponentData", &[(VEHICLE_CONCEPTS, "InputConceptDefinition"), (GUNNER_MAP, "InputMapping")]),
        ]
        .concat();
        let (out, up) = upgrade_input_xml(&xml);
        assert_eq!(up, 5);
        let pairs: Vec<Vec<(String, String)>> = out
            .split("</instance>")
            .filter(|b| b.contains("<instance"))
            .map(|b| {
                b.lines()
                    .filter_map(|l| {
                        let r = ref_of(l)?;
                        let n = l.split("name=\"").nth(1)?.split('"').next()?;
                        Some((n.to_owned(), r.to_owned()))
                    })
                    .collect()
            })
            .collect();
        let want = |c: &str, m: &str| {
            vec![
                ("InputConceptDefinition".to_owned(), c.to_owned()),
                ("InputMapping".to_owned(), m.to_owned()),
            ]
        };
        assert_eq!(
            pairs,
            [
                want(VEHICLE_CONCEPTS, VEHICLE_MAP),
                want(SOLDIER_CONCEPTS, SOLDIER_MAP),
                want(AIR_CONCEPTS, UAV_MAP),
                want(VEHICLE_CONCEPTS, GUNNER_MAP),
                want(AIR_CONCEPTS, AIR_MAP),
                want(VEHICLE_CONCEPTS, GUNNER_MAP),
            ]
        );
        assert!(!out.contains("InputActionMaps"));
        assert!(
            !out.contains("EiaToggleWeapon"),
            "the dormant rename is gone (G15)"
        );
        assert_eq!(out.matches("EiaCycleSecondaryInventory").count(), 6);
        let (again, up2) = upgrade_input_xml(&out);
        assert_eq!(up2, 0);
        assert_eq!(again, out);
    }

    /// BC1-PORT-04: the seat XML the pass writes goes back to binary typed by the original partition (a
    /// `SoldierEntryComponentData` still on `InputActionMaps`, no mapping), and reads back as written.
    #[test]
    fn a_repointed_seat_reimports_to_binary() {
        use x360_frostbite::dbx::{self, DbxFile, Element};
        let mut f = DbxFile::default();
        let concept = Element::text(
            &mut f,
            "field",
            &[
                (
                    "ref",
                    "objects/vehicles/common/input/soldiervehicleinput/41c7e49a-a882-4705-a35e-66a818c43749",
                ),
                ("name", "InputActionMaps"),
            ],
            "",
        );
        let class = Element::text(&mut f, "field", &[("name", "EntryClass")], "ecSecondary");
        let inst = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "11111111-0000-4000-8000-000000000001"),
                ("type", "GameSharedResources.SoldierEntryComponentData"),
            ],
            vec![concept, class],
        );
        let p = Element::container(
            &mut f,
            "partition",
            &[("guid", "11111111-0000-4000-8000-000000000000")],
            vec![inst],
        );
        f.roots.push(p);
        let original = dbx::write(&f).unwrap();
        let (xml, up) = upgrade_input_xml(&crate::dbxio::to_xml(&original).unwrap());
        assert_eq!(up, 1);
        let bin = crate::dbxio::reimport(&xml, &original).unwrap();
        let back = crate::dbxio::to_xml(&bin).unwrap();
        assert!(
            back.contains(&format!(
                "ref=\"{}\" name=\"InputConceptDefinition\"",
                x360_frostbite::bfbc1::SOLDIER_CONCEPTS
            )),
            "{back}"
        );
        assert!(
            back.contains(&format!(
                "ref=\"{}\" name=\"InputMapping\"",
                x360_frostbite::bfbc1::SOLDIER_MAP
            )),
            "{back}"
        );
        assert_eq!(upgrade_input_xml(&back).1, 0);
    }

    /// BC1-PORT-04: a BFBC1 SP level whose seat names the UAV mapping and lacks the partition needs it; an MP level
    /// (on mp_common), a level without such a seat and a level that has it already do not, and none of those reads
    /// the BFBC2 install.
    #[test]
    fn only_an_sp_level_with_a_steered_projectile_needs_the_uav_mapping() {
        let seat = FbrbEntry::new(
            "Objects/Weapons/Projectiles/cruisemissile/cruisemissile.dbx",
            "<non-resource>",
            format!("..{}..", x360_frostbite::bfbc1::UAV_MAP).into_bytes(),
        );
        let other = FbrbEntry::new(
            "Levels/sp_01/sp_01.dbx",
            "<non-resource>",
            b"no seat".to_vec(),
        );
        let have = FbrbEntry::new(UAV_MAPPING_ENTRY, "<non-resource>", vec![1]);
        let nowhere = Path::new("Z:/no/such/bfbc2");
        assert!(
            uav_mapping_for_sp_level("mp_harbour_day1", std::slice::from_ref(&seat), nowhere)
                .unwrap()
                .is_none()
        );
        assert!(
            uav_mapping_for_sp_level("sp_01_greenacres", std::slice::from_ref(&other), nowhere)
                .unwrap()
                .is_none()
        );
        assert!(
            uav_mapping_for_sp_level("sp_06_hot_zone", &[seat.clone(), have], nowhere)
                .unwrap()
                .is_none()
        );
        assert!(
            uav_mapping_for_sp_level("sp_06_hot_zone", &[seat, other], nowhere).is_err(),
            "it would read mp_common"
        );
    }

    #[test]
    fn expands_healthbars_and_remaps_bf43_icons() {
        let xml = "<partition>\n<instance guid=\"AAA\" type=\"UI.Icon\"><field name=\"Icon\">UIHudIcon_Healthbar</field></instance>\n<instance guid=\"BBB\" type=\"UI.Icon\"><field name=\"Icon\">UIHudIcon_BunkerEnemy</field></instance>\n</partition>\n";
        let e = expand_healthbars_xml(xml, "bf1943_mp_common");
        let r = remap_bf43_icons_xml(&e);
        assert!(r.contains("UIHudIcon_HealthbarWhite"));
        assert!(r.contains("UIHudIcon_HealthbarBlue"));
        assert!(r.contains("UIHudIcon_HealthbarGreen"));
        assert!(r.contains("UIHudIcon_HealthbarRed"));
        assert!(r.contains("UIHudIcon_UAVEnemy"));
        assert!(!r.contains(">UIHudIcon_Healthbar<"));
    }

    #[test]
    fn disables_bfbc1_soldier_auto_regen() {
        let xml = "<partition>\n\t<instance guid=\"AAA\" type=\"GameSharedResources.SoldierEntityData\" id=\"Specialist\">\n\t\t<field name=\"MaxHealth\">1120403456</field>\n\t</instance>\n</partition>\n";
        let (out, c1) = disable_soldier_regen_xml(xml);
        assert_eq!(c1, 1);
        assert!(out.contains("<field name=\"RegenerateHealth\">0</field>"));
        // Idempotent on second run
        let (_, c2) = disable_soldier_regen_xml(&out);
        assert_eq!(c2, 0);
    }

}
