//! Pure-Rust Era UI, Minimap, Icon, APT & Dual KBM/Gamepad Input Parity Pipeline for `opfor-cli`.
//!
//! Zero Python or external repo dependencies — runs identically on any clean user PC via
//! `Setup.exe` -> `utility/opfor-cli.exe era-ui-input-parity --era <bfbc1|bf1943> --opfor <dir>`.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use opfor_apt::{bigf, mouse_hittest};

use crate::bfbc1::{FbrbEntry, flag_val, read_fbrb, write_fbrb};

const SOLDIER_CONCEPT: &str =
    "input/bfbc2soldierinputconcepts/5780a065-4637-4fe3-9466-f8e589382cb9";
const SOLDIER_MAPPING: &str =
    "input/inputmappings/bfbc2soldierinputmapping/ea5c6c02-95a6-44d3-9c9c-3338661d2075";
const VEHICLE_CONCEPT: &str =
    "input/bfbc2vehicleinputconcepts/9c6433f0-a3ac-4c41-b29c-90f890ae5e05";
const VEHICLE_MAPPING: &str =
    "input/inputmappings/bfbc2vehicleinputmapping/b37cb2d9-4357-48b6-a31f-9eeff349ea62";
const AIR_CONCEPT: &str = "input/bfbc2airinputconcepts/b1785db2-a92e-4586-a3ba-990960197678";
const AIR_MAPPING: &str =
    "input/inputmappings/bfbc2airinputmapping/a67cdf7a-94e4-435d-b072-85a622ddb7ed";
const GUNNER_MAPPING: &str =
    "input/inputmappings/bfbc2gunnerinputmapping/330b0df6-c990-44a2-8a91-61ee6aff294c";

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

fn upsert_fbrb(entries: &mut Vec<FbrbEntry>, name: String, ext: String, flags: u32, data: Vec<u8>) {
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

/// Fix any big-endian `StaticText` (ctype==10) record/glyph arrays left by `xenolith`.
pub fn fix_apt_stext_endian(res_bytes: &[u8]) -> Result<Vec<u8>, String> {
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
    let mut fixed = 0usize;
    for idx in 0..n_chars {
        let cp = read_u32_le(a, ctab_off + idx * 4) as usize;
        if cp == 0 || cp + 56 > a.len() || read_u32_le(a, cp) != 10 {
            continue;
        }
        let rec_cnt = read_u32_le(a, cp + 48) as usize;
        let rec_ptr = read_u32_le(a, cp + 52) as usize;
        if rec_cnt == 0 || rec_ptr == 0 || rec_ptr + rec_cnt * 56 > a.len() {
            continue;
        }
        for r in 0..rec_cnt {
            let ro = rec_ptr + r * 56;
            let g_ptr = read_u32_le(a, ro + 52);
            let g_ptr_sw = g_ptr.swap_bytes() as usize;
            if (g_ptr as usize) >= a.len() && g_ptr_sw > 0 && g_ptr_sw < a.len() {
                for w in 0..14 {
                    let v = u32::from_be_bytes([
                        a[ro + w * 4],
                        a[ro + w * 4 + 1],
                        a[ro + w * 4 + 2],
                        a[ro + w * 4 + 3],
                    ]);
                    write_u32_le(a, ro + w * 4, v);
                }
                let g_cnt_new = read_u32_le(a, ro + 48) as usize;
                let g_ptr_new = read_u32_le(a, ro + 52) as usize;
                if g_ptr_new + g_cnt_new * 4 <= a.len() {
                    for gw in 0..g_cnt_new {
                        let o = g_ptr_new + gw * 4;
                        let gv = u32::from_be_bytes([a[o], a[o + 1], a[o + 2], a[o + 3]]);
                        write_u32_le(a, o, gv);
                    }
                }
                fixed += 1;
            }
        }
    }
    if fixed == 0 {
        return Ok(res_bytes.to_vec());
    }
    Ok(bigf::write(&members))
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

fn map_bc1_input_ref(ref_lower: &str) -> (&'static str, &'static str) {
    if ref_lower.contains("helivehicleinput") || ref_lower.contains("air") {
        (AIR_CONCEPT, AIR_MAPPING)
    } else if ref_lower.contains("gunnervehicleinput")
        || ref_lower.contains("artilleryvehicleinput")
        || ref_lower.contains("laserguidedbombinput")
    {
        (VEHICLE_CONCEPT, GUNNER_MAPPING)
    } else if ref_lower.contains("carvehicleinput")
        || ref_lower.contains("tankvehicleinput")
        || ref_lower.contains("boat")
    {
        (VEHICLE_CONCEPT, VEHICLE_MAPPING)
    } else {
        (SOLDIER_CONCEPT, SOLDIER_MAPPING)
    }
}

fn upgrade_input_xml(xml: &str) -> (String, usize, usize) {
    let mut out = String::with_capacity(xml.len() + 256);
    let mut up = 0usize;
    let mut eia = 0usize;
    for line in xml.lines() {
        if line.contains("name=\"InputActionMaps\"") && line.contains("ref=\"") {
            let indent_len = line.len() - line.trim_start().len();
            let indent = &line[..indent_len];
            if let Some(s) = line.find("ref=\"") {
                let rest = &line[s + 5..];
                if let Some(e) = rest.find('"') {
                    let ref_val = &rest[..e];
                    if !ref_val.is_empty() && !ref_val.eq_ignore_ascii_case("null") {
                        let (cref, mref) = map_bc1_input_ref(&ref_val.to_ascii_lowercase());
                        out.push_str(&format!(
                            "{indent}<field ref=\"{cref}\" name=\"InputConceptDefinition\" />\n\
                             {indent}<field ref=\"{mref}\" name=\"InputMapping\" />\n"
                        ));
                        up += 1;
                        continue;
                    }
                }
            }
        }
        if line.contains("EiaCycleSecondaryInventory") {
            out.push_str(&line.replace("EiaCycleSecondaryInventory", "EiaToggleWeapon"));
            out.push('\n');
            eia += 1;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    (out, up, eia)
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
        ) {
            if let Ok(fixed) = fix_apt_stext_endian(&he.data) {
                he.data = fixed;
            }
            if let Some(injected) =
                inject_apt_mouse_hittest(&he.data, &format!("{}:{dst_name}", hud_fbrb.display()))?
            {
                he.data = injected;
            }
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

/// Clears a level description's `MinimapTexture` reference (`description +0x158 = 0`, `MMAP1`/`MMAP2`)
/// so BFBC1 uses its converted 3D minimap scene (`minimap_final`/`minimap_raw` + `minimap_Mesh*`)
/// instead of a 2D flat texture overlay.
#[allow(dead_code)]
#[must_use]
pub fn clear_description_minimap_texture(xml: &str) -> Option<String> {
    let pos = xml.find("name=\"MinimapTexture\"")?;
    let line_start = xml[..pos].rfind('\n').map_or(0, |i| i + 1);
    let line_end = xml[pos..].find('\n').map_or(xml.len(), |i| pos + i + 1);
    let line = &xml[line_start..line_end];
    if !line.contains("ref=\"") {
        return None;
    }
    let mut out = String::with_capacity(xml.len());
    out.push_str(&xml[..line_start]);
    out.push_str("\t\t\t<field name=\"MinimapTexture\" />\n");
    out.push_str(&xml[line_end..]);
    Some(out)
}

/// Offline validator (`MMAP1`/`MMAP2`) verifying that a BFBC1 level bundle carries its converted
/// 3D minimap scene assets (`minimap_Mesh*`, `minimap_final.dbx` or `minimap_raw.dbx`, and shaders).
pub fn validate_bfbc1_3d_minimap_bundle(entries: &[FbrbEntry]) -> Result<usize, Vec<String>> {
    let mut errors = Vec::new();
    let mut mesh_count = 0usize;
    let mut has_scene = false;
    let mut has_shaders = false;
    for e in entries {
        let nl = e.name.to_ascii_lowercase().replace('\\', "/");
        if nl.contains("minimap") {
            if matches!(
                e.type_name.as_str(),
                "RigidMeshSet" | "CompositeMeshSet" | "MeshData"
            ) {
                mesh_count += 1;
            }
            if nl.ends_with("minimap_final.dbx") || nl.ends_with("minimap_raw.dbx") {
                has_scene = true;
            }
            if nl.ends_with("minimap_final/shaders.dbx") || nl.ends_with("minimap_raw/shaders.dbx")
            {
                has_shaders = true;
            }
        }
    }
    if mesh_count == 0 {
        errors.push("missing 3D minimap mesh resources".into());
    }
    if !has_scene {
        errors.push("missing minimap_final.dbx / minimap_raw.dbx scene partition".into());
    }
    if !has_shaders {
        errors.push("missing minimap_final/shaders.dbx / minimap_raw/shaders.dbx".into());
    }
    if errors.is_empty() {
        Ok(mesh_count)
    } else {
        Err(errors)
    }
}

/// A level description's `MinimapTexture` reference pointed at `ref_s` (the level's own
/// `Levels/<lv>/UI/minimapTexture`); `None` when it is already, or the description has none.
fn point_description_minimap(xml: &str, ref_s: &str) -> Option<String> {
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
                || e.data
                    .windows(26)
                    .any(|w| w == b"EiaCycleSecondaryInventory");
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
                    let (uxml, u, eia) = upgrade_input_xml(&xml);
                    if u > 0 || eia > 0 {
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

/// Patch BFBC1 `mainmenu-00.fbrb` in-place (`XBM6`): fix StaticText big-endian records, strip any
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
            if let Ok(fixed) = fix_apt_stext_endian(&e.data) {
                e.data = fixed;
            }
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
            patch_bfbc1_mainmenu(&mod_dir.join("menu").join("main").join("mainmenu-00.fbrb"))?;
            patch_bfbc1_levels(&xenolith, &opfor)?;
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
                patch_bf1943_kit_portraits(&mod_dir)?;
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

/// Crops a 4x4-aligned sub-rectangle `(sx, sy, sw, sh)` from a 512x1024 BC3/DXT5 `ITexture`
/// (`atlas0.res`, 92-byte header + 524,288 bytes) and places it centered into a 512x1024 BC3/DXT5
/// `RES\x02ITexture` (64-byte `RES\x02` wrapper + 92-byte `ITexture` header + 524,288 bytes)
/// suitable for `async/ondemand_awards-00.fbrb` kit-selection cards (`CV10b` U7).
#[must_use]
pub fn crop_bc3_kit_portrait(
    atlas_res: &[u8],
    rect: (usize, usize, usize, usize),
) -> Option<Vec<u8>> {
    const W: usize = 512;
    const H: usize = 1024;
    const BW: usize = W / 4; // 128 blocks
    const BH: usize = H / 4; // 256 blocks
    const PAYLOAD: usize = BW * BH * 16; // 524,288
    let src_off = if atlas_res.len() == 92 + PAYLOAD {
        92
    } else if atlas_res.len() == 156 + PAYLOAD {
        156
    } else {
        return None;
    };
    let src = &atlas_res[src_off..src_off + PAYLOAD];
    let (sx, sy, sw, sh) = rect;
    let bx0 = (sx / 4).min(BW);
    let by0 = (sy / 4).min(BH);
    let bw = (sw / 4).min(BW - bx0);
    let bh = (sh / 4).min(BH - by0);
    let dx0 = (BW - bw) / 2;
    let dy0 = (BH - bh) / 2;

    let mut out = vec![0u8; 64 + 92 + PAYLOAD];
    // 64-byte RES\x02ITexture wrapper
    out[0..12].copy_from_slice(b"RES\x02ITexture");
    let inner_len = (92 + PAYLOAD) as u32;
    out[0x38..0x3C].copy_from_slice(&inner_len.to_le_bytes());
    out[0x3C..0x40].copy_from_slice(&inner_len.to_le_bytes());
    // 92-byte PC ITexture header (ver=3, type=0, fmt=2 DXT5/BC3, flags=1, 512x1024, 1 mip)
    out[0x40..0x44].copy_from_slice(&3u32.to_le_bytes());
    out[0x44..0x48].copy_from_slice(&0u32.to_le_bytes());
    out[0x48..0x4C].copy_from_slice(&2u32.to_le_bytes());
    out[0x4C..0x50].copy_from_slice(&1u32.to_le_bytes());
    out[0x50..0x54].copy_from_slice(&(W as u32).to_le_bytes());
    out[0x54..0x58].copy_from_slice(&(H as u32).to_le_bytes());
    out[0x58..0x5C].copy_from_slice(&0u32.to_le_bytes());
    out[0x5C..0x60].copy_from_slice(&1u32.to_le_bytes());
    out[0x60..0x64].copy_from_slice(&(PAYLOAD as u32).to_le_bytes());

    let dst = &mut out[156..156 + PAYLOAD];
    for row in 0..bh {
        let s_row = ((by0 + row) * BW + bx0) * 16;
        let d_row = ((dy0 + row) * BW + dx0) * 16;
        dst[d_row..d_row + bw * 16].copy_from_slice(&src[s_row..s_row + bw * 16]);
    }
    Some(out)
}

/// Replaces Vietnam `KIT_*_NAM` kit-selection portraits in `modules/bf1943` with native BF1943
/// Pacific soldier portraits cropped from `Menu/igm_comp_images_textures_Win32/atlas0.res`
/// (`CV10b` U7). Also writes native `Awards/images/kitSelection/Pacific/*.dbx` and rewrites
/// BF1943 level descriptions in `async/startup-00.fbrb` so zero Vietnam kit stand-in refs remain.
pub fn patch_bf1943_kit_portraits(mod_dir: &Path) -> Result<(), String> {
    const KITS: &[(&str, &str, (usize, usize, usize, usize))] = &[
        ("us_assault", "us_assault", (140, 464, 132, 200)),
        ("us_engineer", "us_engineer", (0, 468, 132, 196)),
        ("us_medic", "us_medic", (0, 468, 132, 196)),
        ("us_recon", "us_recon", (272, 464, 120, 200)),
        ("jp_assault", "vc_assault", (0, 664, 108, 200)),
        ("jp_engineer", "vc_engineer", (392, 480, 96, 216)),
        ("jp_medic", "vc_medic", (392, 480, 96, 216)),
        ("jp_recon", "vc_recon", (320, 0, 136, 204)),
    ];
    let hud_cq = mod_dir
        .join("menu")
        .join("hud")
        .join("hud_multiplayer_cq-00.fbrb");
    let awards = mod_dir.join("async").join("ondemand_awards-00.fbrb");
    if !hud_cq.is_file() || !awards.is_file() {
        return Ok(());
    }
    let (_, hud_entries) = read_fbrb(&hud_cq)?;
    let Some(atlas) = hud_entries.iter().find(|e| {
        e.name
            .to_ascii_lowercase()
            .replace('\\', "/")
            .ends_with("igm_comp_images_textures_win32/atlas0.res")
    }) else {
        return Ok(());
    };

    // 1. Write native Pacific kit textures (+ replace Vietnam slots inside BF1943's isolated ondemand_awards)
    let (aw_ver, mut aw_entries) = read_fbrb(&awards)?;
    let mut written = 0usize;
    for &(pac_key, nam_key, rect) in KITS {
        let Some(tex) = crop_bc3_kit_portrait(&atlas.data, rect) else {
            continue;
        };
        let pac_res = format!("awards/images/kitselection/pacific/{pac_key}.res");
        let nam_res = format!("awards/images/kitselection/vietnam/{nam_key}.res");
        upsert_fbrb(&mut aw_entries, pac_res, "ITexture".into(), 0x10000, tex.clone());
        upsert_fbrb(&mut aw_entries, nam_res, "ITexture".into(), 0x10000, tex);
        written += 1;
    }
    if written > 0 {
        write_fbrb(&awards, aw_ver, &aw_entries, true)?;
        println!(
            "[era-parity] CV10b: wrote {written} native BF1943 Pacific kit portraits into {}",
            awards.display()
        );
    }

    // 2. Add Pacific kit .dbx descriptors and rewrite BF1943 level descriptions in async/startup-00.fbrb
    let startup = mod_dir.join("async").join("startup-00.fbrb");
    if !startup.is_file() {
        return Ok(());
    }
    let (st_ver, mut st_entries) = read_fbrb(&startup)?;
    let template_dbx = st_entries
        .iter()
        .find(|e| {
            e.name
                .to_ascii_lowercase()
                .contains("awards/images/kitselection/")
                && e.name.to_ascii_lowercase().ends_with(".dbx")
        })
        .map(|e| e.data.clone());
    let Some(tpl_bytes) = template_dbx else {
        return Ok(());
    };
    let mut ref_map: Vec<(String, String)> = Vec::new();
    for &(pac_key, nam_key, _) in KITS {
        let part_g = deterministic_guid(&format!("bf1943_kit_part_{pac_key}"));
        let inst_g = deterministic_guid(&format!("bf1943_kit_inst_{pac_key}"));
        let xml = format!(
            "<?xml version=\"1.0\"?>\n\
             <partition guid=\"{part_g}\" primaryInstance=\"{inst_g}\" exportMode=\"All\">\n\
             \t<instance guid=\"{inst_g}\" type=\"Render.TextureAsset\" id=\"{pac_key}\">\n\
             \t\t<field name=\"Name\">Awards/images/kitSelection/Pacific/{pac_key}</field>\n\
             \t\t<field name=\"MemoryReportGroup\">MemoryReportGroup_default</field>\n\
             \t\t<field name=\"OutputFormat\">TofDXT5</field>\n\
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
        );
        let dbx_bytes = crate::dbxio::reimport(&xml, &tpl_bytes)?;
        upsert_fbrb(
            &mut st_entries,
            format!("Awards/images/kitSelection/Pacific/{pac_key}.dbx"),
            "<non-resource>".into(),
            0x10000,
            dbx_bytes,
        );
        ref_map.push((
            format!("awards/images/kitselection/vietnam/{nam_key}/"),
            format!(
                "awards/images/kitselection/pacific/{pac_key}/{}",
                inst_g.to_ascii_lowercase()
            ),
        ));
    }

    let mut descs_patched = 0usize;
    for e in &mut st_entries {
        let nl = e.name.to_ascii_lowercase().replace('\\', "/");
        if !(nl.ends_with("_description.dbx")
            && (nl.contains("wake_island")
                || nl.contains("guadal_canal")
                || nl.contains("iwo_jima")
                || nl.contains("coral_sea")))
        {
            continue;
        }
        let Ok(mut xml) = crate::dbxio::to_xml(&e.data) else {
            continue;
        };
        let mut changed = false;
        for (old_prefix, new_ref) in &ref_map {
            loop {
                let low = xml.to_ascii_lowercase();
                let Some(pos) = low.find(old_prefix.as_str()) else {
                    break;
                };
                let rest = &xml[pos + old_prefix.len()..];
                let end_rel = rest
                    .find(|c: char| matches!(c, '"' | '<' | ' ' | '\t' | '\r' | '\n'))
                    .unwrap_or(rest.len());
                xml.replace_range(pos..pos + old_prefix.len() + end_rel, new_ref);
                changed = true;
            }
        }
        if changed {
            e.data = crate::dbxio::reimport(&xml, &e.data)?;
            descs_patched += 1;
        }
    }
    write_fbrb(&startup, st_ver, &st_entries, true)?;
    println!(
        "[era-parity] CV10b: added 8 Pacific kit DBXs and rewired {descs_patched} BF1943 level description(s) in {}",
        startup.display()
    );
    Ok(())
}

/// Offline validator (`CV10c`) verifying that a BF1943 `mp_common/ingame-00.fbrb` bundle
/// carries BF1943's native HUD movies/config/icons without Vietnam `nam_*` stand-in leaks or
/// unconverted BF1943-only `UIAnimatedTextureDataGroup`/`Info` classes.
pub fn validate_bf1943_hud_parity(entries: &[FbrbEntry]) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let names: std::collections::HashSet<String> = entries
        .iter()
        .map(|e| e.name.to_ascii_lowercase().replace('\\', "/"))
        .collect();
    for req in [
        "menu/hud_root.res",
        "menu/hud_root.dbx",
        "menu/minimap/icons_data.dbx",
    ] {
        if !names.contains(req) {
            errors.push(format!("missing native BF1943 HUD entry: {req}"));
        }
    }
    for e in entries {
        let nl = e.name.to_ascii_lowercase().replace('\\', "/");
        if nl == "menu/minimap/icons_data.dbx"
            && let Ok(d) = x360_frostbite::dbx::parse(&e.data)
            && crate::icons1943::leftover_bf43_classes(&d) != 0
        {
            errors.push("menu/minimap/icons_data.dbx still contains unconverted BF1943 icon classes".into());
        }
        if nl == "menu/hudconfig.dbx"
            && let Ok(xml) = crate::dbxio::to_xml(&e.data)
            && xml.contains("nam_hudConfig")
        {
            errors.push("menu/hudconfig.dbx still references Vietnam stand-in nam_hudConfig".into());
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn upgrades_bfbc1_input_xml_to_dual_kbm_gamepad() {
        let xml = "\t\t<field ref=\"Objects/Vehicles/Common/Input/HeliVehicleInput/1234\" name=\"InputActionMaps\" />\n\t\t<field name=\"Action\">EiaCycleSecondaryInventory</field>\n";
        let (out, up, eia) = upgrade_input_xml(xml);
        assert_eq!(up, 1);
        assert_eq!(eia, 1);
        assert!(out.contains(AIR_CONCEPT));
        assert!(out.contains(AIR_MAPPING));
        assert!(out.contains("EiaToggleWeapon"));
        assert!(!out.contains("InputActionMaps"));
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

    #[test]
    fn cv10c_bf1943_hud_parity_validator_flags_missing_and_accepts_native() {
        let empty: Vec<FbrbEntry> = Vec::new();
        let errs = validate_bf1943_hud_parity(&empty).unwrap_err();
        assert_eq!(errs.len(), 3);

        let ok_entries = vec![
            FbrbEntry::new("menu/hud_root.res", "SwfMovie", vec![1]),
            FbrbEntry::new("menu/hud_root.dbx", "<non-resource>", vec![1]),
            FbrbEntry::new("menu/minimap/icons_data.dbx", "<non-resource>", vec![1]),
        ];
        assert!(validate_bf1943_hud_parity(&ok_entries).is_ok());
    }

    #[test]
    fn cv10b_crop_bc3_kit_portrait_preserves_header_and_blocks() {
        let mut atlas = vec![0u8; 92 + 524_288];
        // Put a distinct 16-byte BC3 block at pixel (140, 464) -> block (35, 116)
        let s_off = 92 + (116 * 128 + 35) * 16;
        atlas[s_off..s_off + 16].copy_from_slice(&[0xAB; 16]);
        let cropped = crop_bc3_kit_portrait(&atlas, (140, 464, 132, 200)).unwrap();
        assert_eq!(cropped.len(), 64 + 92 + 524_288);
        assert_eq!(&cropped[0..12], b"RES\x02ITexture");
        assert_eq!(u32::from_le_bytes(cropped[0x48..0x4C].try_into().unwrap()), 2); // BC3/DXT5
        assert_eq!(u32::from_le_bytes(cropped[0x50..0x54].try_into().unwrap()), 512);
        assert_eq!(u32::from_le_bytes(cropped[0x54..0x58].try_into().unwrap()), 1024);
        // Centered: bw=33, bh=50 -> dx0=(128-33)/2=47, dy0=(256-50)/2=103
        let d_off = 156 + (103 * 128 + 47) * 16;
        assert_eq!(&cropped[d_off..d_off + 16], &[0xAB; 16]);
        // Outside portrait remains transparent zero
        assert_eq!(&cropped[156..172], &[0u8; 16]);
    }

    #[test]
    fn mmap1_and_mmap2_clear_2d_minimap_and_validate_3d_scene_bundle() {
        let xml = "<instance>\n\t\t\t<field ref=\"levels/sp_01_greenacres/ui/minimaptexture/abc\" name=\"MinimapTexture\" />\n</instance>\n";
        let cleared = clear_description_minimap_texture(xml).expect("cleared");
        assert!(cleared.contains("<field name=\"MinimapTexture\" />"));
        assert!(!cleared.contains("ref=\""));
        assert_eq!(clear_description_minimap_texture(&cleared), None);

        let entries = vec![
            FbrbEntry::new("Levels/SP_01_GreenAcres/UI/minimap/minimap_Mesh0-0.res", "RigidMeshSet", vec![1]),
            FbrbEntry::new("levels/sp_01_greenacres/ui/minimap/minimap_final.dbx", "<non-resource>", vec![1]),
            FbrbEntry::new("levels/sp_01_greenacres/ui/minimap/minimap_final/shaders.dbx", "<non-resource>", vec![1]),
        ];
        assert_eq!(validate_bfbc1_3d_minimap_bundle(&entries), Ok(1));
    }
}
