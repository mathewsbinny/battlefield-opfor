//! Static text of every console movie, checked the way the game draws it (round APT-REPORT-01).
//!
//! xenolith's byte-order converter before BF43-FIX-10 (xenolith 20036d4) left every static text record of a converted
//! console movie undrawable: BFBC2Game.exe walks the records without bounds checks and faults at 0x012F9CF2 or
//! 0x01305620 when it draws one ([`opfor_apt::stext`]). BFBC1's menus and HUD, BF1943's HUD and native menu and
//! Onslaught's movies all come from that converter, so Setup checks every `SwfMovie` of the console modules (`bfbc1`,
//! `bf1943`, `onslaught`) once their bundles are final (install step `console-movies`) and refuses an install that
//! still has one. The fix is a re-port with the pinned xenolith, never a patch of the output.
//!
//! Bundles are read header first; only those that hold a movie are opened, so the walk over the level bundles is
//! cheap. A module's `ported\` folder (xenolith's raw output, staged from by the port steps, never served) is left
//! out of the guard; [`scan_dir`] with `include_staging` reads it too.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::bfbc1::{flag_val, read_fbrb};

/// The modules made from console data.
pub const CONSOLE_MODULES: &[&str] = &["bfbc1", "bf1943", "onslaught"];

/// A module's staging folder of raw xenolith output.
const STAGING_DIR: &str = "ported";

/// The static text of one movie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Movie {
    /// The bundle holding it.
    pub bundle: PathBuf,
    /// Its entry name.
    pub entry: String,
    /// Static text characters.
    pub texts: usize,
    /// Their records.
    pub records: usize,
    /// The records the game cannot draw.
    pub bad: usize,
    /// The first undrawable record: character id and why.
    pub first: Option<String>,
    /// The movie could not be read as a `BIGF` of `.apt` and `.const`.
    pub unreadable: Option<String>,
}

/// The movies of one bundle (none when its header lists no `SwfMovie`).
///
/// # Errors
/// The bundle cannot be read.
pub fn scan_bundle(path: &Path) -> Result<Vec<Movie>, String> {
    let types = crate::verify_module::entry_types(path)?;
    if !types.iter().any(|(_, t)| t == "SwfMovie") {
        return Ok(Vec::new());
    }
    let (_, entries) = read_fbrb(path)?;
    Ok(entries
        .iter()
        .filter(|e| e.type_name == "SwfMovie" && !e.data.is_empty())
        .map(|e| movie(path, &e.name, &e.data))
        .collect())
}

fn movie(bundle: &Path, entry: &str, data: &[u8]) -> Movie {
    let mut m = Movie {
        bundle: bundle.to_path_buf(),
        entry: entry.to_owned(),
        texts: 0,
        records: 0,
        bad: 0,
        first: None,
        unreadable: None,
    };
    match opfor_apt::stext::check(data) {
        Ok(rep) => {
            m.texts = rep.texts;
            m.records = rep.records;
            m.bad = rep.bad.len();
            m.first = rep.bad.first().map(|b| format!("character {}: {}", b.character, b.why));
        }
        Err(e) => m.unreadable = Some(e),
    }
    m
}

fn walk(dir: &Path, include_staging: bool, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut items: Vec<_> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .collect();
    items.sort_by_key(fs::DirEntry::file_name);
    for it in items {
        let p = it.path();
        let ft = it.file_type().map_err(|e| format!("{}: {e}", p.display()))?;
        if ft.is_dir() {
            if include_staging || !it.file_name().eq_ignore_ascii_case(STAGING_DIR) {
                walk(&p, include_staging, out)?;
            }
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("fbrb")) {
            out.push(p);
        }
    }
    Ok(())
}

/// Every movie of the bundles under `dir` (or of `dir` itself, a bundle).
///
/// # Errors
/// A folder or bundle cannot be read.
pub fn scan_dir(dir: &Path, include_staging: bool) -> Result<Vec<Movie>, String> {
    let mut bundles = Vec::new();
    if dir.is_file() {
        bundles.push(dir.to_path_buf());
    } else {
        walk(dir, include_staging, &mut bundles)?;
    }
    let mut out = Vec::new();
    for b in bundles {
        out.extend(scan_bundle(&b)?);
    }
    Ok(out)
}

/// The movies whose static text the game cannot draw.
pub fn failing(movies: &[Movie]) -> impl Iterator<Item = &Movie> {
    movies.iter().filter(|m| m.bad != 0)
}

/// Totals: movies, static text records, undrawable records.
#[must_use]
pub fn totals(movies: &[Movie]) -> (usize, usize, usize) {
    movies
        .iter()
        .fold((0, 0, 0), |(n, r, b), m| (n + 1, r + m.records, b + m.bad))
}

/// Setup's guard (install step `console-movies`): every installed console module's movies must draw.
///
/// `ported` names the console modules this install (re)ported; None: all of them (a full install or repair). A
/// module the install left alone (`install --only bf1943` and BFBC1's module) is still checked, but its undrawable
/// movies are a warning with the repair to run, not a refusal: this run did not write them and cannot fix them, and
/// refusing it would leave the era it did port half installed (round FIX-T7-UNINST: LIVE-TRAIN-7's `--only bf1943`
/// repair stopped on BFBC1's 79 movies from before APT-REPORT-01).
///
/// # Errors
/// A module this install ported has a movie with undrawable static text, or a bundle cannot be read.
pub fn guard(opfor: &Path, ported: Option<&[&str]>) -> Result<(), String> {
    let mut errors = Vec::new();
    for module in CONSOLE_MODULES {
        let dir = opfor.join("modules").join(module);
        if !dir.is_dir() {
            continue;
        }
        let movies = scan_dir(&dir, false)?;
        let (n, records, bad) = totals(&movies);
        println!("  [console-movies] {module}: {n} movies, {records} static text records, {bad} undrawable");
        if ported.is_some_and(|p| !p.contains(module)) {
            let left = failing(&movies).count();
            if left != 0 {
                println!(
                    "  [console-movies:WARN] {module}: {left} movie(s) with undrawable static text, not ported by this \
                     install (left as they were); re-port it with the pinned utility\\xenolith.exe: Setup repair, \
                     or `opfor-cli install --only {module} --repair`"
                );
            }
            continue;
        }
        for m in failing(&movies) {
            errors.push(format!(
                "{} {}: {} of {} static text records cannot be drawn ({})",
                m.bundle.display(),
                m.entry,
                m.bad,
                m.records,
                m.first.as_deref().unwrap_or("")
            ));
        }
    }
    if errors.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{} console movie(s) have static text the game cannot draw (converted by a xenolith without BF43-FIX-10); \
         re-port the era with the pinned utility\\xenolith.exe (Setup repair, or `opfor-cli install --only <era> \
         --repair`):\n  {}",
        errors.len(),
        errors.join("\n  ")
    ))
}

fn json_str(s: &str) -> String {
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

/// The movies as a JSON array (one object per movie).
#[must_use]
pub fn to_json(movies: &[Movie]) -> String {
    let rows: Vec<String> = movies
        .iter()
        .map(|m| {
            format!(
                "  {{\"bundle\": {}, \"entry\": {}, \"texts\": {}, \"records\": {}, \"bad\": {}, \"first\": {}, \"unreadable\": {}}}",
                json_str(&m.bundle.display().to_string()),
                json_str(&m.entry),
                m.texts,
                m.records,
                m.bad,
                m.first.as_deref().map_or("null".into(), json_str),
                m.unreadable.as_deref().map_or("null".into(), json_str),
            )
        })
        .collect();
    format!("[\n{}\n]\n", rows.join(",\n"))
}

/// `opfor-cli stext-check [--opfor <dir>] [--staging] [--json <file>] [<bundle or folder> ...]`: the static text of
/// every movie of the given bundles / folders, else of the install's console modules. Fails when one cannot be drawn.
pub fn cmd_stext_check(root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| root.to_path_buf());
    let staging = args.iter().any(|a| a == "--staging");
    let json = flag_val(args, "--json");
    let mut targets: Vec<PathBuf> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--opfor" | "--json" => i += 2,
            "--staging" => i += 1,
            a => {
                targets.push(PathBuf::from(a));
                i += 1;
            }
        }
    }
    if targets.is_empty() {
        targets = CONSOLE_MODULES
            .iter()
            .map(|m| opfor.join("modules").join(m))
            .filter(|d| d.is_dir())
            .collect();
    }
    let mut all = Vec::new();
    for t in &targets {
        let movies = scan_dir(t, staging)?;
        let (n, records, bad) = totals(&movies);
        println!(
            "{}: {n} movies, {records} static text records, {bad} undrawable",
            t.display()
        );
        for m in &movies {
            if m.bad != 0 {
                println!(
                    "  {} {}: {}/{} undrawable ({})",
                    m.bundle.display(),
                    m.entry,
                    m.bad,
                    m.records,
                    m.first.as_deref().unwrap_or("")
                );
            } else if let Some(e) = &m.unreadable {
                println!("  {} {}: not checked ({e})", m.bundle.display(), m.entry);
            }
        }
        all.extend(movies);
    }
    if let Some(j) = json {
        fs::write(&j, to_json(&all)).map_err(|e| format!("write {}: {e}", j.display()))?;
    }
    let (n, records, bad) = totals(&all);
    println!("total: {n} movies, {records} static text records, {bad} undrawable");
    if bad == 0 {
        Ok(())
    } else {
        Err(format!("{bad} static text records cannot be drawn"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bfbc1::{FbrbEntry, write_fbrb};

    struct Tmp(PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn tmp(tag: &str) -> Tmp {
        let d = std::env::temp_dir().join(format!("opfor_stext_guard_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        Tmp(d)
    }

    fn bundle(path: &Path, movie: Option<Vec<u8>>) {
        let mut entries = vec![FbrbEntry::new("menu/x.dbx", "<non-resource>", vec![1, 2, 3])];
        if let Some(m) = movie {
            entries.push(FbrbEntry::new("menu/main_root.res", "SwfMovie", m));
        }
        write_fbrb(path, 2, &entries, true).unwrap();
    }

    #[test]
    fn every_console_modules_movies_are_guarded_not_only_bf1943s_hud() {
        let t = tmp("guard");
        let m = |rel: &str| t.0.join("modules").join(rel);
        bundle(
            &m(r"bf1943\menu\hud\hud_multiplayer-00.fbrb"),
            Some(opfor_apt::stext::sample_res(false)),
        );
        bundle(&m(r"onslaught\levels\ons_mp_002\level-00.fbrb"), None);
        guard(&t.0, None).unwrap();
        // an old conversion anywhere in a console module (here BFBC1's main menu) is refused
        bundle(
            &m(r"bfbc1\menu\main\mainmenu-00.fbrb"),
            Some(opfor_apt::stext::sample_res(true)),
        );
        let e = guard(&t.0, None).unwrap_err();
        assert!(e.starts_with("1 console movie(s)"), "{e}");
        assert!(e.contains("mainmenu-00.fbrb menu/main_root.res: 1 of 1"), "{e}");
        // xenolith's raw output in `ported\` is staging, not served: the guard leaves it out, a scan may read it
        fs::remove_file(m(r"bfbc1\menu\main\mainmenu-00.fbrb")).unwrap();
        bundle(
            &m(r"bf1943\ported\dist\xenon\menu\main\mainmenu-00.fbrb"),
            Some(opfor_apt::stext::sample_res(true)),
        );
        guard(&t.0, None).unwrap();
        let all = scan_dir(&m("bf1943"), true).unwrap();
        assert_eq!(totals(&all), (2, 2, 1));
        // PC modules are not console data
        bundle(
            &m(r"bfbc2\menu\main\mainmenu-00.fbrb"),
            Some(opfor_apt::stext::sample_res(true)),
        );
        guard(&t.0, None).unwrap();
    }

    /// LIVE-TRAIN-7: `install --only bf1943` over an install whose BFBC1 module still holds movies converted before
    /// APT-REPORT-01 stopped at this step. The era it ports is guarded; the eras it leaves alone only warn.
    #[test]
    fn an_only_install_refuses_its_own_eras_movies_and_warns_on_the_others() {
        let t = tmp("only");
        let m = |rel: &str| t.0.join("modules").join(rel);
        bundle(
            &m(r"bf1943\menu\hud\hud_multiplayer-00.fbrb"),
            Some(opfor_apt::stext::sample_res(false)),
        );
        bundle(
            &m(r"bfbc1\menu\main\mainmenu-00.fbrb"),
            Some(opfor_apt::stext::sample_res(true)),
        );
        // a full install or repair: refused, BFBC1's movie named
        assert!(guard(&t.0, None).unwrap_err().contains("mainmenu-00.fbrb"));
        // --only bf1943: BFBC1's movie is not this install's, so not refused
        guard(&t.0, Some(&["bf1943"])).unwrap();
        // --only bfbc1 (the repair the warning names) is refused until it re-ports the movie
        assert!(guard(&t.0, Some(&["bfbc1"])).is_err());
        // the era ported with an old conversion is refused even when another era is left alone
        bundle(
            &m(r"bf1943\menu\hud\hud_multiplayer-00.fbrb"),
            Some(opfor_apt::stext::sample_res(true)),
        );
        let e = guard(&t.0, Some(&["bf1943"])).unwrap_err();
        assert!(
            e.starts_with("1 console movie(s)") && e.contains("hud_multiplayer-00.fbrb"),
            "{e}"
        );
        // --only vietnam ports no console era: every console module only warns
        guard(&t.0, Some(&[])).unwrap();
    }

    #[test]
    fn a_bundle_without_movies_is_read_from_its_header_only() {
        let t = tmp("header");
        let p = t.0.join("level-00.fbrb");
        bundle(&p, None);
        assert!(scan_bundle(&p).unwrap().is_empty());
        bundle(&p, Some(b"not a movie".to_vec()));
        let ms = scan_bundle(&p).unwrap();
        assert_eq!(ms.len(), 1);
        assert!(ms[0].unreadable.is_some() && ms[0].bad == 0);
        assert!(to_json(&ms).contains("\"unreadable\": \""));
    }
}
