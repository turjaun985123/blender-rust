//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_viewer_path.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Viewer path (geometry-nodes viewer identification). Omissions:
//! blend-file I/O and ID remapping internals; element model, equality
//! and hashing ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_viewer_path.hh";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written-partial";


pub const VIEWER_PATH_EQUAL_FLAG_IGNORE_ITERATION: i32 = 1 << 0;
pub const VIEWER_PATH_EQUAL_FLAG_CONSIDER_UI_NAME: i32 = 1 << 1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewerPathElemType { Id, Modifier, GroupNode, SimulationZone, ViewerNode,
    RepeatZone, ForeachGeometryElementZone, EvaluateClosureNode }
#[derive(Clone, Debug, PartialEq)]
pub struct ViewerPathElem {
    pub elem_type: ViewerPathElemType, pub id_name: String, pub modifier_name: String,
    pub node_name: String, pub ui_name: String, pub iteration: i32,
}
impl ViewerPathElem {
    pub fn new(elem_type: ViewerPathElemType) -> Self { Self { elem_type,
        id_name: String::new(), modifier_name: String::new(), node_name: String::new(),
        ui_name: String::new(), iteration: 0 } }
    pub fn new_id(id_name: &str) -> Self { let mut e = Self::new(ViewerPathElemType::Id);
        e.id_name = id_name.into(); e }
    pub fn new_modifier(name: &str) -> Self { let mut e = Self::new(ViewerPathElemType::Modifier);
        e.modifier_name = name.into(); e }
    pub fn new_group_node(name: &str) -> Self { let mut e = Self::new(ViewerPathElemType::GroupNode);
        e.node_name = name.into(); e }
    pub fn new_simulation_zone(name: &str) -> Self {
        let mut e = Self::new(ViewerPathElemType::SimulationZone); e.node_name = name.into(); e }
    pub fn new_viewer_node(name: &str) -> Self {
        let mut e = Self::new(ViewerPathElemType::ViewerNode); e.node_name = name.into(); e }
    pub fn new_repeat_zone(name: &str) -> Self {
        let mut e = Self::new(ViewerPathElemType::RepeatZone); e.node_name = name.into(); e }
    pub fn equal(&self, other: &Self, flag: i32) -> bool {
        if self.elem_type != other.elem_type || self.id_name != other.id_name
            || self.modifier_name != other.modifier_name || self.node_name != other.node_name {
            return false;
        }
        if flag & VIEWER_PATH_EQUAL_FLAG_IGNORE_ITERATION == 0
            && self.iteration != other.iteration { return false; }
        if flag & VIEWER_PATH_EQUAL_FLAG_CONSIDER_UI_NAME != 0
            && self.ui_name != other.ui_name { return false; }
        true
    }
    pub fn hash(&self) -> u64 {
        let mut h = 1469598103934665603u64;
        let mut mix = |bytes: &[u8]| for b in bytes {
            h = (h ^ *b as u64).wrapping_mul(1099511628211);
        };
        mix(&[self.elem_type as u8]); mix(self.id_name.as_bytes());
        mix(self.modifier_name.as_bytes()); mix(self.node_name.as_bytes());
        mix(&self.iteration.to_le_bytes());
        h
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewerPath { pub elems: Vec<ViewerPathElem> }
impl ViewerPath {
    pub fn init(&mut self) { self.elems.clear(); }
    pub fn clear(&mut self) { self.elems.clear(); }
    pub fn copy_from(&mut self, src: &ViewerPath) { self.elems = src.elems.clone(); }
    pub fn equal(&self, other: &ViewerPath, flag: i32) -> bool {
        self.elems.len() == other.elems.len()
            && self.elems.iter().zip(&other.elems).all(|(a, b)| a.equal(b, flag))
    }
    pub fn hash(&self) -> u64 {
        self.elems.iter().fold(1469598103934665603u64,
            |h, e| (h ^ e.hash()).wrapping_mul(1099511628211))
    }
    pub fn is_empty(&self) -> bool { self.elems.is_empty() }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn equality_flags() {
        let mut a = ViewerPath::default();
        a.elems.push(ViewerPathElem::new_id("Cube"));
        let mut b = a.clone();
        b.elems[0].iteration = 3;
        assert!(!a.equal(&b, 0));
        assert!(a.equal(&b, VIEWER_PATH_EQUAL_FLAG_IGNORE_ITERATION));
        assert_ne!(a.hash(), 0);
    }
}
