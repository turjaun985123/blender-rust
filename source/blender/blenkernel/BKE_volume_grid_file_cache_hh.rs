//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_volume_grid_file_cache.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Cache of volume grids loaded from files. Omissions: OpenVDB file
//! reading; cache keying and unused-entry unloading ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_volume_grid_file_cache.hh";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;
#[derive(Clone, Debug, Default)]
pub struct CachedGrid { pub name: String, pub grid_type: i8, pub simplify_level: i32,
    pub ref_count: usize }
#[derive(Clone, Debug, Default)]
pub struct GridsFromFile { pub error_message: String, pub has_file_meta_data: bool,
    pub grids: Vec<CachedGrid> }
impl GridsFromFile { pub fn is_error(&self) -> bool { !self.error_message.is_empty() } }
#[derive(Default)]
pub struct VolumeGridFileCache {
    entries: HashMap<(String, String, i32), CachedGrid>,
    files: HashMap<(String, i32), GridsFromFile>,
}
impl VolumeGridFileCache {
    pub fn get_grid_from_file(&mut self, file_path: &str, grid_name: &str,
                              simplify_level: i32) -> Option<&CachedGrid> {
        let key = (file_path.to_string(), grid_name.to_string(), simplify_level);
        if let Some(g) = self.entries.get_mut(&key) { g.ref_count += 1; }
        self.entries.get(&key)
    }
    pub fn insert_grid(&mut self, file_path: &str, grid: CachedGrid) {
        let key = (file_path.to_string(), grid.name.clone(), grid.simplify_level);
        self.entries.insert(key, grid);
    }
    pub fn get_all_grids_from_file(&self, file_path: &str, simplify_level: i32)
        -> Option<&GridsFromFile> {
        self.files.get(&(file_path.to_string(), simplify_level))
    }
    pub fn insert_file(&mut self, file_path: &str, simplify_level: i32, grids: GridsFromFile) {
        self.files.insert((file_path.to_string(), simplify_level), grids);
    }
    /// Drop entries no longer referenced.
    pub fn unload_unused(&mut self) {
        self.entries.retain(|_, g| g.ref_count > 0);
        self.files.retain(|_, f| f.grids.iter().any(|g| g.ref_count > 0));
    }
    pub fn len(&self) -> usize { self.entries.len() }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn cache_unload() {
        let mut c = VolumeGridFileCache::default();
        c.insert_grid("a.vdb", CachedGrid { name: "density".into(), ref_count: 0,
            ..Default::default() });
        assert!(c.get_grid_from_file("a.vdb", "density", 0).is_some());
        c.unload_unused();
        assert_eq!(c.len(), 1); // referenced once by the get
    }
}
