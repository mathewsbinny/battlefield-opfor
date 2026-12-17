//! `opfor-cli console-menus`: the console-call rewrite pass (round XBM1) over BFBC1's or BF1943's Xbox menu bundle.
//!
//! Every `SwfMovie` of the bundle is converted to the PC byte order when it is still big-endian (xenolith's
//! `convert_bigf_be_to_le`, the same structural swap the ports use; nothing else changes), then
//! `opfor_apt::console::rewrite` applies the game's route table (`menus/console/<game>.routes`, built in): Xbox Live,
//! party, marketplace, storage and tutorial sends are retargeted to `consoleTrace`, the PC equivalents renamed, and
//! everything else kept for the PC engine or the host. The gate (`opfor_apt::console::gate`) then refuses the bundle
//! when any movie has an unrouted console call, a dropped or renamed-away command still sent, a dynamic send the table
//! does not accept, a changed original constant, an `.apt` byte changed outside a repointed word, or a stream that
//! fails the checker (APT-CODE-1 - 7); with `OPFOR_APTCHECK` the suite's `aptcheck check` runs on each movie too.
//!
//! The report (`--report <json>`) holds per movie the normalised command list (each command after the pass with its
//! route and sends), the edits and the gate's findings. Only movies are changed; textures, sounds and scenes are the
//! era bundles' work (XBM5, XBM6). The output is the user's own converted copy, never shipped.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use opfor_apt::bigf::{self, BigfEntry};
use opfor_apt::console::{self, Movie, Route, Table};

use crate::bfbc1::{flag_val, read_fbrb, write_fbrb};

/// The built-in route tables: (game, text).
pub const ROUTES: &[(&str, &str)] = &[
    ("bfbc1", include_str!("../menus/console/bfbc1.routes")),
    ("bf1943", include_str!("../menus/console/bf1943.routes")),
];

/// The route table of `game`.
pub fn table(game: &str) -> Result<Table, String> {
    let text = ROUTES
        .iter()
        .find(|(g, _)| *g == game)
        .map(|(_, t)| *t)
        .ok_or_else(|| format!("--game {game}: bfbc1 or bf1943"))?;
    let t = Table::parse(text)?;
    if t.game != game {
        return Err(format!("{game}.routes says game {}", t.game));
    }
    Ok(t)
}

fn is_big_endian_movie(res: &[u8]) -> Result<bool, String> {
    let m = bigf::parse(res)?;
    let (ai, ci) = console::members(&m)?;
    Ok(opfor_apt::swap::inspect_const(&m[ci].data, m[ai].data.len())?.big_endian)
}

fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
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

/// What the pass did to one movie.
pub struct MovieResult {
    pub name: String,
    pub swapped: bool,
    pub streams: usize,
    pub functions: usize,
    pub sites_before: usize,
    pub normalised: BTreeMap<String, (String, usize)>,
    pub edits: Vec<console::Edit>,
    pub new_constants: usize,
    pub deferred: Vec<(usize, String)>,
    pub dynamic: usize,
    pub findings: Vec<String>,
    pub res: Vec<u8>,
    /// The movie before the pass, in the PC byte order.
    pub pristine: Vec<u8>,
}

/// Run the pass on one `SwfMovie` `.res` (either byte order).
pub fn run_movie(name: &str, res: &[u8], t: &Table) -> Result<MovieResult, String> {
    let swapped = is_big_endian_movie(res)?;
    let le = if swapped {
        x360_frostbite::apt::convert_bigf_be_to_le(res).map_err(|e| format!("{name}: byte-order swap: {e}"))?
    } else {
        res.to_vec()
    };
    // the swap exchanges each DefineFunction2's register count and flags (u16s swapped as one u32): put them back,
    // in a movie converted earlier too (opfor_apt::fn2; VR2's V1 / V2 / V6)
    let le = match opfor_apt::fn2::repair_res(&le).map_err(|e| format!("{name}: DefineFunction2 headers: {e}"))? {
        (Some(fixed), r) => {
            println!(
                "[console-menus] {name}: {} DefineFunction2 header(s) swapped back",
                r.functions
            );
            fixed
        }
        (None, _) => le,
    };
    let pristine = bigf::parse(&le)?;
    let (ai, ci) = console::members(&pristine)?;
    let before = console::scan(
        &Movie {
            apt: &pristine[ai].data,
            cst: &pristine[ci].data,
        },
        &t.proxies,
    )
    .map_err(|e| format!("{name}: {e}"))?;
    // `OPFOR_CONSOLE_TRACE=<movie>:<hex offset>`: the resolved strings in the 0x100 bytes before an offset (to read a
    // site the gate reports)
    if let Ok(tr) = std::env::var("OPFOR_CONSOLE_TRACE")
        && let Some((m, off)) = tr.split_once(':')
        && m.eq_ignore_ascii_case(&movie_name(name))
        && let Ok(off) = usize::from_str_radix(off.trim_start_matches("0x"), 16)
    {
        for (k, v) in before.values.range(off.saturating_sub(0x100)..=off + 8) {
            println!("[console-menus] trace {k:#x}: {v:?}");
        }
    }
    let mut after: Vec<BigfEntry> = pristine.clone();
    let r = console::rewrite(&mut after, t).map_err(|e| format!("{name}: {e}"))?;
    let am = Movie {
        apt: &after[ai].data,
        cst: &after[ci].data,
    };
    let pm = Movie {
        apt: &pristine[ai].data,
        cst: &pristine[ci].data,
    };
    let short = movie_name(name);
    let findings = console::gate(&short, &am, &pm, t);
    let sc = console::scan(&am, &t.proxies).map_err(|e| format!("{name}: {e}"))?;
    let out = if r.edits.is_empty() {
        le.clone()
    } else {
        bigf::write(&after)
    };
    Ok(MovieResult {
        name: name.to_string(),
        swapped,
        streams: sc.streams,
        functions: sc.functions,
        sites_before: before.sites.len(),
        normalised: console::normalised(&sc, t),
        edits: r.edits,
        new_constants: r.new_constants,
        deferred: r.deferred,
        dynamic: sc.dynamic.len(),
        findings,
        res: out,
        pristine: le,
    })
}

/// `Menu/main_nav.res` -> `main_nav`.
fn movie_name(entry: &str) -> String {
    let base = entry.rsplit(['/', '\\']).next().unwrap_or(entry);
    base.strip_suffix(".res").unwrap_or(base).to_ascii_lowercase()
}

fn report_json(game: &str, src: &Path, results: &[MovieResult], t: &Table) -> String {
    let mut o = String::new();
    let _ = writeln!(
        o,
        "{{\n  \"game\": {},\n  \"input\": {},",
        json_str(game),
        json_str(&src.display().to_string())
    );
    let unrouted: usize = results
        .iter()
        .map(|r| r.findings.iter().filter(|f| f.contains("unrouted")).count())
        .sum();
    let findings: usize = results.iter().map(|r| r.findings.len()).sum();
    let edits: usize = results.iter().map(|r| r.edits.len()).sum();
    let _ = writeln!(
        o,
        "  \"movies\": {}, \"edits\": {edits}, \"unrouted\": {unrouted}, \"findings\": {findings},",
        results.len()
    );
    // the bundle's normalised command set: name -> route, sends
    let mut all: BTreeMap<&str, (&str, usize)> = BTreeMap::new();
    for r in results {
        for (n, (k, c)) in &r.normalised {
            let e = all.entry(n).or_insert((k, 0));
            e.1 += c;
        }
    }
    o.push_str("  \"normalised_commands\": {");
    for (i, (n, (k, c))) in all.iter().enumerate() {
        let note = t.routes.get(*n).map(|(r, _)| match r {
            Route::Host(x) | Route::Keep(x) | Route::Drop(x) | Route::Rename(x) => x.clone(),
            Route::Pass => String::new(),
        });
        let _ = write!(
            o,
            "{}\n    {}: {{\"route\": {}, \"sends\": {c}, \"note\": {}}}",
            if i == 0 { "" } else { "," },
            json_str(n),
            json_str(k),
            json_str(&note.unwrap_or_default())
        );
    }
    o.push_str("\n  },\n  \"per_movie\": [");
    for (i, r) in results.iter().enumerate() {
        let _ = write!(
            o,
            "{}\n    {{\"movie\": {}, \"swapped\": {}, \"streams\": {}, \"functions\": {}, \"sends\": {}, \"dynamic\": {}, \"new_constants\": {}, \"edits\": [",
            if i == 0 { "" } else { "," },
            json_str(&r.name),
            r.swapped,
            r.streams,
            r.functions,
            r.sites_before,
            r.dynamic,
            r.new_constants
        );
        for (k, e) in r.edits.iter().enumerate() {
            let _ = write!(
                o,
                "{}{{\"at\": \"{:#x}\", \"from\": {}, \"to\": {}, \"how\": {}}}",
                if k == 0 { "" } else { ", " },
                e.at,
                json_str(&e.from),
                json_str(&e.to),
                json_str(&e.how)
            );
        }
        o.push_str("], \"deferred\": [");
        for (k, (at, n)) in r.deferred.iter().enumerate() {
            let _ = write!(
                o,
                "{}{{\"at\": \"{at:#x}\", \"name\": {}}}",
                if k == 0 { "" } else { ", " },
                json_str(n)
            );
        }
        o.push_str("], \"findings\": [");
        for (k, f) in r.findings.iter().enumerate() {
            let _ = write!(o, "{}{}", if k == 0 { "" } else { ", " }, json_str(f));
        }
        o.push_str("]}");
    }
    o.push_str("\n  ]\n}\n");
    o
}

/// `opfor-cli console-menus --game bfbc1|bf1943 --in <mainmenu or hud .fbrb> [--out <.fbrb>] [--report <.json>]
/// [--dump <dir>]` (`--dump`: each movie after the pass as `<dir>/<movie>.res`, for the suite's readers)
pub fn cmd_console_menus(args: &[String]) -> Result<(), String> {
    let usage = "usage: opfor-cli console-menus --game bfbc1|bf1943 --in <bundle.fbrb> [--out <bundle.fbrb>] [--report <report.json>] [--dump <dir>]";
    let game = args
        .windows(2)
        .find(|w| w[0] == "--game")
        .map(|w| w[1].to_ascii_lowercase())
        .ok_or(usage)?;
    let src = flag_val(args, "--in").ok_or(usage)?;
    let dst = flag_val(args, "--out");
    if dst.as_deref() == Some(src.as_path()) {
        return Err("console-menus writes a new bundle: --out must differ from --in".into());
    }
    let t = table(&game)?;
    let (ver, mut entries) = read_fbrb(&src)?;
    let mut results = Vec::new();
    for e in &mut entries {
        if e.type_name != "SwfMovie" {
            continue;
        }
        let r = run_movie(&e.name, &e.data, &t)?;
        if r.findings.is_empty() {
            crate::era_parity::aptcheck_gate(&r.res, &format!("{}:{}", src.display(), e.name))?;
        }
        let sends: usize = r.normalised.values().map(|v| v.1).sum();
        println!(
            "[console-menus] {}: {} stream(s), {} function(s), {} send(s) -> {} edit(s), {} new constant(s), {} finding(s)",
            e.name,
            r.streams,
            r.functions,
            sends,
            r.edits.len(),
            r.new_constants,
            r.findings.len()
        );
        for (at, n) in &r.deferred {
            println!("[console-menus]   deferred to the host registry: {n} at {at:#x}");
        }
        for f in &r.findings {
            println!("[console-menus]   {f}");
        }
        if let Some(d) = flag_val(args, "--dump") {
            fs::create_dir_all(&d).map_err(|e| format!("mkdir {}: {e}", d.display()))?;
            let f = d.join(format!("{}.res", movie_name(&e.name)));
            fs::write(&f, &r.res).map_err(|e| format!("write {}: {e}", f.display()))?;
            if !r.edits.is_empty() {
                let f = d.join(format!("{}.pristine.res", movie_name(&e.name)));
                fs::write(&f, &r.pristine).map_err(|e| format!("write {}: {e}", f.display()))?;
            }
        }
        e.data.clone_from(&r.res);
        results.push(r);
    }
    if let Some(rp) = flag_val(args, "--report") {
        fs::write(&rp, report_json(&game, &src, &results, &t)).map_err(|e| format!("write {}: {e}", rp.display()))?;
    }
    let findings: usize = results.iter().map(|r| r.findings.len()).sum();
    if findings > 0 {
        return Err(format!(
            "console-menus: the gate refused {} ({findings} finding(s)); nothing written",
            src.display()
        ));
    }
    if let Some(d) = dst {
        write_fbrb(&d, ver, &entries, true)?;
        println!("[console-menus] {} -> {}", src.display(), d.display());
    }
    println!(
        "[console-menus] {game}: {} movie(s), gate clean ({} edit(s))",
        results.len(),
        results.iter().map(|r| r.edits.len()).sum::<usize>()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_route_tables_parse_and_drop_only_services() {
        for (g, _) in ROUTES {
            let t = table(g).unwrap();
            for (name, (r, _)) in &t.routes {
                if let Route::Drop(why) = r {
                    assert!(
                        ["live", "storage", "marketplace", "tutorial"].contains(&why.as_str()),
                        "{g}: {name} dropped for {why}"
                    );
                }
                // ownership checks and the kept features are never edited
                if ["claimVeteran", "redeemCode", "showAchivementBlade", "startQuickMatch"].contains(&name.as_str()) {
                    assert!(matches!(r, Route::Keep(_)), "{g}: {name}");
                }
            }
            assert!(t.routes.contains_key(console::DROP_TARGET), "{g}");
        }
    }

    /// `OPFOR_CONSOLE_MENU_<GAME>=<bundle.fbrb>[;<bundle.fbrb>...]`: every movie of the game's pristine console menus
    /// (xenolith's port, before this pass) passes the gate after the pass. Default: BF1943's ported main menu in the
    /// install (`modules/bf1943/ported/dist/xenon`); BFBC1 keeps no pristine copy, so it needs its variable (its
    /// installed menu has been through the pass and is not the gate's input).
    #[test]
    #[ignore = "game: OPFOR_CONSOLE_MENU_<GAME>=<bundle.fbrb>[;...] (default: the install's ported BF1943 main menu)"]
    fn the_pristine_bundles_pass_the_gate() {
        let mut games = 0;
        for (g, _) in ROUTES {
            let defaults: &[&str] = match *g {
                "bf1943" => &["modules/bf1943/ported/dist/xenon/menu/main/mainmenu-00.fbrb"],
                _ => &[],
            };
            let var = format!("OPFOR_CONSOLE_MENU_{}", g.to_ascii_uppercase());
            let list: Vec<std::path::PathBuf> = match std::env::var(&var) {
                Ok(v) if !v.trim().is_empty() => v
                    .split(';')
                    .filter(|s| !s.trim().is_empty())
                    .map(std::path::PathBuf::from)
                    .collect(),
                _ => opfor_vfs::game_tier::in_root(defaults)
                    .into_iter()
                    .filter(|p| p.is_file())
                    .collect(),
            };
            if list.is_empty() {
                println!("game tier: {var} unset and no default: {g} not checked");
                continue;
            }
            games += 1;
            let t = table(g).unwrap();
            for path in &list {
                println!("game tier: {g}: reading {}", path.display());
                let p = path.display();
                let (_, entries) = read_fbrb(path).unwrap();
                for e in entries.iter().filter(|e| e.type_name == "SwfMovie") {
                    let r = run_movie(&e.name, &e.data, &t).unwrap();
                    assert!(r.findings.is_empty(), "{p}: {}: {:?}", e.name, r.findings);
                }
            }
        }
        if games == 0 {
            opfor_vfs::game_tier::skip("no console game's menu (OPFOR_CONSOLE_MENU_<GAME>, or an install with one)");
        }
    }
}
