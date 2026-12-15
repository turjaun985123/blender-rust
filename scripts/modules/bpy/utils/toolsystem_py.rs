//! Rust conversion of upstream Blender file `scripts/modules/bpy/utils/toolsystem.py`.
//!
//! Module API (0 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy/utils/toolsystem.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 11;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('ToolDef',)"),
];

/// The original module only re-exports `ToolDef` from
/// `bl_ui.space_toolsystem_common` to document it. This stand-in carries
/// the identifying fields a tool definition is registered with.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ToolDef {
    pub idname: String,
    pub label: String,
    pub description: String,
    pub icon: String,
    pub keymap: String,
    pub group: String,
}

impl ToolDef {
    pub fn new(idname: &str, label: &str) -> Self {
        ToolDef { idname: idname.to_string(), label: label.to_string(), ..Default::default() }
    }
    /// Space-type prefix of the idname, e.g. `builtin` in `builtin.move`.
    pub fn namespace(&self) -> &str {
        self.idname.split('.').next().unwrap_or("")
    }
    pub fn is_valid(&self) -> bool {
        !self.idname.is_empty() && !self.label.is_empty()
    }
}

/// Names re-exported by the original module (`__all__`).
pub const ALL: &[&str] = &["ToolDef"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_def_namespace_and_validity() {
        let tool = ToolDef::new("builtin.move", "Move");
        assert_eq!(tool.namespace(), "builtin");
        assert!(tool.is_valid());
        assert!(!ToolDef::default().is_valid());
    }
}
