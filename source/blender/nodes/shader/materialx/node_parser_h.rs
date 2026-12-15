//! Rust port of `source/blender/nodes/shader/materialx/node_parser.h`: node parser base declarations and MaterialX macro shape.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/materialx/node_parser.h";
pub const ORIGINAL_LINES: u32 = 123;
pub const STATUS: &str = "written";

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

pub const LOG_NAME: &str = "io.materialx";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExportParams {
    pub output_node_name: String,
    pub new_active_uvmap_name: String,
    pub original_active_uvmap_name: String,
}

/// Data passed through a node's MaterialX function.
#[derive(Clone, Debug)]
pub struct NodeParserData {
    pub graph_id: u64,
    pub to_type: ItemType,
    pub group_parser_id: Option<u64>,
    pub result: NodeItem,
    pub export_params: ExportParams,
}
/// Shape generated by the upstream BEGIN/END macros: a parser subclass whose
/// compute() body is written in the node file, plus a C callback that runs
/// compute_full() and stores the result.
pub struct MaterialXMacroShape {
    pub parser_class: &'static str,
    pub callback_name: &'static str,
    pub runs_compute_full: bool,
}
pub const MACRO_SHAPE: MaterialXMacroShape = MaterialXMacroShape {
    parser_class: "MaterialXNodeParser",
    callback_name: "node_shader_materialx",
    runs_compute_full: true,
};
/// Base parser state: graph, node, output socket, target type, group parser.
#[derive(Clone, Debug)]
pub struct NodeParserBase {
    pub graph_id: u64,
    pub node_id: Option<u64>,
    pub socket_out_identifier: Option<String>,
    pub to_type: ItemType,
    pub group_parser_id: Option<u64>,
}
pub const DECLARED_METHODS: &[&str] = &[
    "compute", "compute_full", "node_name", "create_node", "create_input",
    "create_output", "get_input_default", "get_output_default",
    "get_input_link", "get_input_value", "empty", "val", "texcoord_node",
    "get_default",
];
/// `val<T>` on a parser forwards to an empty item's value constructor.
pub fn parser_val(value: MxValue) -> NodeItem { NodeItem::val(value) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn decl() {
        assert!(MACRO_SHAPE.runs_compute_full);
        assert_eq!(parser_val(MxValue::Float(1.0)).item_type, ItemType::Float);
    }
}
