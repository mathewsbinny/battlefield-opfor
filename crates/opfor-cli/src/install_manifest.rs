//! The era modules' `manifest.toml` writes through the ledger (round FIX-T5-UNINST).
//!
//! `write-manifests` installs each era's manifest under the era's owner (`opfor:bf1943`, ...). Four other writers
//! rewrote it with a plain file write: `era-tags` (BF1943 Vanilla's `kit_set` / `kit_count` lines, run by the
//! `era-tags-bf1943` step, `port-bf1943` and every `sync-cache`), the `sync-cache` step's BF1943 opt-out
//! (`toggle_bf1943`), the `vietnam-toggle` and `write-manifests` commands, and the map editor's install. Outside an
//! install step's capture nothing recorded the new bytes, so the ledger took our own write for an outside edit: the
//! next repair's `write-manifests` and `uninstall --era <era>` refused the file (live train 5: `modules/bf1943/
//! manifest.toml changed outside the ledger`).
//!
//! - [`write`]: every manifest writer goes through here. In a folder with a ledger, a manifest an owner holds is
//!   re-installed by the owner on top (`install_keep`: its prior and its other files kept), so its recorded hash is
//!   the new file's. A folder without a ledger (a checkout, a test tree) or a manifest nobody holds gets the plain
//!   write, as before (an install step's capture adopts it).
//! - [`record_own_writes`]: an install made before this round can hold such an unrecorded write. A drifted manifest
//!   whose bytes are exactly one our tools write ([`own_renders`]: `write-manifests`' text for the era, enabled or not,
//!   with or without `era-tags`' kit set lines) is restated by its owner before `write-manifests` and before an
//!   uninstall. Any other change is a genuine outside edit: left alone, so the ledger still refuses it.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use opfor_vfs::EraId;
use xenolith_ledger::ledger::Ledger;

use super::eras::top_of;

/// The note a manifest recorded late carries.
const RECORDED_LATE: &str = "written by opfor-cli outside the ledger before FIX-T5-UNINST: recorded";

/// The era modules' manifests (`modules/<slug>/manifest.toml`), every era with a module plus Onslaught.
#[must_use]
pub fn manifest_rels() -> Vec<String> {
    EraId::ALL
        .iter()
        .map(|e| e.slug())
        .chain(std::iter::once("onslaught"))
        .map(|slug| format!("modules/{slug}/manifest.toml"))
        .collect()
}

/// Every text our tools write as `rel` (a module manifest): `write-manifests`' for its era, enabled and not, each also
/// as `era-tags` leaves it (the era's kit set named). Empty for any other file.
#[must_use]
pub fn own_renders(rel: &str) -> Vec<Vec<u8>> {
    let low = rel.replace('\\', "/").to_ascii_lowercase();
    let Some(slug) = low
        .strip_prefix("modules/")
        .and_then(|r| r.strip_suffix("/manifest.toml"))
    else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    if slug == "onslaught" {
        out.extend([true, false].map(super::onslaught_manifest));
    }
    for era in EraId::ALL.iter().copied().filter(|e| e.slug() == slug) {
        for enabled in [true, false] {
            let text = crate::setup_bootstrap::render_era_manifest(era, enabled);
            if let Some(set) = era.kit_set().and_then(opfor_vfs::kitsets::by_id) {
                out.push(opfor_vfs::kitsets::with_manifest_kit_set(&text, &set));
            }
            out.push(text);
        }
    }
    out.into_iter().map(String::into_bytes).collect()
}

/// Restates `rel` under its owner when the file drifted from the owner's record AND its bytes are one of
/// [`own_renders`] (see the module docs). `dry_run`: says so, records nothing. Returns the line to report, None when
/// there was nothing to record (no owner, the file as recorded, missing, or a genuine outside edit).
///
/// # Errors
/// The ledger refused the restatement or could not be read.
pub fn record_own_write(led: &mut Ledger, opfor: &Path, rel: &str, dry_run: bool) -> Result<Option<String>, String> {
    let Some((top, Some(top_sha))) = top_of(led, rel)? else {
        return Ok(None);
    };
    let Ok(cur) = fs::read(opfor.join(rel)) else {
        return Ok(None);
    };
    if xenolith_ledger::sha256::hex(&cur) == top_sha || !own_renders(rel).contains(&cur) {
        return Ok(None);
    }
    if !dry_run {
        led.restate(&top, rel, true, None, RECORDED_LATE)
            .map_err(|e| format!("ledger restate {top}: {e}"))?;
    }
    Ok(Some(format!(
        "{top}: {rel} was written by opfor-cli outside the ledger: {} as {top}'s",
        if dry_run { "would be recorded" } else { "recorded" }
    )))
}

/// [`record_own_write`] for every module manifest. Returns the lines to report and the manifests recorded (or, in a
/// dry run, that would be).
///
/// # Errors
/// As [`record_own_write`].
pub fn record_own_writes(
    led: &mut Ledger,
    opfor: &Path,
    dry_run: bool,
) -> Result<(Vec<String>, BTreeSet<String>), String> {
    let mut lines = Vec::new();
    let mut rels = BTreeSet::new();
    for rel in manifest_rels() {
        if let Some(l) = record_own_write(led, opfor, &rel, dry_run)? {
            lines.push(l);
            rels.insert(rel);
        }
    }
    Ok((lines, rels))
}

/// Writes the module manifest `rel` (`modules/<slug>/manifest.toml`) as `bytes`, through the ledger when the folder
/// has one and an owner holds the file (see the module docs); `why` is the ledger note.
///
/// # Errors
/// The ledger refused the write (the file changed outside the ledger, or another owner's install sits on it: nothing
/// written), or the file could not be written.
pub fn write(opfor: &Path, rel: &str, bytes: &[u8], why: &str) -> Result<(), String> {
    let path = opfor.join(rel);
    let plain = || -> Result<(), String> {
        if let Some(p) = path.parent() {
            fs::create_dir_all(p).map_err(|e| format!("mkdir {}: {e}", p.display()))?;
        }
        xenolith_ledger::atomic::write(&path, &[bytes]).map_err(|e| format!("write {}: {e}", path.display()))
    };
    if !opfor.join("ledger").join("opfor").is_dir() {
        return plain();
    }
    let mut led = super::open_ledger(opfor)?;
    let Some((top, top_sha)) = top_of(&led, rel)? else {
        return plain();
    };
    let cur = fs::read(&path).ok();
    if cur.as_deref() == Some(bytes) {
        // the bytes our writer wants are there: recorded as the owner's if they are not yet
        if top_sha.as_deref() != Some(xenolith_ledger::sha256::hex(bytes).as_str()) {
            led.restate(&top, rel, true, None, RECORDED_LATE)
                .map_err(|e| format!("ledger restate {top}: {e}"))?;
        }
        return Ok(());
    }
    record_own_write(&mut led, opfor, rel, false)?;
    led.install_keep(&top, &[(rel.to_string(), bytes.to_vec())], false, why, false)
        .map_err(|e| format!("ledger install {top}: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live train 5's warm install: `modules\bf1943\manifest.toml` as our tools left it on 2026-12-06, outside the
    /// ledger (opfor:bf1943 recorded 234da8db..., 333 bytes; this file is c5018897..., 361 bytes).
    const TRAIN5_WARM_BF1943: &str = "# Generated by opfor-cli write-manifests (SETUP-G2)\r\n\
        id = \"bf1943\"\r\n\
        name = \"Battlefield 1943\"\r\n\
        era_order = 0\r\n\
        enabled = true\r\n\
        matchmaking_mod_id = \"PACIFIC\"\r\n\
        label = \"BFBC2143\"\r\n\
        accent_hex = \"#3ba6a8\"\r\n\
        menu_config = \"pacific_menuConfig\"\r\n\
        hud_config = \"pacific_hudConfig\"\r\n\
        game_tips = \"Menu/GameTips/pacific_GameTips\"\r\n\
        kit_count = 3\r\n\
        kit_set = \"bf1943-vanilla\"\r\n";

    #[test]
    fn the_train5_warm_manifest_is_one_of_ours() {
        assert_eq!(
            xenolith_ledger::sha256::hex(TRAIN5_WARM_BF1943.as_bytes()),
            "c5018897cea358cd211027541440286157e3ff6a728430c42f1f1f02ee7d9bbb",
            "the fixture is the warm install's file"
        );
        assert!(own_renders("modules/bf1943/manifest.toml").contains(&TRAIN5_WARM_BF1943.as_bytes().to_vec()));
        assert!(own_renders(r"modules\BF1943\manifest.toml").contains(&TRAIN5_WARM_BF1943.as_bytes().to_vec()));
    }

    #[test]
    fn a_typed_line_is_not_ours() {
        let edited = format!("{TRAIN5_WARM_BF1943}# my note\r\n");
        assert!(!own_renders("modules/bf1943/manifest.toml").contains(&edited.into_bytes()));
        assert!(own_renders("modules/bf1943/other.toml").is_empty());
        assert!(own_renders("cache/startup-00.fbrb").is_empty());
    }

    #[test]
    fn every_era_and_onslaught_has_its_renders() {
        for rel in manifest_rels() {
            let r = own_renders(&rel);
            assert!(r.len() >= 2, "{rel}: {}", r.len());
            assert!(
                r.iter().any(|b| String::from_utf8_lossy(b).contains("enabled = false")),
                "{rel}"
            );
        }
        assert!(manifest_rels().contains(&"modules/onslaught/manifest.toml".to_string()));
        assert!(manifest_rels().contains(&"modules/bf1943plus/manifest.toml".to_string()));
    }

    /// A folder without a ledger (a checkout, a test tree) gets the plain write, as before.
    #[test]
    fn without_a_ledger_the_write_is_plain() {
        let d = std::env::temp_dir().join(format!("opfor-manifest-plain-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        write(&d, "modules/vietnam/manifest.toml", b"id = \"vietnam\"\r\n", "test").unwrap();
        assert_eq!(
            fs::read(d.join("modules/vietnam/manifest.toml")).unwrap(),
            b"id = \"vietnam\"\r\n"
        );
        assert!(!d.join("ledger").exists());
        let _ = fs::remove_dir_all(&d);
    }
}
