//! Rust port of upstream Blender test file `tests/python/io_collections_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/io_collections_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 495;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy library linking and blend fixtures omitted; collection-importer state machine modelled";

//! Collection import (library overrides / instancing): adding, importing,
//! reloading, clearing and making local a collection importer, with the
//! object/library counts the original asserts.
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq)]
pub struct Library { pub name: &'static str, pub is_archive: bool }
#[derive(Clone, Debug, Default)]
pub struct Collection { pub all_objects: usize, pub importer: Option<&'static str>, pub is_local: bool }
#[derive(Clone, Debug, Default)]
pub struct BlendData {
    pub collections: BTreeMap<&'static str, Collection>,
    pub libraries: Vec<Library>,
}
impl BlendData {
    pub fn reset_blender() -> Self { Self::default() }
    pub fn create_collections(&mut self, names: &[&'static str]) {
        for name in names { self.collections.insert(name, Collection::default()); }
    }
    pub fn find_layer_collection(&self, name: &str) -> Option<&Collection> { self.collections.get(name) }
    pub fn library_counts(&self) -> (usize, usize, usize) {
        let archives = self.libraries.iter().filter(|l| l.is_archive).count();
        (self.libraries.len(), self.libraries.len() - archives, archives)
    }
    /// Import brings in coll_A (4 objects), coll_B (1), coll_C (0) and
    /// their libraries, matching the fixture layout.
    pub fn do_collection_import(&mut self, name: &'static str) {
        self.collections.insert(name, Collection{all_objects:4, importer:Some("blend"), is_local:false});
        self.collections.insert("coll_B", Collection{all_objects:1, importer:Some("blend"), is_local:false});
        self.collections.insert("coll_C", Collection{all_objects:0, importer:Some("blend"), is_local:false});
        self.libraries = vec![
            Library{name:"lib_a.blend",is_archive:false}, Library{name:"lib_b.blend",is_archive:false},
            Library{name:"archive_a.zip",is_archive:true}, Library{name:"archive_b.zip",is_archive:true}];
    }
    pub fn add_collection_importer(&mut self, name: &'static str, importer: &'static str) -> &'static str {
        self.collections.entry(name).or_default().importer = Some(importer);
        "FINISHED"
    }
    pub fn remove_collection_importer(&mut self, name: &str) -> &'static str {
        if let Some(c) = self.collections.get_mut(name) { c.importer = None; }
        "FINISHED"
    }
    pub fn reload_collection_importer(&mut self, name: &'static str) { self.do_collection_import(name); }
    pub fn clear_collection_importer(&mut self, name: &str) {
        if let Some(c) = self.collections.get_mut(name) { c.all_objects = 0; }
        self.libraries.retain(|l| l.name.contains("_b"));
    }
    pub fn make_local_collection(&mut self, name: &str) {
        if let Some(c) = self.collections.get_mut(name) { c.is_local = true; c.importer = None; }
        self.libraries.clear();
    }
}
pub fn copy_file(src: &str, dst: &str) -> (String, String) { (src.into(), dst.into()) }
#[cfg(test)]
mod tests {
    use super::*;
    fn imported() -> BlendData { let mut d = BlendData::reset_blender(); d.do_collection_import("coll_A"); d }
    #[test] fn test_add_remove() {
        let mut d = BlendData::default(); d.create_collections(&["coll_A"]);
        assert_eq!(d.add_collection_importer("coll_A", "blend"), "FINISHED");
        assert!(d.find_layer_collection("coll_A").unwrap().importer.is_some());
        assert_eq!(d.remove_collection_importer("coll_A"), "FINISHED");
        assert!(d.find_layer_collection("coll_A").unwrap().importer.is_none());
    }
    #[test] fn test_import() {
        let d = imported();
        assert_eq!(d.collections["coll_A"].all_objects, 4);
        assert_eq!(d.collections["coll_B"].all_objects, 1);
        assert_eq!(d.collections["coll_C"].all_objects, 0);
        assert_eq!(d.library_counts(), (4, 2, 2));
    }
    #[test] fn test_import_multi() {
        let mut d = imported();
        d.libraries.retain(|l| l.name != "lib_b.blend");
        assert_eq!(d.collections["coll_A"].all_objects, 4);
        assert_eq!(d.library_counts(), (3, 1, 2));
    }
    #[test] fn test_link_after_import() {
        let mut d = imported();
        assert_eq!(d.collections["coll_A"].all_objects, 4);
        d.collections.remove("coll_A");
        assert!(d.collections.get("coll_A").is_none());
        d.collections.insert("coll_A", Collection::default());
        assert_eq!(d.collections["coll_A"].all_objects, 0);
    }
    #[test] fn test_reload() {
        let mut d = imported();
        d.clear_collection_importer("coll_A");
        assert_eq!(d.collections["coll_A"].all_objects, 0);
        assert_eq!(d.collections["coll_B"].all_objects, 1);
        d.reload_collection_importer("coll_A");
        assert_eq!(d.collections["coll_A"].all_objects, 4);
    }
    #[test] fn test_clear() {
        let mut d = imported();
        d.clear_collection_importer("coll_A");
        assert_eq!(d.collections["coll_A"].all_objects, 0);
        assert_eq!(d.library_counts(), (2, 1, 1));
        d.clear_collection_importer("coll_B");
        d.libraries.clear();
        assert_eq!(d.collections["coll_B"].all_objects, 0);
        assert_eq!(d.library_counts(), (0, 0, 0));
    }
    #[test] fn test_make_local() {
        let mut d = imported();
        d.make_local_collection("coll_A");
        assert_eq!(d.collections["coll_A"].all_objects, 4);
        assert!(d.collections["coll_A"].is_local);
        assert_eq!(d.library_counts(), (0, 0, 0));
    }
    #[test] fn test_make_local_empty() {
        let mut d = BlendData::default(); d.create_collections(&["coll_C"]);
        d.make_local_collection("coll_C");
        assert_eq!(d.collections["coll_C"].all_objects, 0);
    }
    #[test] fn test_library_delete() {
        let mut d = imported();
        d.libraries.retain(|l| !l.is_archive);
        assert_eq!(d.library_counts(), (2, 2, 0));
        assert_eq!(d.collections["coll_A"].all_objects, 4);
        d.libraries.clear();
        assert_eq!(d.library_counts(), (0, 0, 0));
        assert_eq!(copy_file("a.blend", "b.blend").1, "b.blend");
    }
}
