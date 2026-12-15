//! Rust port of `source/blender/python/intern/bpy_rna_gizmo.hh`.
//! Declares installation of the gizmo target-handler methods.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_gizmo.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial";
// Omitted: CPython module mutation (C-API runtime).
pub const GIZMO_MODULE_METHODS: [&str; 4] =
    ["target_set_handler", "target_get_value", "target_set_value", "target_get_range"];
/// `BPY_rna_gizmo_module`: false only when the module is absent.
pub fn bpy_rna_gizmo_module(methods: Option<&mut Vec<&'static str>>) -> bool {
    let Some(m) = methods else { return false };
    for n in GIZMO_MODULE_METHODS { if !m.contains(&n) { m.push(n); } }
    true
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn registers() { let mut m = Vec::new();
        assert!(bpy_rna_gizmo_module(Some(&mut m))); assert!(bpy_rna_gizmo_module(Some(&mut m)));
        assert_eq!(m.len(), 4); assert!(!bpy_rna_gizmo_module(None)); } }
