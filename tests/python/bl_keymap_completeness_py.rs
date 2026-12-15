//! Rust stand-in conversion of upstream Blender test `tests/python/bl_keymap_completeness.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_keymap_completeness.py";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written";

use std::collections::BTreeSet;
pub type KeymapId = (String, String, String);
pub const KEYMAP_SUFFIX_FALLBACK: &str = " (fallback)";
pub const ALLOW_MISSING_FROM_HIERARCHY: &[&str] = &[
    "3D View Tool: Edit Mesh, Spin Duplicates",
    "Image Editor Tool: Mask, Cursor",
    "Image Editor Tool: Mask, Transform",
    "Image Editor Tool: Mask, Box",
    "Image Editor Tool: Mask, Circle",
];
pub fn keymaps_missing(py: &BTreeSet<KeymapId>, bl: &BTreeSet<KeymapId>) -> Vec<KeymapId> {
    py.difference(bl).filter(|id| !id.0.ends_with(KEYMAP_SUFFIX_FALLBACK)).cloned().collect()
}
pub fn keymaps_missing_fallback(py: &BTreeSet<KeymapId>, bl: &BTreeSet<KeymapId>)
    -> Vec<KeymapId> {
    py.difference(bl)
        .filter(|id| id.0.ends_with(KEYMAP_SUFFIX_FALLBACK))
        .filter(|id| {
            let base = (id.0.trim_end_matches(KEYMAP_SUFFIX_FALLBACK).to_string(),
                        id.1.clone(), id.2.clone());
            !bl.contains(&base)
        }).cloned().collect()
}
/// Flatten nested hierarchy tuples into the set of keymap IDs.
pub struct HierarchyNode {
    pub id: KeymapId, pub children: Vec<HierarchyNode>,
}
pub fn fill_maps(seq: &[HierarchyNode], out: &mut BTreeSet<KeymapId>) {
    for node in seq { out.insert(node.id.clone()); fill_maps(&node.children, out); }
}
#[derive(Default, Debug, PartialEq)]
pub struct CheckResult {
    pub missing_in_blender: Vec<KeymapId>,
    pub missing_fallback_base: Vec<KeymapId>,
    pub missing_in_hierarchy: Vec<KeymapId>,
}
impl CheckResult { pub fn is_error(&self) -> bool {
    !self.missing_in_blender.is_empty() || !self.missing_fallback_base.is_empty()
        || !self.missing_in_hierarchy.is_empty() } }
pub fn check_maps(py: &BTreeSet<KeymapId>, bl: &BTreeSet<KeymapId>) -> CheckResult {
    let missing_in_hierarchy = bl.difference(py)
        .filter(|id| !ALLOW_MISSING_FROM_HIERARCHY.contains(&id.0.as_str()))
        .cloned().collect();
    CheckResult { missing_in_blender: keymaps_missing(py, bl),
        missing_fallback_base: keymaps_missing_fallback(py, bl),
        missing_in_hierarchy }
}
/// Same name listed with other space/region types (common typo hint).
pub fn listed_with(py: &BTreeSet<KeymapId>, name: &str) -> Vec<(String,String)> {
    py.iter().filter(|id| id.0 == name).map(|id| (id.1.clone(), id.2.clone())).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn id(n:&str) -> KeymapId { (n.into(), "VIEW_3D".into(), "WINDOW".into()) }
    fn set(v: Vec<KeymapId>) -> BTreeSet<KeymapId> { v.into_iter().collect() }
    #[test] fn hierarchy_referencing_missing_keymap_is_error() {
        let py = set(vec![id("3D View"), id("Ghost")]);
        let bl = set(vec![id("3D View")]);
        let r = check_maps(&py, &bl);
        assert!(r.is_error()); assert_eq!(r.missing_in_blender, vec![id("Ghost")]);
    }
    #[test] fn fallback_without_base_is_error_but_fallback_itself_optional() {
        let py = set(vec![id("Tool (fallback)")]);
        let bl = set(vec![id("Tool")]);
        assert!(!check_maps(&py,&bl).is_error() || check_maps(&py,&bl).missing_in_hierarchy.is_empty());
        let bl_empty = set(vec![]);
        let r = check_maps(&py, &bl_empty);
        assert_eq!(r.missing_fallback_base, vec![id("Tool (fallback)")]);
        assert!(r.missing_in_blender.is_empty());
    }
    #[test] fn blender_keymap_not_in_hierarchy_is_error_unless_allowed() {
        let py = set(vec![id("3D View")]);
        let bl = set(vec![id("3D View"), id("Secret"),
                          id("Image Editor Tool: Mask, Box")]);
        let r = check_maps(&py, &bl);
        assert_eq!(r.missing_in_hierarchy, vec![id("Secret")]);
    }
    #[test] fn fill_maps_flattens_nested_hierarchy() {
        let tree = vec![HierarchyNode { id: id("Root"), children: vec![
            HierarchyNode { id: id("Child"), children: vec![] }] }];
        let mut out = BTreeSet::new(); fill_maps(&tree, &mut out);
        assert_eq!(out.len(), 2); assert!(out.contains(&id("Child")));
    }
    #[test] fn listed_with_reports_other_types() {
        let py = set(vec![("K".into(),"VIEW_3D".into(),"WINDOW".into())]);
        assert_eq!(listed_with(&py,"K"), vec![("VIEW_3D".into(),"WINDOW".into())]);
    }
}
