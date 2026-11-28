//! DBX partitions as DbxEdit's XML and back, by frostbite-core's rules (through `x360-frostbite`, round XM3):
//! [`to_xml`] is `DbxEdit xml` (floats as decimals, DBX-XML-3), [`reimport`] is `DbxEdit import --like <original>`
//! (every value typed by the original partition, DBX-IMP-1), [`import_new`] a new partition typed by the partitions
//! given (or guessed, DBX-IMP-2). xenolith's own `to_xml` / `from_xml`, which these replace, printed floats as integer
//! bit patterns and turned texts of digits, `true` / `false` and 2- or 8-byte numbers into other kinds.

use x360_frostbite::{dbx, dbxedit};

/// `DbxEdit xml` of a binary partition.
pub(crate) fn to_xml(data: &[u8]) -> Result<String, String> {
    dbx::to_xml(data).map_err(|e| format!("dbx-to-xml: {e}"))
}

/// `xml` (DbxEdit's XML of `original`, edited) as a binary partition typed by `original`.
pub(crate) fn reimport(xml: &str, original: &[u8]) -> Result<Vec<u8>, String> {
    dbxedit::reimport(xml, original)
        .map(|(bytes, _)| bytes)
        .map_err(|e| format!("xml-to-dbx: {e}"))
}

/// A new partition from `xml`, its values typed by the fields of the same names in `type_files` (partitions of the
/// game holding the same classes); what none of them shows is guessed from the text.
pub(crate) fn import_new(xml: &str, type_files: &[&[u8]]) -> Result<Vec<u8>, String> {
    let types = type_files
        .iter()
        .map(|d| dbxedit::read(d))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("xml-to-dbx: a type file: {e}"))?;
    let (file, _) = dbxedit::import(|| Ok(xml.to_owned()), "<xml>", None, &types)
        .map_err(|e| format!("xml-to-dbx: {e}"))?;
    dbxedit::serialize(&file).map_err(|e| format!("xml-to-dbx: {e}"))
}

/// [`import_new`] typed by a reference partition and more type files: `xml` merged from `reference` and others.
pub(crate) fn import_merged(
    xml: &str,
    reference: &[u8],
    type_files: &[&[u8]],
) -> Result<Vec<u8>, String> {
    let r = dbxedit::read(reference).map_err(|e| format!("xml-to-dbx: the reference: {e}"))?;
    let types = type_files
        .iter()
        .map(|d| dbxedit::read(d))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("xml-to-dbx: a type file: {e}"))?;
    let (file, _) = dbxedit::import(|| Ok(xml.to_owned()), "<xml>", Some(&r), &types)
        .map_err(|e| format!("xml-to-dbx: {e}"))?;
    dbxedit::serialize(&file).map_err(|e| format!("xml-to-dbx: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use x360_frostbite::dbx::{DbxFile, Element};

    fn partition() -> Vec<u8> {
        let mut f = DbxFile::default();
        let kids = vec![
            Element::text(&mut f, "field", &[("name", "Label")], "42"),
            Element::numbers(
                &mut f,
                "field",
                &[("name", "Scale")],
                4,
                &1.0f32.to_be_bytes(),
            ),
            Element::scalar(&mut f, "field", 6, &[("name", "Enabled")], [1, 0]),
        ];
        let inst = Element::container(
            &mut f,
            "instance",
            &[("guid", "AB"), ("type", "X.Thing")],
            kids,
        );
        let part = Element::container(&mut f, "partition", &[("guid", "CD")], vec![inst]);
        f.roots.push(part);
        dbx::write(&f).unwrap_or_default()
    }

    #[test]
    fn floats_print_as_decimals_and_edits_keep_kinds() {
        let o = partition();
        let xml = to_xml(&o).unwrap_or_default();
        assert!(xml.contains("<field name=\"Scale\">1</field>") && xml.contains(">false<"));
        let edited = xml.replace(">false<", ">true<").replace(">42<", ">7<");
        let b = reimport(&edited, &o).unwrap_or_default();
        let back = to_xml(&b).unwrap_or_default();
        assert!(back.contains(">true<") && back.contains(">7<"));
        let f = dbx::parse(&b).ok();
        let kinds: Vec<(u8, Vec<u8>)> = f
            .as_ref()
            .and_then(|f| f.instances().next())
            .map(|i| {
                i.children()
                    .iter()
                    .map(|c| (c.kind, c.raw().to_vec()))
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(kinds.first().map(|k| k.0), Some(dbx::TEXT));
        assert_eq!(
            kinds.get(1),
            Some(&(
                dbx::NUMBERS,
                [&[1u8, 4][..], &1.0f32.to_be_bytes()].concat()
            ))
        );
        assert_eq!(kinds.get(2), Some(&(6, vec![1, 1])));
    }

    #[test]
    fn new_partitions_take_their_types_from_type_files() {
        let o = partition();
        let xml = to_xml(&o)
            .unwrap_or_default()
            .replace("\"AB\"", "\"EF\"")
            .replace("\"CD\"", "\"GH\"");
        let b = import_new(&xml, &[&o]).unwrap_or_default();
        assert_eq!(to_xml(&b).ok(), Some(xml));
        let scale = dbx::parse(&b)
            .ok()
            .and_then(|f| f.instances().next().map(|i| i.children()[1].raw().to_vec()));
        assert_eq!(scale, Some([&[1u8, 4][..], &1.0f32.to_be_bytes()].concat()));
    }
}
