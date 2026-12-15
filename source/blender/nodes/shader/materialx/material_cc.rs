//! Rust port of `source/blender/nodes/shader/materialx/material.cc`: material export to MaterialX.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/materialx/material.cc";
pub const ORIGINAL_LINES: u32 = 95;
pub const STATUS: &str = "written-partial: shader tree inlining and MaterialX document/XML represented by records; output-node search approximated by first output-kind node";

/// Item types in upstream order (arithmetic types ordered by cast rank).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum ItemType {
    Any = 0, Empty, Multioutput, String, Filename,
    Boolean, Integer, Float, Vector2, Vector3, Color3, Vector4, Color4,
    Bsdf, Edf, DisplacementShader, SurfaceShader, Material, SurfaceOpacity,
}
impl ItemType {
    pub fn type_str(self) -> &'static str {
        match self {
            ItemType::Any => "any", ItemType::Empty => "",
            ItemType::Multioutput => "multioutput", ItemType::String => "string",
            ItemType::Filename => "filename", ItemType::Boolean => "boolean",
            ItemType::Integer => "integer", ItemType::Float => "float",
            ItemType::Vector2 => "vector2", ItemType::Vector3 => "vector3",
            ItemType::Vector4 => "vector4", ItemType::Color3 => "color3",
            ItemType::Color4 => "color4", ItemType::Bsdf => "BSDF",
            ItemType::Edf => "EDF", ItemType::DisplacementShader => "displacementshader",
            ItemType::SurfaceShader => "surfaceshader", ItemType::Material => "material",
            ItemType::SurfaceOpacity => "opacity",
        }
    }
    pub fn is_arithmetic(self) -> bool {
        self >= ItemType::Boolean && self <= ItemType::Color4
    }
}
/// Socket datatypes (DNA_node_types.h).
pub mod socket_type {
    pub const FLOAT: i32 = 0; pub const VECTOR: i32 = 1; pub const RGBA: i32 = 2;
    pub const SHADER: i32 = 3; pub const BOOLEAN: i32 = 4; pub const INT: i32 = 6;
    pub const STRING: i32 = 7; pub const CUSTOM: i32 = -1;
}
#[derive(Clone, Debug, PartialEq)]
pub enum MxValue {
    Bool(bool), Int(i32), Float(f32), Vector3([f32; 3]), Color4([f32; 4]),
    Color3([f32; 3]), String(String),
}
impl MxValue {
    pub fn value_type(&self) -> ItemType {
        match self {
            MxValue::Bool(_) => ItemType::Boolean, MxValue::Int(_) => ItemType::Integer,
            MxValue::Float(_) => ItemType::Float, MxValue::Vector3(_) => ItemType::Vector3,
            MxValue::Color4(_) => ItemType::Color4, MxValue::Color3(_) => ItemType::Color3,
            MxValue::String(_) => ItemType::String,
        }
    }
}
/// Expression-record stand-in for a MaterialX item.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeItem {
    pub item_type: ItemType,
    pub category: Option<String>,
    pub name: Option<String>,
    pub value: Option<MxValue>,
    pub inputs: Vec<(String, NodeItem)>,
    pub is_input: bool,
    pub is_output: bool,
}
impl NodeItem {
    pub fn empty() -> Self {
        Self { item_type: ItemType::Empty, category: None, name: None, value: None,
               inputs: Vec::new(), is_input: false, is_output: false }
    }
    pub fn is_truthy(&self) -> bool {
        self.value.is_some() || self.category.is_some() || self.is_input || self.is_output
    }
    pub fn val(value: MxValue) -> Self {
        let ty = value.value_type();
        Self { value: Some(value), item_type: ty, ..Self::empty() }
    }
    pub fn create_node(&self, category: &str, ty: ItemType,
                       inputs: Vec<(&str, NodeItem)>) -> Self {
        Self { item_type: ty, category: Some(category.to_string()),
               inputs: inputs.into_iter().filter(|(_, i)| i.is_truthy())
                   .map(|(n, i)| (n.to_string(), i)).collect(),
               ..Self::empty() }
    }
    pub fn set_input(&mut self, name: &str, item: NodeItem) {
        if let Some(slot) = self.inputs.iter_mut().find(|(n, _)| n == name) {
            slot.1 = item;
        } else { self.inputs.push((name.to_string(), item)); }
    }
    pub fn convert(&self, to_type: ItemType) -> Self {
        if self.item_type == ItemType::Empty || self.item_type == to_type
            || to_type == ItemType::Any { return self.clone(); }
        match to_type {
            ItemType::Edf if self.item_type.is_arithmetic() =>
                self.create_node("uniform_edf", ItemType::Edf,
                    vec![("color", self.convert(ItemType::Color3))]),
            ItemType::DisplacementShader if self.item_type.is_arithmetic() =>
                self.create_node("displacement", ItemType::DisplacementShader,
                    vec![("displacement", self.convert(ItemType::Vector3))]),
            ItemType::SurfaceOpacity => self.convert(ItemType::Float),
            ItemType::Bsdf | ItemType::SurfaceShader | ItemType::Material
            | ItemType::Edf | ItemType::DisplacementShader => Self::empty(),
            _ if self.item_type.is_arithmetic() && to_type.is_arithmetic() =>
                self.create_node("convert", to_type, vec![("in", self.clone())]),
            _ => Self::empty(),
        }
    }
    pub fn is_convertible(from_socket_type: i32, to_type: ItemType) -> bool {
        use socket_type as s;
        match to_type {
            ItemType::Any => true,
            ItemType::Empty | ItemType::Multioutput => false,
            ItemType::String | ItemType::Filename => from_socket_type == s::STRING,
            ItemType::Boolean => from_socket_type == s::BOOLEAN,
            ItemType::Integer => from_socket_type == s::INT,
            ItemType::Float | ItemType::Vector2 | ItemType::Vector3 | ItemType::Color3
            | ItemType::Vector4 | ItemType::Color4 | ItemType::DisplacementShader =>
                matches!(from_socket_type, s::FLOAT | s::VECTOR | s::RGBA),
            ItemType::Edf =>
                matches!(from_socket_type, s::FLOAT | s::VECTOR | s::RGBA | s::SHADER),
            ItemType::Bsdf | ItemType::SurfaceShader | ItemType::Material
            | ItemType::SurfaceOpacity => from_socket_type == s::SHADER,
        }
    }
}

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct SocketRecord {
    pub identifier: String,
    pub socket_type: i32,
    pub default: Option<MxValue>,
    pub available: bool,
    pub link: Option<LinkRecord>,
}
impl SocketRecord {
    pub fn new(identifier: &str, socket_type: i32) -> Self {
        Self { identifier: identifier.to_string(), socket_type, default: None,
               available: true, link: None }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct LinkRecord {
    pub from_node: u64,
    pub from_socket: String,
    pub is_used: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind { Regular, Reroute, Group, GroupInput, GroupOutput }
#[derive(Clone, Debug, PartialEq)]
pub struct NodeRecord {
    pub id: u64,
    pub name: String,
    pub legacy_type: i32,
    pub kind: NodeKind,
    pub inputs: Vec<SocketRecord>,
    pub outputs: Vec<SocketRecord>,
    /// Group tree id for group nodes.
    pub group_tree: Option<u64>,
    pub has_materialx_fn: bool,
}
impl NodeRecord {
    pub fn input_by_identifier(&self, identifier: &str) -> Option<&SocketRecord> {
        self.inputs.iter().find(|s| s.identifier == identifier)
    }
    pub fn output_by_identifier(&self, identifier: &str) -> Option<&SocketRecord> {
        self.outputs.iter().find(|s| s.identifier == identifier)
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeRecord {
    pub id: u64,
    pub name: String,
    pub nodes: Vec<NodeRecord>,
    pub has_link_cycle: bool,
}
impl TreeRecord {
    pub fn node(&self, id: u64) -> Option<&NodeRecord> {
        self.nodes.iter().find(|n| n.id == id)
    }
    pub fn group_output_node(&self) -> Option<&NodeRecord> {
        self.nodes.iter().find(|n| n.kind == NodeKind::GroupOutput)
    }
    pub fn group_input_nodes(&self) -> Vec<&NodeRecord> {
        self.nodes.iter().filter(|n| n.kind == NodeKind::GroupInput).collect()
    }
}
/// All trees by id, plus per-node MaterialX compute callbacks. A callback
/// receives a parser facade and returns the item for its output socket.
pub struct Registry {
    pub trees: HashMap<u64, TreeRecord>,
    pub warnings: Vec<String>,
}
impl Registry {
    pub fn new() -> Self { Self { trees: HashMap::new(), warnings: Vec::new() } }
}
impl Default for Registry { fn default() -> Self { Self::new() } }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExportParams {
    pub output_node_name: String,
    pub new_active_uvmap_name: String,
    pub original_active_uvmap_name: String,
}

pub const SHD_OUTPUT_ALL: i32 = 0;
pub const INLINED_TREE_NAME: &str = "Inlined Tree";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialRecord {
    pub base_color: [f32; 3],
    pub roughness: f32,
    pub specular: f32,
    pub metallic: f32,
    pub node_tree_id: Option<u64>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentRecord {
    pub output_item: NodeItem,
    pub output_node_name: String,
}

/// Fallback surface from the material's viewport properties.
pub fn default_material_item(material: &MaterialRecord) -> NodeItem {
    let surface = NodeItem::empty().create_node("open_pbr_surface",
        ItemType::SurfaceShader, vec![
            ("base_weight", NodeItem::val(MxValue::Float(1.0))),
            ("base_color", NodeItem::val(MxValue::Color3(material.base_color))),
            ("base_diffuse_roughness", NodeItem::val(MxValue::Float(material.roughness))),
            ("specular_weight", NodeItem::val(MxValue::Float(material.specular))),
            ("base_metalness", NodeItem::val(MxValue::Float(material.metallic))),
        ]);
    NodeItem::empty().create_node("surfacematerial", ItemType::Material,
        vec![("surfaceshader", surface)])
}
/// Error surface: magenta, so failures are visible.
pub fn error_material_item() -> NodeItem {
    let surface = NodeItem::empty().create_node("open_pbr_surface",
        ItemType::SurfaceShader, vec![
            ("base_color", NodeItem::val(MxValue::Color3([1.0, 0.0, 1.0]))),
        ]);
    NodeItem::empty().create_node("surfacematerial", ItemType::Material,
        vec![("surfaceshader", surface)])
}

/// Export a material: inline its shader tree, run the output node's
/// MaterialX function when present, otherwise use the error surface, then
/// name the result as the expected output node for USD linking.
pub fn export_to_materialx<F>(registry: &Registry, material: &MaterialRecord,
                              export_params: &ExportParams,
                              mut run_output_fn: F) -> DocumentRecord
where F: FnMut(&TreeRecord, &NodeRecord, ItemType) -> Option<NodeItem> {
    let mut output_item = NodeItem::empty();
    let mut handled = false;
    if let Some(tree) = material.node_tree_id.and_then(|id| registry.trees.get(&id)) {
        // The inlined copy has the same node set for this record model.
        if let Some(output_node) = tree.nodes.iter()
            .find(|n| n.kind == NodeKind::GroupOutput || n.has_materialx_fn) {
            if output_node.has_materialx_fn {
                if let Some(item) = run_output_fn(tree, output_node, ItemType::Material) {
                    output_item = item;
                    handled = true;
                }
            }
        }
    }
    if !handled {
        output_item = error_material_item();
    }
    output_item.name = Some(export_params.output_node_name.clone());
    DocumentRecord { output_node_name: export_params.output_node_name.clone(),
                     output_item }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn default_and_error() {
        let material = MaterialRecord { base_color: [0.5, 0.25, 0.125],
            roughness: 0.4, specular: 0.5, metallic: 0.1, node_tree_id: None };
        let item = default_material_item(&material);
        assert_eq!(item.category.as_deref(), Some("surfacematerial"));
        let registry = Registry::new();
        let params = ExportParams { output_node_name: "Material".into(),
            ..ExportParams::default() };
        let doc = export_to_materialx(&registry, &material, &params,
            |_, _, _| None);
        assert_eq!(doc.output_item.name.as_deref(), Some("Material"));
        // Error surface carries the magenta base color.
        let surface = &doc.output_item.inputs[0].1;
        assert_eq!(surface.inputs[0].1.value,
                   Some(MxValue::Color3([1.0, 0.0, 1.0])));
    }
}
