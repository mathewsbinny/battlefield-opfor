//! BF1943 Pacific kit portraits (`CV10b`/`CV10c`) and BFBC1 3D minimap scene validation (`MMAP1`/`MMAP2`),
//! split out of `era_parity.rs` for modularity.

use std::path::Path;

use crate::bfbc1::{FbrbEntry, read_fbrb, write_fbrb};
use crate::era_parity::{deterministic_guid, upsert_fbrb};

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
    type CropRect = (usize, usize, usize, usize);
    const KITS: &[(&str, &str, CropRect)] = &[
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

    let (aw_ver, mut aw_entries) = read_fbrb(&awards)?;
    let mut written = 0usize;
    for &(pac_key, nam_key, rect) in KITS {
        let Some(tex) = crop_bc3_kit_portrait(&atlas.data, rect) else {
            continue;
        };
        let pac_res = format!("awards/images/kitselection/pacific/{pac_key}.res");
        let nam_res = format!("awards/images/kitselection/vietnam/{nam_key}.res");
        upsert_fbrb(
            &mut aw_entries,
            pac_res,
            "ITexture".into(),
            0x10000,
            tex.clone(),
        );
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
                    .find(['"', '<', ' ', '\t', '\r', '\n'])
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
            errors.push(
                "menu/minimap/icons_data.dbx still contains unconverted BF1943 icon classes".into(),
            );
        }
        // BF43-FIX-10: a static text record the game cannot draw crashes it at 0x01305620 / 0x012F9CF2 (a console
        // movie converted by xenolith before BF43-FIX-10; the fix is a re-port, not a patch of the output)
        if e.type_name == "SwfMovie"
            && let Ok(rep) = opfor_apt::stext::check(&e.data)
            && let Some(b) = rep.bad.first()
        {
            errors.push(format!(
                "{}: {} of {} static text records cannot be drawn (character {}: {}); re-port the BF1943 HUD with a xenolith that has BF43-FIX-10",
                e.name,
                rep.bad.len(),
                rep.records,
                b.character,
                b.why
            ));
        }
        if nl == "menu/hudconfig.dbx"
            && let Ok(xml) = crate::dbxio::to_xml(&e.data)
            && xml.contains("nam_hudConfig")
        {
            errors
                .push("menu/hudconfig.dbx still references Vietnam stand-in nam_hudConfig".into());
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
    fn bf43_fix_10_a_hud_movie_with_undrawable_static_text_is_refused() {
        let with = |res: Vec<u8>| {
            vec![
                FbrbEntry::new("menu/hud_root.res", "SwfMovie", vec![1]),
                FbrbEntry::new("menu/hud_root.dbx", "<non-resource>", vec![1]),
                FbrbEntry::new("menu/minimap/icons_data.dbx", "<non-resource>", vec![1]),
                FbrbEntry::new("menu/hud_crosshair.res", "SwfMovie", res),
            ]
        };
        assert!(validate_bf1943_hud_parity(&with(opfor_apt::stext::sample_res(false))).is_ok());
        let errs =
            validate_bf1943_hud_parity(&with(opfor_apt::stext::sample_res(true))).unwrap_err();
        assert_eq!(errs.len(), 1, "{errs:?}");
        assert!(
            errs[0]
                .starts_with("menu/hud_crosshair.res: 1 of 1 static text records cannot be drawn"),
            "{errs:?}"
        );
    }

    #[test]
    fn cv10b_crop_bc3_kit_portrait_preserves_header_and_blocks() {
        let mut atlas = vec![0u8; 92 + 524_288];
        let s_off = 92 + (116 * 128 + 35) * 16;
        atlas[s_off..s_off + 16].copy_from_slice(&[0xAB; 16]);
        let cropped = crop_bc3_kit_portrait(&atlas, (140, 464, 132, 200)).unwrap();
        assert_eq!(cropped.len(), 64 + 92 + 524_288);
        assert_eq!(&cropped[0..12], b"RES\x02ITexture");
        assert_eq!(
            u32::from_le_bytes(cropped[0x48..0x4C].try_into().unwrap()),
            2
        );
        assert_eq!(
            u32::from_le_bytes(cropped[0x50..0x54].try_into().unwrap()),
            512
        );
        assert_eq!(
            u32::from_le_bytes(cropped[0x54..0x58].try_into().unwrap()),
            1024
        );
        let d_off = 156 + (103 * 128 + 47) * 16;
        assert_eq!(&cropped[d_off..d_off + 16], &[0xAB; 16]);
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
            FbrbEntry::new(
                "Levels/SP_01_GreenAcres/UI/minimap/minimap_Mesh0-0.res",
                "RigidMeshSet",
                vec![1],
            ),
            FbrbEntry::new(
                "levels/sp_01_greenacres/ui/minimap/minimap_final.dbx",
                "<non-resource>",
                vec![1],
            ),
            FbrbEntry::new(
                "levels/sp_01_greenacres/ui/minimap/minimap_final/shaders.dbx",
                "<non-resource>",
                vec![1],
            ),
        ];
        assert_eq!(validate_bfbc1_3d_minimap_bundle(&entries), Ok(1));
    }
}
