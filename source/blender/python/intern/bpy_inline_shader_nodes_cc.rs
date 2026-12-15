//! Conversion of upstream Blender file `source/blender/python/intern/bpy_inline_shader_nodes.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_inline_shader_nodes.cc";
pub const ORIGINAL_LINES: u32 = 292;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); node-tree inlining engine and RNA ID wrapping";

pub const TYPE_NAME: &str = "InlineShaderNodes";
pub const METHODS: &[&str] = &["from_material", "from_light", "from_world"];
pub const GETSET: &[&str] = &["node_tree"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind { Material, Light, World }
impl SourceKind {
    pub fn expected_name(self) -> &'static str {
        match self { Self::Material => "Material", Self::Light => "Light", Self::World => "World" }
    }
    pub fn keyword(self) -> &'static str {
        match self { Self::Material => "material", Self::Light => "light", Self::World => "world" }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineShaderNodesRecord { pub node_tree_name: String }
/// Shared `from_*` validation: right ID type, and it must have a node tree
/// which is then inlined into a fresh tree.
pub fn from_source(
    kind: SourceKind, actual_type: &str, id_name: &str, has_node_tree: bool,
    inline: impl FnOnce() -> String,
) -> Result<InlineShaderNodesRecord, String> {
    if actual_type != kind.expected_name() {
        return Err(format!("Expected a {}, not {}", kind.expected_name(), actual_type));
    }
    if !has_node_tree {
        return Err(format!("{} '{}' has no node tree", kind.expected_name(), id_name));
    }
    Ok(InlineShaderNodesRecord { node_tree_name: inline() })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sources() {
        let ok = from_source(SourceKind::Material, "Material", "Mat", true,
                             || "inline".to_string()).unwrap();
        assert_eq!(ok.node_tree_name, "inline");
        assert!(from_source(SourceKind::Light, "Material", "Mat", true,
                            || String::new()).is_err());
        assert!(from_source(SourceKind::World, "World", "W", false,
                            || String::new()).is_err());
    }
}
