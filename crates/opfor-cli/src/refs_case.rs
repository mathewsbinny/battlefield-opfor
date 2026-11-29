//! `opfor-cli console-refs-case [--check] [--opfor <dir>] [--era bfbc1[,bf1943]] [<bundle.fbrb>...]`: the converted
//! console partitions' references in DICE's PC form, lower case (round FIX7b, VR3's B1).
//!
//! DICE's PC data writes every `ref` value lower case: a local reference is a lower-case GUID, an external one a
//! lower-case partition path ending in a lower-case GUID (suite spec REF-FORM-2: 6,383,103 local and 1,646,007
//! external references of the level corpus, no other form), while instance GUIDs stay upper case. BFBC1's Xbox 360
//! data writes its references upper case (`250DA03C-...`, `Levels/SP_01_GreenAcres/Materials_Xenon/D1CBE90B-...`),
//! and the BFBC1 port kept them. The PC loader then resolves none of them: every one of SP_01's 7,577
//! `LevelData.Objects` reads null at run time (levelfix's `lf.vo.vo_walk` / `lf.vo.sp_level_walk_guard` skip 7,577
//! each), and the AI level load's terrain search (0x547FD0, called from 0x574FB0) reads the first null object at
//! 0x547FFB. Onslaught's and the PC's own levels (lower case) resolve.
//!
//! The port now lowers every reference of every partition it writes; this command repairs an install ported before.
//! Only `ref` attributes change (instance GUIDs, `primaryInstance`, texts and names keep their case), so it is safe to
//! run again: a bundle whose references are all lower case already is left alone. `--check` only reports.

use std::fs;
use std::path::{Path, PathBuf};

use x360_frostbite::dbx::edit::EditDbx;

use crate::bfbc1::{FbrbEntry, flag_val, read_fbrb, write_fbrb};

/// A `ref` value that is not DICE's lower-case form (`null` is already the PC's).
fn needs_lowering(r: &[u8]) -> bool {
    r.iter().any(u8::is_ascii_uppercase) && !r.eq_ignore_ascii_case(b"null")
}

/// The partition with every reference lower case: `Ok(None)` when it has none to change (or is not a binary
/// partition), else the rewritten bytes and the number of references lowered.
pub fn lower_refs(dbx: &[u8]) -> Result<Option<(Vec<u8>, usize)>, String> {
    let mut d = match EditDbx::parse(dbx) {
        Ok(d) if d.is_binary() => d,
        _ => return Ok(None),
    };
    let mut todo = Vec::new();
    for &root in d.roots() {
        for n in d.walk(root) {
            if let Some(r) = d.attr(n, b"ref")
                && needs_lowering(r)
            {
                todo.push((n, r.to_ascii_lowercase()));
            }
        }
    }
    if todo.is_empty() {
        return Ok(None);
    }
    for (n, r) in &todo {
        d.set_ref(*n, r).map_err(|e| format!("dbx: {e}"))?;
    }
    let out = d.write().map_err(|e| format!("dbx: {e}"))?;
    Ok(Some((out, todo.len())))
}

/// Lower the references of one bundle's partitions in place: (partitions changed, references lowered).
pub(crate) fn lower_entries(entries: &mut [FbrbEntry], label: &str) -> (usize, usize) {
    let (mut parts, mut refs) = (0, 0);
    for e in entries
        .iter_mut()
        .filter(|e| e.name.to_ascii_lowercase().ends_with(".dbx"))
    {
        match lower_refs(&e.data) {
            Ok(Some((bytes, n))) => {
                e.data = bytes;
                parts += 1;
                refs += n;
            }
            Ok(None) => {}
            Err(err) => println!(
                "[refs-case] {label}:{}: not read ({err}) - left as it is",
                e.name
            ),
        }
    }
    (parts, refs)
}

fn bundles_under(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            bundles_under(&p, out);
        } else if p
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("fbrb"))
        {
            out.push(p);
        }
    }
}

/// Repair every bundle of `bundles`; returns the references lowered.
pub fn fix_bundles(bundles: &[PathBuf], check: bool) -> Result<usize, String> {
    let (mut parts, mut refs, mut written, mut touched) = (0, 0, 0, 0);
    for b in bundles {
        // only the header first: a bundle without partitions (the 2 GB streaming bundle) is never read whole
        match x360_frostbite::fbrb::entries_path(b) {
            Ok(h)
                if !h
                    .entries
                    .iter()
                    .any(|e| e.name.to_ascii_lowercase().ends_with(".dbx")) =>
            {
                continue;
            }
            Ok(_) => {}
            Err(e) => {
                println!("[refs-case] {}: not a bundle ({e}) - skipped", b.display());
                continue;
            }
        }
        let (ver, mut entries) = match read_fbrb(b) {
            Ok(x) => x,
            Err(e) => {
                println!("[refs-case] {}: not a bundle ({e}) - skipped", b.display());
                continue;
            }
        };
        let (p, r) = lower_entries(&mut entries, &b.display().to_string());
        if p > 0 {
            println!(
                "[refs-case] {}: {r} reference(s) in {p} partition(s) lowered",
                b.display()
            );
            parts += p;
            refs += r;
            touched += 1;
            if !check {
                write_fbrb(b, ver, &entries, true)?;
                written += 1;
            }
        }
    }
    println!(
        "[refs-case] {} bundle(s): {refs} upper-case reference(s) in {parts} partition(s) of {touched} bundle(s); {}",
        bundles.len(),
        if check {
            "--check: nothing written".to_string()
        } else {
            format!("{written} bundle(s) rewritten")
        }
    );
    Ok(refs)
}

pub fn cmd_console_refs_case(default_root: &Path, args: &[String]) -> Result<(), String> {
    let check = args.iter().any(|a| a == "--check");
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let eras: Vec<String> = flag_val(args, "--era")
        .map(|v| {
            v.to_string_lossy()
                .split(',')
                .map(|s| s.trim().to_ascii_lowercase())
                .collect()
        })
        .unwrap_or_else(|| vec!["bfbc1".into()]);
    let mut bundles: Vec<PathBuf> = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
            continue;
        }
        if a == "--opfor" || a == "--era" {
            skip = true;
        } else if !a.starts_with("--") {
            bundles.push(PathBuf::from(a));
        }
    }
    if bundles.is_empty() {
        for era in &eras {
            bundles_under(&opfor.join("modules").join(era), &mut bundles);
        }
        bundles.sort();
    }
    fix_bundles(&bundles, check).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from_xml(xml: &str) -> Vec<u8> {
        crate::dbxio::import_new(xml, &[]).expect("xml")
    }

    fn to_xml(data: &[u8]) -> String {
        crate::dbxio::to_xml(data).expect("dbx")
    }

    // BFBC1's Xbox form: upper-case local and external references
    const XBOX: &str = r#"<?xml version="1.0"?>
<partition guid="A97029C1-88C4-45BF-AB54-5BF704A9B896" primaryInstance="4C42C203-C7C4-491E-B4A0-E1070551AC75" exportMode="All">
	<instance guid="4C42C203-C7C4-491E-B4A0-E1070551AC75" type="GameSharedResources.LevelData" id="SP_01_GreenAcres">
		<field name="Name">Levels/SP_01_GreenAcres</field>
		<array name="Objects">
			<item ref="250DA03C-32F6-40DB-9BD4-E11D6F050470" />
			<item ref="null" />
		</array>
		<field ref="Levels/SP_01_GreenAcres/Materials_Xenon/D1CBE90B-D5B9-4161-B517-8D0259034605" name="MaterialGrid" />
	</instance>
	<instance guid="250DA03C-32F6-40DB-9BD4-E11D6F050470" type="GameSharedResources.TerrainEntityData">
		<field name="Name">Terrain</field>
	</instance>
</partition>
"#;

    #[test]
    fn references_become_dices_lower_case_form_and_nothing_else_changes() {
        let (out, n) = lower_refs(&from_xml(XBOX)).unwrap().expect("changed");
        assert_eq!(n, 2, "the local and the external reference; null is left");
        let xml = to_xml(&out);
        assert!(xml.contains(r#"ref="250da03c-32f6-40db-9bd4-e11d6f050470""#));
        assert!(xml.contains(
            r#"ref="levels/sp_01_greenacres/materials_xenon/d1cbe90b-d5b9-4161-b517-8d0259034605""#
        ));
        assert!(xml.contains(r#"ref="null""#));
        // instance GUIDs, the primary instance, ids and texts keep their case (DICE's instance GUIDs are upper case)
        assert!(xml.contains(r#"<instance guid="250DA03C-32F6-40DB-9BD4-E11D6F050470""#));
        assert!(xml.contains(r#"primaryInstance="4C42C203-C7C4-491E-B4A0-E1070551AC75""#));
        assert!(xml.contains("Levels/SP_01_GreenAcres</field>"));
        assert!(xml.contains(r#"id="SP_01_GreenAcres""#));
        // idempotent
        assert!(lower_refs(&out).unwrap().is_none());
    }

    #[test]
    fn a_pc_partition_and_a_non_dbx_are_left() {
        let pc = from_xml(
            &XBOX
                .to_ascii_lowercase()
                .replace("<instance guid=\"4c42c203", "<instance guid=\"4C42C203"),
        );
        assert!(lower_refs(&pc).unwrap().is_none());
        assert!(lower_refs(b"not a partition").unwrap().is_none());
    }

    /// `OPFOR_REFS_BUNDLE=<installed level-00.fbrb>`: after the repair no reference of the bundle has an upper-case
    /// letter and every local reference names an instance of its partition (case ignored). Nothing is written.
    #[test]
    fn real_bundle() {
        let Some(p) = std::env::var_os("OPFOR_REFS_BUNDLE") else {
            return;
        };
        let (_, mut entries) = read_fbrb(Path::new(&p)).unwrap();
        let (parts, refs) = lower_entries(&mut entries, "test");
        eprintln!("{parts} partition(s), {refs} reference(s) lowered");
        for e in entries
            .iter()
            .filter(|e| e.name.to_ascii_lowercase().ends_with(".dbx"))
        {
            let Ok(d) = EditDbx::parse(&e.data) else {
                continue;
            };
            if !d.is_binary() {
                continue;
            }
            let guids: std::collections::HashSet<Vec<u8>> = d
                .instances()
                .into_iter()
                .filter_map(|i| d.attr(i, b"guid").map(<[u8]>::to_ascii_lowercase))
                .collect();
            for &root in d.roots() {
                for n in d.walk(root) {
                    if let Some(r) = d.attr(n, b"ref") {
                        assert!(
                            !needs_lowering(r),
                            "{}: {}",
                            e.name,
                            String::from_utf8_lossy(r)
                        );
                        if r.len() == 36 && !r.contains(&b'/') {
                            assert!(
                                guids.contains(r),
                                "{}: dangling {}",
                                e.name,
                                String::from_utf8_lossy(r)
                            );
                        }
                    }
                }
            }
        }
    }
}
