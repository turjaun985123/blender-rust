//! Rust port of `source/blender/nodes/shader/materialx/node_item.h`: MaterialX node-item abstraction declarations.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/materialx/node_item.h";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written";

/// Item types. Arithmetic types are ordered by cast rank (Boolean lowest,
/// Color4 highest); shader types follow. Discriminants match upstream order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum Type {
    Any = 0, Empty, Multioutput,
    String, Filename,
    Boolean, Integer, Float, Vector2, Vector3, Color3, Vector4, Color4,
    Bsdf, Edf, DisplacementShader, SurfaceShader, Material,
    /// Special type used to retrieve opacity for a surface.
    SurfaceOpacity,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum CompareOp { Less = 0, LessEq, Eq, GreaterEq, Greater, NotEq }

/// Constant values an item can hold (stand-in for MaterialX values).
#[derive(Clone, Debug, PartialEq)]
pub enum MxValue {
    Bool(bool), Int(i32), Float(f32),
    Vector2([f32; 2]), Vector3([f32; 3]), Vector4([f32; 4]),
    Color3([f32; 3]), Color4([f32; 4]),
    String(String), Filename(String),
}
impl MxValue {
    pub fn value_type(&self) -> Type {
        match self {
            MxValue::Bool(_) => Type::Boolean, MxValue::Int(_) => Type::Integer,
            MxValue::Float(_) => Type::Float, MxValue::Vector2(_) => Type::Vector2,
            MxValue::Vector3(_) => Type::Vector3, MxValue::Vector4(_) => Type::Vector4,
            MxValue::Color3(_) => Type::Color3, MxValue::Color4(_) => Type::Color4,
            MxValue::String(_) => Type::String, MxValue::Filename(_) => Type::Filename,
        }
    }
}
/// Types convertible into a constant item value (the upstream `val<T>`).
pub trait IntoMxValue { fn into_mx_value(self) -> MxValue; }
impl IntoMxValue for bool { fn into_mx_value(self) -> MxValue { MxValue::Bool(self) } }
impl IntoMxValue for i32 { fn into_mx_value(self) -> MxValue { MxValue::Int(self) } }
impl IntoMxValue for f32 { fn into_mx_value(self) -> MxValue { MxValue::Float(self) } }
impl IntoMxValue for [f32; 2] { fn into_mx_value(self) -> MxValue { MxValue::Vector2(self) } }
impl IntoMxValue for [f32; 3] { fn into_mx_value(self) -> MxValue { MxValue::Vector3(self) } }
impl IntoMxValue for [f32; 4] { fn into_mx_value(self) -> MxValue { MxValue::Vector4(self) } }
impl IntoMxValue for String { fn into_mx_value(self) -> MxValue { MxValue::String(self) } }
impl IntoMxValue for &str { fn into_mx_value(self) -> MxValue { MxValue::String(self.to_string()) } }

/// What an item refers to: a constant, a graph node, or a graph input/output.
#[derive(Clone, Debug, PartialEq)]
pub enum ItemRepr {
    Empty,
    Value(MxValue),
    Node { name: Option<String>, category: String, inputs: Vec<(String, NodeItem)>,
           outputs: Vec<(String, Type)> },
    Input { name: String, connected: Option<Box<NodeItem>> },
    Output { name: String, connected: Option<Box<NodeItem>>, interface_name: Option<String> },
}

/// Abstraction over the MaterialX API: arithmetic, type conversion, node
/// creation and input wiring are all done through this type.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeItem {
    pub item_type: Type,
    pub repr: ItemRepr,
    /// Identity of the owning graph element (stand-in pointer).
    pub graph_id: u64,
}
impl Default for NodeItem {
    /// Only for map-like storage; do not use to create real items.
    fn default() -> Self { Self { item_type: Type::Empty, repr: ItemRepr::Empty, graph_id: 0 } }
}
impl NodeItem {
    pub fn new(graph_id: u64) -> Self {
        Self { item_type: Type::Empty, repr: ItemRepr::Empty, graph_id }
    }
    pub fn is_truthy(&self) -> bool { !matches!(self.repr, ItemRepr::Empty) }
    pub fn empty(&self) -> Self { Self::new(self.graph_id) }
    pub fn val<T: IntoMxValue>(&self, data: T) -> Self {
        let value = data.into_mx_value();
        Self { item_type: value.value_type(), repr: ItemRepr::Value(value), graph_id: self.graph_id }
    }
}

/// Method surface declared by the header (implemented in the .cc port).
pub const DECLARED_METHODS: &[&str] = &[
    "type_from_str", "type_to_str", "is_arithmetic_type", "is_convertible",
    "add", "subtract", "negate", "multiply", "divide", "modulo", "power",
    "extract", "equals", "abs", "floor", "ceil", "length", "normalize",
    "min", "max", "dotproduct", "mix", "clamp", "rotate_axis", "rotate_xyz",
    "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh",
    "tanh", "ln", "sqrt", "sign", "exp", "convert", "to_vector", "if_else",
    "empty", "val", "item_type", "create_node", "set_input", "add_output",
    "create_input", "create_output",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ordering_and_val() {
        assert!(Type::Boolean < Type::Float && Type::Float < Type::Color4);
        let item = NodeItem::new(1).val(0.5f32);
        assert_eq!(item.item_type, Type::Float);
        assert!(item.is_truthy());
        assert!(!NodeItem::default().is_truthy());
    }
}
