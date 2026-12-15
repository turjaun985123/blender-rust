//! Port of upstream Blender `source/blender/draw/intern/attribute_convert.hh` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/attribute_convert.hh";
pub const ORIGINAL_LINES: u32 = 170;
pub const STATUS: &str = "written";

//! Attribute-to-VBO conversion traits. Scalars widen to 3 components so
//! shader fetch yields (s, s, s, 1) instead of OpenGL's (s, 0, 0, 1).

pub const COMPONENT_LEN_SCALAR: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuCompType { F32, U16 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuFetchMode { Float, IntToFloatUnit }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConverterInfo {
    pub comp_type: GpuCompType,
    pub comp_len: usize,
    pub fetch_mode: GpuFetchMode,
    pub vbo_elem_bytes: usize,
}

const fn info(comp_type: GpuCompType, comp_len: usize, fetch: GpuFetchMode,
              elem: usize) -> ConverterInfo {
    ConverterInfo { comp_type, comp_len, fetch_mode: fetch, vbo_elem_bytes: elem }
}
pub const SCALAR_INFO: ConverterInfo =
    info(GpuCompType::F32, COMPONENT_LEN_SCALAR, GpuFetchMode::Float, 12);
pub const FLOAT2_INFO: ConverterInfo = info(GpuCompType::F32, 2, GpuFetchMode::Float, 8);
pub const FLOAT3_INFO: ConverterInfo = info(GpuCompType::F32, 3, GpuFetchMode::Float, 12);
pub const FLOAT4_INFO: ConverterInfo = info(GpuCompType::F32, 4, GpuFetchMode::Float, 16);
pub const COLOR4B_INFO: ConverterInfo =
    info(GpuCompType::U16, 4, GpuFetchMode::IntToFloatUnit, 8);

pub trait AttributeConvert: Sized {
    type Vbo;
    const INFO: ConverterInfo;
    fn convert(&self) -> Self::Vbo;
}

macro_rules! scalar_convert {
    ($t:ty) => {
        impl AttributeConvert for $t {
            type Vbo = [f32; COMPONENT_LEN_SCALAR];
            const INFO: ConverterInfo = SCALAR_INFO;
            fn convert(&self) -> Self::Vbo { let v = *self as f32; [v, v, v] }
        }
    };
}
scalar_convert!(i8);
scalar_convert!(i32);
scalar_convert!(f32);
impl AttributeConvert for bool {
    type Vbo = [f32; COMPONENT_LEN_SCALAR];
    const INFO: ConverterInfo = SCALAR_INFO;
    fn convert(&self) -> Self::Vbo { let v = *self as i32 as f32; [v, v, v] }
}
impl AttributeConvert for [i32; 2] {
    type Vbo = [f32; 2];
    const INFO: ConverterInfo = FLOAT2_INFO;
    fn convert(&self) -> Self::Vbo { [self[0] as f32, self[1] as f32] }
}
impl AttributeConvert for [f32; 2] {
    type Vbo = [f32; 2];
    const INFO: ConverterInfo = FLOAT2_INFO;
    fn convert(&self) -> Self::Vbo { *self }
}
impl AttributeConvert for [f32; 3] {
    type Vbo = [f32; 3];
    const INFO: ConverterInfo = FLOAT3_INFO;
    fn convert(&self) -> Self::Vbo { *self }
}
impl AttributeConvert for [f32; 4] {
    type Vbo = [f32; 4];
    const INFO: ConverterInfo = FLOAT4_INFO;
    fn convert(&self) -> Self::Vbo { *self }
}

/// Quaternion stored (w, x, y, z) in the VBO.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quaternion { pub w: f32, pub x: f32, pub y: f32, pub z: f32 }
impl AttributeConvert for Quaternion {
    type Vbo = [f32; 4];
    const INFO: ConverterInfo = FLOAT4_INFO;
    fn convert(&self) -> Self::Vbo { [self.w, self.x, self.y, self.z] }
}

/// Byte color: sRGB decode + Rec.709-to-scene-linear approximated by the
/// sRGB EOTF, stored as u16 per channel (16 bits avoid precision loss).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColorGeometry4b { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }
pub fn srgb_byte_to_linear(v: u8) -> f32 {
    let s = v as f32 / 255.0;
    if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
}
pub fn unit_float_to_ushort_clamp(v: f32) -> u16 {
    (v.clamp(0.0, 1.0) * 65535.0 + 0.5) as u16
}
impl AttributeConvert for ColorGeometry4b {
    type Vbo = [u16; 4];
    const INFO: ConverterInfo = COLOR4B_INFO;
    fn convert(&self) -> Self::Vbo {
        [unit_float_to_ushort_clamp(srgb_byte_to_linear(self.r)),
         unit_float_to_ushort_clamp(srgb_byte_to_linear(self.g)),
         unit_float_to_ushort_clamp(srgb_byte_to_linear(self.b)),
         self.a as u16 * 257]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrType {
    Bool, Int8, Int32, Int32_2, Float, Float2, Float3, Float4,
    ColorByte, ColorFloat, Quaternion, Unsupported,
}

pub fn converter_info(data_type: AttrType) -> Option<ConverterInfo> {
    Some(match data_type {
        AttrType::Bool | AttrType::Int8 | AttrType::Int32 | AttrType::Float => SCALAR_INFO,
        AttrType::Int32_2 | AttrType::Float2 => FLOAT2_INFO,
        AttrType::Float3 => FLOAT3_INFO,
        AttrType::Float4 | AttrType::ColorFloat | AttrType::Quaternion => FLOAT4_INFO,
        AttrType::ColorByte => COLOR4B_INFO,
        AttrType::Unsupported => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn conversions() {
        assert_eq!(true.convert(), [1.0, 1.0, 1.0]);
        assert_eq!(3i32.convert(), [3.0, 3.0, 3.0]);
        assert_eq!([1i32, -2].convert(), [1.0, -2.0]);
        let q = Quaternion { w: 1.0, x: 2.0, y: 3.0, z: 4.0 };
        assert_eq!(q.convert(), [1.0, 2.0, 3.0, 4.0]);
        let c = ColorGeometry4b { r: 255, g: 0, b: 0, a: 128 }.convert();
        assert_eq!(c, [65535, 0, 0, 128 * 257]);
        assert_eq!(converter_info(AttrType::Unsupported), None);
        assert_eq!(converter_info(AttrType::Float).unwrap().comp_len, 3);
    }
}
