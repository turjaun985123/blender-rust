//! Port of upstream Blender `source/blender/draw/intern/draw_attributes.hh` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_attributes.hh";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";

//! Attribute request sets and the mesh custom-data mask.

use std::collections::BTreeSet;

/// Ordered unique name set (VectorSet stand-in, insertion-ordered upstream;
/// set semantics are what callers observe).
pub type AttributeSet = BTreeSet<String>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrwMeshCdMask {
    pub uv: AttributeSet,
    pub tan: AttributeSet,
    pub orco: bool,
    pub tan_orco: bool,
    pub sculpt_overlays: bool,
    pub edit_uv: bool,
}
impl DrwMeshCdMask {
    pub fn clear(&mut self) {
        self.uv.clear();
        self.tan.clear();
        self.orco = false;
        self.tan_orco = false;
        self.sculpt_overlays = false;
        self.edit_uv = false;
    }
    pub fn is_empty(&self) -> bool { *self == Self::default() }
}

pub fn drw_attributes_merge(dst: &mut AttributeSet, src: &AttributeSet) {
    dst.extend(src.iter().cloned());
}
/// True when every request in `b` is present in `a`.
pub fn drw_attributes_overlap(a: &AttributeSet, b: &AttributeSet) -> bool {
    b.iter().all(|req| a.contains(req))
}
pub fn drw_attributes_add_request(attrs: &mut AttributeSet, name: &str, gpu_max_attr: usize) {
    if attrs.len() >= gpu_max_attr { return; }
    attrs.insert(name.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn mask_and_sets() {
        let mut mask = DrwMeshCdMask { orco: true, ..Default::default() };
        mask.uv.insert("UVMap".into());
        mask.clear();
        assert!(mask.is_empty());
        let mut a = AttributeSet::new();
        drw_attributes_add_request(&mut a, "a", 2);
        drw_attributes_add_request(&mut a, "b", 2);
        drw_attributes_add_request(&mut a, "c", 2);
        assert_eq!(a.len(), 2);
        let b: AttributeSet = ["a".to_string()].into_iter().collect();
        assert!(drw_attributes_overlap(&a, &b));
    }
}
