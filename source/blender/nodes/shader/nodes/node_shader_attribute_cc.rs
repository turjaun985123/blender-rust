//! Rust port of `source/blender/nodes/shader/nodes/node_shader_attribute.cc` (Blender shader node definition).
//! Socket/property tables and the node's GPU/MaterialX decision logic are
//! expressed over local stand-in records; no GPU or MaterialX runtime is linked.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/nodes/node_shader_attribute.cc";
pub const ORIGINAL_LINES: u32 = 210;
pub const STATUS: &str = "written-partial: BLI_ghashutil_strhash_p attribute hash and GPU attribute allocation substituted by named plan records";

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

pub const NODE_INFO: NodeTypeInfo = NodeTypeInfo { idname: "ShaderNodeAttribute", ui_name: "Attribute", ui_description: "Retrieve attributes attached to objects or geometry", legacy_type: 129, legacy_enum_name: "ATTRIBUTE", node_class: 0, default_width: None, gpu_function: Some("node_attribute"), has_materialx: true, alias: None, add_ui_poll: Some("search_link_ops_for_shader_material_lighting_node"), button_properties: &["attribute_type", "attribute_name"], init_custom1: None, is_function_node: false, custom_socket_order: false };
pub const INPUTS: &[SocketDecl] = &[
    SocketDecl { name: "LightIndex", identifier: "LightIndex", kind: SocketKind::Int, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: true, panel: None, subtype: None, description: None },
];
pub const OUTPUTS: &[SocketDecl] = &[
    SocketDecl { name: "Color", identifier: "Color", kind: SocketKind::Color, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
    SocketDecl { name: "Vector", identifier: "Vector", kind: SocketKind::Vector, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
    SocketDecl { name: "Factor", identifier: "Fac", kind: SocketKind::Float, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
    SocketDecl { name: "Alpha", identifier: "Alpha", kind: SocketKind::Float, default: DefaultValue::None, min: None, max: None, hide_value: false, gpu_internal_only: false, panel: None, subtype: None, description: None },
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AttributeType { Geometry = 0, Object = 1, Instancer = 2, ViewLayer = 3, Light = 4 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeShaderAttribute { pub attr_type: AttributeType, pub name: String }
impl Default for NodeShaderAttribute {
    fn default() -> Self { Self { attr_type: AttributeType::Geometry, name: String::new() } }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GpuAttributePlan {
    /// Light attribute without a light-accumulation link: GPU setup fails.
    MissingLightLink,
    LightBuiltin(&'static str),
    LightCustom { name: String, hash_code: u32 },
    Geometry { name: String, post_process: Option<&'static str>, bump_tex_coord: bool },
    ViewLayer { name: String },
    Uniform { name: String, instancer: bool },
}
/// The hash word packed for custom light attributes: `(hash << 1) | 1`
/// (the non-dupli variant). The string hash itself is a stand-in input.
pub fn light_attribute_hash_code(string_hash: u32) -> u32 { (string_hash << 1) | 1 }
pub fn gpu_plan(storage: &NodeShaderAttribute, light_index_linked: bool, string_hash: u32) -> GpuAttributePlan {
    match storage.attr_type {
        AttributeType::Light => {
            if !light_index_linked { return GpuAttributePlan::MissingLightLink; }
            match storage.name.as_str() {
                "is_sun" => GpuAttributePlan::LightBuiltin("node_attribute_light_is_sun"),
                "is_point" => GpuAttributePlan::LightBuiltin("node_attribute_light_is_point"),
                "is_spot" => GpuAttributePlan::LightBuiltin("node_attribute_light_is_spot"),
                "is_area" => GpuAttributePlan::LightBuiltin("node_attribute_light_is_area"),
                "cutoff_distance" => GpuAttributePlan::LightBuiltin("node_attribute_light_cutoff_distance"),
                _ => GpuAttributePlan::LightCustom { name: storage.name.clone(),
                        hash_code: light_attribute_hash_code(string_hash) },
            }
        }
        AttributeType::Geometry => GpuAttributePlan::Geometry { name: storage.name.clone(),
            post_process: match storage.name.as_str() {
                "color" => Some("node_attribute_color"),
                "temperature" => Some("node_attribute_temperature"), _ => None },
            bump_tex_coord: true },
        AttributeType::ViewLayer => GpuAttributePlan::ViewLayer { name: storage.name.clone() },
        AttributeType::Object => GpuAttributePlan::Uniform { name: storage.name.clone(), instancer: false },
        AttributeType::Instancer => GpuAttributePlan::Uniform { name: storage.name.clone(), instancer: true },
    }
}
/// Deduplication compares storage type and name (on top of common node equality).
pub fn storage_equal(a: &NodeShaderAttribute, b: &NodeShaderAttribute) -> bool {
    a.attr_type == b.attr_type && a.name == b.name
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn plans() {
        let s = NodeShaderAttribute { attr_type: AttributeType::Light, name: "is_sun".into() };
        assert_eq!(gpu_plan(&s, false, 0), GpuAttributePlan::MissingLightLink);
        assert_eq!(gpu_plan(&s, true, 0), GpuAttributePlan::LightBuiltin("node_attribute_light_is_sun"));
        assert_eq!(light_attribute_hash_code(3), 7);
        assert_eq!(OUTPUTS[2].identifier, "Fac");
    }
}
