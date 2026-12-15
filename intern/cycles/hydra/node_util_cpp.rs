//! Rust port of `intern/cycles/hydra/node_util.cpp`: bidirectional
//! conversion between Hydra values and Cycles node socket values, including
//! the cast fallbacks and per-type array handling.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/node_util.cpp";
pub const ORIGINAL_LINES: u32 = 574;
pub const STATUS: &str = "written-partial: VtValue/Gf types and Node socket storage are stand-ins (value enum models the holding/cast behaviour)";

use std::collections::HashMap;

pub type Mat4 = [[f64; 4]; 4];
pub const IDENTITY: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                            [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];

/// Stand-in for VtValue: the held type plus payload.
#[derive(Clone, Debug, PartialEq)]
pub enum VtValue {
    Empty, Bool(bool), Float(f32), Double(f64), Int(i32), Uint(u32),
    Vec2([f32; 2]), Vec3([f32; 3]), Vec4([f32; 4]),
    Token(String), String(String), AssetPath { resolved: String, authored: String },
    Matrix4f(Mat4), Matrix3f([[f64; 3]; 3]), Matrix4d(Mat4), Matrix3d([[f64; 3]; 3]),
    BoolArray(Vec<bool>), FloatArray(Vec<f32>), IntArray(Vec<i32>),
    Vec2Array(Vec<[f32; 2]>), Vec3Array(Vec<[f32; 3]>), Vec4Array(Vec<[f32; 4]>),
    StringArray(Vec<String>), TokenArray(Vec<String>), PathArray(Vec<String>),
    Matrix4fArray(Vec<Mat4>), Matrix3fArray(Vec<[[f64; 3]; 3]>),
    Matrix4dArray(Vec<Mat4>), Matrix3dArray(Vec<[[f64; 3]; 3]>),
}
impl VtValue {
    pub fn is_empty(&self) -> bool { matches!(self, VtValue::Empty) }
    /// Numeric cast chain VtValue::Cast would perform, modelled for the
    /// scalar/vector cases the converter relies on.
    fn cast_float(&self) -> Option<f32> {
        match self {
            VtValue::Float(v) => Some(*v), VtValue::Double(v) => Some(*v as f32),
            VtValue::Int(v) => Some(*v as f32), VtValue::Uint(v) => Some(*v as f32),
            VtValue::Bool(v) => Some(if *v { 1.0 } else { 0.0 }),
            _ => None,
        }
    }
    fn cast_int(&self) -> Option<i32> {
        match self {
            VtValue::Int(v) => Some(*v), VtValue::Uint(v) => Some(*v as i32),
            VtValue::Float(v) => Some(*v as i32), VtValue::Double(v) => Some(*v as i32),
            VtValue::Bool(v) => Some(if *v { 1 } else { 0 }),
            _ => None,
        }
    }
}

/// Generic scalar conversion: exact hold, else cast, else zero + warning.
pub fn convert_bool(v: &VtValue) -> (bool, Option<&'static str>) {
    match v {
        VtValue::Bool(b) => (*b, None),
        _ => match v.cast_int() {
            Some(i) => (i != 0, None),
            None => (false, Some("Could not convert VtValue to Cycles type")),
        },
    }
}
pub fn convert_float(v: &VtValue) -> (f32, Option<&'static str>) {
    match v.cast_float() {
        Some(f) => (f, None),
        None => (0.0, Some("Could not convert VtValue to Cycles type")),
    }
}
pub fn convert_int(v: &VtValue) -> (i32, Option<&'static str>) {
    match v.cast_int() {
        Some(i) => (i, None),
        None => (0, Some("Could not convert VtValue to Cycles type")),
    }
}
pub fn convert_uint(v: &VtValue) -> (u32, Option<&'static str>) {
    match v.cast_int() {
        Some(i) => (i as u32, None),
        None => (0, Some("Could not convert VtValue to Cycles type")),
    }
}
pub fn convert_float2(v: &VtValue) -> ([f32; 2], Option<&'static str>) {
    match v {
        VtValue::Vec2(a) => (*a, None),
        VtValue::Vec3(a) => ([a[0], a[1]], None),
        VtValue::Vec4(a) => ([a[0], a[1]], None),
        _ => ([0.0; 2], Some("Could not convert VtValue to Cycles type")),
    }
}
/// float3 accepts vec3 directly and vec4 by dropping w.
pub fn convert_float3(v: &VtValue) -> ([f32; 3], Option<&'static str>) {
    match v {
        VtValue::Vec3(a) => (*a, None),
        VtValue::Vec4(a) => ([a[0], a[1], a[2]], None),
        VtValue::Vec2(a) => ([a[0], a[1], 0.0], None),
        _ => ([0.0; 3], Some("Could not convert VtValue to float3")),
    }
}
/// Strings come from tokens, plain strings, or asset paths (resolved path).
pub fn convert_string(v: &VtValue) -> (String, Option<&'static str>) {
    match v {
        VtValue::Token(s) | VtValue::String(s) => (s.clone(), None),
        VtValue::AssetPath { resolved, authored } =>
            (if resolved.is_empty() { authored.clone() } else { resolved.clone() }, None),
        _ => (String::new(), Some("Could not convert VtValue to ustring")),
    }
}
/// 4x4 row-vector matrix to Cycles 3x4 (transpose of upper part).
pub fn convert_matrix4(m: &Mat4) -> [[f64; 4]; 3] {
    [[m[0][0], m[1][0], m[2][0], m[3][0]],
     [m[0][1], m[1][1], m[2][1], m[3][1]],
     [m[0][2], m[1][2], m[2][2], m[3][2]]]
}
pub fn convert_matrix3(m: &[[f64; 3]; 3]) -> [[f64; 4]; 3] {
    [[m[0][0], m[1][0], m[2][0], 0.0],
     [m[0][1], m[1][1], m[2][1], 0.0],
     [m[0][2], m[1][2], m[2][2], 0.0]]
}
pub fn convert_transform(v: &VtValue) -> ([[f64; 4]; 3], Option<&'static str>) {
    match v {
        VtValue::Matrix4f(m) | VtValue::Matrix4d(m) => (convert_matrix4(m), None),
        VtValue::Matrix3f(m) | VtValue::Matrix3d(m) => (convert_matrix3(m), None),
        _ => (convert_matrix4(&IDENTITY),
              Some("Could not convert VtValue to Transform")),
    }
}

/// Array conversions: exact array hold, else cast attempt, else empty.
pub fn convert_bool_array(v: &VtValue) -> Vec<bool> {
    match v { VtValue::BoolArray(a) => a.clone(),
              VtValue::IntArray(a) => a.iter().map(|&i| i != 0).collect(),
              _ => Vec::new() }
}
pub fn convert_float_array(v: &VtValue) -> Vec<f32> {
    match v { VtValue::FloatArray(a) => a.clone(),
              VtValue::IntArray(a) => a.iter().map(|&i| i as f32).collect(),
              _ => Vec::new() }
}
pub fn convert_int_array(v: &VtValue) -> Vec<i32> {
    match v { VtValue::IntArray(a) => a.clone(),
              VtValue::FloatArray(a) => a.iter().map(|&f| f as i32).collect(),
              _ => Vec::new() }
}
pub fn convert_float2_array(v: &VtValue) -> Vec<[f32; 2]> {
    match v { VtValue::Vec2Array(a) => a.clone(),
              VtValue::Vec3Array(a) => a.iter().map(|x| [x[0], x[1]]).collect(),
              _ => Vec::new() }
}
pub fn convert_float3_array(v: &VtValue) -> Vec<[f32; 3]> {
    match v { VtValue::Vec3Array(a) => a.clone(),
              VtValue::Vec4Array(a) => a.iter().map(|x| [x[0], x[1], x[2]]).collect(),
              _ => Vec::new() }
}
pub fn convert_string_array(v: &VtValue) -> (Vec<String>, Option<&'static str>) {
    match v {
        VtValue::StringArray(a) | VtValue::TokenArray(a) | VtValue::PathArray(a) =>
            (a.clone(), None),
        _ => (Vec::new(), Some("Could not convert VtValue to array<ustring>")),
    }
}
pub fn convert_transform_array(v: &VtValue) -> (Vec<[[f64; 4]; 3]>, Option<&'static str>) {
    match v {
        VtValue::Matrix4fArray(a) | VtValue::Matrix4dArray(a) =>
            (a.iter().map(convert_matrix4).collect(), None),
        VtValue::Matrix3fArray(a) | VtValue::Matrix3dArray(a) =>
            (a.iter().map(convert_matrix3).collect(), None),
        _ => (Vec::new(), Some("Could not convert VtValue to array<Transform>")),
    }
}

/// Reverse conversions (Cycles -> VtValue).
pub fn from_float2(v: [f32; 2]) -> VtValue { VtValue::Vec2(v) }
pub fn from_float3(v: [f32; 3]) -> VtValue { VtValue::Vec3(v) }
pub fn from_string(v: &str) -> VtValue { VtValue::String(v.to_string()) }
pub fn matrix_from_cycles(t: &[[f64; 4]; 3]) -> Mat4 {
    [[t[0][0], t[1][0], t[2][0], 0.0],
     [t[0][1], t[1][1], t[2][1], 0.0],
     [t[0][2], t[1][2], t[2][2], 0.0],
     [t[0][3], t[1][3], t[2][3], 1.0]]
}
pub fn from_transform(t: &[[f64; 4]; 3]) -> VtValue {
    VtValue::Matrix4f(matrix_from_cycles(t))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketKind {
    Undefined, Boolean, Float, Int, Uint, Color, Vector, Point, Normal,
    Point2, Closure, String, Enum, Transform, Node,
    BooleanArray, FloatArray, IntArray, ColorArray, VectorArray,
    PointArray, NormalArray, Point2Array, StringArray, TransformArray, NodeArray,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SocketType { pub name: String, pub kind: SocketKind }

/// Stored socket value on the stand-in node.
#[derive(Clone, Debug, PartialEq)]
pub enum NodeValue {
    Bool(bool), Float(f32), Int(i32), Uint(u32), Float3([f32; 3]),
    Float2([f32; 2]), String(String), Transform([[f64; 4]; 3]),
    BoolArray(Vec<bool>), FloatArray(Vec<f32>), IntArray(Vec<i32>),
    Float3Array(Vec<[f32; 3]>), Float2Array(Vec<[f32; 2]>),
    StringArray(Vec<String>), TransformArray(Vec<[[f64; 4]; 3]>),
}
#[derive(Clone, Debug, Default)]
pub struct Node {
    pub values: HashMap<String, NodeValue>,
    pub warnings: Vec<String>,
}

/// SetNodeValue: dispatch on socket kind; enum accepts string or int,
/// closure is silently ignored, node sockets warn as unimplemented.
pub fn set_node_value(node: &mut Node, socket: &SocketType, value: &VtValue) {
    use SocketKind::*;
    let mut warn = |node: &mut Node, w: Option<&'static str>| {
        if let Some(w) = w { node.warnings.push(w.to_string()); }
    };
    match socket.kind {
        Undefined => node.warnings.push(
            "Unexpected conversion: SocketType::UNDEFINED".to_string()),
        Boolean => { let (v, w) = convert_bool(value);
                     node.values.insert(socket.name.clone(), NodeValue::Bool(v)); warn(node, w); }
        Float => { let (v, w) = convert_float(value);
                   node.values.insert(socket.name.clone(), NodeValue::Float(v)); warn(node, w); }
        Int => { let (v, w) = convert_int(value);
                 node.values.insert(socket.name.clone(), NodeValue::Int(v)); warn(node, w); }
        Uint => { let (v, w) = convert_uint(value);
                  node.values.insert(socket.name.clone(), NodeValue::Uint(v)); warn(node, w); }
        Color | Vector | Point | Normal => {
            let (v, w) = convert_float3(value);
            node.values.insert(socket.name.clone(), NodeValue::Float3(v)); warn(node, w); }
        Point2 => { let (v, w) = convert_float2(value);
                    node.values.insert(socket.name.clone(), NodeValue::Float2(v)); warn(node, w); }
        Closure => {}
        String => { let (v, w) = convert_string(value);
                    node.values.insert(socket.name.clone(), NodeValue::String(v)); warn(node, w); }
        Enum => {
            // String form resolves through the enum table upstream; the
            // stand-in stores the string, ints store directly.
            if matches!(value, VtValue::Token(_) | VtValue::String(_)) {
                let (v, w) = convert_string(value);
                node.values.insert(socket.name.clone(), NodeValue::String(v)); warn(node, w);
            } else {
                let (v, w) = convert_int(value);
                node.values.insert(socket.name.clone(), NodeValue::Int(v)); warn(node, w);
            }
        }
        Transform => { let (v, w) = convert_transform(value);
                       node.values.insert(socket.name.clone(), NodeValue::Transform(v));
                       warn(node, w); }
        Node => node.warnings.push("Unimplemented conversion: SocketType::NODE".to_string()),
        BooleanArray => { node.values.insert(socket.name.clone(),
                              NodeValue::BoolArray(convert_bool_array(value))); }
        FloatArray => { node.values.insert(socket.name.clone(),
                            NodeValue::FloatArray(convert_float_array(value))); }
        IntArray => { node.values.insert(socket.name.clone(),
                          NodeValue::IntArray(convert_int_array(value))); }
        ColorArray | VectorArray | PointArray | NormalArray => {
            node.values.insert(socket.name.clone(),
                NodeValue::Float3Array(convert_float3_array(value))); }
        Point2Array => { node.values.insert(socket.name.clone(),
                             NodeValue::Float2Array(convert_float2_array(value))); }
        StringArray => { let (v, w) = convert_string_array(value);
                         node.values.insert(socket.name.clone(), NodeValue::StringArray(v));
                         warn(node, w); }
        TransformArray => { let (v, w) = convert_transform_array(value);
                            node.values.insert(socket.name.clone(),
                                NodeValue::TransformArray(v)); warn(node, w); }
        NodeArray => node.warnings.push(
            "Unimplemented conversion: SocketType::NODE_ARRAY".to_string()),
    }
}

/// GetNodeValue: mirror dispatch; enum reads back as int, closure/node
/// sockets return an empty value.
pub fn get_node_value(node: &Node, socket: &SocketType) -> VtValue {
    use SocketKind::*;
    let stored = node.values.get(&socket.name);
    match socket.kind {
        Undefined | Closure | Node | NodeArray => VtValue::Empty,
        Boolean => match stored { Some(NodeValue::Bool(v)) => VtValue::Bool(*v),
                                  _ => VtValue::Bool(false) },
        Float => match stored { Some(NodeValue::Float(v)) => VtValue::Float(*v),
                                _ => VtValue::Float(0.0) },
        Int | Enum => match stored {
            Some(NodeValue::Int(v)) => VtValue::Int(*v),
            Some(NodeValue::String(s)) => VtValue::String(s.clone()),
            _ => VtValue::Int(0) },
        Uint => match stored { Some(NodeValue::Uint(v)) => VtValue::Uint(*v),
                               _ => VtValue::Uint(0) },
        Color | Vector | Point | Normal => match stored {
            Some(NodeValue::Float3(v)) => from_float3(*v),
            _ => from_float3([0.0; 3]) },
        Point2 => match stored { Some(NodeValue::Float2(v)) => from_float2(*v),
                                 _ => from_float2([0.0; 2]) },
        String => match stored { Some(NodeValue::String(s)) => from_string(s),
                                 _ => from_string("") },
        Transform => match stored {
            Some(NodeValue::Transform(t)) => from_transform(t),
            _ => from_transform(&convert_matrix4(&IDENTITY)) },
        BooleanArray => match stored {
            Some(NodeValue::BoolArray(a)) => VtValue::BoolArray(a.clone()),
            _ => VtValue::BoolArray(Vec::new()) },
        FloatArray => match stored {
            Some(NodeValue::FloatArray(a)) => VtValue::FloatArray(a.clone()),
            _ => VtValue::FloatArray(Vec::new()) },
        IntArray => match stored {
            Some(NodeValue::IntArray(a)) => VtValue::IntArray(a.clone()),
            _ => VtValue::IntArray(Vec::new()) },
        ColorArray | VectorArray | PointArray | NormalArray => match stored {
            Some(NodeValue::Float3Array(a)) => VtValue::Vec3Array(a.clone()),
            _ => VtValue::Vec3Array(Vec::new()) },
        Point2Array => match stored {
            Some(NodeValue::Float2Array(a)) => VtValue::Vec2Array(a.clone()),
            _ => VtValue::Vec2Array(Vec::new()) },
        StringArray => match stored {
            Some(NodeValue::StringArray(a)) => VtValue::StringArray(a.clone()),
            _ => VtValue::StringArray(Vec::new()) },
        TransformArray => match stored {
            Some(NodeValue::TransformArray(a)) =>
                VtValue::Matrix4fArray(a.iter().map(matrix_from_cycles).collect()),
            _ => VtValue::Matrix4fArray(Vec::new()) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sock(name: &str, kind: SocketKind) -> SocketType {
        SocketType { name: name.into(), kind }
    }
    #[test]
    fn round_trips_and_fallbacks() {
        let mut n = Node::default();
        set_node_value(&mut n, &sock("roughness", SocketKind::Float), &VtValue::Int(1));
        assert_eq!(get_node_value(&n, &sock("roughness", SocketKind::Float)),
                   VtValue::Float(1.0));
        set_node_value(&mut n, &sock("color", SocketKind::Color),
                       &VtValue::Vec4([1.0, 0.5, 0.25, 0.0]));
        assert_eq!(get_node_value(&n, &sock("color", SocketKind::Color)),
                   VtValue::Vec3([1.0, 0.5, 0.25]));
        set_node_value(&mut n, &sock("file", SocketKind::String),
                       &VtValue::AssetPath { resolved: "/abs/tex.png".into(),
                                             authored: "tex.png".into() });
        assert_eq!(get_node_value(&n, &sock("file", SocketKind::String)),
                   VtValue::String("/abs/tex.png".into()));
        // Unconvertible value: zero plus warning.
        set_node_value(&mut n, &sock("x", SocketKind::Float), &VtValue::Token("no".into()));
        assert_eq!(get_node_value(&n, &sock("x", SocketKind::Float)), VtValue::Float(0.0));
        assert!(!n.warnings.is_empty());
        // Closure ignored, node socket warns.
        set_node_value(&mut n, &sock("bsdf", SocketKind::Closure), &VtValue::Empty);
        assert!(get_node_value(&n, &sock("bsdf", SocketKind::Closure)).is_empty());
    }
    #[test]
    fn transform_round_trip() {
        let mut m = IDENTITY; m[3] = [1.0, 2.0, 3.0, 1.0];
        let (t, w) = convert_transform(&VtValue::Matrix4d(m));
        assert!(w.is_none());
        assert_eq!(t[0][3], 1.0);
        assert_eq!(from_transform(&t), VtValue::Matrix4f(m));
        let (bad, w) = convert_transform(&VtValue::Float(1.0));
        assert!(w.is_some());
        assert_eq!(bad, convert_matrix4(&IDENTITY));
    }
}
