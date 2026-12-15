//! Rust port of `source/blender/nodes/shader/nodes/node_shader_ambient_occlusion.cc` (Blender shader node definition).
//! Socket/property tables and the node's GPU/MaterialX decision logic are
//! expressed over local stand-in records; no GPU or MaterialX runtime is linked.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_ambient_occlusion.cc";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketKind { Shader, Color, Float, Vector, Int }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DefaultValue { None, Float(f32), Color([f32; 4]), Vector([f32; 3]), Int(i32) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SocketDecl {
    pub name: &'static str,
    pub identifier: &'static str,
    pub kind: SocketKind,
    pub default: DefaultValue,
    pub min: Option<f32>,
    pub max: Option<f32>,
    pub hide_value: bool,
    /// Only present in GPU-internal trees (the upstream "Weight"/internal sockets).
    pub gpu_internal_only: bool,
    pub panel: Option<&'static str>,
    pub subtype: Option<&'static str>,
    pub description: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeTypeInfo {
    pub idname: &'static str,
    pub ui_name: &'static str,
    pub ui_description: &'static str,
    pub legacy_type: i16,
    pub legacy_enum_name: &'static str,
    pub node_class: i32,
    pub default_width: Option<u16>,
    pub gpu_function: Option<&'static str>,
    pub has_materialx: bool,
    pub alias: Option<&'static str>,
    pub add_ui_poll: Option<&'static str>,
    pub button_properties: &'static [&'static str],
    pub init_custom1: Option<i32>,
    pub is_function_node: bool,
    pub custom_socket_order: bool,
}

pub const NODE_INFO: NodeTypeInfo = NodeTypeInfo { idname: "ShaderNodeAmbientOcclusion", ui_name: "Ambient Occlusion", ui_description: "Compute how much the hemisphere above the shading point is occluded, for example to add weathering effects to corners.\nNote: For Cycles, this may slow down renders significantly", legacy_type: 172, legacy_enum_name: "AMBIENT_OCCLUSION", node_class: 0, default_width: None, gpu_function: Some("node_ambient_occlusion"), has_materialx: true, alias: None, add_ui_poll: None, button_properties: &["samples", "inside", "only_local"], init_custom1: Some(16), is_function_node: false, custom_socket_order: false };
pub const INPUTS: &[SocketDecl] = &[
    SocketDecl { name: "Color", identifier: "Color", kind: SocketKind::Color, default: DefaultValue::Color([1.0, 1.0, 1.0, 1.0]), min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
    SocketDecl { name: "Distance", identifier: "Distance", kind: SocketKind::Float, default: DefaultValue::Float(1.0), min: Some(0.0), max: Some(1000.0), hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
    SocketDecl { name: "Normal", identifier: "Normal", kind: SocketKind::Vector, default: DefaultValue::None, min: Some(-1.0), max: Some(1.0), hide_value: true, gpu_internal_only: false, panel: None, subtype: None, description: None },
];
pub const OUTPUTS: &[SocketDecl] = &[
    SocketDecl { name: "Color", identifier: "Color", kind: SocketKind::Color, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
    SocketDecl { name: "AO", identifier: "AO", kind: SocketKind::Float, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
];

/// Inputs visible for a tree; GPU-internal sockets appear only in internal trees.
pub fn visible_inputs(is_gpu_internal: bool) -> Vec<&'static SocketDecl> {
    INPUTS.iter().filter(|s| is_gpu_internal || !s.gpu_internal_only).collect()
}
pub fn input_by_identifier(identifier: &str) -> Option<&'static SocketDecl> {
    INPUTS.iter().find(|s| s.identifier == identifier)
}
pub fn output_by_identifier(identifier: &str) -> Option<&'static SocketDecl> {
    OUTPUTS.iter().find(|s| s.identifier == identifier)
}
/// Registration record (the stand-in for registering the type with the node system).
pub fn register_node_type() -> NodeTypeInfo { NODE_INFO }

pub const SHD_AO_INSIDE: i32 = 1;
pub const SHD_AO_LOCAL: i32 = 2;
pub const GPU_MATFLAG_AO: &'static str = "GPU_MATFLAG_AO";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuPlan { pub inverted: f32, pub samples: f32, pub needs_world_normal: bool }
/// GPU setup: an unlinked Normal is filled from the world normal; the sample
/// count is scaled down for the horizon-scan method (ceil(samples / 8)).
pub fn gpu_plan(custom1_samples: u32, custom2_flags: i32, normal_linked: bool) -> GpuPlan {
    GpuPlan { inverted: if custom2_flags & SHD_AO_INSIDE != 0 { 1.0 } else { 0.0 },
              samples: ((custom1_samples + 7) / 8) as f32, needs_world_normal: !normal_linked }
}
/// MaterialX has no working AO lowering upstream; the output default is used.
pub fn materialx_output(identifier: &str) -> Option<&'static SocketDecl> { output_by_identifier(identifier) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn plan() { assert_eq!(gpu_plan(16, 1, false), GpuPlan { inverted: 1.0, samples: 2.0, needs_world_normal: true });
        assert_eq!(gpu_plan(17, 0, true).samples, 3.0); }
}
