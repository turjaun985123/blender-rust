//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_freestyle.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Freestyle NPR rendering configuration: line sets with selection
/// criteria and style modules, per view layer.
/// Omission: the Freestyle stroke rendering engine itself.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_freestyle.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 53;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineSetSelection {
    Visibility, EdgeTypes, FaceMarks, Collection, ImageBorder,
}
pub mod lineset_edge_types {
    pub const SILHOUETTE: i32 = 1 << 0;
    pub const BORDER: i32 = 1 << 1;
    pub const CREASE: i32 = 1 << 2;
    pub const RIDGE_VALLEY: i32 = 1 << 3;
    pub const SUGGESTIVE_CONTOUR: i32 = 1 << 4;
    pub const MATERIAL_BOUNDARY: i32 = 1 << 5;
    pub const CONTOUR: i32 = 1 << 6;
    pub const EXTERNAL_CONTOUR: i32 = 1 << 7;
    pub const EDGE_MARK: i32 = 1 << 8;
}

#[derive(Clone, Debug, PartialEq)]
pub struct FreestyleLineSet {
    pub name: String,
    pub selection: LineSetSelection,
    pub edge_types: i32,
    pub exclude_edge_types: i32,
    pub collection: Option<u64>,
    pub linestyle: Option<u64>,
    pub visibility: i16, // 0 visible, 1 hidden, 2 both
    pub qi_start: i16,
    pub qi_end: i16,
    pub show_render: bool,
}
impl FreestyleLineSet {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), selection: LineSetSelection::Visibility,
               edge_types: lineset_edge_types::SILHOUETTE
                   | lineset_edge_types::CREASE
                   | lineset_edge_types::BORDER,
               exclude_edge_types: 0, collection: None, linestyle: None,
               visibility: 0, qi_start: 0, qi_end: 100, show_render: true }
    }
    pub fn accepts_edge_type(&self, edge_type: i32) -> bool {
        self.edge_types & edge_type != 0 && self.exclude_edge_types & edge_type == 0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FreestyleModuleConfig {
    pub script: Option<String>,
    pub is_builtin: bool,
    pub show_render: bool,
}
impl FreestyleModuleConfig {
    pub fn new(script: &str) -> Self {
        Self { script: Some(script.into()), is_builtin: false, show_render: true }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FreestyleConfig {
    pub linesets: Vec<FreestyleLineSet>,
    pub modules: Vec<FreestyleModuleConfig>,
    pub active_lineset_index: i32,
    pub mode: i16, // 0 script, 1 editor
    pub sphere_radius: f32,
    pub crease_angle: f32,
    pub use_smoothness: bool,
    pub use_culling: bool,
    pub use_ridges_and_valleys: bool,
    pub use_suggestive_contours: bool,
    pub use_material_boundaries: bool,
    pub use_face_smoothness: bool,
}
impl FreestyleConfig {
    pub fn init() -> Self {
        Self { sphere_radius: 1.0, crease_angle: 2.44346, // 140 degrees
               use_smoothness: true, ..Self::default() }
    }
    pub fn copy(&self) -> Self { self.clone() }
    pub fn lineset_unique_name(&self, desired: &str) -> String {
        if !self.linesets.iter().any(|l| l.name == desired) { return desired.into(); }
        for i in 1.. { let cand = format!("{desired}.{i:03}");
            if !self.linesets.iter().any(|l| l.name == cand) { return cand; } }
        unreachable!()
    }
    pub fn lineset_add(&mut self, name: &str) -> usize {
        let name = self.lineset_unique_name(name);
        self.linesets.push(FreestyleLineSet::new(&name));
        self.active_lineset_index = self.linesets.len() as i32 - 1;
        self.linesets.len() - 1
    }
    pub fn lineset_delete(&mut self, index: usize) -> bool {
        if index >= self.linesets.len() { return false; }
        self.linesets.remove(index);
        self.active_lineset_index = self.active_lineset_index
            .min(self.linesets.len() as i32 - 1).max(0);
        true
    }
    pub fn lineset_get_active(&self) -> Option<&FreestyleLineSet> {
        self.linesets.get(self.active_lineset_index.max(0) as usize)
    }
    pub fn lineset_get_active_index(&self) -> i32 { self.active_lineset_index }
    pub fn lineset_set_active_index(&mut self, index: i32) {
        self.active_lineset_index = index.clamp(0, self.linesets.len() as i32 - 1);
    }
    pub fn module_add(&mut self, script: &str) -> usize {
        self.modules.push(FreestyleModuleConfig::new(script));
        self.modules.len() - 1
    }
    pub fn module_delete(&mut self, index: usize) -> bool {
        if index < self.modules.len() { self.modules.remove(index); true } else { false }
    }
    pub fn module_move(&mut self, from: usize, to: usize) -> bool {
        if from >= self.modules.len() || to >= self.modules.len() { return false; }
        let module = self.modules.remove(from);
        self.modules.insert(to, module);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn config() {
        let mut config = FreestyleConfig::init();
        config.lineset_add("LineSet");
        config.lineset_add("LineSet");
        assert_eq!(config.linesets[1].name, "LineSet.001");
        assert_eq!(config.lineset_get_active_index(), 1);
        assert!(config.linesets[0].accepts_edge_type(lineset_edge_types::SILHOUETTE));
        config.module_add("contour.py");
        config.module_add("crease.py");
        assert!(config.module_move(1, 0));
        assert_eq!(config.modules[0].script.as_deref(), Some("crease.py"));
        assert!(config.lineset_delete(0));
    }
}
