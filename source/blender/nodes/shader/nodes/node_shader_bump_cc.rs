//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_bump.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_bump.cc";
pub const ORIGINAL_LINES: u32 = 164;
pub const STATUS: &str = "written";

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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
pub const NODE_CLASS_OP_VECTOR: i32 = 4;

/// Declared socket indices used by the GPU translation.
pub const SOCK_STRENGTH_ID: usize = 0;
pub const SOCK_DISTANCE_ID: usize = 1;
pub const SOCK_FILTER_WIDTH_ID: usize = 2;
pub const SOCK_HEIGHT_ID: usize = 3;
pub const SOCK_NORMAL_ID: usize = 4;

/// Declared sockets for `ShaderNodeBump` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
    SocketDecl { name: "Strength", identifier: "Strength", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: Some(0.0), max: Some(1.0), subtype: Some("PROP_FACTOR"), description: Some("Strength of the bump mapping effect, interpolating between no bump mapping and full bump mapping"), flags: &["translation_context:BLT_I18NCONTEXT_AMOUNT"] },
    SocketDecl { name: "Distance", identifier: "Distance", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.001], default_bool: None, min: Some(0.0), max: Some(1000.0), subtype: None, description: Some("Multiplier for the height value to control the overall distance for bump mapping"), flags: &[] },
    SocketDecl { name: "Filter Width", identifier: "Filter Width", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[0.1], default_bool: None, min: Some(0.001), max: Some(10.0), subtype: Some("PROP_PIXEL"), description: Some("Filter width in pixels, used to compute the bump mapping direction. For most textures the default value of 0.1 enables subpixel filtering for stable results. For stepwise textures a larger filter width can be used to get a bevel like effect on the edges"), flags: &[] },
    SocketDecl { name: "Height", identifier: "Height", socket_type: SocketType::Float, is_input: true, panel: None, default_value: &[1.0], default_bool: None, min: Some(-1000.0), max: Some(1000.0), subtype: None, description: Some("Height above surface. Connect the height map texture to this input"), flags: &["hide_value"] },
    SocketDecl { name: "Normal", identifier: "Normal", socket_type: SocketType::Vector, is_input: true, panel: None, default_value: &[], default_bool: None, min: Some(-1.0), max: Some(1.0), subtype: None, description: None, flags: &["hide_value"] },
    SocketDecl { name: "Normal", identifier: "Normal", socket_type: SocketType::Vector, is_input: false, panel: None, default_value: &[], default_bool: None, min: None, max: None, subtype: None, description: None, flags: &[] },
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeBump",
        legacy_type_name: Some("SH_NODE_BUMP"),
        legacy_type: Some(170),
        ui_name: "Bump",
        ui_description: "Generate a perturbed normal from a height texture for bump mapping. Typically used for faking highly detailed surfaces",
        enum_name_legacy: Some("BUMP"),
        node_class_name: Some("NODE_CLASS_OP_VECTOR"),
        node_class: Some(4),
        width: None,
        no_muting: false,
        storage: None,
        callbacks: &[("declare", "file_ns::node_declare"), ("draw_buttons", "file_ns::node_shader_buts_bump"), ("gpu_fn", "file_ns::gpu_shader_bump"), ("materialx_fn", "file_ns::node_shader_materialx")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &["invert"];
/// Field assignments performed at node creation (custom/storage).
pub const INIT_ASSIGNMENTS: &[(&str, &str)] = &[];
/// Socket availability rules applied by the update callback:
/// (socket name, enabling condition over node fields).
pub const AVAILABILITY_RULES: &[(&str, &str)] = &[];

pub const GPU_PLAN: GpuPlan = GpuPlan {
    kernels: &["world_normals_get", "vector_copy", "node_bump"],
    material_flags: &[],
    extra_args: &["invert"],
};

pub const HAS_MATERIALX: bool = true;
pub const MATERIALX_PLAN: MaterialXPlan = MaterialXPlan {
    created_nodes: &["normalmap"],
    inputs: &[("Height", "Float"), ("Normal", "Vector3"), ("Strength", "Float"), ("Distance", "Float")],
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


/// Sign passed to the bump kernel from the invert flag (`custom1`).
pub fn invert_sign(invert: bool) -> f32 { if invert { -1.0 } else { 1.0 } }
/// With zero strength the node passes the input normal through unchanged
/// (or the world normal when unconnected): modeled as a passthrough flag.
pub fn passes_through(strength: f32) -> bool { strength == 0.0 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeBump");
        assert_eq!(NODE_TYPES[0].sockets.len(), 6);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 5);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 1);
        assert_eq!(NODE_TYPES[0].sockets[0].name, "Strength");
        assert!(GPU_PLAN.kernels.contains(&"world_normals_get"));
    }

    #[test]
    fn bump_flags() {
        assert_eq!(invert_sign(true), -1.0);
        assert!(passes_through(0.0) && !passes_through(1.0));
    }
}
