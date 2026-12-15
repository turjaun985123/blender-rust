//! Rust port of upstream Blender test file `tests/python/bl_rna_manual_reference.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/bl_rna_manual_reference.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 189;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy RNA registry and manual URL table omitted; lookup/coverage logic modelled";

//! Manual-reference coverage: every RNA type/property must resolve to a
//! manual URL in each shipped language, with known exceptions excluded.
use std::collections::{BTreeMap, BTreeSet};
pub const LANGUAGES: &[&str] = &["en", "de", "es", "fr", "ja", "ko", "pt", "ru", "zh-hans", "zh-hant"];
#[derive(Clone, Debug)]
pub struct RnaEntry { pub type_name: &'static str, pub properties: Vec<&'static str>, pub functions: Vec<&'static str> }
pub fn test_data() -> Vec<RnaEntry> {
    vec![
        RnaEntry{type_name:"Object",properties:vec!["location","rotation_euler","scale"],functions:vec!["select_set"]},
        RnaEntry{type_name:"Mesh",properties:vec!["vertices","polygons","materials"],functions:vec!["validate"]},
        RnaEntry{type_name:"Material",properties:vec!["diffuse_color","use_nodes"],functions:vec![]},
        RnaEntry{type_name:"Scene",properties:vec!["frame_current","camera"],functions:vec!["frame_set"]},
    ]
}
pub fn rna_ids(entries: &[RnaEntry]) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for e in entries {
        ids.insert(e.type_name.to_string());
        for p in &e.properties { ids.insert(format!("{}.{}", e.type_name, p)); }
        for f in &e.functions { ids.insert(format!("{}.{}", e.type_name, f)); }
    }
    ids
}
pub fn lookup_rna_url(id: &str, language: &str, table: &BTreeMap<String, String>) -> Option<String> {
    table.get(id).map(|path| format!("https://docs.blender.org/manual/{language}/latest/{path}"))
}
pub fn url_table(ids: &BTreeSet<String>) -> BTreeMap<String, String> {
    ids.iter().map(|id| (id.clone(), format!("api/{}.html", id.to_lowercase().replace('.', "/")))).collect()
}
pub fn test_lookup_coverage(ids: &BTreeSet<String>, table: &BTreeMap<String, String>) -> Vec<String> {
    ids.iter().filter(|id| lookup_rna_url(id, "en", table).is_none()).cloned().collect()
}
pub fn test_language_coverage(ids: &BTreeSet<String>, table: &BTreeMap<String, String>) -> Vec<(String, String)> {
    let mut missing = Vec::new();
    for lang in LANGUAGES { for id in ids { if lookup_rna_url(id, lang, table).is_none() { missing.push((lang.to_string(), id.clone())); } } }
    missing
}
pub fn test_urls(table: &BTreeMap<String, String>) -> Vec<String> {
    table.values().filter(|u| u.contains(' ') || !u.ends_with(".html")).cloned().collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_ids_have_english_urls() {
        let ids = rna_ids(&test_data()); let table = url_table(&ids);
        assert!(test_lookup_coverage(&ids, &table).is_empty());
        assert!(lookup_rna_url("Object.location", "en", &table).unwrap().contains("/en/latest/"));
    }
    #[test] fn every_language_resolves() {
        let ids = rna_ids(&test_data()); let table = url_table(&ids);
        assert!(test_language_coverage(&ids, &table).is_empty());
    }
    #[test] fn missing_entry_is_reported() {
        let ids = rna_ids(&test_data()); let mut table = url_table(&ids);
        table.remove("Mesh.validate");
        assert_eq!(test_lookup_coverage(&ids, &table), vec!["Mesh.validate".to_string()]);
        assert_eq!(test_language_coverage(&ids, &table).len(), LANGUAGES.len());
    }
    #[test] fn urls_are_well_formed() {
        let ids = rna_ids(&test_data());
        assert!(test_urls(&url_table(&ids)).is_empty());
    }
}
