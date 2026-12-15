//! Rust port of `intern/cycles/graph/node_type.h`: socket type tags and
//! flags, socket descriptors, node type descriptors, and builder
//! functions standing in for the SOCKET_* declaration macro family.
pub const ORIGINAL_PATH: &str = "intern/cycles/graph/node_type.h";
pub const ORIGINAL_LINES: u32 = 441;
pub const STATUS: &str = "written-partial: C++ SOCKET_*/NODE_* macro family represented by builder functions rather than per-variant macros; socket/node type descriptors and flags modelled in full";

/// Bits reserved for per-socket modified tracking.
pub const SOCKET_MODIFIED_FLAG_BITS: usize = 128;

/// Socket value kind, in the original enumeration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SocketValueType {
    Undefined = 0,
    Boolean,
    Float,
    Int,
    UInt,
    UInt64,
    Color,
    Vector,
    Point,
    Normal,
    Point2,
    Closure,
    String,
    Enum,
    Transform,
    Node,
    BooleanArray,
    FloatArray,
    IntArray,
    ColorArray,
    VectorArray,
    PointArray,
    NormalArray,
    Point2Array,
    StringArray,
    TransformArray,
    NodeArray,
}

impl SocketValueType {
    pub const NUM_TYPES: usize = 27;
    pub fn is_array(&self) -> bool {
        matches!(
            self,
            Self::BooleanArray
                | Self::FloatArray
                | Self::IntArray
                | Self::ColorArray
                | Self::VectorArray
                | Self::PointArray
                | Self::NormalArray
                | Self::Point2Array
                | Self::StringArray
                | Self::TransformArray
                | Self::NodeArray
        )
    }
    pub fn is_float3(&self) -> bool {
        matches!(self, Self::Color | Self::Vector | Self::Point | Self::Normal)
    }
    /// Element type for arrays; identity for scalars.
    pub fn element_type(&self) -> Self {
        match self {
            Self::BooleanArray => Self::Boolean,
            Self::FloatArray => Self::Float,
            Self::IntArray => Self::Int,
            Self::ColorArray => Self::Color,
            Self::VectorArray => Self::Vector,
            Self::PointArray => Self::Point,
            Self::NormalArray => Self::Normal,
            Self::Point2Array => Self::Point2,
            Self::StringArray => Self::String,
            Self::TransformArray => Self::Transform,
            Self::NodeArray => Self::Node,
            other => *other,
        }
    }
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Undefined => "undefined",
            Self::Boolean => "boolean",
            Self::Float => "float",
            Self::Int => "int",
            Self::UInt => "uint",
            Self::UInt64 => "uint64",
            Self::Color => "color",
            Self::Vector => "vector",
            Self::Point => "point",
            Self::Normal => "normal",
            Self::Point2 => "point2",
            Self::Closure => "closure",
            Self::String => "string",
            Self::Enum => "enum",
            Self::Transform => "transform",
            Self::Node => "node",
            Self::BooleanArray => "boolean_array",
            Self::FloatArray => "float_array",
            Self::IntArray => "int_array",
            Self::ColorArray => "color_array",
            Self::VectorArray => "vector_array",
            Self::PointArray => "point_array",
            Self::NormalArray => "normal_array",
            Self::Point2Array => "point2_array",
            Self::StringArray => "string_array",
            Self::TransformArray => "transform_array",
            Self::NodeArray => "node_array",
        }
    }
}

/// Socket flag bits.
pub mod socket_flags {
    pub const LINKABLE: i32 = 1 << 0;
    pub const ANIMATABLE: i32 = 1 << 1;
    pub const SVM_INTERNAL: i32 = 1 << 2;
    pub const OSL_INTERNAL: i32 = 1 << 3;
    pub const INTERNAL: i32 = (1 << 2) | (1 << 3);
    pub const LINK_TEXTURE_GENERATED: i32 = 1 << 4;
    pub const LINK_TEXTURE_NORMAL: i32 = 1 << 5;
    pub const LINK_TEXTURE_UV: i32 = 1 << 6;
    pub const LINK_TEXTURE_INCOMING: i32 = 1 << 7;
    pub const LINK_INCOMING: i32 = 1 << 8;
    pub const LINK_NORMAL: i32 = 1 << 9;
    pub const LINK_POSITION: i32 = 1 << 10;
    pub const LINK_TANGENT: i32 = 1 << 11;
    pub const LINK_OSL_INITIALIZER: i32 = 1 << 12;
    pub const DEFAULT_LINK_MASK: i32 = (1 << 4)
        | (1 << 5)
        | (1 << 6)
        | (1 << 7)
        | (1 << 8)
        | (1 << 9)
        | (1 << 10)
        | (1 << 11)
        | (1 << 12);
}

/// Default value descriptor for a socket (the original stores a pointer
/// to a static default; here the value is carried by description).
#[derive(Clone, Debug, PartialEq)]
pub enum SocketDefault {
    None,
    Bool(bool),
    Int(i64),
    Float(f32),
    Float3([f32; 3]),
    Float2([f32; 2]),
    Text(String),
    Transform([f32; 12]),
}

/// One socket declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct SocketType {
    pub name: String,
    pub ui_name: String,
    pub value_type: SocketValueType,
    pub struct_offset: i32,
    pub default_value: SocketDefault,
    pub enum_name: Option<String>,
    pub node_type_name: Option<String>,
    pub flags: i32,
    pub modified_flag_bit: u8,
}

impl SocketType {
    pub fn new(name: &str, ui_name: &str, value_type: SocketValueType) -> Self {
        Self {
            name: name.to_string(),
            ui_name: ui_name.to_string(),
            value_type,
            struct_offset: -1,
            default_value: SocketDefault::None,
            enum_name: None,
            node_type_name: None,
            flags: 0,
            modified_flag_bit: 0,
        }
    }
    pub fn is_array(&self) -> bool {
        self.value_type.is_array()
    }
    pub fn is_linkable(&self) -> bool {
        self.flags & socket_flags::LINKABLE != 0
    }
    pub fn is_internal(&self) -> bool {
        self.flags & socket_flags::INTERNAL != 0
    }
    pub fn with_default(mut self, default_value: SocketDefault) -> Self {
        self.default_value = default_value;
        self
    }
    pub fn with_flags(mut self, flags: i32) -> Self {
        self.flags = flags;
        self
    }
}

/// Node type category.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NodeTypeKind {
    #[default]
    None,
    Shader,
}

/// Node type descriptor: name, optional base type, sockets, and the
/// factory name used to instantiate nodes of this type.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeType {
    pub name: String,
    pub kind: NodeTypeKind,
    pub base_name: Option<String>,
    pub inputs: Vec<SocketType>,
    pub outputs: Vec<SocketType>,
    pub create_fn: Option<String>,
}

impl NodeType {
    pub fn new(name: &str, kind: NodeTypeKind) -> Self {
        Self { name: name.to_string(), kind, ..Self::default() }
    }
    pub fn find_input(&self, name: &str) -> Option<&SocketType> {
        self.inputs.iter().find(|s| s.name == name)
    }
    pub fn find_output(&self, name: &str) -> Option<&SocketType> {
        self.outputs.iter().find(|s| s.name == name)
    }
}

/// Builder equivalents of the socket declaration macros: each returns a
/// socket with the macro's type, default and linkable flag applied.
pub fn socket_boolean(name: &str, ui_name: &str, default: bool) -> SocketType {
    SocketType::new(name, ui_name, SocketValueType::Boolean)
        .with_default(SocketDefault::Bool(default))
        .with_flags(socket_flags::LINKABLE)
}
pub fn socket_int(name: &str, ui_name: &str, default: i32) -> SocketType {
    SocketType::new(name, ui_name, SocketValueType::Int)
        .with_default(SocketDefault::Int(default as i64))
        .with_flags(socket_flags::LINKABLE)
}
pub fn socket_float(name: &str, ui_name: &str, default: f32) -> SocketType {
    SocketType::new(name, ui_name, SocketValueType::Float)
        .with_default(SocketDefault::Float(default))
        .with_flags(socket_flags::LINKABLE | socket_flags::ANIMATABLE)
}
pub fn socket_color(name: &str, ui_name: &str, default: [f32; 3]) -> SocketType {
    SocketType::new(name, ui_name, SocketValueType::Color)
        .with_default(SocketDefault::Float3(default))
        .with_flags(socket_flags::LINKABLE | socket_flags::DEFAULT_LINK_MASK)
}
pub fn socket_vector(name: &str, ui_name: &str, default: [f32; 3]) -> SocketType {
    SocketType::new(name, ui_name, SocketValueType::Vector)
        .with_default(SocketDefault::Float3(default))
        .with_flags(socket_flags::LINKABLE | socket_flags::DEFAULT_LINK_MASK)
}
pub fn socket_string(name: &str, ui_name: &str, default: &str) -> SocketType {
    SocketType::new(name, ui_name, SocketValueType::String)
        .with_default(SocketDefault::Text(default.to_string()))
}
pub fn socket_enum(name: &str, ui_name: &str, enum_name: &str, default: i32) -> SocketType {
    let mut s = SocketType::new(name, ui_name, SocketValueType::Enum)
        .with_default(SocketDefault::Int(default as i64));
    s.enum_name = Some(enum_name.to_string());
    s
}
pub fn socket_node(name: &str, ui_name: &str, node_type_name: &str) -> SocketType {
    let mut s = SocketType::new(name, ui_name, SocketValueType::Node);
    s.node_type_name = Some(node_type_name.to_string());
    s
}
pub fn socket_closure_in(name: &str, ui_name: &str) -> SocketType {
    SocketType::new(name, ui_name, SocketValueType::Closure)
        .with_flags(socket_flags::LINKABLE)
}
pub fn socket_out(name: &str, ui_name: &str, value_type: SocketValueType) -> SocketType {
    SocketType::new(name, ui_name, value_type)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn type_classification() {
        assert!(SocketValueType::Color.is_float3());
        assert!(SocketValueType::FloatArray.is_array());
        assert_eq!(SocketValueType::FloatArray.element_type(), SocketValueType::Float);
        assert_eq!(SocketValueType::Transform.type_name(), "transform");
        assert_eq!(SocketValueType::NUM_TYPES, 27);
    }
    #[test]
    fn builders_and_lookup() {
        let mut nt = NodeType::new("diffuse_bsdf", NodeTypeKind::Shader);
        nt.inputs.push(socket_color("color", "Color", [0.8, 0.8, 0.8]));
        nt.inputs.push(socket_float("roughness", "Roughness", 0.0));
        nt.outputs.push(socket_out("closure", "BSDF", SocketValueType::Closure));
        let color = nt.find_input("color").unwrap();
        assert!(color.is_linkable());
        assert!(!color.is_internal());
        assert!(nt.find_output("closure").is_some());
        assert!(nt.find_input("missing").is_none());
    }
}
