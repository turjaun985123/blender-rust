// Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_script.cc`.
//
// Node declaration/registration tables plus the node logic that is
// expressible as pure functions over local stand-in types. GPU and
// MaterialX translation are recorded as plans (kernel/node names,
// material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_script.cc";
pub const ORIGINAL_LINES: u32 = 108;
pub const STATUS: &str = "written-partial: OSL compilation/bytecode storage and dynamic socket generation from script metadata";

/// Socket value kinds used by the declaration tables in this file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketType { Float, Vector, Color, Shader, Bool, Int, String, Rotation, Quaternion, Extend }

/// One declared socket: name/identifier, kind, direction, panel, default
/// components, soft range, RNA subtype, description and builder flags.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SocketDecl {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: SocketType,
    pub is_input: bool,
    pub panel: Option<&'static str>,
    pub default_value: &'static [f32],
    pub default_bool: Option<bool>,
    pub min: Option<f32>,
    pub max: Option<f32>,
    pub subtype: Option<&'static str>,
    pub description: Option<&'static str>,
    pub flags: &'static [&'static str],
}

/// A declaration panel and whether it starts closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelDecl { pub name: &'static str, pub default_closed: bool }

/// Node-type registration record (identity, class, callbacks, storage).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeTypeDecl {
    pub idname: &'static str,
    pub legacy_type_name: Option<&'static str>,
    pub legacy_type: Option<i32>,
    pub ui_name: &'static str,
    pub ui_description: &'static str,
    pub enum_name_legacy: Option<&'static str>,
    pub node_class_name: Option<&'static str>,
    pub node_class: Option<i32>,
    pub width: Option<&'static str>,
    pub no_muting: bool,
    pub storage: Option<&'static str>,
    pub callbacks: &'static [(&'static str, &'static str)],
    pub sockets: &'static [SocketDecl],
    pub panels: &'static [PanelDecl],
}

/// GPU translation plan: shader kernels linked, material flags raised and
/// extra constant/uniform argument names passed to the main kernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuPlan {
    pub kernels: &'static [&'static str],
    pub material_flags: &'static [&'static str],
    pub extra_args: &'static [&'static str],
}

/// MaterialX translation summary: created node kinds and consumed inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialXPlan {
    pub created_nodes: &'static [&'static str],
    pub inputs: &'static [(&'static str, &'static str)],
}

/// Verified DNA/BKE enum and flag values referenced by this node.
pub const NODE_CLASS_SCRIPT: i32 = 32;
pub const NODE_SCRIPT_INTERNAL: i32 = 0;
/// Upstream: `enum eNodeScript_Mode` in
/// `source/blender/makesdna/DNA_node_types.h` (`NODE_SCRIPT_EXTERNAL = 1`).
pub const NODE_SCRIPT_EXTERNAL: i32 = 1;

/// Declared sockets for `ShaderNodeScript` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeScript",
        legacy_type_name: Some("SH_NODE_SCRIPT"),
        legacy_type: Some(171),
        ui_name: "Script",
        ui_description: "Generate an OSL shader from a file or text data-block.\nNote: OSL shaders are not supported on all GPU backends",
        enum_name_legacy: Some("SCRIPT"),
        node_class_name: Some("NODE_CLASS_SCRIPT"),
        node_class: Some(32),
        width: None,
        no_muting: false,
        storage: Some("NodeShaderScript"),
        callbacks: &[("draw_buttons", "file_ns::node_shader_buts_script"), ("draw_buttons_ex", "file_ns::node_shader_buts_script_ex"), ("initfunc", "file_ns::init")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["mode", "script", "filepath"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &[],
    material_flags: &[],
    extra_args: &[],
};

pub const HAS_MATERIALX: bool = false;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &[],
    inputs: &[],
};

/// Look up a registered node type by its idname.
pub fn node_type(idname: &str) -> Option<&'static NodeTypeDecl> {
    NODE_TYPES.iter().find(|n| n.idname == idname)
}

/// Declared inputs of the first registered node type.
pub fn inputs() -> impl Iterator<Item = &'static SocketDecl> {
    NODE_TYPES[0].sockets.iter().filter(|s| s.is_input)
}

/// Declared outputs of the first registered node type.
pub fn outputs() -> impl Iterator<Item = &'static SocketDecl> {
    NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input)
}


/// Script source mode (`NODE_SCRIPT_*`, stored on the storage struct).
pub fn mode_property_shown(mode: i32) -> &'static str {
    if mode == NODE_SCRIPT_INTERNAL { "script" } else { "filepath" }
}
/// Storage stand-in: mode plus optional compiled bytecode presence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScriptStorage { pub mode: i32, pub has_bytecode: bool }
impl ScriptStorage {
    pub fn new() -> Self { Self::default() }
    /// Copying duplicates the storage and its bytecode.
    pub fn duplicated(&self) -> Self { *self }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeScript");
        assert_eq!(NODE_TYPES[0].sockets.len(), 0);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 0);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 0);
    }

    #[test]
    fn script_mode() {
        assert_eq!(mode_property_shown(NODE_SCRIPT_INTERNAL), "script");
        assert_eq!(mode_property_shown(NODE_SCRIPT_EXTERNAL), "filepath");
    }
}
