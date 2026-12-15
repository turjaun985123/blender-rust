//! Implicit conversions between attribute data types: the registry
//! of pairwise converters, single/span conversion, and lazy
//! converted array views (read-only and mutable write-back).

use std::collections::HashMap;
use std::sync::OnceLock;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/type_conversions.cc";
pub const ORIGINAL_LINES: u32 = 1037;
pub const STATUS: &str =
    "written-partial: CPPType/GVArray/GField/multi-function machinery replaced by a typed \
     Value model; color encode/decode uses sRGB transfer instead of OCIO color management";

/// Data types participating in implicit conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TypeId {
    Float,
    Float2,
    Float3,
    Float4,
    Int,
    Short2,
    Int2,
    Int3,
    Int8,
    Bool,
    Color,
    ByteColor,
    Quaternion,
    Float4x4,
}

impl TypeId {
    pub fn name(self) -> &'static str {
        match self {
            TypeId::Float => "float",
            TypeId::Float2 => "float2",
            TypeId::Float3 => "float3",
            TypeId::Float4 => "float4",
            TypeId::Int => "int",
            TypeId::Short2 => "short2",
            TypeId::Int2 => "int2",
            TypeId::Int3 => "int3",
            TypeId::Int8 => "int8",
            TypeId::Bool => "bool",
            TypeId::Color => "ColorGeometry4f",
            TypeId::ByteColor => "ColorGeometry4b",
            TypeId::Quaternion => "Quaternion",
            TypeId::Float4x4 => "float4x4",
        }
    }
    /// Types in the fully-connected conversion graph.
    fn is_main(self) -> bool {
        !matches!(self, TypeId::Quaternion | TypeId::Float4x4)
    }
}

pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
pub type Short2 = [i16; 2];
pub type Int2 = [i32; 2];
pub type Int3 = [i32; 3];
pub type Color = [f32; 4];
pub type ByteColor = [u8; 4];
/// Quaternion in (w, x, y, z) order.
pub type Quaternion = [f32; 4];
/// Column-major 4x4 matrix.
pub type Float4x4 = [[f32; 4]; 4];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Float(f32),
    Float2(Float2),
    Float3(Float3),
    Float4(Float4),
    Int(i32),
    Short2(Short2),
    Int2(Int2),
    Int3(Int3),
    Int8(i8),
    Bool(bool),
    Color(Color),
    ByteColor(ByteColor),
    Quaternion(Quaternion),
    Float4x4(Float4x4),
}

impl Value {
    pub fn type_id(&self) -> TypeId {
        match self {
            Value::Float(_) => TypeId::Float,
            Value::Float2(_) => TypeId::Float2,
            Value::Float3(_) => TypeId::Float3,
            Value::Float4(_) => TypeId::Float4,
            Value::Int(_) => TypeId::Int,
            Value::Short2(_) => TypeId::Short2,
            Value::Int2(_) => TypeId::Int2,
            Value::Int3(_) => TypeId::Int3,
            Value::Int8(_) => TypeId::Int8,
            Value::Bool(_) => TypeId::Bool,
            Value::Color(_) => TypeId::Color,
            Value::ByteColor(_) => TypeId::ByteColor,
            Value::Quaternion(_) => TypeId::Quaternion,
            Value::Float4x4(_) => TypeId::Float4x4,
        }
    }
    pub fn default_for(type_id: TypeId) -> Value {
        match type_id {
            TypeId::Float => Value::Float(0.0),
            TypeId::Float2 => Value::Float2([0.0; 2]),
            TypeId::Float3 => Value::Float3([0.0; 3]),
            TypeId::Float4 => Value::Float4([0.0; 4]),
            TypeId::Int => Value::Int(0),
            TypeId::Short2 => Value::Short2([0; 2]),
            TypeId::Int2 => Value::Int2([0; 2]),
            TypeId::Int3 => Value::Int3([0; 3]),
            TypeId::Int8 => Value::Int8(0),
            TypeId::Bool => Value::Bool(false),
            TypeId::Color => Value::Color([0.0, 0.0, 0.0, 1.0]),
            TypeId::ByteColor => Value::ByteColor([0, 0, 0, 255]),
            TypeId::Quaternion => Value::Quaternion([1.0, 0.0, 0.0, 0.0]),
            TypeId::Float4x4 => {
                let mut m = [[0.0; 4]; 4];
                for i in 0..4 {
                    m[i][i] = 1.0;
                }
                Value::Float4x4(m)
            }
        }
    }
}

/* ------------------------------------------------------------------ */
/* Color encode/decode and luminance                                   */
/* ------------------------------------------------------------------ */

fn srgb_encode_channel(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let encoded = if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round() as u8
}

fn srgb_decode_channel(v: u8) -> f32 {
    let v = v as f32 / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

pub fn color_encode(color: Color) -> ByteColor {
    [
        srgb_encode_channel(color[0]),
        srgb_encode_channel(color[1]),
        srgb_encode_channel(color[2]),
        (color[3].clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

pub fn color_decode(color: ByteColor) -> Color {
    [
        srgb_decode_channel(color[0]),
        srgb_decode_channel(color[1]),
        srgb_decode_channel(color[2]),
        color[3] as f32 / 255.0,
    ]
}

pub fn color_luminance(color: Color) -> f32 {
    0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2]
}

/* ------------------------------------------------------------------ */
/* Quaternion helpers                                                  */
/* ------------------------------------------------------------------ */

/// Euler XYZ angles (radians) to quaternion.
pub fn euler_xyz_to_quaternion(euler: Float3) -> Quaternion {
    let (sx, cx) = (euler[0] / 2.0).sin_cos();
    let (sy, cy) = (euler[1] / 2.0).sin_cos();
    let (sz, cz) = (euler[2] / 2.0).sin_cos();
    // q = qz * qy * qx (XYZ intrinsic order as in Blender).
    [
        cz * cy * cx + sz * sy * sx,
        cz * cy * sx - sz * sy * cx,
        cz * sy * cx + sz * cy * sx,
        sz * cy * cx - cz * sy * sx,
    ]
}

pub fn quaternion_to_euler_xyz(q: Quaternion) -> Float3 {
    let [w, x, y, z] = q;
    let sin_x = 2.0 * (w * x + y * z);
    let cos_x = 1.0 - 2.0 * (x * x + y * y);
    let euler_x = sin_x.atan2(cos_x);
    let sin_y = (2.0 * (w * y - z * x)).clamp(-1.0, 1.0);
    let euler_y = sin_y.asin();
    let sin_z = 2.0 * (w * z + x * y);
    let cos_z = 1.0 - 2.0 * (y * y + z * z);
    let euler_z = sin_z.atan2(cos_z);
    [euler_x, euler_y, euler_z]
}

pub fn quaternion_to_float4x4(q: Quaternion) -> Float4x4 {
    let len = (q[0].powi(2) + q[1].powi(2) + q[2].powi(2) + q[3].powi(2)).sqrt();
    let [w, x, y, z] = if len > 1e-9 {
        [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
    } else {
        [1.0, 0.0, 0.0, 0.0]
    };
    let mut m = [[0.0f32; 4]; 4];
    m[0] = [
        1.0 - 2.0 * (y * y + z * z),
        2.0 * (x * y + w * z),
        2.0 * (x * z - w * y),
        0.0,
    ];
    m[1] = [
        2.0 * (x * y - w * z),
        1.0 - 2.0 * (x * x + z * z),
        2.0 * (y * z + w * x),
        0.0,
    ];
    m[2] = [
        2.0 * (x * z + w * y),
        2.0 * (y * z - w * x),
        1.0 - 2.0 * (x * x + y * y),
        0.0,
    ];
    m[3] = [0.0, 0.0, 0.0, 1.0];
    m
}

/// Rotation matrix (columns normalized first) to quaternion.
pub fn float4x4_to_quaternion(m: &Float4x4) -> Quaternion {
    let mut r = [[0.0f32; 3]; 3];
    for col in 0..3 {
        let len =
            (m[col][0].powi(2) + m[col][1].powi(2) + m[col][2].powi(2)).sqrt().max(1e-9);
        for row in 0..3 {
            r[col][row] = m[col][row] / len;
        }
    }
    let trace = r[0][0] + r[1][1] + r[2][2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [
            s / 4.0,
            (r[1][2] - r[2][1]) / s,
            (r[2][0] - r[0][2]) / s,
            (r[0][1] - r[1][0]) / s,
        ]
    } else if r[0][0] > r[1][1] && r[0][0] > r[2][2] {
        let s = (1.0 + r[0][0] - r[1][1] - r[2][2]).sqrt() * 2.0;
        [
            (r[1][2] - r[2][1]) / s,
            s / 4.0,
            (r[1][0] + r[0][1]) / s,
            (r[2][0] + r[0][2]) / s,
        ]
    } else if r[1][1] > r[2][2] {
        let s = (1.0 + r[1][1] - r[0][0] - r[2][2]).sqrt() * 2.0;
        [
            (r[2][0] - r[0][2]) / s,
            (r[1][0] + r[0][1]) / s,
            s / 4.0,
            (r[2][1] + r[1][2]) / s,
        ]
    } else {
        let s = (1.0 + r[2][2] - r[0][0] - r[1][1]).sqrt() * 2.0;
        [
            (r[0][1] - r[1][0]) / s,
            (r[2][0] + r[0][2]) / s,
            (r[2][1] + r[1][2]) / s,
            s / 4.0,
        ]
    };
    let len = (q[0].powi(2) + q[1].powi(2) + q[2].powi(2) + q[3].powi(2)).sqrt();
    if len > 1e-9 {
        [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
    } else {
        [1.0, 0.0, 0.0, 0.0]
    }
}

/* ------------------------------------------------------------------ */
/* Single-value conversion                                             */
/* ------------------------------------------------------------------ */

/// Canonical view of a source value used to build target values.
struct Repr {
    /// Components as floats (decoded for byte color).
    comps: [f32; 4],
    /// Number of meaningful components.
    count: usize,
    /// Scalar reduction: average of components, or luminance.
    scalar: f32,
    bool_value: bool,
    /// Color form of the value.
    color: Color,
    /// Byte-color form (raw components for byte color sources).
    byte_color: ByteColor,
    /// Raw integer components when the source is integral.
    int_comps: Option<[i32; 4]>,
}

fn repr_of(value: &Value) -> Repr {
    match *value {
        Value::Float(a) => Repr {
            comps: [a, a, a, a],
            count: 1,
            scalar: a,
            bool_value: a > 0.0,
            color: [a, a, a, 1.0],
            byte_color: color_encode([a, a, a, 1.0]),
            int_comps: None,
        },
        Value::Float2(a) => Repr {
            comps: [a[0], a[1], 0.0, 0.0],
            count: 2,
            scalar: (a[0] + a[1]) / 2.0,
            bool_value: a != [0.0, 0.0],
            color: [a[0], a[1], 0.0, 1.0],
            byte_color: color_encode([a[0], a[1], 0.0, 1.0]),
            int_comps: None,
        },
        Value::Float3(a) => Repr {
            comps: [a[0], a[1], a[2], 0.0],
            count: 3,
            scalar: (a[0] + a[1] + a[2]) / 3.0,
            bool_value: a != [0.0; 3],
            color: [a[0], a[1], a[2], 1.0],
            byte_color: color_encode([a[0], a[1], a[2], 1.0]),
            int_comps: None,
        },
        Value::Float4(a) => Repr {
            comps: a,
            count: 4,
            scalar: (a[0] + a[1] + a[2] + a[3]) / 4.0,
            bool_value: a != [0.0; 4],
            color: a,
            byte_color: color_encode(a),
            int_comps: None,
        },
        Value::Int(a) => Repr {
            comps: [a as f32; 4],
            count: 1,
            scalar: a as f32,
            bool_value: a > 0,
            color: [a as f32, a as f32, a as f32, 1.0],
            byte_color: color_encode([a as f32, a as f32, a as f32, 1.0]),
            int_comps: Some([a, a, a, a]),
        },
        Value::Short2(a) => Repr {
            comps: [a[0] as f32, a[1] as f32, 0.0, 0.0],
            count: 2,
            scalar: (a[0] as f32 + a[1] as f32) / 2.0,
            bool_value: a != [0, 0],
            color: [a[0] as f32, a[1] as f32, 0.0, 1.0],
            byte_color: color_encode([a[0] as f32, a[1] as f32, 0.0, 1.0]),
            int_comps: Some([a[0] as i32, a[1] as i32, 0, 0]),
        },
        Value::Int2(a) => Repr {
            comps: [a[0] as f32, a[1] as f32, 0.0, 0.0],
            count: 2,
            scalar: (a[0] as f32 + a[1] as f32) / 2.0,
            bool_value: a != [0, 0],
            color: [a[0] as f32, a[1] as f32, 0.0, 1.0],
            byte_color: color_encode([a[0] as f32, a[1] as f32, 0.0, 1.0]),
            int_comps: Some([a[0], a[1], 0, 0]),
        },
        Value::Int3(a) => Repr {
            comps: [a[0] as f32, a[1] as f32, a[2] as f32, 0.0],
            count: 3,
            scalar: (a[0] as f32 + a[1] as f32 + a[2] as f32) / 3.0,
            bool_value: a != [0; 3],
            color: [a[0] as f32, a[1] as f32, a[2] as f32, 1.0],
            byte_color: color_encode([a[0] as f32, a[1] as f32, a[2] as f32, 1.0]),
            int_comps: Some([a[0], a[1], a[2], 0]),
        },
        Value::Int8(a) => Repr {
            comps: [a as f32; 4],
            count: 1,
            scalar: a as f32,
            bool_value: a > 0,
            color: [a as f32, a as f32, a as f32, 1.0],
            byte_color: color_encode([a as f32, a as f32, a as f32, 1.0]),
            int_comps: Some([a as i32; 4]),
        },
        Value::Bool(a) => {
            let f = if a { 1.0 } else { 0.0 };
            Repr {
                comps: [f; 4],
                count: 1,
                scalar: f,
                bool_value: a,
                color: if a {
                    [1.0, 1.0, 1.0, 1.0]
                } else {
                    [0.0, 0.0, 0.0, 1.0]
                },
                byte_color: color_encode(if a {
                    [1.0, 1.0, 1.0, 1.0]
                } else {
                    [0.0, 0.0, 0.0, 1.0]
                }),
                int_comps: Some([a as i32; 4]),
            }
        }
        Value::Color(a) => Repr {
            comps: a,
            count: 4,
            scalar: color_luminance(a),
            bool_value: color_luminance(a) > 0.0,
            color: a,
            byte_color: color_encode(a),
            int_comps: None,
        },
        Value::ByteColor(a) => {
            let decoded = color_decode(a);
            Repr {
                comps: decoded,
                count: 4,
                scalar: color_luminance(decoded),
                bool_value: a[0] > 0 || a[1] > 0 || a[2] > 0,
                color: decoded,
                byte_color: a,
                // Integral targets take raw byte components upstream.
                int_comps: Some([a[0] as i32, a[1] as i32, a[2] as i32, a[3] as i32]),
            }
        }
        Value::Quaternion(_) | Value::Float4x4(_) => Repr {
            comps: [0.0; 4],
            count: 0,
            scalar: 0.0,
            bool_value: false,
            color: [0.0, 0.0, 0.0, 1.0],
            byte_color: [0, 0, 0, 255],
            int_comps: None,
        },
    }
}

fn float_to_int8(a: f32) -> i8 {
    a.clamp(i8::MIN as f32, i8::MAX as f32) as i8
}

fn int_to_int8(a: i32) -> i8 {
    a.clamp(i8::MIN as i32, i8::MAX as i32) as i8
}

/// Whether an implicit conversion exists between two types
/// (identity always converts).
pub fn is_convertible(from: TypeId, to: TypeId) -> bool {
    if from == to {
        return true;
    }
    if from.is_main() && to.is_main() {
        return true;
    }
    match (from, to) {
        (TypeId::Float | TypeId::Float2 | TypeId::Float3 | TypeId::Float4, TypeId::Quaternion) => {
            true
        }
        (TypeId::Quaternion, TypeId::Float2 | TypeId::Float3 | TypeId::Float4) => true,
        (TypeId::Float4x4, TypeId::Quaternion) => true,
        (TypeId::Quaternion, TypeId::Float4x4) => true,
        _ => false,
    }
}

/// Convert one value; `None` when no implicit conversion exists.
pub fn convert_value(value: &Value, to: TypeId) -> Option<Value> {
    let from = value.type_id();
    if from == to {
        return Some(*value);
    }
    if !is_convertible(from, to) {
        return None;
    }

    // Quaternion / matrix special cases.
    match (*value, to) {
        (Value::Float(a), TypeId::Quaternion) => {
            return Some(Value::Quaternion(euler_xyz_to_quaternion([a, a, a])));
        }
        (Value::Float2(a), TypeId::Quaternion) => {
            return Some(Value::Quaternion(euler_xyz_to_quaternion([a[0], a[1], 0.0])));
        }
        (Value::Float3(a), TypeId::Quaternion) => {
            return Some(Value::Quaternion(euler_xyz_to_quaternion(a)));
        }
        (Value::Float4(a), TypeId::Quaternion) => {
            return Some(Value::Quaternion(a));
        }
        (Value::Float4x4(m), TypeId::Quaternion) => {
            return Some(Value::Quaternion(float4x4_to_quaternion(&m)));
        }
        (Value::Quaternion(q), TypeId::Float2) => {
            let euler = quaternion_to_euler_xyz(q);
            return Some(Value::Float2([euler[0], euler[1]]));
        }
        (Value::Quaternion(q), TypeId::Float3) => {
            return Some(Value::Float3(quaternion_to_euler_xyz(q)));
        }
        (Value::Quaternion(q), TypeId::Float4) => {
            return Some(Value::Float4(q));
        }
        (Value::Quaternion(q), TypeId::Float4x4) => {
            return Some(Value::Float4x4(quaternion_to_float4x4(q)));
        }
        _ => {}
    }

    let repr = repr_of(value);
    let int_comp = |i: usize| -> i32 {
        match repr.int_comps {
            Some(comps) => comps[i],
            None => repr.comps[i] as i32,
        }
    };
    let result = match to {
        TypeId::Float => Value::Float(repr.scalar),
        TypeId::Float2 => Value::Float2([repr.comps[0], repr.comps[1]]),
        TypeId::Float3 => {
            if repr.count == 1 {
                Value::Float3([repr.comps[0]; 3])
            } else {
                Value::Float3([repr.comps[0], repr.comps[1], repr.comps[2]])
            }
        }
        TypeId::Float4 => {
            if repr.count == 1 {
                Value::Float4([repr.comps[0]; 4])
            } else {
                Value::Float4(repr.comps)
            }
        }
        TypeId::Int => Value::Int(repr.scalar as i32),
        TypeId::Short2 => Value::Short2([
            int_comp(0).clamp(i16::MIN as i32, i16::MAX as i32) as i16,
            int_comp(1).clamp(i16::MIN as i32, i16::MAX as i32) as i16,
        ]),
        TypeId::Int2 => Value::Int2([int_comp(0), int_comp(1)]),
        TypeId::Int3 => {
            if repr.count == 1 {
                Value::Int3([int_comp(0); 3])
            } else {
                Value::Int3([int_comp(0), int_comp(1), int_comp(2)])
            }
        }
        TypeId::Int8 => Value::Int8(match repr.int_comps {
            Some(_) => int_to_int8(repr.scalar as i32),
            None => float_to_int8(repr.scalar),
        }),
        TypeId::Bool => Value::Bool(repr.bool_value),
        TypeId::Color => Value::Color(repr.color),
        TypeId::ByteColor => Value::ByteColor(repr.byte_color),
        TypeId::Quaternion | TypeId::Float4x4 => return None,
    };
    Some(result)
}

/* ------------------------------------------------------------------ */
/* Registry                                                            */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug)]
pub struct ConversionFunctions {
    pub name: String,
    pub from: TypeId,
    pub to: TypeId,
}

impl ConversionFunctions {
    pub fn convert_single(&self, value: &Value) -> Option<Value> {
        convert_value(value, self.to)
    }
}

#[derive(Clone, Debug, Default)]
pub struct DataTypeConversions {
    conversions: HashMap<(TypeId, TypeId), ConversionFunctions>,
}

impl DataTypeConversions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, from: TypeId, to: TypeId) {
        let name = format!("{} to {}", from.name(), to.name());
        let previous = self.conversions.insert(
            (from, to),
            ConversionFunctions { name, from, to },
        );
        assert!(previous.is_none(), "duplicate conversion {from:?} -> {to:?}");
    }

    pub fn get_conversion_functions(
        &self,
        from: TypeId,
        to: TypeId,
    ) -> Option<&ConversionFunctions> {
        self.conversions.get(&(from, to))
    }

    pub fn is_convertible(&self, from: TypeId, to: TypeId) -> bool {
        from == to || self.conversions.contains_key(&(from, to))
    }

    pub fn convert_single(&self, value: &Value, to: TypeId) -> Option<Value> {
        if value.type_id() == to {
            return Some(*value);
        }
        self.get_conversion_functions(value.type_id(), to)?
            .convert_single(value)
    }

    /// Convert a span in place into `to_span` (same length).
    pub fn convert_to_initialized_n(&self, from_span: &[Value], to_span: &mut [Value]) -> bool {
        if from_span.len() != to_span.len() {
            return false;
        }
        for (src, dst) in from_span.iter().zip(to_span.iter_mut()) {
            match self.convert_single(src, dst.type_id()) {
                Some(converted) => *dst = converted,
                None => return false,
            }
        }
        true
    }

    pub fn try_convert_varray(&self, varray: GVArray, to: TypeId) -> Option<GVArray> {
        if varray.type_id() == to {
            return Some(varray);
        }
        if !self.is_convertible(varray.type_id(), to) {
            return None;
        }
        Some(GVArray::Converted(Box::new(ConvertedGVArray {
            varray,
            to_type: to,
        })))
    }

    pub fn try_convert_mutable(
        &self,
        varray: GVMutableArray,
        to: TypeId,
    ) -> Option<GVMutableArray> {
        if varray.type_id() == to {
            return Some(varray);
        }
        // Write-back needs the reverse conversion too.
        if !self.is_convertible(varray.type_id(), to)
            || !self.is_convertible(to, varray.type_id())
        {
            return None;
        }
        Some(GVMutableArray::Converted(Box::new(ConvertedGVMutableArray {
            varray,
            to_type: to,
        })))
    }

    pub fn try_convert_field(&self, field: GField, to: TypeId) -> Option<GField> {
        match field {
            GField::Single(value) => self.convert_single(&value, to).map(GField::Single),
            GField::Array(varray) => self.try_convert_varray(varray, to).map(GField::Array),
        }
    }
}

fn create_implicit_conversions() -> DataTypeConversions {
    let mut conversions = DataTypeConversions::new();
    let main = [
        TypeId::Float,
        TypeId::Float2,
        TypeId::Float3,
        TypeId::Float4,
        TypeId::Int,
        TypeId::Short2,
        TypeId::Int2,
        TypeId::Int3,
        TypeId::Int8,
        TypeId::Bool,
        TypeId::Color,
        TypeId::ByteColor,
    ];
    for from in main {
        for to in main {
            if from != to {
                conversions.add(from, to);
            }
        }
    }
    for from in [TypeId::Float, TypeId::Float2, TypeId::Float3, TypeId::Float4] {
        conversions.add(from, TypeId::Quaternion);
    }
    for to in [TypeId::Float2, TypeId::Float3, TypeId::Float4, TypeId::Float4x4] {
        conversions.add(TypeId::Quaternion, to);
    }
    conversions.add(TypeId::Float4x4, TypeId::Quaternion);
    conversions
}

pub fn get_implicit_type_conversions() -> &'static DataTypeConversions {
    static CONVERSIONS: OnceLock<DataTypeConversions> = OnceLock::new();
    CONVERSIONS.get_or_init(create_implicit_conversions)
}

/* ------------------------------------------------------------------ */
/* Generic arrays                                                      */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug)]
pub enum GVArray {
    Owned { type_id: TypeId, values: Vec<Value> },
    Single { value: Value, size: usize },
    Converted(Box<ConvertedGVArray>),
}

#[derive(Clone, Debug)]
pub struct ConvertedGVArray {
    pub varray: GVArray,
    pub to_type: TypeId,
}

impl GVArray {
    pub fn from_span(values: Vec<Value>) -> Self {
        let type_id = values.first().map(|v| v.type_id()).unwrap_or(TypeId::Float);
        GVArray::Owned { type_id, values }
    }
    pub fn single(value: Value, size: usize) -> Self {
        GVArray::Single { value, size }
    }
    pub fn type_id(&self) -> TypeId {
        match self {
            GVArray::Owned { type_id, .. } => *type_id,
            GVArray::Single { value, .. } => value.type_id(),
            GVArray::Converted(converted) => converted.to_type,
        }
    }
    pub fn size(&self) -> usize {
        match self {
            GVArray::Owned { values, .. } => values.len(),
            GVArray::Single { size, .. } => *size,
            GVArray::Converted(converted) => converted.varray.size(),
        }
    }
    pub fn get(&self, index: usize) -> Option<Value> {
        match self {
            GVArray::Owned { values, .. } => values.get(index).copied(),
            GVArray::Single { value, size } => {
                if index < *size {
                    Some(*value)
                } else {
                    None
                }
            }
            GVArray::Converted(converted) => {
                let raw = converted.varray.get(index)?;
                convert_value(&raw, converted.to_type)
            }
        }
    }
    /// Materialize selected indices into a dense vector.
    pub fn materialize(&self, indices: &[usize]) -> Vec<Value> {
        indices.iter().filter_map(|&i| self.get(i)).collect()
    }
    pub fn materialize_all(&self) -> Vec<Value> {
        (0..self.size()).filter_map(|i| self.get(i)).collect()
    }
}

#[derive(Clone, Debug)]
pub enum GVMutableArray {
    Owned { type_id: TypeId, values: Vec<Value> },
    Converted(Box<ConvertedGVMutableArray>),
}

#[derive(Clone, Debug)]
pub struct ConvertedGVMutableArray {
    pub varray: GVMutableArray,
    pub to_type: TypeId,
}

impl GVMutableArray {
    pub fn from_span(values: Vec<Value>) -> Self {
        let type_id = values.first().map(|v| v.type_id()).unwrap_or(TypeId::Float);
        GVMutableArray::Owned { type_id, values }
    }
    pub fn type_id(&self) -> TypeId {
        match self {
            GVMutableArray::Owned { type_id, .. } => *type_id,
            GVMutableArray::Converted(converted) => converted.to_type,
        }
    }
    pub fn size(&self) -> usize {
        match self {
            GVMutableArray::Owned { values, .. } => values.len(),
            GVMutableArray::Converted(converted) => converted.varray.size(),
        }
    }
    pub fn get(&self, index: usize) -> Option<Value> {
        match self {
            GVMutableArray::Owned { values, .. } => values.get(index).copied(),
            GVMutableArray::Converted(converted) => {
                let raw = converted.varray.get(index)?;
                convert_value(&raw, converted.to_type)
            }
        }
    }
    /// Set an element, converting back to the storage type for
    /// converted views.
    pub fn set(&mut self, index: usize, value: Value) -> bool {
        match self {
            GVMutableArray::Owned { type_id, values } => {
                if value.type_id() != *type_id || index >= values.len() {
                    return false;
                }
                values[index] = value;
                true
            }
            GVMutableArray::Converted(converted) => {
                let storage_type = converted.varray.type_id();
                match convert_value(&value, storage_type) {
                    Some(converted_value) => converted.varray.set(index, converted_value),
                    None => false,
                }
            }
        }
    }
    pub fn materialize_all(&self) -> Vec<Value> {
        (0..self.size()).filter_map(|i| self.get(i)).collect()
    }
}

/// Field: either a single value broadcast, or an array.
#[derive(Clone, Debug)]
pub enum GField {
    Single(Value),
    Array(GVArray),
}

impl GField {
    pub fn type_id(&self) -> TypeId {
        match self {
            GField::Single(value) => value.type_id(),
            GField::Array(varray) => varray.type_id(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn converted(value: Value, to: TypeId) -> Value {
        convert_value(&value, to).unwrap()
    }

    #[test]
    fn scalar_and_vector_conversions() {
        assert_eq!(converted(Value::Float(2.0), TypeId::Float3), Value::Float3([2.0; 3]));
        assert_eq!(
            converted(Value::Float3([1.0, 2.0, 3.0]), TypeId::Float),
            Value::Float(2.0)
        );
        assert_eq!(
            converted(Value::Float2([1.0, 3.0]), TypeId::Int),
            Value::Int(2)
        );
        assert_eq!(converted(Value::Float(-1.0), TypeId::Bool), Value::Bool(false));
        assert_eq!(
            converted(Value::Int3([1, 2, 3]), TypeId::Float2),
            Value::Float2([1.0, 2.0])
        );
        assert_eq!(converted(Value::Bool(true), TypeId::Color), Value::Color([1.0; 4]));
        assert_eq!(
            converted(Value::Float(200.0), TypeId::Int8),
            Value::Int8(127)
        );
    }

    #[test]
    fn color_conversions() {
        let byte = converted(Value::Color([1.0, 0.0, 0.0, 1.0]), TypeId::ByteColor);
        assert_eq!(byte, Value::ByteColor([255, 0, 0, 255]));
        let back = converted(byte, TypeId::Color);
        assert_eq!(back, Value::Color([1.0, 0.0, 0.0, 1.0]));
        // Byte components go raw into integral targets.
        assert_eq!(
            converted(Value::ByteColor([10, 20, 30, 255]), TypeId::Int3),
            Value::Int3([10, 20, 30])
        );
        assert_eq!(
            converted(Value::ByteColor([0, 0, 0, 255]), TypeId::Bool),
            Value::Bool(false)
        );
    }

    #[test]
    fn quaternion_conversions() {
        let q = converted(Value::Float3([0.0, 0.0, 0.0]), TypeId::Quaternion);
        assert_eq!(q, Value::Quaternion([1.0, 0.0, 0.0, 0.0]));
        let euler = converted(
            Value::Quaternion(euler_xyz_to_quaternion([0.1, -0.2, 0.3])),
            TypeId::Float3,
        );
        if let Value::Float3(e) = euler {
            assert!((e[0] - 0.1).abs() < 1e-5);
            assert!((e[1] + 0.2).abs() < 1e-5);
            assert!((e[2] - 0.3).abs() < 1e-5);
        } else {
            panic!("float3 expected");
        }
        let mat = converted(q, TypeId::Float4x4);
        assert_eq!(converted(mat, TypeId::Quaternion), q);
        // No implicit path from int to quaternion.
        assert!(convert_value(&Value::Int(1), TypeId::Quaternion).is_none());
    }

    #[test]
    fn registry_and_arrays() {
        let conversions = get_implicit_type_conversions();
        assert!(conversions.is_convertible(TypeId::Float, TypeId::Color));
        assert!(!conversions.is_convertible(TypeId::Color, TypeId::Quaternion));

        let varray = GVArray::from_span(vec![Value::Float(1.0), Value::Float(2.0)]);
        let converted = conversions.try_convert_varray(varray, TypeId::Int).unwrap();
        assert_eq!(converted.type_id(), TypeId::Int);
        assert_eq!(
            converted.materialize_all(),
            vec![Value::Int(1), Value::Int(2)]
        );

        let mut mutable =
            GVMutableArray::from_span(vec![Value::Float(1.0), Value::Float(2.0)]);
        mutable = conversions.try_convert_mutable(mutable, TypeId::Int).unwrap();
        assert!(mutable.set(0, Value::Int(5)));
        assert_eq!(mutable.get(0), Some(Value::Int(5)));

        let field = conversions
            .try_convert_field(GField::Single(Value::Int(3)), TypeId::Float)
            .unwrap();
        assert_eq!(field.type_id(), TypeId::Float);
    }

    #[test]
    fn span_conversion() {
        let conversions = get_implicit_type_conversions();
        let from = vec![Value::Float3([1.0, 2.0, 3.0])];
        let mut to = vec![Value::Float(0.0)];
        assert!(conversions.convert_to_initialized_n(&from, &mut to));
        assert_eq!(to[0], Value::Float(2.0));
    }
}
