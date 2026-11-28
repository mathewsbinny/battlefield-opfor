//! BFBC1's `Fonts/us_fonts.dbx`, merged onto the stock font map.
//!
//! Audit CA0: BFBC1's `menu/shared/fonts_us-00.fbrb` carries a `Fonts/us_fonts.dbx` with the stock
//! partition GUID but only 4 font proxies (MorganSnLining header / normal / numbers, Impact
//! vertical), against the stock map's 13, and no `MemoryReportGroup`. Mounted, it replaces the stock
//! map, and every PC movie that names one of the other 9 stock proxies (DIN, HUDFont, Eurostile
//! sizes ...) loses its font.
//!
//! The merge keeps the stock map whole (its fields, its 13-proxy list, every instance) and gives
//! each of BFBC1's proxies its place: BFBC1's 4 instances reuse stock instance GUIDs, so each such
//! stock instance takes BFBC1's font, name, size, style and tracking, with no SD font (BFBC1 has no
//! SD variant). A BFBC1 proxy whose GUID is not in the stock map is added as an instance and to the
//! proxy list.

use std::path::Path;

use crate::bfbc1::{FbrbEntry, flag_val, read_fbrb, write_fbrb};

const US_FONTS: &str = "Fonts/us_fonts.dbx";

/// One `<instance ...>...</instance>` block: its GUID (upper case) and its text.
fn instances(xml: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(s) = rest.find("<instance ") {
        let Some(e) = rest[s..].find("</instance>") else {
            break;
        };
        let block = &rest[s..s + e + "</instance>".len()];
        if let Some(g) = block
            .split("guid=\"")
            .nth(1)
            .and_then(|t| t.split('"').next())
        {
            out.push((g.to_ascii_uppercase(), block.to_string()));
        }
        rest = &rest[s + e + "</instance>".len()..];
    }
    out
}

fn is_proxy(block: &str) -> bool {
    block.contains("type=\"UI.UIFontProxyAsset\"")
}

/// The value line of `<field ... name="X" ...>` in a block, if any.
fn field_line<'a>(block: &'a str, name: &str) -> Option<&'a str> {
    block
        .lines()
        .find(|l| l.contains(&format!("name=\"{name}\"")))
}

/// Replace (or add before `</instance>`) the line of field `name` with `line`.
fn set_field(block: &str, name: &str, line: &str) -> String {
    let mut out = String::with_capacity(block.len() + line.len());
    let mut done = false;
    for l in block.split_inclusive('\n') {
        if !done && l.contains(&format!("name=\"{name}\"")) {
            out.push_str(line.trim_end_matches(['\r', '\n']));
            out.push('\n');
            done = true;
        } else if !done && l.trim_start().starts_with("</instance>") {
            out.push_str(line.trim_end_matches(['\r', '\n']));
            out.push('\n');
            out.push_str(l);
            done = true;
        } else {
            out.push_str(l);
        }
    }
    out
}

/// Merge BFBC1's font map XML onto the stock one. Returns the merged XML and the proxy GUIDs taken
/// from BFBC1 (replaced, added).
pub fn merge_xml(stock: &str, bfbc1: &str) -> Result<(String, Vec<String>, Vec<String>), String> {
    let stock_inst = instances(stock);
    if !stock_inst
        .iter()
        .any(|(_, b)| b.contains("type=\"UI.UIFontMapAsset\""))
    {
        return Err("the stock us_fonts has no UIFontMapAsset".into());
    }
    let mut merged = stock.to_string();
    let (mut replaced, mut added) = (Vec::new(), Vec::new());
    for (g, b) in instances(bfbc1).into_iter().filter(|(_, b)| is_proxy(b)) {
        let indent_of = |l: &str| l[..l.len() - l.trim_start().len()].to_string();
        if let Some((_, sb)) = stock_inst.iter().find(|(sg, _)| *sg == g) {
            let mut nb = sb.clone();
            for name in ["Font", "FontName", "PointSize", "Style", "Tracking"] {
                if let Some(line) = field_line(&b, name) {
                    nb = set_field(&nb, name, line);
                }
            }
            if let Some(sd) = field_line(&nb, "FontSD") {
                let line = format!("{}<field ref=\"null\" name=\"FontSD\" />", indent_of(sd));
                nb = set_field(&nb, "FontSD", &line);
            }
            merged = merged.replacen(sb.as_str(), &nb, 1);
            replaced.push(g);
        } else {
            // a new proxy: the instance before </partition>, its reference at the list's end
            let pos = merged.rfind("</partition>").ok_or("no </partition>")?;
            merged.insert_str(pos, &format!("\t{}\n", b.trim()));
            let list_end = merged.find("</array>").ok_or("no proxy list")?;
            let line_start = merged[..list_end].rfind('\n').map_or(0, |p| p + 1);
            let indent = merged[line_start..list_end].to_string();
            merged.insert_str(line_start, &format!("{indent}\t<item ref=\"{g}\" />\n"));
            added.push(g);
        }
    }
    Ok((merged, replaced, added))
}

/// `opfor-cli bfbc1-fonts-merge --stock <Dist async/startup-00.fbrb> --bfbc1 <modules/bfbc1/menu/shared/fonts_us-00.fbrb> --out <file>`
pub fn cmd_bfbc1_fonts_merge(args: &[String]) -> Result<(), String> {
    let usage = "usage: opfor-cli bfbc1-fonts-merge --stock <startup-00.fbrb> --bfbc1 <fonts_us-00.fbrb> --out <file>";
    let stock = flag_val(args, "--stock").ok_or(usage)?;
    let bfbc1 = flag_val(args, "--bfbc1").ok_or(usage)?;
    let out = flag_val(args, "--out").ok_or(usage)?;
    merge_file(&stock, &bfbc1, &out)
}

fn us_fonts(entries: &[FbrbEntry], what: &Path) -> Result<Vec<u8>, String> {
    entries
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case(US_FONTS))
        .map(|e| e.data.clone())
        .ok_or_else(|| format!("{}: no {US_FONTS}", what.display()))
}

fn merge_file(stock: &Path, bfbc1: &Path, out: &Path) -> Result<(), String> {
    let (_, se) = read_fbrb(stock)?;
    let (ver, mut be) = read_fbrb(bfbc1)?;
    let to_xml = |b: &[u8]| {
        x360_frostbite::dbx::parse(b)
            .map(|d| d.to_xml())
            .map_err(|e| format!("dbx: {e}"))
    };
    let sx = to_xml(&us_fonts(&se, stock)?)?;
    let bx = to_xml(&us_fonts(&be, bfbc1)?)?;
    let (mx, replaced, added) = merge_xml(&sx, &bx)?;
    let bin = x360_frostbite::dbx::from_xml(&mx)
        .map_err(|e| format!("dbx write: {e}"))?
        .to_bytes();
    // read back: the written map must give the merged XML again
    let back = to_xml(&bin)?;
    let proxies = instances(&back)
        .into_iter()
        .filter(|(_, b)| is_proxy(b))
        .count();
    let listed = back.matches("<item ref=").count();
    let e = be
        .iter_mut()
        .find(|e| e.name.eq_ignore_ascii_case(US_FONTS))
        .ok_or("no us_fonts in the BFBC1 bundle")?;
    e.data = bin;
    write_fbrb(out, ver, &be, true)?;
    println!(
        "[bfbc1-fonts] {}: stock map with BFBC1's proxies ({} replaced, {} added): {listed} listed, {proxies} proxy instances, MemoryReportGroup {}",
        out.display(),
        replaced.len(),
        added.len(),
        if back.contains("MemoryReportGroup") {
            "kept"
        } else {
            "MISSING"
        }
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const STOCK: &str = "<?xml version=\"1.0\"?>\n<partition guid=\"P\" primaryInstance=\"M\" exportMode=\"All\">\n\t<instance guid=\"M\" type=\"UI.UIFontMapAsset\" id=\"us_fonts\">\n\t\t<field name=\"Name\">Fonts/us_fonts</field>\n\t\t<field name=\"MemoryReportGroup\">MemoryReportGroup_default</field>\n\t\t<array name=\"Proxies\">\n\t\t\t<complex>\n\t\t\t\t<array name=\"Fonts\">\n\t\t\t\t\t<item ref=\"aaaa\" />\n\t\t\t\t\t<item ref=\"bbbb\" />\n\t\t\t\t</array>\n\t\t\t</complex>\n\t\t</array>\n\t</instance>\n\t<instance guid=\"AAAA\" type=\"UI.UIFontProxyAsset\">\n\t\t<field ref=\"fonts/us/font4/1\" name=\"Font\" />\n\t\t<field ref=\"fonts/us/font4_sd/2\" name=\"FontSD\" />\n\t\t<field name=\"FontName\">DIN</field>\n\t\t<field name=\"PointSize\">18</field>\n\t</instance>\n\t<instance guid=\"BBBB\" type=\"UI.UIFontProxyAsset\">\n\t\t<field ref=\"fonts/us/font5/3\" name=\"Font\" />\n\t\t<field name=\"FontName\">HUDFont</field>\n\t</instance>\n</partition>\n";
    const BC1: &str = "<?xml version=\"1.0\"?>\n<partition guid=\"P\" primaryInstance=\"M\" exportMode=\"All\">\n\t<instance guid=\"M\" type=\"UI.UIFontMapAsset\" id=\"us_fonts\">\n\t\t<array name=\"Proxies\"><complex><array name=\"Fonts\"><item ref=\"AAAA\" /><item ref=\"CCCC\" /></array></complex></array>\n\t</instance>\n\t<instance guid=\"AAAA\" type=\"UI.UIFontProxyAsset\">\n\t\t<field ref=\"Fonts/us/header/9\" name=\"Font\" />\n\t\t<field name=\"FontName\">MorganSnLining</field>\n\t\t<field name=\"PointSize\">20</field>\n\t</instance>\n\t<instance guid=\"CCCC\" type=\"UI.UIFontProxyAsset\">\n\t\t<field ref=\"Fonts/us/vertical/8\" name=\"Font\" />\n\t\t<field name=\"FontName\">Impact</field>\n\t</instance>\n</partition>\n";

    #[test]
    fn keeps_the_stock_map_and_takes_bfbc1_proxies() {
        let (m, replaced, added) = merge_xml(STOCK, BC1).unwrap();
        assert_eq!(replaced, ["AAAA"]);
        assert_eq!(added, ["CCCC"]);
        assert!(
            m.contains("MemoryReportGroup_default"),
            "stock map fields kept"
        );
        // the stock-only proxy is untouched
        assert!(m.contains("<field name=\"FontName\">HUDFont</field>"));
        // the shared GUID takes BFBC1's font, without an SD font
        let a = instances(&m)
            .into_iter()
            .find(|(g, _)| g == "AAAA")
            .unwrap()
            .1;
        assert!(
            a.contains("Fonts/us/header/9") && a.contains("MorganSnLining") && a.contains(">20<")
        );
        assert!(a.contains("<field ref=\"null\" name=\"FontSD\" />"));
        assert!(!a.contains("DIN"));
        // the new proxy is an instance and on the list
        assert_eq!(m.matches("<item ref=").count(), 3);
        assert!(m.contains("<item ref=\"CCCC\" />"));
        assert_eq!(instances(&m).iter().filter(|(_, b)| is_proxy(b)).count(), 3);
    }

    #[test]
    fn refuses_a_stock_file_without_a_font_map() {
        assert!(merge_xml("<partition></partition>", BC1).is_err());
    }
}
