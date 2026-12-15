//! Rust port of `source/blender/nodes/shader/materialx/node_item.cc`: MaterialX item arithmetic, conversion and node creation over expression records.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/materialx/node_item.cc";
pub const ORIGINAL_LINES: u32 = 1169;
pub const STATUS: &str = "written-partial: MaterialX graph-element mutation (addNode/setConnectedNode/document placement) represented by expression-tree records; anonymous node naming delegated to node_graph port";

use std::cmp::Ordering;

/// Item types in upstream order; arithmetic types are ordered by cast rank.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum Type {
    Any = 0, Empty, Multioutput, String, Filename,
    Boolean, Integer, Float, Vector2, Vector3, Color3, Vector4, Color4,
    Bsdf, Edf, DisplacementShader, SurfaceShader, Material, SurfaceOpacity,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareOp { Less, LessEq, Eq, GreaterEq, Greater, NotEq }

/// Socket datatypes (DNA_node_types.h).
pub mod socket_type {
    pub const FLOAT: i32 = 0; pub const VECTOR: i32 = 1; pub const RGBA: i32 = 2;
    pub const SHADER: i32 = 3; pub const BOOLEAN: i32 = 4; pub const INT: i32 = 6;
    pub const STRING: i32 = 7;
}

#[derive(Clone, Debug, PartialEq)]
pub enum MxValue {
    Bool(bool), Int(i32), Float(f32), Vector2([f32; 2]), Vector3([f32; 3]),
    Vector4([f32; 4]), Color3([f32; 3]), Color4([f32; 4]),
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
    /// Numeric components; bool/int widen to a single float component.
    pub fn components(&self) -> Vec<f32> {
        match self {
            MxValue::Bool(b) => vec![if *b { 1.0 } else { 0.0 }],
            MxValue::Int(i) => vec![*i as f32],
            MxValue::Float(f) => vec![*f],
            MxValue::Vector2(v) => v.to_vec(), MxValue::Vector3(v) => v.to_vec(),
            MxValue::Vector4(v) => v.to_vec(), MxValue::Color3(v) => v.to_vec(),
            MxValue::Color4(v) => v.to_vec(),
            MxValue::String(_) | MxValue::Filename(_) => Vec::new(),
        }
    }
    /// Rebuild a value of `ty` from components. Boolean/Integer arithmetic
    /// results become Float upstream, so those map to Float here too.
    pub fn from_components(ty: Type, c: &[f32]) -> MxValue {
        let g = |i: usize| c.get(i).copied().unwrap_or(0.0);
        match ty {
            Type::Vector2 => MxValue::Vector2([g(0), g(1)]),
            Type::Vector3 => MxValue::Vector3([g(0), g(1), g(2)]),
            Type::Vector4 => MxValue::Vector4([g(0), g(1), g(2), g(3)]),
            Type::Color3 => MxValue::Color3([g(0), g(1), g(2)]),
            Type::Color4 => MxValue::Color4([g(0), g(1), g(2), g(3)]),
            _ => MxValue::Float(g(0)),
        }
    }
    pub fn value_string(&self) -> String {
        match self {
            MxValue::String(s) | MxValue::Filename(s) => s.clone(),
            _ => self.components().iter().map(|c| c.to_string())
                .collect::<Vec<_>>().join(","),
        }
    }
}
pub trait IntoMxValue { fn into_mx_value(self) -> MxValue; }
impl IntoMxValue for bool { fn into_mx_value(self) -> MxValue { MxValue::Bool(self) } }
impl IntoMxValue for i32 { fn into_mx_value(self) -> MxValue { MxValue::Int(self) } }
impl IntoMxValue for f32 { fn into_mx_value(self) -> MxValue { MxValue::Float(self) } }
impl IntoMxValue for [f32; 2] { fn into_mx_value(self) -> MxValue { MxValue::Vector2(self) } }
impl IntoMxValue for [f32; 3] { fn into_mx_value(self) -> MxValue { MxValue::Vector3(self) } }
impl IntoMxValue for [f32; 4] { fn into_mx_value(self) -> MxValue { MxValue::Vector4(self) } }
impl IntoMxValue for String { fn into_mx_value(self) -> MxValue { MxValue::String(self) } }
impl IntoMxValue for &str { fn into_mx_value(self) -> MxValue { MxValue::String(self.to_string()) } }
impl IntoMxValue for MxValue { fn into_mx_value(self) -> MxValue { self } }

#[derive(Clone, Debug, PartialEq)]
pub enum ItemRepr {
    Empty,
    Value(MxValue),
    Node { name: Option<String>, category: String,
           inputs: Vec<(String, NodeItem)>, outputs: Vec<(String, Type)> },
    Input { name: String, connected: Option<Box<NodeItem>> },
    Output { name: String, connected: Option<Box<NodeItem>>, interface_name: Option<String> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeItem { pub item_type: Type, pub repr: ItemRepr, pub graph_id: u64 }
impl Default for NodeItem {
    fn default() -> Self { Self { item_type: Type::Empty, repr: ItemRepr::Empty, graph_id: 0 } }
}

impl NodeItem {
    pub fn new(graph_id: u64) -> Self {
        Self { item_type: Type::Empty, repr: ItemRepr::Empty, graph_id }
    }
    pub fn type_from_str(type_str: &str) -> Type {
        match type_str {
            "multioutput" => Type::Multioutput, "string" => Type::String,
            "filename" => Type::Filename, "boolean" => Type::Boolean,
            "integer" => Type::Integer, "float" => Type::Float,
            "vector2" => Type::Vector2, "vector3" => Type::Vector3,
            "vector4" => Type::Vector4, "color3" => Type::Color3,
            "color4" => Type::Color4, "BSDF" => Type::Bsdf, "EDF" => Type::Edf,
            "displacementshader" => Type::DisplacementShader,
            "surfaceshader" => Type::SurfaceShader, "material" => Type::Material,
            _ => Type::Empty,
        }
    }
    pub fn type_to_str(ty: Type) -> &'static str {
        match ty {
            Type::Any => "any", Type::Empty => "", Type::Multioutput => "multioutput",
            Type::String => "string", Type::Filename => "filename",
            Type::Boolean => "boolean", Type::Integer => "integer",
            Type::Float => "float", Type::Vector2 => "vector2",
            Type::Vector3 => "vector3", Type::Vector4 => "vector4",
            Type::Color3 => "color3", Type::Color4 => "color4",
            Type::Bsdf => "BSDF", Type::Edf => "EDF",
            Type::DisplacementShader => "displacementshader",
            Type::SurfaceShader => "surfaceshader", Type::Material => "material",
            Type::SurfaceOpacity => "opacity",
        }
    }
    pub fn is_arithmetic_type(ty: Type) -> bool {
        ty >= Type::Boolean && ty <= Type::Color4
    }
    pub fn is_truthy(&self) -> bool { !matches!(self.repr, ItemRepr::Empty) }
    pub fn empty(&self) -> Self { Self::new(self.graph_id) }
    pub fn val<T: IntoMxValue>(&self, data: T) -> Self {
        let value = data.into_mx_value();
        Self { item_type: value.value_type(), repr: ItemRepr::Value(value), graph_id: self.graph_id }
    }
    pub fn value(&self) -> Option<&MxValue> {
        match &self.repr { ItemRepr::Value(v) => Some(v), _ => None }
    }
    pub fn node_name(&self) -> Option<&str> {
        match &self.repr {
            ItemRepr::Node { name, .. } => name.as_deref(), _ => None }
    }
    pub fn set_node_name(&mut self, name: String) {
        if let ItemRepr::Node { name: n, .. } = &mut self.repr { *n = Some(name); }
    }

    pub fn create_node(&self, category: &str, ty: Type) -> Self {
        Self { item_type: ty, graph_id: self.graph_id,
            repr: ItemRepr::Node { name: None, category: category.to_string(),
                inputs: Vec::new(), outputs: Vec::new() } }
    }
    pub fn create_node_with_inputs(&self, category: &str, ty: Type,
                                   inputs: Vec<(&str, NodeItem)>) -> Self {
        let mut res = self.create_node(category, ty);
        for (name, item) in inputs {
            if item.is_truthy() { res.set_input(name, item); }
        }
        res
    }
    /// Wire an input. Surface-shader nodes connect through a named graph
    /// output (`<node>_out`); input items set the interface name. Returns
    /// false for an empty item (upstream logs a warning).
    pub fn set_input(&mut self, in_name: &str, item: NodeItem) -> bool {
        let wired = match &item.repr {
            ItemRepr::Empty => return false,
            ItemRepr::Node { name, .. } if self.item_type == Type::SurfaceShader => {
                let out_name = format!("{}_out", name.clone().unwrap_or_default());
                NodeItem { item_type: item.item_type, graph_id: self.graph_id,
                    repr: ItemRepr::Output { name: out_name,
                        connected: Some(Box::new(item)), interface_name: None } }
            }
            ItemRepr::Input { name, .. } => NodeItem {
                item_type: item.item_type, graph_id: self.graph_id,
                repr: ItemRepr::Input { name: name.clone(), connected: None } },
            _ => item,
        };
        if let ItemRepr::Node { inputs, .. } = &mut self.repr {
            if let Some(slot) = inputs.iter_mut().find(|(n, _)| n == in_name) {
                slot.1 = wired;
            } else {
                inputs.push((in_name.to_string(), wired));
            }
            true
        } else { false }
    }
    pub fn set_input_value<T: IntoMxValue>(&mut self, in_name: &str, value: T) -> bool {
        let item = self.val(value);
        self.set_input(in_name, item)
    }
    pub fn add_output(&mut self, out_name: &str, out_type: Type) -> Self {
        if let ItemRepr::Node { outputs, .. } = &mut self.repr {
            outputs.push((out_name.to_string(), out_type));
        }
        Self { item_type: out_type, graph_id: self.graph_id,
            repr: ItemRepr::Output { name: out_name.to_string(),
                connected: Some(Box::new(self.clone())), interface_name: None } }
    }
    pub fn create_input(&self, name: &str, item: NodeItem) -> Self {
        if !matches!(item.repr, ItemRepr::Node { .. }) { return self.empty(); }
        Self { item_type: item.item_type, graph_id: self.graph_id,
            repr: ItemRepr::Input { name: name.to_string(),
                connected: Some(Box::new(item)) } }
    }
    pub fn create_output(&self, name: &str, item: NodeItem) -> Self {
        match &item.repr {
            ItemRepr::Node { .. } => Self { item_type: item.item_type,
                graph_id: self.graph_id,
                repr: ItemRepr::Output { name: name.to_string(),
                    connected: Some(Box::new(item)), interface_name: None } },
            ItemRepr::Input { name: in_name, .. } => Self {
                item_type: item.item_type, graph_id: self.graph_id,
                repr: ItemRepr::Output { name: name.to_string(), connected: None,
                    interface_name: Some(in_name.clone()) } },
            _ => self.empty(),
        }
    }

    fn cast_types(item1: &mut NodeItem, item2: &mut NodeItem) -> Type {
        let (t1, t2) = (item1.item_type, item2.item_type);
        if t1 == t2 { return t1; }
        if !Self::is_arithmetic_type(t1) || !Self::is_arithmetic_type(t2) {
            return Type::Empty;
        }
        if t1 < t2 { *item1 = item1.convert(t2); t2 }
        else { *item2 = item2.convert(t1); t1 }
    }
    fn is_arithmetic(&self) -> bool { Self::is_arithmetic_type(self.item_type) }

    fn arithmetic_unary<F: Fn(f32) -> f32>(&self, category: &str, func: F) -> Self {
        debug_assert!(self.is_arithmetic());
        if let Some(v) = self.value() {
            let comps: Vec<f32> = v.components().iter().map(|c| func(*c)).collect();
            return self.val(MxValue::from_components(self.item_type, &comps));
        }
        self.create_node_with_inputs(category, self.item_type, vec![("in", self.clone())])
    }
    fn arithmetic_binary<F: Fn(f32, f32) -> f32>(&self, other: &NodeItem,
            category: &str, func: F) -> Self {
        let mut item1 = self.clone();
        let mut item2 = other.clone();
        let to_type = Self::cast_types(&mut item1, &mut item2);
        if to_type == Type::Empty { return self.empty(); }
        if let (Some(v1), Some(v2)) = (item1.value(), item2.value()) {
            let (c1, c2) = (v1.components(), v2.components());
            let comps: Vec<f32> = c1.iter().zip(c2.iter())
                .map(|(a, b)| func(*a, *b)).collect();
            return self.val(MxValue::from_components(to_type, &comps));
        }
        // MaterialX > 1.38 names atan2 inputs iny/inx.
        let inputs = if category == "atan2" {
            vec![("iny", item1), ("inx", item2)]
        } else {
            vec![("in1", item1), ("in2", item2)]
        };
        self.create_node_with_inputs(category, to_type, inputs)
    }

    pub fn add(&self, other: &NodeItem) -> Self {
        if matches!(self.item_type, Type::Bsdf | Type::Edf) {
            if other.item_type != self.item_type { return self.empty(); }
            return self.create_node_with_inputs("add", self.item_type,
                vec![("in1", self.clone()), ("in2", other.clone())]);
        }
        self.arithmetic_binary(other, "add", |a, b| a + b)
    }
    pub fn subtract(&self, other: &NodeItem) -> Self {
        self.arithmetic_binary(other, "subtract", |a, b| a - b)
    }
    pub fn negate(&self) -> Self { self.val(0.0f32).subtract(self) }
    pub fn multiply(&self, other: &NodeItem) -> Self {
        if matches!(self.item_type, Type::Bsdf | Type::Edf) {
            if !matches!(other.item_type, Type::Float | Type::Color3) {
                return self.empty();
            }
            return self.create_node_with_inputs("multiply", self.item_type,
                vec![("in1", self.clone()), ("in2", other.clone())]);
        }
        self.arithmetic_binary(other, "multiply", |a, b| a * b)
    }
    pub fn divide(&self, other: &NodeItem) -> Self {
        self.arithmetic_binary(other, "divide", |a, b| if b == 0.0 { 0.0 } else { a / b })
    }
    pub fn modulo(&self, other: &NodeItem) -> Self {
        self.arithmetic_binary(other, "modulo", |a, b| if b == 0.0 { 0.0 } else { a % b })
    }
    pub fn power(&self, other: &NodeItem) -> Self {
        self.arithmetic_binary(other, "power", |a, b| a.powf(b))
    }
    pub fn extract(&self, index: i32) -> Self {
        debug_assert!(self.is_arithmetic());
        if let Some(v) = self.value() {
            let comps = v.components();
            let picked = comps.get(index as usize).copied().unwrap_or(0.0);
            return self.val(picked);
        }
        self.create_node_with_inputs("extract", Type::Float,
            vec![("in", self.clone()), ("index", self.val(index))])
    }
    pub fn equals(&self, other: &NodeItem) -> bool {
        if !self.is_truthy() { return !other.is_truthy(); }
        if !other.is_truthy() { return false; }
        if let (ItemRepr::Node { name: Some(a), .. },
                ItemRepr::Node { name: Some(b), .. }) = (&self.repr, &other.repr) {
            if a == b { return true; }
        }
        let self_is_node = matches!(self.repr, ItemRepr::Node { .. });
        let other_is_node = matches!(other.repr, ItemRepr::Node { .. });
        if (self_is_node && other.value().is_some())
            || (self.value().is_some() && other_is_node) { return false; }
        let mut item1 = self.clone();
        let mut item2 = other.clone();
        if Self::cast_types(&mut item1, &mut item2) == Type::Empty { return false; }
        match (item1.value(), item2.value()) {
            (Some(a), Some(b)) => a.value_string() == b.value_string(),
            _ => false,
        }
    }

    pub fn abs(&self) -> Self { self.arithmetic_unary("absval", |a| a.abs()) }
    pub fn floor(&self) -> Self { self.arithmetic_unary("floor", |a| a.floor()) }
    pub fn ceil(&self) -> Self { self.arithmetic_unary("ceil", |a| a.ceil()) }
    pub fn length(&self) -> Self {
        if self.value().is_some() { return self.dotproduct(self).sqrt(); }
        self.create_node_with_inputs("magnitude", Type::Float,
            vec![("in", self.to_vector())])
    }
    pub fn normalize(&self) -> Self {
        if self.value().is_some() { return self.divide(&self.length()); }
        self.create_node_with_inputs("normalize", Type::Vector3,
            vec![("in", self.to_vector())])
    }
    pub fn min(&self, other: &NodeItem) -> Self {
        self.arithmetic_binary(other, "min", |a, b| a.min(b))
    }
    pub fn max(&self, other: &NodeItem) -> Self {
        self.arithmetic_binary(other, "max", |a, b| a.max(b))
    }
    pub fn dotproduct(&self, other: &NodeItem) -> Self {
        if self.value().is_some() && other.value().is_some() {
            let product = self.multiply(other);
            let sum: f32 = product.value()
                .map(|v| v.components().iter().sum()).unwrap_or(0.0);
            return self.val(sum);
        }
        let mut item1 = self.to_vector();
        let mut item2 = other.to_vector();
        Self::cast_types(&mut item1, &mut item2);
        self.create_node_with_inputs("dotproduct", Type::Float,
            vec![("in1", item1), ("in2", item2)])
    }
    /// `self` is the mix factor.
    pub fn mix(&self, val1: &NodeItem, val2: &NodeItem) -> Self {
        let all_values = self.value().is_some() && val1.value().is_some()
            && val2.value().is_some();
        if all_values || self.item_type != Type::Float {
            return self.val(1.0f32).subtract(self).multiply(val1)
                .add(&self.multiply(val2));
        }
        if matches!(val1.item_type, Type::Bsdf | Type::Edf) {
            debug_assert_eq!(val2.item_type, val1.item_type);
            return self.create_node_with_inputs("mix", val1.item_type,
                vec![("bg", val1.clone()), ("fg", val2.clone()), ("mix", self.clone())]);
        }
        let mut item1 = val1.clone();
        let mut item2 = val2.clone();
        let to_type = Self::cast_types(&mut item1, &mut item2);
        self.create_node_with_inputs("mix", to_type,
            vec![("bg", item1), ("fg", item2), ("mix", self.clone())])
    }
    pub fn clamp_items(&self, min_val: &NodeItem, max_val: &NodeItem) -> Self {
        if self.value().is_some() && min_val.value().is_some() && max_val.value().is_some() {
            return self.min(max_val).max(min_val);
        }
        if min_val.item_type == Type::Float && max_val.item_type == Type::Float {
            return self.create_node_with_inputs("clamp", self.item_type,
                vec![("in", self.clone()), ("low", min_val.clone()),
                     ("high", max_val.clone())]);
        }
        self.create_node_with_inputs("clamp", self.item_type,
            vec![("in", self.clone()),
                 ("low", min_val.convert(self.item_type)),
                 ("high", max_val.convert(self.item_type))])
    }
    pub fn clamp(&self, min_val: f32, max_val: f32) -> Self {
        self.clamp_items(&self.val(min_val), &self.val(max_val))
    }
    pub fn rotate_axis(&self, angle: &NodeItem, axis: &NodeItem) -> Self {
        debug_assert_eq!(self.item_type, Type::Vector3);
        self.create_node_with_inputs("rotate3d", Type::Vector3,
            vec![("in", self.clone()), ("amount", angle.clone()), ("axis", axis.clone())])
    }
    /// Euler rotation, angles in degrees; invert reverses the axis order.
    pub fn rotate_xyz(&self, angle_xyz: &NodeItem, invert: bool) -> Self {
        let (x, y, z) = (angle_xyz.extract(0), angle_xyz.extract(1), angle_xyz.extract(2));
        let x_axis = self.val([1.0f32, 0.0, 0.0]);
        let y_axis = self.val([0.0f32, 1.0, 0.0]);
        let z_axis = self.val([0.0f32, 0.0, 1.0]);
        if invert {
            self.rotate_axis(&z, &z_axis).rotate_axis(&y, &y_axis).rotate_axis(&x, &x_axis)
        } else {
            self.rotate_axis(&x, &x_axis).rotate_axis(&y, &y_axis).rotate_axis(&z, &z_axis)
        }
    }
    pub fn sin(&self) -> Self { self.to_vector().arithmetic_unary("sin", |a| a.sin()) }
    pub fn cos(&self) -> Self { self.to_vector().arithmetic_unary("cos", |a| a.cos()) }
    pub fn tan(&self) -> Self { self.to_vector().arithmetic_unary("tan", |a| a.tan()) }
    pub fn asin(&self) -> Self { self.to_vector().arithmetic_unary("asin", |a| a.asin()) }
    pub fn acos(&self) -> Self { self.to_vector().arithmetic_unary("acos", |a| a.acos()) }
    pub fn atan(&self) -> Self { self.to_vector().arithmetic_unary("atan", |a| a.atan()) }
    pub fn atan2(&self, other: &NodeItem) -> Self {
        self.to_vector().arithmetic_binary(other, "atan2", |a, b| a.atan2(b))
    }
    pub fn sinh(&self) -> Self {
        let v = self.to_vector();
        v.exp().subtract(&v.negate().exp()).divide(&self.val(2.0f32))
    }
    pub fn cosh(&self) -> Self {
        let v = self.to_vector();
        v.exp().add(&v.negate().exp()).divide(&self.val(2.0f32))
    }
    pub fn tanh(&self) -> Self {
        let v = self.to_vector();
        let (a, b) = (v.exp(), v.negate().exp());
        a.subtract(&b).divide(&a.add(&b))
    }
    pub fn ln(&self) -> Self { self.to_vector().arithmetic_unary("ln", |a| a.ln()) }
    pub fn sqrt(&self) -> Self { self.to_vector().arithmetic_unary("sqrt", |a| a.sqrt()) }
    pub fn sign(&self) -> Self {
        self.arithmetic_unary("sign",
            |a| if a < 0.0 { -1.0 } else if a == 0.0 { 0.0 } else { 1.0 })
    }
    pub fn exp(&self) -> Self { self.to_vector().arithmetic_unary("exp", |a| a.exp()) }

    pub fn is_convertible(from_socket_type: i32, to_type: Type) -> bool {
        use socket_type as s;
        match to_type {
            Type::Any => true,
            Type::Empty | Type::Multioutput => false,
            Type::String | Type::Filename => from_socket_type == s::STRING,
            Type::Boolean => from_socket_type == s::BOOLEAN,
            Type::Integer => from_socket_type == s::INT,
            Type::Float | Type::Vector2 | Type::Vector3 | Type::Color3
            | Type::Vector4 | Type::Color4 | Type::DisplacementShader =>
                matches!(from_socket_type, s::FLOAT | s::VECTOR | s::RGBA),
            Type::Edf => matches!(from_socket_type, s::FLOAT | s::VECTOR | s::RGBA | s::SHADER),
            Type::Bsdf | Type::SurfaceShader | Type::Material | Type::SurfaceOpacity =>
                from_socket_type == s::SHADER,
        }
    }

    pub fn convert(&self, to_type: Type) -> Self {
        let from_type = self.item_type;
        if from_type == Type::Empty || from_type == to_type || to_type == Type::Any {
            return self.clone();
        }
        let to_type = match to_type {
            Type::Edf => {
                if Self::is_arithmetic_type(from_type) {
                    return self.create_node_with_inputs("uniform_edf", Type::Edf,
                        vec![("color", self.convert(Type::Color3))]);
                }
                return self.empty();
            }
            Type::DisplacementShader => {
                if Self::is_arithmetic_type(from_type) {
                    return self.create_node_with_inputs("displacement",
                        Type::DisplacementShader,
                        vec![("displacement", self.convert(Type::Vector3))]);
                }
                return self.empty();
            }
            // Surface opacity is just a float.
            Type::SurfaceOpacity => Type::Float,
            Type::Bsdf | Type::SurfaceShader | Type::Material => return self.empty(),
            other => other,
        };
        if from_type == to_type { return self.clone(); }
        if !Self::is_arithmetic_type(from_type) || !Self::is_arithmetic_type(to_type) {
            return self.empty();
        }
        if to_type == Type::Float { return self.extract(0); }
        // Conversions that go through intermediate types.
        let via: Option<&[Type]> = match (from_type, to_type) {
            (Type::Boolean, Type::Integer) => None,
            (Type::Boolean | Type::Integer, t) if t != Type::Float =>
                Some(&[Type::Float]),
            (Type::Vector2, Type::Vector4 | Type::Color3) => Some(&[Type::Vector3]),
            (Type::Vector2, Type::Color4) => Some(&[Type::Vector3, Type::Color3]),
            (Type::Vector3, Type::Color4) => Some(&[Type::Color3]),
            (Type::Vector4, Type::Vector2 | Type::Color3) => Some(&[Type::Vector3]),
            (Type::Color3, Type::Vector2 | Type::Vector4) => Some(&[Type::Vector3]),
            (Type::Color4, Type::Vector2) => Some(&[Type::Vector4, Type::Vector3]),
            (Type::Color4, Type::Vector3) => Some(&[Type::Vector4]),
            _ => None,
        };
        if let Some(steps) = via {
            let mut item = self.clone();
            for step in steps { item = item.convert(*step); }
            return item.convert(to_type);
        }
        if let Some(v) = self.value() {
            let c = v.components();
            let g = |i: usize| c.get(i).copied().unwrap_or(0.0);
            let converted = match (from_type, to_type) {
                (Type::Boolean, Type::Integer) =>
                    MxValue::Int(if g(0) != 0.0 { 1 } else { 0 }),
                (Type::Float, Type::Vector2) => MxValue::Vector2([g(0), g(0)]),
                (Type::Float, Type::Vector3) => MxValue::Vector3([g(0); 3]),
                (Type::Float, Type::Vector4) => MxValue::Vector4([g(0), g(0), g(0), 1.0]),
                (Type::Float, Type::Color3) => MxValue::Color3([g(0); 3]),
                (Type::Float, Type::Color4) => MxValue::Color4([g(0), g(0), g(0), 1.0]),
                (Type::Vector2, Type::Vector3) => MxValue::Vector3([g(0), g(1), 0.0]),
                (Type::Vector3, Type::Vector2) => MxValue::Vector2([g(0), g(1)]),
                (Type::Vector3, Type::Vector4) => MxValue::Vector4([g(0), g(1), g(2), 0.0]),
                (Type::Vector3, Type::Color3) => MxValue::Color3([g(0), g(1), g(2)]),
                (Type::Vector4, Type::Vector3) => MxValue::Vector3([g(0), g(1), g(2)]),
                (Type::Vector4, Type::Color4) => MxValue::Color4([g(0), g(1), g(2), g(3)]),
                (Type::Color3, Type::Vector3) => MxValue::Vector3([g(0), g(1), g(2)]),
                (Type::Color3, Type::Color4) => MxValue::Color4([g(0), g(1), g(2), 1.0]),
                (Type::Color4, Type::Vector4) => MxValue::Vector4([g(0), g(1), g(2), g(3)]),
                (Type::Color4, Type::Color3) => MxValue::Color3([g(0), g(1), g(2)]),
                _ => return self.empty(),
            };
            return Self { item_type: converted.value_type(),
                repr: ItemRepr::Value(converted), graph_id: self.graph_id };
        }
        self.create_node_with_inputs("convert", to_type, vec![("in", self.clone())])
    }
    pub fn to_vector(&self) -> Self {
        match self.item_type {
            Type::Float | Type::Vector2 | Type::Vector3 | Type::Vector4 => self.clone(),
            Type::Color3 => self.convert(Type::Vector3),
            Type::Color4 => self.convert(Type::Vector4),
            _ => self.empty(),
        }
    }
    pub fn if_else(&self, op: CompareOp, other: &NodeItem,
                   if_val: &NodeItem, else_val: &NodeItem) -> Self {
        match op {
            CompareOp::Less => return self.if_else(CompareOp::GreaterEq, other, else_val, if_val),
            CompareOp::LessEq => return self.if_else(CompareOp::Greater, other, else_val, if_val),
            CompareOp::NotEq => return self.if_else(CompareOp::Eq, other, else_val, if_val),
            _ => {}
        }
        if self.item_type != Type::Float || other.item_type != Type::Float {
            return self.empty();
        }
        let mut item1 = if_val.clone();
        let mut item2 = else_val.clone();
        let to_type = Self::cast_types(&mut item1, &mut item2);
        if to_type == Type::Empty { return self.empty(); }
        let (category, ord): (&str, Ordering) = match op {
            CompareOp::Greater => ("ifgreater", Ordering::Greater),
            CompareOp::GreaterEq => ("ifgreatereq", Ordering::Greater),
            CompareOp::Eq => ("ifequal", Ordering::Equal),
            _ => unreachable!(),
        };
        if let (Some(a), Some(b)) = (self.value(), other.value()) {
            let (a, b) = (a.components()[0], b.components()[0]);
            let take_if = match op {
                CompareOp::Greater => a > b,
                CompareOp::GreaterEq => a >= b,
                _ => a == b,
            };
            let _ = ord;
            return if take_if { item1 } else { item2 };
        }
        self.create_node_with_inputs(category, to_type,
            vec![("value1", self.clone()), ("value2", other.clone()),
                 ("in1", item1), ("in2", item2)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn base() -> NodeItem { NodeItem::new(1) }
    #[test] fn constant_folding() {
        let a = base().val(2.0f32);
        let b = base().val(3.0f32);
        assert_eq!(a.add(&b).value(), Some(&MxValue::Float(5.0)));
        assert_eq!(a.divide(&base().val(0.0f32)).value(), Some(&MxValue::Float(0.0)));
        let v = base().val([1.0f32, 2.0, 3.0]);
        assert_eq!(v.dotproduct(&v).value(), Some(&MxValue::Float(14.0)));
        assert_eq!(v.extract(1).value(), Some(&MxValue::Float(2.0)));
    }
    #[test] fn conversions() {
        let f = base().val(0.25f32);
        assert_eq!(f.convert(Type::Color4).value(),
                   Some(&MxValue::Color4([0.25, 0.25, 0.25, 1.0])));
        assert_eq!(f.convert(Type::Bsdf).item_type, Type::Empty);
        assert_eq!(NodeItem::type_from_str("color3"), Type::Color3);
        assert!(NodeItem::is_convertible(socket_type::SHADER, Type::Bsdf));
        assert!(!NodeItem::is_convertible(socket_type::FLOAT, Type::Bsdf));
    }
    #[test] fn node_creation_and_mix() {
        let factor = base().create_node("texcoord", Type::Float);
        let mixed = factor.mix(&base().val(0.0f32), &base().val(1.0f32));
        assert!(matches!(mixed.repr, ItemRepr::Node { .. }));
        let chosen = base().val(2.0f32).if_else(CompareOp::Greater,
            &base().val(1.0f32), &base().val(10.0f32), &base().val(20.0f32));
        assert_eq!(chosen.value(), Some(&MxValue::Float(10.0)));
    }
}
