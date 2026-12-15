//! Rust equivalent of upstream Blender file `source/blender/nodes/shader/nodes/node_shader_common.cc`.
//!
//! Node declaration/registration tables plus the node logic that is
//! expressible as pure functions over local stand-in types. GPU and
//! MaterialX translation are recorded as plans (kernel/node names,
//! material flags, consumed inputs) rather than host calls.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_common.cc";
pub const ORIGINAL_LINES: u32 = 121;
pub const STATUS: &str = "written-partial: group tree execution and GPU stack conversion host calls; registration and copy/move plan modeled";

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
pub const NODE_CLASS_GROUP: i32 = 6;
pub const NODE_GROUP: i32 = 2;

/// Declared sockets for `ShaderNodeGroup` in declaration order.
pub const SOCKETS: &[SocketDecl] = &[
];

pub const PANELS: &[PanelDecl] = &[];

/// Every node type registered by this file.
pub const NODE_TYPES: &[NodeTypeDecl] = &[
    NodeTypeDecl {
        idname: "ShaderNodeGroup",
        legacy_type_name: Some("NODE_GROUP"),
        legacy_type: Some(2),
        ui_name: "Group",
        ui_description: "",
        enum_name_legacy: Some("GROUP"),
        node_class_name: Some("NODE_CLASS_GROUP"),
        node_class: Some(6),
        width: Some("GroupMin"),
        no_muting: false,
        storage: None,
        callbacks: &[("poll", "sh_node_poll_default"), ("poll_instance", "node_group_poll_instance"), ("insert_link", "node_insert_link_default"), ("ui_class", "node_group_ui_class"), ("ui_description_fn", "node_group_ui_description"), ("labelfunc", "node_group_label"), ("declare", "nodes::node_group_declare"), ("gpu_fn", "gpu_group_execute")],
        sockets: SOCKETS, panels: PANELS,
    },
];

pub const USE_CUSTOM_SOCKET_ORDER: bool = false;
pub const IS_FUNCTION_NODE: bool = false;
/// RNA properties drawn by the node buttons, in draw order.
pub const UI_PROPERTIES: &[&str] = &[];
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


/// Group execution plan over stand-in stacks: external inputs are copied to
/// group-input outputs, the inner tree runs, group-output inputs are moved
/// to the external outputs. A missing group tree fails execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupStep { CopyInputs, ExecuteInner, MoveOutputs }
pub fn execution_plan(has_group_tree: bool) -> Option<&'static [GroupStep]> {
    if has_group_tree {
        Some(&[GroupStep::CopyInputs, GroupStep::ExecuteInner, GroupStep::MoveOutputs])
    } else { None }
}
/// Copy values by socket index, skipping unmapped sockets.
pub fn copy_by_index<T: Copy>(src: &[Option<T>], dst: &mut [Option<T>]) {
    for (i, v) in src.iter().enumerate() {
        if let (Some(v), Some(slot)) = (v, dst.get_mut(i)) { *slot = Some(*v); }
    }
}
/// Defaults installed on a custom group node type when callbacks are unset.
pub const CUSTOM_GROUP_DEFAULTS: &[(&str, &str)] = &[
    ("poll", "sh_node_poll_default"),
    ("insert_link", "node_insert_link_default"),
    ("declare", "nodes::node_group_declare"),
    ("gpu_fn", "gpu_group_execute"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables_are_consistent() {
        assert_eq!(NODE_TYPES.len(), 1);
        assert_eq!(NODE_TYPES[0].idname, "ShaderNodeGroup");
        assert_eq!(NODE_TYPES[0].sockets.len(), 0);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| s.is_input).count(), 0);
        assert_eq!(NODE_TYPES[0].sockets.iter().filter(|s| !s.is_input).count(), 0);
    }

    #[test]
    fn group_plan() {
        assert_eq!(execution_plan(false), None);
        assert_eq!(execution_plan(true).unwrap().len(), 3);
        let mut dst = [None, None];
        copy_by_index(&[Some(1), Some(2)], &mut dst);
        assert_eq!(dst, [Some(1), Some(2)]);
    }
}
