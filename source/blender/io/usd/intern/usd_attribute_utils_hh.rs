//! Attribute conversion utilities: layout-compatible types, value converters, sparse attribute setting and primvar copy templates.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_attribute_utils.hh";
pub const ORIGINAL_LINES: u32 = 354;
pub const STATUS: &str = "written-partial: pxr Vt/UsdGeom types modeled as typed vectors and primvar records";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrType {
    Float, Int8, Int32, Float2, Float3, String, Bool,
    ColorFloat, ColorByte, Quaternion, Float4x4, Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrDomain { Point, Edge, Face, Corner, Curve, Instance }

pub const DISPLAY_COLOR_TOKEN: &str = "displayColor";

pub fn convert_value_float2(v: [f32; 2]) -> [f32; 2] { v }
pub fn convert_value_float3(v: [f32; 3]) -> [f32; 3] { v }
pub fn convert_color_float_to_vec3(c: [f32; 4]) -> [f32; 3] { [c[0], c[1], c[2]] }
pub fn convert_color_float_to_vec4(c: [f32; 4]) -> [f32; 4] { c }
pub fn decode_byte_color(c: [u8; 4]) -> [f32; 4] {
    // sRGB byte color to scene-linear float color.
    let decode = |v: u8| {
        let s = v as f32 / 255.0;
        if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    [decode(c[0]), decode(c[1]), decode(c[2]), c[3] as f32 / 255.0]
}
pub fn convert_color_byte_to_vec3(c: [u8; 4]) -> [f32; 3] {
    let f = decode_byte_color(c);
    [f[0], f[1], f[2]]
}
pub fn convert_color_byte_to_vec4(c: [u8; 4]) -> [f32; 4] { decode_byte_color(c) }
/// Quaternion (w,x,y,z) is already the USD GfQuatf order.
pub fn convert_quaternion(q: [f32; 4]) -> [f32; 4] { q }
pub fn convert_vec3_to_color(v: [f32; 3]) -> [f32; 4] { [v[0], v[1], v[2], 1.0] }
pub fn convert_vec4_to_color(v: [f32; 4]) -> [f32; 4] { v }

/// Blender column-major float4x4 to USD row-major matrix4d (transpose).
pub fn convert_matrix_to_usd(m: &[[f32; 4]; 4]) -> [[f64; 4]; 4] {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[j][i] = m[i][j] as f64;
        }
    }
    out
}
pub fn convert_matrix_from_usd(m: &[[f64; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[j][i] = m[i][j] as f32;
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
pub enum AttributeValue {
    Floats(Vec<f32>),
    Ints(Vec<i32>),
    Bytes(Vec<u8>),
    Bools(Vec<bool>),
    Float2s(Vec<[f32; 2]>),
    Float3s(Vec<[f32; 3]>),
    Colors(Vec<[f32; 4]>),
    Quats(Vec<[f32; 4]>),
    Matrices(Vec<[[f64; 4]; 4]>),
    Strings(Vec<String>),
}

#[derive(Debug, Clone, Default)]
pub struct Primvar {
    pub name: String,
    pub type_name: String,
    pub interpolation: String,
    pub value: Option<AttributeValue>,
    pub time_samples: Vec<(f64, AttributeValue)>,
}

#[derive(Debug, Default)]
pub struct SparseValueWriter {
    pub written: Vec<(String, f64)>,
}
impl SparseValueWriter {
    pub fn set_attribute(&mut self, primvar: &mut Primvar,
                         value: AttributeValue, time: f64) {
        if primvar.value.is_none() {
            primvar.value = Some(value.clone());
        }
        primvar.time_samples.push((time, value));
        self.written.push((primvar.name.clone(), time));
    }
}
