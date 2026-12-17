//! Round ISK-2: the per-level cache's keys, versions, forced runs, final-state checks, and the own-stage source
//! tripwire. The game-tier proof (real ports on a scratch install) is `game_tier_port_cache` at the end (ignored).
use super::*;

struct Tmp(PathBuf);
impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn tmp(tag: &str) -> Tmp {
    let p = std::env::temp_dir().join(format!("opfor-isk2-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    Tmp(p)
}

const XEN_SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OWN_SHA: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// A contract like ISK-1b's clean release build, with `bump` raised by one and `extra` spliced in.
fn contract(clean: bool, bump: Option<&str>, no_cutoff: &[&str]) -> String {
    let ids = [
        "fbrb.container",
        "dbx.upgrade.bfbc1",
        "dbx.cutscene.bfbc1",
        "anim.tree",
        "texture.x360",
        "mesh",
        "havok.550",
        "terrain",
        "wave",
        "sound.template",
        "granny",
        "shaderdb.strip",
        "dedup.bfbc1",
        "register-level",
        "shaders.bfbc1-level",
        "xenos.hlsl",
        "streaming.xma",
        "hpd.upgrade",
        "sector-offsets",
        "apt.bigf",
        "port.inline",
    ];
    let sv: Vec<String> = ids
        .iter()
        .map(|id| format!("\"{id}\":{}", if Some(*id) == bump { 2 } else { 1 }))
        .collect();
    let nc: Vec<String> = no_cutoff.iter().map(|s| format!("\"{s}\"")).collect();
    format!(
        "{{\"schema\":\"xenolith-cli-contract/1\",\"contract_version\":1,\"stage_schema\":1,\"stage_versions\":{{{}}},\
         \"check_versions\":{{\"shadow-check\":1}},\"stage_no_early_cutoff\":[{}],\
         \"build\":{{\"git_rev\":\"b283e29c666746f1d54523f1ef4f624a93e58014\",\"clean\":{clean},\"exe_sha256\":\"{XEN_SHA}\"}}}}",
        sv.join(","),
        nc.join(",")
    )
}

fn clean() -> Versions {
    Versions::from_contract(Some(&contract(true, None, &[])), XEN_SHA, true, OWN_SHA)
}

fn group_inputs() -> GroupInputs {
    GroupInputs {
        level: "mp_harbour_day1".into(),
        common: "c".into(),
        shared: vec![("tex:startup".into(), "s".into())],
        ui_raw: vec![("raw:ui/multiplayer-00.fbrb".into(), "u".into())],
    }
}

/// Every key a level and the module have, from `v`.
fn all_keys(v: &Versions) -> BTreeMap<&'static str, String> {
    let g = group_inputs();
    BTreeMap::from([
        ("terrain", bundle_key(v, "terrain", "r1")),
        ("vo", bundle_key(v, "vo", "r2")),
        ("port", port_key(v, "r3", "exe", "tpl")),
        ("group", group_key(v, &g, "po", Some(b"desc"), "donors")),
        ("streaming", streaming_key(v, "r4", &[("w".into(), "h".into())])),
    ])
}

#[test]
fn a_key_is_its_parts_whatever_their_order_and_nothing_else() {
    let mut a = Key::new("k");
    a.put("x", "1").put("y", "2");
    let mut b = Key::new("k");
    b.put("y", "2").put("x", "1");
    assert_eq!(a.finish(), b.finish());
    b.put("y", "3");
    assert_ne!(a.finish(), b.finish());
    assert_ne!(Key::new("k").finish(), Key::new("j").finish());
    // no path, no mtime: the same content keyed from two installs gives one key
    let v = clean();
    assert_eq!(bundle_key(&v, "terrain", "r1"), bundle_key(&clean(), "terrain", "r1"));
    // one byte of a raw bundle is a different key
    assert_ne!(bundle_key(&v, "terrain", "r1"), bundle_key(&v, "terrain", "r2"));
}

#[test]
fn a_clean_contract_gives_stage_versions() {
    let v = clean();
    assert_eq!(v.xen("terrain"), "v1");
    assert_eq!(v.own("fn2-fix"), "v1");
    assert!(v.early_cutoff(PORT_FBRB_STAGES));
    // a stage this xenolith does not report is keyed on its exe
    assert_eq!(v.xen("no.such.stage"), format!("exe:{XEN_SHA}"));
    assert!(v.summary.contains("21 stage versions"), "{}", v.summary);
}

#[test]
fn a_dirty_old_or_unreadable_xenolith_is_keyed_on_its_exe() {
    let old = r#"{"schema":"xenolith-cli-contract/1","contract_version":1,"commands":["contract"]}"#;
    for c in [
        Some(contract(false, None, &[])),
        Some(old.to_owned()),
        Some("not json".to_owned()),
        None,
    ] {
        let v = Versions::from_contract(c.as_deref(), XEN_SHA, true, OWN_SHA);
        for id in PORT_FBRB_STAGES.iter().chain(CHAIN_STAGES).chain(STREAMING_STAGES) {
            assert_eq!(v.xen(id), format!("exe:{XEN_SHA}"), "{c:?}");
        }
        assert!(!v.early_cutoff(PORT_FBRB_STAGES), "{c:?}");
        // a new exe build is then a new key everywhere
        let w = Versions::from_contract(c.as_deref(), &XEN_SHA.replace('a', "c"), true, OWN_SHA);
        let (a, b) = (all_keys(&v), all_keys(&w));
        assert!(a.iter().all(|(k, x)| b[k] != *x), "{c:?}");
    }
}

#[test]
fn a_dirty_opfor_cli_keys_its_own_stages_on_its_exe() {
    let v = Versions::from_contract(Some(&contract(true, None, &[])), XEN_SHA, false, OWN_SHA);
    assert_eq!(v.own("fn2-fix"), format!("exe:{OWN_SHA}"));
    assert_eq!(v.xen("terrain"), "v1");
    let w = Versions::from_contract(Some(&contract(true, None, &[])), XEN_SHA, false, XEN_SHA);
    let (a, b) = (all_keys(&v), all_keys(&w));
    // every key has the in-place passes, so every key moves; the port step has none of opfor-cli's stages
    for (k, x) in &a {
        assert_eq!(b[k] == *x, *k == "port", "{k}");
    }
}

#[test]
fn a_stage_bump_moves_only_the_keys_that_use_it() {
    let base = all_keys(&clean());
    let bumped = |id: &str| {
        all_keys(&Versions::from_contract(
            Some(&contract(true, Some(id), &[])),
            XEN_SHA,
            true,
            OWN_SHA,
        ))
    };
    let moved = |id: &str| -> Vec<&'static str> {
        let b = bumped(id);
        base.iter().filter(|(k, v)| b[*k] != **v).map(|(k, _)| *k).collect()
    };
    // BC1-FIX-09's case: a port-fbrb stage moves every port-fbrb key, not the streaming bundle
    assert_eq!(moved("dbx.upgrade.bfbc1"), ["group", "port", "terrain", "vo"]);
    assert_eq!(moved("dedup.bfbc1"), ["group"]);
    assert_eq!(moved("shaders.bfbc1-level"), ["group"]);
    assert_eq!(moved("streaming.xma"), ["streaming"]);
    assert_eq!(moved("wave"), ["group", "port", "streaming", "terrain", "vo"]);
    assert!(moved("sector-offsets").is_empty());
}

#[test]
fn early_cutoff_honours_stage_no_early_cutoff() {
    let v = Versions::from_contract(Some(&contract(true, None, &["mesh"])), XEN_SHA, true, OWN_SHA);
    assert!(!v.early_cutoff(PORT_FBRB_STAGES));
    assert!(v.early_cutoff(STREAMING_STAGES));
}

#[test]
fn every_in_place_pass_is_in_every_level_key() {
    let posts: Vec<&str> = OWN_STAGES.iter().filter(|s| s.in_place).map(|s| s.id).collect();
    assert!(posts.contains(&"era-parity.bfbc1") && posts.contains(&"gm3-data") && posts.contains(&"fn2-fix"));
    assert!(
        OWN_STAGES.iter().all(|s| !s.convergent),
        "a convergent pass needs its proof first"
    );
    // a pass's version reaches every key but the port step's (each pass rewrites the level after the port)
    let v = clean();
    let mut k = Key::new("x");
    v.put_post_passes(&mut k);
    for id in posts {
        assert!(k.parts.contains_key(&format!("post:{id}")), "{id}");
    }
}

#[test]
fn own_stage_ids_are_unique_and_well_formed() {
    let mut seen = BTreeSet::new();
    for s in OWN_STAGES {
        assert!(seen.insert(s.id), "duplicate {}", s.id);
        assert!(s.version >= 1);
        assert!(
            s.id.starts_with(|c: char| c.is_ascii_lowercase())
                && s.id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-'),
            "{}",
            s.id
        );
        assert!(!s.sources.is_empty(), "{}", s.id);
    }
}

#[test]
fn rebuild_values_force_the_named_levels() {
    let v = |s: &[&str]| s.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    let f = Force::parse(&v(&["bfbc1:MP_Harbour_Day1, sp_01_greenacres"]), "bfbc1").unwrap();
    assert!(!f.all);
    assert!(f.hits("mp_harbour_day1") && f.hits("sp_01_greenacres") && !f.hits("sp_03_crossroads"));
    assert!(Force::parse(&v(&["bfbc1"]), "bfbc1").unwrap().all);
    assert!(Force::parse(&v(&["all"]), "bfbc1").unwrap().all);
    // another era's levels do not force BFBC1's
    assert_eq!(
        Force::parse(&v(&["bf1943:wake_island_s"]), "bfbc1").unwrap(),
        Force::default()
    );
    assert!(Force::parse(&v(&["bc1"]), "bfbc1").is_err());
    assert!(Force::parse(&v(&["bfbc1:"]), "bfbc1").is_err());
    let args = v(&["--levels", "a", "--rebuild", "bfbc1:a", "--rebuild", "bfbc1:streaming"]);
    assert_eq!(rebuild_values(&args), ["bfbc1:a", "bfbc1:streaming"]);
    let f = Force::parse(&rebuild_values(&args), "bfbc1").unwrap();
    assert!(f.hits("a") && f.hits("streaming"));
}

#[test]
fn a_skip_needs_every_output_as_recorded() {
    let t = tmp("finals");
    let m = &t.0;
    fs::create_dir_all(m.join("levels").join("l").join("ui")).unwrap();
    fs::write(m.join("levels/l/level-00.fbrb"), b"level").unwrap();
    fs::write(m.join("levels/l/ui/multiplayer-00.fbrb"), b"ui").unwrap();
    let rels = vec![
        "levels/l/level-00.fbrb".to_owned(),
        "levels/l/ui/multiplayer-00.fbrb".to_owned(),
        "levels/l/loader-00.fbrb".to_owned(),
    ];
    let rec = SubRec {
        key: "k".into(),
        outputs: hash_outputs(m, &rels).unwrap(),
        ..SubRec::default()
    };
    // a missing output is not recorded; the existing ones are
    assert_eq!(rec.outputs.len(), 2);
    assert!(finals_ok(&rec, m));
    // an outside writer (a hand edit, a restored backup) re-runs the level
    fs::write(m.join("levels/l/ui/multiplayer-00.fbrb"), b"uI").unwrap();
    assert!(!finals_ok(&rec, m));
    fs::write(m.join("levels/l/ui/multiplayer-00.fbrb"), b"ui").unwrap();
    assert!(finals_ok(&rec, m));
    fs::remove_file(m.join("levels/l/level-00.fbrb")).unwrap();
    assert!(!finals_ok(&rec, m));
    assert!(!finals_ok(&SubRec::default(), m));
}

#[test]
fn the_cache_file_round_trips_and_another_schema_is_ignored() {
    let t = tmp("file");
    let mut c = LevelCache::load(&t.0);
    assert!(c.eras.is_empty());
    let rec = SubRec {
        key: "k".into(),
        outputs: BTreeMap::from([("levels/l/level-00.fbrb".into(), "h".into())]),
        port_key: Some("p".into()),
        port_out_sha256: Some("o".into()),
        desc_sha256: Some("d".into()),
        settled: true,
        timings_ms: BTreeMap::from([("dedup".into(), 12)]),
    };
    c.set_sub("bfbc1", "l", "group", rec.clone());
    c.save(&t.0).unwrap();
    let back = LevelCache::load(&t.0);
    assert_eq!(back.sub("bfbc1", "l", "group"), Some(&rec));
    let text = fs::read_to_string(LevelCache::path(&t.0)).unwrap();
    assert!(text.contains(SCHEMA));
    fs::write(LevelCache::path(&t.0), text.replace(SCHEMA, "opfor-level-cache/0")).unwrap();
    assert!(LevelCache::load(&t.0).eras.is_empty());
}

#[test]
fn the_memo_hashes_a_source_once_and_again_when_it_changes() {
    let t = tmp("memo");
    let f = t.0.join("src.bin");
    fs::write(&f, b"one").unwrap();
    let mut c = LevelCache::load(&t.0);
    let h1 = c.memo_file(&f).unwrap();
    assert_eq!(h1, sha_bytes(b"one"));
    assert_eq!(c.memo.len(), 1);
    fs::write(&f, b"three").unwrap();
    let h2 = c.memo_file(&f).unwrap();
    assert_eq!(h2, sha_bytes(b"three"));
    // the old stamp's entry is gone
    assert_eq!(c.memo.len(), 1);
    assert_eq!(c.memo_file(&t.0.join("nope")).unwrap(), "missing");
    // a range of a file (an ISO entry): its own entry beside the whole file's
    let r = c.memo_range(&f, 1, 3).unwrap();
    assert_eq!(r, sha_bytes(b"hre"));
    assert_eq!(sha_range(&f, 1, 3).unwrap(), r);
    assert_eq!(c.memo.len(), 2);
    assert!(sha_range(&f, 4, 3).is_err());
}

#[test]
fn install_records_the_final_state_of_current_levels_only() {
    let t = tmp("refresh");
    let opfor = &t.0;
    let m = opfor.join("modules").join("bfbc1");
    for lv in ["a", "b"] {
        fs::create_dir_all(m.join("levels").join(lv)).unwrap();
        fs::write(m.join("levels").join(lv).join("level-00.fbrb"), lv.as_bytes()).unwrap();
    }
    let mut c = LevelCache::load(opfor);
    for lv in ["a", "b"] {
        let rel = format!("levels/{lv}/level-00.fbrb");
        c.set_sub(
            "bfbc1",
            lv,
            "group",
            SubRec {
                key: "k".into(),
                outputs: hash_outputs(&m, &[rel]).unwrap(),
                settled: true,
                ..SubRec::default()
            },
        );
    }
    c.save(opfor).unwrap();
    assert_eq!(
        verified_bfbc1_levels(opfor),
        BTreeSet::from(["a".to_owned(), "b".to_owned()])
    );
    // an install pass rewrites both; a hand edit had changed b before the install (so b is not current)
    fs::write(m.join("levels/b/level-00.fbrb"), b"hand").unwrap();
    let current = verified_bfbc1_levels(opfor);
    assert_eq!(current, BTreeSet::from(["a".to_owned()]));
    fs::write(m.join("levels/a/level-00.fbrb"), b"a+pass").unwrap();
    fs::write(m.join("levels/b/level-00.fbrb"), b"hand+pass").unwrap();
    assert_eq!(refresh_finals(opfor, &current).unwrap(), 1);
    assert_eq!(verified_bfbc1_levels(opfor), BTreeSet::from(["a".to_owned()]));
}

/// Read the lock's `stage <id> <version> <sha256>` lines.
fn lock_lines(text: &str) -> BTreeMap<String, (u32, String)> {
    text.lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            (w.next() == Some("stage")).then_some(())?;
            let id = w.next()?.to_owned();
            let v = w.next()?.parse().ok()?;
            Some((id, (v, w.next()?.to_owned())))
        })
        .collect()
}

/// A source file's text as the tripwire hashes it: `\n` line ends, no `///` / `//!` lines, no trailing top-level
/// `#[cfg(test)] mod` (tests do not change output).
fn normalized(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let lines: Vec<&str> = text.lines().collect();
    let mut end = lines.len();
    for (i, l) in lines.iter().enumerate() {
        if *l == "#[cfg(test)]"
            && lines[i + 1..]
                .iter()
                .find(|n| !n.starts_with("#["))
                .is_some_and(|n| n.starts_with("mod "))
        {
            end = i;
            break;
        }
    }
    lines[..end]
        .iter()
        .filter(|l| {
            let t = l.trim_start();
            !t.starts_with("///") && !t.starts_with("//!")
        })
        .fold(String::new(), |mut s, l| {
            s.push_str(l);
            s.push('\n');
            s
        })
}

fn stage_source_hash(crate_dir: &Path, s: &OwnStage) -> String {
    let mut files: Vec<&str> = s.sources.to_vec();
    files.sort_unstable();
    let mut k = Key::new("own-stage-sources");
    for f in files {
        let text = fs::read_to_string(crate_dir.join(f)).unwrap_or_else(|e| panic!("{}: {f}: {e}", s.id));
        k.put(f, sha_bytes(normalized(&text).as_bytes()));
    }
    k.finish()
}

/// The source tripwire (design §2.5 layer 2, for opfor-cli's own stages): a stage's source changed while its version
/// did not fails, until the change is recorded with `OPFOR_UPDATE_STAGE_LOCK=1` (which writes an explicit
/// `no-output-change` line for the merge to see) or the stage is bumped.
#[test]
fn own_stage_sources_match_the_lock() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lock_path = crate_dir.join("tests").join("data").join("own_stage_sources.lock");
    let text = fs::read_to_string(&lock_path).unwrap_or_default();
    let lock = lock_lines(&text);
    let mut problems = Vec::new();
    let mut fresh: Vec<String> = Vec::new();
    let mut notes: Vec<String> = text
        .lines()
        .filter(|l| l.starts_with("no-output-change:"))
        .map(str::to_owned)
        .collect();
    for s in OWN_STAGES {
        let h = stage_source_hash(crate_dir, s);
        match lock.get(s.id) {
            None => problems.push(format!("stage {} is not in the lock", s.id)),
            Some((v, _)) if *v > s.version => problems.push(format!("stage {} went down from v{v}", s.id)),
            Some((v, old)) if *v == s.version && *old != h => {
                problems.push(format!(
                    "stage {} sources changed under v{v}: bump its version (level_cache::OWN_STAGES) or record \
                     no-output-change with OPFOR_UPDATE_STAGE_LOCK=1",
                    s.id
                ));
                notes.push(format!("no-output-change: {} v{v} {}", s.id, &h[..12]));
            }
            Some((v, _)) if *v < s.version => notes.retain(|n| !n.starts_with(&format!("no-output-change: {} ", s.id))),
            _ => {}
        }
        fresh.push(format!("stage {} {} {h}", s.id, s.version));
    }
    for id in lock.keys() {
        if !OWN_STAGES.iter().any(|s| s.id == id) {
            problems.push(format!("the lock names {id}, which is not a stage"));
        }
    }
    if std::env::var("OPFOR_UPDATE_STAGE_LOCK").is_ok_and(|v| v == "1") {
        let mut out = String::from(
            "# opfor-cli's own stage sources (level_cache::OWN_STAGES): `stage <id> <version> <sha256>`.\n\
             # Written by OPFOR_UPDATE_STAGE_LOCK=1 cargo test -p opfor-cli own_stage_sources; a\n\
             # `no-output-change` line records a source change that keeps the stage's output.\n",
        );
        for l in fresh.iter().chain(&notes) {
            out.push_str(l);
            out.push('\n');
        }
        fs::create_dir_all(lock_path.parent().unwrap()).unwrap();
        fs::write(&lock_path, out).unwrap();
        return;
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn the_tripwire_ignores_docs_and_tests_but_not_code() {
    let a = "//! m\nfn f() {}\n/// d\nfn g() {}\n#[cfg(test)]\nmod tests {\n    fn t() {}\n}\n";
    let b =
        "//! changed\r\nfn f() {}\r\n/// other\r\nfn g() {}\r\n#[cfg(test)]\r\nmod tests {\r\n    fn u() {}\r\n}\r\n";
    assert_eq!(normalized(a), normalized(b));
    assert_ne!(normalized(a), normalized(&a.replace("fn g", "fn h")));
    // a cfg(test) item that is not a module is code
    let c = "#[cfg(test)]\nfn only_in_tests() {}\nfn f() {}\n";
    assert!(normalized(c).contains("fn f()"));
}

/// A reader that hands out one byte per `read`.
struct Trickle<'a>(&'a [u8]);
impl Read for Trickle<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let Some((first, rest)) = self.0.split_first() else {
            return Ok(0);
        };
        if buf.is_empty() {
            return Ok(0);
        }
        buf[0] = *first;
        self.0 = rest;
        Ok(1)
    }
}

#[test]
fn short_reads_hash_like_one_buffer() {
    let data: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
    let want = sha_bytes(&data);
    assert_eq!(sha_stream(&mut Trickle(&data), None, Path::new("t")).unwrap(), want);
    assert_eq!(
        sha_stream(&mut Trickle(&data), Some(1000), Path::new("t")).unwrap(),
        sha_bytes(&data[..1000])
    );
    assert!(sha_stream(&mut Trickle(&data[..10]), Some(11), Path::new("t")).is_err());
    // the ledger hasher's partial-update fault this works around (xenolith 99d36ad / b283e29): two short updates
    // lose the first one's bytes
    let mut s = Sha256::default();
    s.update(b"ab");
    s.update(b"c");
    assert_ne!(
        s.hexdigest(),
        sha_bytes(b"abc"),
        "fixed upstream: sha_stream's whole-block rule can go"
    );
}
