//! Rust port of `source/blender/python/intern/bpy_rna_types_capi.hh`.
//! Declares the hook grafting C-API methods/getsets onto bpy.types types.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_types_capi.hh";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written-partial";
// Omitted: CPython type mutation (C-API runtime); plan ported in the .cc.
pub const EXTENDED_RNA_TYPES: [&str; 9] = ["BlendData", "BlendDataLibraries", "UILayout",
    "Space", "Text", "Operator", "WindowManager", "Window", "Context"];
pub type BpyRnaTypesExtendCapiFn = fn(bpy_types_present: bool) -> bool;
#[cfg(test)]
mod tests { use super::*;
    #[test] fn nine() { assert_eq!(EXTENDED_RNA_TYPES.len(), 9);
        assert!(EXTENDED_RNA_TYPES.contains(&"Context")); } }
