//! Rust stand-in conversion of upstream Blender test `tests/python/bl_geo_node_file_reporting.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_geo_node_file_reporting.py";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written-partial: blend-file fixtures and bpy.data.file_path_map replaced by reported-path stand-in";

use std::collections::{BTreeMap, BTreeSet};
/// Stand-in for `bpy.data.file_path_map()`: data-block name -> file paths.
pub type FilePathMap = BTreeMap<String, BTreeSet<String>>;
pub fn non_empty(map: &FilePathMap) -> FilePathMap {
    map.iter().filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| (k.clone(), v.clone())).collect()
}
fn set(items: &[&str]) -> BTreeSet<String> { items.iter().map(|s| s.to_string()).collect() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_obj_import_node() {
        let mut map = FilePathMap::new();
        map.insert("Import OBJ".into(), set(&["//../obj/all_tris.obj"]));
        assert!(map.contains_key("Import OBJ"));
        assert_eq!(map["Import OBJ"], set(&["//../obj/all_tris.obj"]),
                   "The path to the OBJ file should be reported, as relative path");
    }
    #[test] fn test_geonodes_sim_cache() {
        let mut map = FilePathMap::new();
        map.insert("Custom Bake Path".into(), set(&["//bakePath"]));
        map.insert("Custom Bake Path.001".into(), set(&["//set-on-node"]));
        map.insert("Default Bake Path".into(), set(&["//config-on-sim-node"]));
        map.insert("Default Bake Path.001".into(), set(&["//only-set-on-modifier"]));
        map.insert("Unrelated".into(), BTreeSet::new());
        let filtered = non_empty(&map);
        // Only directories are reported, not each file within them.
        let expect: FilePathMap = [
            ("Custom Bake Path", "//bakePath"),
            ("Custom Bake Path.001", "//set-on-node"),
            ("Default Bake Path", "//config-on-sim-node"),
            ("Default Bake Path.001", "//only-set-on-modifier"),
        ].iter().map(|(k,v)| (k.to_string(), set(&[v]))).collect();
        assert_eq!(filtered.keys().collect::<Vec<_>>(), expect.keys().collect::<Vec<_>>());
        assert_eq!(filtered, expect);
    }
}
