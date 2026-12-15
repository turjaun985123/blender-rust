//! Rust port of `source/blender/python/intern/bpy_rna_types_capi.cc`.
//!
//! Grafts C-API methods/getsets onto `bpy.types` RNA types. Upstream this
//! is a last resort: RNA C API or `_bpy_types.py` are preferred. Tables
//! are sentinel-terminated and size-asserted; the counts below are the
//! asserted table sizes (entries + sentinel).
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_types_capi.cc";
pub const ORIGINAL_LINES: u32 = 265;
pub const STATUS: &str = "written-partial";
// Omitted: CPython type mutation (C-API runtime); the extension plan,
// method tables and size assertions are ported.

/// One type extension: RNA type, method names, getset names, and the
/// upstream asserted method-table size (including the null sentinel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeExtension {
    pub rna_type: &'static str,
    pub methods: &'static [&'static str],
    pub getsets: &'static [&'static str],
    pub asserted_table_size: usize,
}

pub const TYPE_EXTENSIONS: &[TypeExtension] = &[
    TypeExtension { rna_type: "BlendData",
        methods: &["user_map", "file_path_map", "file_path_foreach",
                   "batch_remove", "orphans_purge", "temp_data"],
        getsets: &[], asserted_table_size: 7 },
    TypeExtension { rna_type: "BlendDataLibraries",
        methods: &["load", "write"], getsets: &[], asserted_table_size: 3 },
    TypeExtension { rna_type: "UILayout",
        methods: &["introspect"], getsets: &[], asserted_table_size: 2 },
    // Space draw handlers are defined locally in this file (classmethods).
    TypeExtension { rna_type: "Space",
        methods: &["draw_handler_add", "draw_handler_remove"],
        getsets: &[], asserted_table_size: 3 },
    TypeExtension { rna_type: "Text",
        methods: &["region_as_string", "region_from_string"],
        getsets: &[], asserted_table_size: 3 },
    TypeExtension { rna_type: "Operator",
        methods: &["poll_message_set"], getsets: &[], asserted_table_size: 2 },
    TypeExtension { rna_type: "WindowManager",
        methods: &["draw_cursor_add", "draw_cursor_remove"],
        getsets: &["clipboard"], asserted_table_size: 3 },
    TypeExtension { rna_type: "Window",
        methods: &["screenshot"], getsets: &[], asserted_table_size: 2 },
    // Context: temp_override, after bpy_rna_context_types_init(bpy_types).
    TypeExtension { rna_type: "Context",
        methods: &["temp_override"], getsets: &[], asserted_table_size: 2 },
];

pub const SPACE_METHOD_FLAGS: &str = "METH_VARARGS|METH_CLASS";
/// draw_handler_add(callback, args, region_type, draw_type) — positional
/// only; draw_type is POST_PIXEL / POST_VIEW / PRE_VIEW.
pub const DRAW_HANDLER_ADD_PARAMS: [&str; 4] = ["callback", "args", "region_type", "draw_type"];
pub const DRAW_HANDLER_REMOVE_PARAMS: [&str; 2] = ["handler", "region_type"];

/// Apply the plan to a stand-in registry; verifies each table size the
/// way the upstream static asserts do. Returns types extended.
pub fn bpy_rna_types_extend_capi(
    registry: &mut Vec<(&'static str, Vec<&'static str>, Vec<&'static str>)>,
) -> Result<usize, &'static str> {
    for ext in TYPE_EXTENSIONS {
        if ext.methods.len() + 1 != ext.asserted_table_size {
            return Err("Unexpected number of methods");
        }
        registry.push((ext.rna_type, ext.methods.to_vec(), ext.getsets.to_vec()));
    }
    Ok(TYPE_EXTENSIONS.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plan_sizes_match_asserts() {
        let mut reg = Vec::new();
        assert_eq!(bpy_rna_types_extend_capi(&mut reg).unwrap(), 9);
        assert_eq!(reg[0].1.len(), 6); // BlendData
        assert_eq!(reg[6].2, vec!["clipboard"]); // WindowManager getset
    }
}
