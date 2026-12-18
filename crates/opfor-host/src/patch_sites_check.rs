//! The host's patch constants checked against the suite's patch-site table (round HK1c; MOD-SITE-4).
//!
//! `patch_sites.rs` is the table, vendored by `tools/regen_patch_sites.ps1`. Every `install_detour(ADDR, &BYTES, ..)`,
//! `patch_verified(ADDR, &BYTES, ..)` and `bytes_match(ADDR, &BYTES)` call in the host's sources is read here, its
//! constants resolved (`const NAME: usize = 0x..;` and `const NAME: [u8; N] = [..];`, in any file), and:
//! - a detour or byte patch must be at an applied table site, and its bytes must agree with the site's original
//!   bytes (the same, or one a prefix of the other: a prologue is the start of the replaced range);
//! - a `bytes_match` (a read-only signature check) that names a table site must agree with it too;
//! - every applied table site with bytes must be named in the sources as a literal, or be one of the computed
//!   addresses listed in [`COMPUTED`].
//!
//! A wrong address or prologue therefore fails `cargo test`, not the game.

use crate::patch_sites::{OTHER_APPLIED, SITES};
use std::collections::HashMap;

const SOURCES: &[(&str, &str)] = &[
    ("eras/airraid.rs", include_str!("eras/airraid.rs")),
    // the bot code is in opfor_bots.dll (HOST-11): its sources are read from crates/opfor-bots
    (
        "opfor-bots/ai_runtime.rs",
        include_str!("../../opfor-bots/src/ai_runtime.rs"),
    ),
    ("apt_addproperty.rs", include_str!("apt_addproperty.rs")),
    ("eras/bf1943.rs", include_str!("eras/bf1943.rs")),
    ("console_hud.rs", include_str!("console_hud.rs")),
    ("console_input.rs", include_str!("console_input.rs")),
    ("console_lists.rs", include_str!("console_lists.rs")),
    ("console_menu.rs", include_str!("console_menu.rs")),
    ("console_menu_hooks.rs", include_str!("console_menu_hooks.rs")),
    ("console_services.rs", include_str!("console_services.rs")),
    ("controller.rs", include_str!("controller.rs")),
    ("crash_record.rs", include_str!("crash_record.rs")),
    ("display_mode.rs", include_str!("display_mode.rs")),
    ("dx_overlay.rs", include_str!("dx_overlay.rs")),
    ("era_names.rs", include_str!("era_names.rs")),
    ("era_table.rs", include_str!("era_table.rs")),
    ("era_ui.rs", include_str!("era_ui.rs")),
    ("fullscreen_focus.rs", include_str!("fullscreen_focus.rs")),
    ("hooks.rs", include_str!("hooks.rs")),
    ("imports.rs", include_str!("imports.rs")),
    ("intro_watchdog.rs", include_str!("intro_watchdog.rs")),
    ("main.rs", include_str!("main.rs")),
    ("menu_canvas.rs", include_str!("menu_canvas.rs")),
    ("net_guard.rs", include_str!("net_guard.rs")),
    ("output_ref.rs", include_str!("output_ref.rs")),
    (
        "opfor-bots/opfor_nemesis.rs",
        include_str!("../../opfor-bots/src/opfor_nemesis.rs"),
    ),
    ("eras/onslaught_hud.rs", include_str!("eras/onslaught_hud.rs")),
    ("eras/pacific.rs", include_str!("eras/pacific.rs")),
    ("pad.rs", include_str!("pad.rs")),
    ("padaimer.rs", include_str!("padaimer.rs")),
    ("persistence.rs", include_str!("persistence.rs")),
    ("pe_loader.rs", include_str!("pe_loader.rs")),
    ("probes.rs", include_str!("probes.rs")),
    ("profile.rs", include_str!("profile.rs")),
    ("prompts.rs", include_str!("prompts.rs")),
    ("render_sync.rs", include_str!("render_sync.rs")),
    ("server_browser.rs", include_str!("server_browser.rs")),
    ("start_queue.rs", include_str!("start_queue.rs")),
    ("stats_screens.rs", include_str!("stats_screens.rs")),
    ("ui_3d_scene.rs", include_str!("ui_3d_scene.rs")),
    ("ui_state.rs", include_str!("ui_state.rs")),
    ("userdata.rs", include_str!("userdata.rs")),
    ("voprobe.rs", include_str!("voprobe.rs")),
    ("wndthread.rs", include_str!("wndthread.rs")),
    ("levelfix/diag.rs", include_str!("levelfix/diag.rs")),
    ("levelfix/havok.rs", include_str!("levelfix/havok.rs")),
    ("levelfix/hits.rs", include_str!("levelfix/hits.rs")),
    ("levelfix/mod.rs", include_str!("levelfix/mod.rs")),
    ("levelfix/net.rs", include_str!("levelfix/net.rs")),
    ("levelfix/ptr.rs", include_str!("levelfix/ptr.rs")),
    ("levelfix/render.rs", include_str!("levelfix/render.rs")),
    ("levelfix/seh.rs", include_str!("levelfix/seh.rs")),
    ("levelfix/trie.rs", include_str!("levelfix/trie.rs")),
    ("levelfix/ui.rs", include_str!("levelfix/ui.rs")),
    ("levelfix/vo.rs", include_str!("levelfix/vo.rs")),
];

/// Table sites whose address the host computes rather than names.
/// Legacy mode-1 piggyback sites in `patch_sites.rs` (`0x75FCC9`, `0x75FDB7`, `0x75FE35`, `0x75AEA1`,
/// `0x751BC9`, `0x7776F1`, `0x775D1F`, `0x775D24`) were superseded by `GM2` (`era_table.rs`).
const COMPUTED: &[usize] = &[
    0x0075_1BC9,
    0x0077_76F1,
    0x0075_FCC9,
    0x0075_FDB7,
    0x0075_FE35,
    0x0075_AEA1,
    0x0077_5D1F,
    0x0077_5D24,
];

/// Sites the host applies whose table entries the suite has not recorded yet (the suite's spec/engine/module.md lists
/// them as OPFOR's). A suite round adds them to the table and `tools/regen_patch_sites.ps1` vendors it; then they leave
/// this list (the test below fails until they do). Empty since the suite's 729a1228 recorded fix5's 0x401E8D / 0x74EAB3
/// and SP-2's 0x9421F0 / 0x95178F / 0x956C2F.
/// PATCH-TABLE-SYNC vendored FIX7a's 0x00F90CE0 (lf.ui.movie_part_probe) and dropped the retired 0x00F9CAA0.
/// MERGE-T8 vendored EXIT-CRASH-FIX's 0x00AF82B0 / 0x006C47FC, EXIT-CRASH-FIX-2's 0x00574FB0 and BOT-RUSH-1's
/// 0x01427B90 / 0x01423AB4 (the suite's table records them since its merge-t8 f72cff2e).
/// HK3: 0x00777B30 (HUD getter), 0x0095A1B0 (generic getter), 0x00918E50 (event drain).
/// XBM2: 0x007764F0 (HUD FSCommand dispatcher, replacing 0x00753540).
/// HK4: 0x00FA8D80 (loadScene), 0x00FA4BF0 (bind), 0x00FA4550 (createView), 0x00FA7EB0 (scene aux).
/// XBM6: 0x009294EC / 0x009098B8 (BFBC1 UI +0xC3F20 menu/main/mainmenu -> mainmenu_bc1 name thunks).
/// Fonts: 0x00FA3410 (AptTextRenderer::buildText BF1943 style-string font override),
///        0x00F9D0A0 (FontBank::loadFont diagnostic trace under OPFOR_FONT_TRACE=1).
/// APT-AP1: 0x0130F100 (AptMemberTable::GetMember), 0x01316040 (AptMemberTable::SetMember).
/// XBM-POLISH: 0x0041B07D (small-block pool pop guard #3 in 0x0041AFB0).
/// BFBC1 SP: 0x005AC4C0 / 0x0078EDA0 / 0x0078FB70 (SP_01_GreenAcres blueprint/component guards).
const PENDING_SUITE: &[usize] = &[
    // STALE-PTR-2 (REVIEW-SP3): 0x00570CF0 (the server level destructor's entry: the bots' level hold).
    0x0057_0CF0,
    // BC1FIX1: 0x005CA178 (renderDispatch UI wait moved out of the display lock, render_sync.rs).
    0x005C_A178,
    0x0041_B07D,
    0x005A_C4C0,
    0x0078_EDA0,
    0x0078_FB70,
    0x0077_7B30,
    0x0095_A1B0,
    0x0091_8E50,
    0x0077_64F0,
    0x00FA_8D80,
    0x00BA_A400,
    0x00FA_4BF0,
    0x00FA_4550,
    0x00FA_7EB0,
    0x0092_94EC,
    0x0090_98B8,
    0x00FA_3410,
    0x00F9_D0A0,
    0x0130_F100,
    0x0131_6040,
    // probes.rs movie_probe (round PLAY1): the movie resource's open, [debug] movie_probe only
    0x0098_2B00,
    // probes.rs cull_probe (round BC1-FIX-08): the static cull job setup, [debug] cull_probe only
    0x0103_6910,
    // probes.rs texture_probe (round BF43-UI-02b): the menus' texture loader and its texture store, [debug] texture_probe only
    0x00FA_3FF0,
    0x0098_F7E0,
    // and the movies' atlas object lookup by name and its image id map search
    0x00F8_A7C0,
    0x00F8_6420,
    // GM2 / GM4 native-era sites (era_table.rs, verified against spec/probes/gamemodes.py)
    0x0075_FCC0,
    0x0075_FDA4,
    0x0075_AEA7,
    0x0075_AEB0,
    0x0075_AEB2,
    0x0075_84A8,
    0x0075_84AB,
    0x0075_1BC2,
    0x0077_76EA,
    0x0077_5D16,
    0x0094_2247,
    0x0094_2291,
    0x0094_22E0,
    0x0095_73D1,
    0x0095_7631,
    0x0092_0D24,
    0x0092_0E77,
    0x0092_0FB4,
    0x0092_1107,
    0x0093_D14F,
    0x0093_D198,
    0x0093_D19A,
    0x0094_69D5,
    0x0094_69DC,
    0x0094_69E3,
    0x0094_6A75,
    0x0094_6A7C,
    0x0094_6A83,
    0x0094_6B35,
    0x0094_6B3C,
    0x0094_6B43,
    0x0093_C4E1,
    0x0093_C4E8,
    0x0093_C4EF,
    0x0093_C561,
    0x0093_C568,
    0x0093_C56F,
    // AIS-rest2 Nemesis live hooks & probes (opfor_nemesis.rs, prologues verified against BFBC2Game.exe 795745)
    0x0058_6F30,
    0x0058_6EE0,
    0x0058_6DC0,
    0x0058_6E30,
    0x0058_DF80,
    0x0058_DAB0,
    0x0068_1A70,
    0x0068_9200,
    0x0068_97D0,
    0x00EC_4FE0,
    0x00EC_0C10,
    0x00EC_AA90,
    0x0057_8960,
    // HOST-02 pad.rs (TEST-GAPS1: recorded in the suite's spec/engine/patch_sites/opfor_only.toml as applied; the
    // vendored copy follows): the global pad update's detour and the client input's no-device `je`
    0x007C_C4A0,
    0x007D_24F9,
];

#[test]
fn pending_sites_are_not_in_the_table_yet() {
    let table = table_bytes();
    let stale: Vec<String> = PENDING_SUITE
        .iter()
        .filter(|a| table.contains_key(a))
        .map(|a| format!("0x{a:08X}"))
        .collect();
    assert!(
        stale.is_empty(),
        "now in the vendored table, drop them from PENDING_SUITE: {stale:?}"
    );
}

fn hex(s: &str) -> Option<usize> {
    let h: String = s
        .chars()
        .take_while(|c| c.is_ascii_hexdigit() || *c == '_')
        .filter(|c| *c != '_')
        .collect();
    usize::from_str_radix(&h, 16).ok()
}

fn ident(s: &str) -> &str {
    let end = s
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == ':'))
        .unwrap_or(s.len());
    &s[..end]
}

/// A plain identifier (no path separators).
fn name(s: &str) -> &str {
    let end = s
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(s.len());
    &s[..end]
}

fn bytes_of(list: &str) -> Vec<u8> {
    list.split(',')
        .filter_map(|t| t.trim().strip_prefix("0x").and_then(|h| u8::from_str_radix(h, 16).ok()))
        .collect()
}

/// Every `const NAME: usize = 0x..;` and `const NAME: [u8; N] = [..];` of the sources (the first definition wins).
fn constants() -> (HashMap<&'static str, usize>, HashMap<&'static str, Vec<u8>>) {
    let (mut addrs, mut bytes) = (HashMap::new(), HashMap::new());
    for (_, src) in SOURCES {
        for part in src.split("const ").skip(1) {
            let name = name(part);
            let rest = &part[name.len()..];
            if let Some(v) = rest.strip_prefix(": usize = 0x") {
                if let Some(a) = hex(v) {
                    addrs.entry(name).or_insert(a);
                }
            } else if rest.starts_with(": [u8; ")
                && let Some(open) = rest.find("= [")
                && let Some(close) = rest[open..].find(']')
            {
                bytes
                    .entry(name)
                    .or_insert_with(|| bytes_of(&rest[open + 3..open + close]));
            }
        }
    }
    (addrs, bytes)
}

struct Call {
    file: &'static str,
    kind: &'static str,
    addr_name: String,
    address: Option<usize>,
    bytes: Option<Vec<u8>>,
}

/// The patch calls with their arguments resolved.
fn calls() -> Vec<Call> {
    let (addrs, consts) = constants();
    let mut out = Vec::new();
    for &(file, src) in SOURCES {
        for kind in ["install_detour(", "patch_verified(", "bytes_match("] {
            for part in src.split(kind).skip(1) {
                let args = part.trim_start();
                let a = ident(args);
                if a.is_empty()
                    || a.chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_lowercase() && !a.contains("::"))
                {
                    continue; // a parameter (the function's own definition), not a constant
                }
                let rest = args[a.len()..]
                    .trim_start()
                    .strip_prefix(',')
                    .unwrap_or("")
                    .trim_start();
                let Some(rest) = rest.strip_prefix('&') else {
                    continue;
                };
                let rest = rest.trim_start();
                let bytes = if let Some(l) = rest.strip_prefix('[') {
                    l.find(']').map(|e| bytes_of(&l[..e]))
                } else {
                    let b = ident(rest);
                    consts.get(b.rsplit("::").next().unwrap_or(b)).cloned()
                };
                let key = a.rsplit("::").next().unwrap_or(a);
                let address = if let Some(h) = key.strip_prefix("0x") {
                    hex(h)
                } else {
                    addrs.get(key).copied()
                };
                out.push(Call {
                    file,
                    kind,
                    addr_name: a.to_string(),
                    address,
                    bytes,
                });
            }
        }
    }
    out
}

fn table_bytes() -> HashMap<usize, Vec<&'static [u8]>> {
    let mut m: HashMap<usize, Vec<&'static [u8]>> = HashMap::new();
    for s in SITES {
        m.entry(s.address).or_default().push(s.original);
    }
    m
}

fn agree(a: &[u8], b: &[u8]) -> bool {
    a.starts_with(b) || b.starts_with(a)
}

#[test]
fn every_patch_constant_is_a_table_site_with_its_bytes() {
    let table = table_bytes();
    let described: Vec<usize> = OTHER_APPLIED.iter().map(|&(_, a)| a).collect();
    let all = calls();
    assert!(all.len() > 60, "parsed {} patch calls", all.len());
    let mut problems = Vec::new();
    let mut checked = 0;
    for c in &all {
        let (Some(a), Some(b)) = (c.address, c.bytes.as_ref()) else {
            continue; // a computed address or byte string (a run-time value): nothing constant to compare
        };
        match table.get(&a) {
            Some(origs) => {
                checked += 1;
                if !origs.iter().any(|o| agree(o, b)) {
                    problems.push(format!(
                        "{}: {}({} = 0x{a:08X}) bytes {b:02X?} differ from the table's {origs:02X?}",
                        c.file, c.kind, c.addr_name
                    ));
                }
            }
            None if described.contains(&a) || PENDING_SUITE.contains(&a) || c.kind == "bytes_match(" => {}
            None => problems.push(format!(
                "{}: {}({} = 0x{a:08X}) is no applied site of the table",
                c.file, c.kind, c.addr_name
            )),
        }
    }
    assert!(checked >= 50, "only {checked} calls compared");
    assert!(
        problems.is_empty(),
        "{} problem(s):\n{}",
        problems.len(),
        problems.join("\n")
    );
}

/// MERGE-T8 review R1-3: the bots' code-pointer swaps (`patch_code_pointer` in opfor_nemesis.rs, not an
/// `install_detour` the parser above reads) expect exactly the table's original pointers at its vtable-slot sites.
#[test]
fn the_bots_code_pointer_slots_hold_the_table_s_pointers() {
    let src = include_str!("../../opfor-bots/src/mcom_watch.rs");
    let value = |n: &str| -> usize {
        let at = src
            .find(&format!("pub const {n}: usize = 0x"))
            .unwrap_or_else(|| panic!("mcom_watch.rs has no {n}"));
        hex(&src[at + format!("pub const {n}: usize = 0x").len()..]).unwrap()
    };
    let table = table_bytes();
    for (slot, original) in [
        ("INTERACTION_CREATE_SLOT", "INTERACTION_CREATE"),
        ("INTERACTION_DTOR_SLOT", "INTERACTION_DTOR"),
    ] {
        let (a, v) = (value(slot), value(original));
        let want = u32::try_from(v).unwrap().to_le_bytes();
        let origs = table
            .get(&a)
            .unwrap_or_else(|| panic!("{slot} 0x{a:08X} is no applied table site"));
        assert!(
            origs.contains(&want.as_slice()),
            "{slot} 0x{a:08X}: the bots expect {want:02X?}, the table has {origs:02X?}"
        );
    }
    let nemesis = include_str!("../../opfor-bots/src/opfor_nemesis.rs");
    for slot in ["mw::INTERACTION_CREATE_SLOT", "mw::INTERACTION_DTOR_SLOT"] {
        assert!(nemesis.contains(slot), "opfor_nemesis.rs no longer swaps {slot}");
    }
}

#[test]
fn every_table_site_is_named_by_the_host() {
    let text: String = SOURCES.iter().map(|(_, s)| *s).collect::<Vec<_>>().join("\n");
    let mut named = std::collections::HashSet::new();
    for part in text.split("0x").skip(1) {
        if let Some(v) = hex(part) {
            named.insert(v);
        }
    }
    let missing: Vec<String> = SITES
        .iter()
        .filter(|s| !named.contains(&s.address) && !COMPUTED.contains(&s.address))
        .map(|s| format!("{} 0x{:08X}", s.id, s.address))
        .collect();
    assert!(missing.is_empty(), "table sites the host does not name: {missing:?}");
}

#[test]
fn the_vendored_table_is_well_formed() {
    assert!(SITES.len() > 60);
    for s in SITES {
        assert!(
            !s.original.is_empty() && (0x0040_0000..0x01D1_3000).contains(&s.address),
            "{}",
            s.id
        );
    }
    assert_eq!(crate::patch_sites::id_at(0x0075_FCB0), Some("era.hooks.set_game_mod"));
}

/// Every host or bots source that patches the game is read above (TEST-GAPS1: pad.rs was missing,
/// so its two sites were never compared). A file calls `install_detour` / `patch_verified` /
/// `bytes_match` with a constant address (not a parameter) when it patches a fixed site.
#[test]
fn every_patching_source_is_read() {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    fn patches_a_constant_site(src: &str) -> bool {
        ["install_detour(", "patch_verified(", "bytes_match("]
            .iter()
            .any(|kind| {
                src.split(kind).skip(1).any(|part| {
                    let a = ident(part.trim_start());
                    let constant = a.contains("::") || a.chars().next().is_some_and(|c| !c.is_ascii_lowercase());
                    !a.is_empty() && constant
                })
            })
    }
    // files that call with a constant but patch nothing of the game's
    let exempt = [
        "patch_sites_check.rs", // this file's own text
        "opfor-bots/host.rs",   // the bots' forwarder to the host; its one constant call is a test's
    ];
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut missing = Vec::new();
    for (krate, prefix) in [("opfor-host", ""), ("opfor-bots", "opfor-bots/")] {
        let src = crates.join(krate).join("src");
        let mut files = Vec::new();
        walk(&src, &mut files);
        for f in files {
            let rel = f.strip_prefix(&src).unwrap().to_string_lossy().replace('\\', "/");
            let key = format!("{prefix}{rel}");
            let text = std::fs::read_to_string(&f).unwrap();
            if patches_a_constant_site(&text)
                && !exempt.contains(&key.as_str())
                && !SOURCES.iter().any(|(k, _)| *k == key)
            {
                missing.push(key);
            }
        }
    }
    assert!(missing.is_empty(), "patching sources missing from SOURCES: {missing:?}");
}

/// Game tier: the sites the vendored table does not hold yet (PENDING_SUITE, pad.rs's among them)
/// have the bytes the host expects in the game's own image: BFO_ROOT's engine/frostbite.bin (or
/// OPFOR_GAME_EXE, e.g. a stock BFBC2Game.exe build 795745).
#[test]
#[ignore = "game: BFO_ROOT (engine/frostbite.bin) or OPFOR_GAME_EXE"]
fn pending_sites_match_the_game_image() {
    let exe = opfor_vfs::game_tier::path("OPFOR_GAME_EXE", "engine/frostbite.bin");
    let bytes = std::fs::read(&exe).unwrap();
    let pe = crate::test_pe::PeFile::parse(&bytes).expect("a PE32 game image");
    let mut checked = Vec::new();
    let mut problems = Vec::new();
    for c in calls() {
        let (Some(a), Some(b)) = (c.address, c.bytes.as_ref()) else {
            continue;
        };
        if !PENDING_SUITE.contains(&a) {
            continue;
        }
        match pe.at_va(a, b.len()) {
            Some(found) if found == b.as_slice() => checked.push(a),
            found => problems.push(format!(
                "{}: {}({} = 0x{a:08X}) expects {b:02X?}, the image has {found:02X?}",
                c.file, c.kind, c.addr_name
            )),
        }
    }
    for site in [0x007C_C4A0, 0x007D_24F9] {
        assert!(checked.contains(&site), "pad.rs site 0x{site:08X} not checked");
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
