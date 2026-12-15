//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_attribute_math.hh` (commit 7d892b4e).
//! Attribute value mixing: mix2/mix3/mix4, SimpleMixer, type dispatch.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_attribute_math.hh";
pub const ORIGINAL_LINES: u32 = 1005;
pub const STATUS: &str = "written-partial: quaternion/matrix mixing is component-wise (upstream slerp/normalize in DefaultMixer), string type excluded from AttributeTypes as upstream";

/// Attribute type (duplicated).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum AttrType {
    Bool = 0, Int8 = 1, Int16_2d = 2, Int32 = 3, Int32_2d = 4,
    Float = 5, Float2 = 6, Float3 = 7, Float4x4 = 8,
    ColorByte = 9, ColorFloat = 10, Quaternion = 11, String = 12, Float4 = 13,
}
/// Runtime type descriptor (duplicated minimal form).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CppType { pub name: &'static str, pub attr_type: Option<AttrType> }
pub fn attribute_type_to_cpp_type(attr_type: AttrType) -> CppType {
    let name = match attr_type {
        AttrType::Bool => "bool", AttrType::Int8 => "int8_t",
        AttrType::Int16_2d => "short2", AttrType::Int32 => "int",
        AttrType::Int32_2d => "int2", AttrType::Float => "float",
        AttrType::Float2 => "float2", AttrType::Float3 => "float3",
        AttrType::Float4 => "float4", AttrType::Float4x4 => "float4x4",
        AttrType::ColorByte => "ColorGeometry4b", AttrType::ColorFloat => "ColorGeometry4f",
        AttrType::Quaternion => "Quaternion", AttrType::String => "std::string",
    };
    CppType { name, attr_type: Some(attr_type) }
}
/// The attribute value types (upstream `AttributeTypes` sequence):
/// float, float2, float3, float4, int, int2, bool, int8, short2,
/// ColorGeometry4f, ColorGeometry4b, Quaternion, float4x4.
pub const ATTRIBUTE_TYPES: [AttrType; 13] = [
    AttrType::Float, AttrType::Float2, AttrType::Float3, AttrType::Float4,
    AttrType::Int32, AttrType::Int32_2d, AttrType::Bool, AttrType::Int8,
    AttrType::Int16_2d, AttrType::ColorFloat, AttrType::ColorByte,
    AttrType::Quaternion, AttrType::Float4x4,
];
/// Dispatch on a run-time type: calls `func` with the AttrType when it
/// is one of the attribute types (upstream `to_static_type`).
pub fn to_static_type<T>(cpp_type: &CppType, func: impl FnOnce(AttrType) -> T) -> Option<T> {
    let attr_type = cpp_type.attr_type?;
    if ATTRIBUTE_TYPES.contains(&attr_type) { Some(func(attr_type)) } else { None }
}
pub fn to_static_type_attr<T>(data_type: AttrType, func: impl FnOnce(AttrType) -> T) -> Option<T> {
    to_static_type(&attribute_type_to_cpp_type(data_type), func)
}
/// Byte-wise dispatch: same, for types handled as raw bytes.
pub fn to_static_bytes_type<T>(cpp_type: &CppType, func: impl FnOnce(AttrType) -> T) -> Option<T> {
    to_static_type(cpp_type, func)
}

/// Values that can be mixed (interpolated) with float weights.
pub trait Mix: Copy + Default {
    /// Weighted sum accumulator type.
    type Accum: Copy + Default;
    fn to_accum(self, weight: f32) -> Self::Accum;
    fn add_accum(accum: &mut Self::Accum, value: Self, weight: f32);
    fn from_accum(accum: Self::Accum, total_weight: f32) -> Self;
}
macro_rules! impl_mix_float_vec {
    ($t:ty, $n:expr) => {
        impl Mix for $t {
            type Accum = [f32; $n];
            fn to_accum(self, weight: f32) -> Self::Accum {
                let mut out = [0.0; $n];
                for i in 0..$n { out[i] = self[i] * weight; }
                out
            }
            fn add_accum(accum: &mut Self::Accum, value: Self, weight: f32) {
                for i in 0..$n { accum[i] += value[i] * weight; }
            }
            fn from_accum(accum: Self::Accum, total_weight: f32) -> Self {
                let mut out = [0.0; $n];
                if total_weight != 0.0 {
                    for i in 0..$n { out[i] = accum[i] / total_weight; }
                }
                out
            }
        }
    };
}
impl Mix for f32 {
    type Accum = f32;
    fn to_accum(self, weight: f32) -> f32 { self * weight }
    fn add_accum(accum: &mut f32, value: Self, weight: f32) { *accum += value * weight; }
    fn from_accum(accum: f32, total_weight: f32) -> Self {
        if total_weight != 0.0 { accum / total_weight } else { 0.0 }
    }
}
impl_mix_float_vec!([f32; 2], 2);
impl_mix_float_vec!([f32; 3], 3);
impl_mix_float_vec!([f32; 4], 4);
/// Quaternion (w, x, y, z), mixed component-wise here.
pub type Quaternion = [f32; 4];
/// ColorGeometry4f.
pub type ColorGeometry4f = [f32; 4];
impl Mix for [[f32; 4]; 4] {
    type Accum = [[f32; 4]; 4];
    fn to_accum(self, weight: f32) -> Self::Accum {
        self.map(|col| col.map(|v| v * weight))
    }
    fn add_accum(accum: &mut Self::Accum, value: Self, weight: f32) {
        for col in 0..4 {
            for row in 0..4 { accum[col][row] += value[col][row] * weight; }
        }
    }
    fn from_accum(accum: Self::Accum, total_weight: f32) -> Self {
        if total_weight == 0.0 { return [[0.0; 4]; 4]; }
        accum.map(|col| col.map(|v| v / total_weight))
    }
}
macro_rules! impl_mix_rounded {
    ($t:ty) => {
        impl Mix for $t {
            type Accum = f32;
            fn to_accum(self, weight: f32) -> f32 { self as f32 * weight }
            fn add_accum(accum: &mut f32, value: Self, weight: f32) {
                *accum += value as f32 * weight;
            }
            fn from_accum(accum: f32, total_weight: f32) -> Self {
                if total_weight != 0.0 { (accum / total_weight).round() as $t } else { 0 }
            }
        }
    };
}
impl_mix_rounded!(i32);
impl_mix_rounded!(i8);
impl Mix for bool {
    type Accum = f32;
    fn to_accum(self, weight: f32) -> f32 { if self { weight } else { 0.0 } }
    fn add_accum(accum: &mut f32, value: Self, weight: f32) {
        if value { *accum += weight; }
    }
    fn from_accum(accum: f32, total_weight: f32) -> Self {
        total_weight != 0.0 && accum / total_weight >= 0.5
    }
}
macro_rules! impl_mix_int_vec {
    ($t:ty, $n:expr) => {
        impl Mix for $t {
            type Accum = [f32; $n];
            fn to_accum(self, weight: f32) -> Self::Accum {
                let mut out = [0.0; $n];
                for i in 0..$n { out[i] = self[i] as f32 * weight; }
                out
            }
            fn add_accum(accum: &mut Self::Accum, value: Self, weight: f32) {
                for i in 0..$n { accum[i] += value[i] as f32 * weight; }
            }
            fn from_accum(accum: Self::Accum, total_weight: f32) -> Self {
                let mut out = [0; $n];
                if total_weight != 0.0 {
                    for i in 0..$n { out[i] = (accum[i] / total_weight).round() as _; }
                }
                out
            }
        }
    };
}
impl_mix_int_vec!([i32; 2], 2);
impl_mix_int_vec!([i16; 2], 2);
impl Mix for [u8; 4] {
    type Accum = [f32; 4];
    fn to_accum(self, weight: f32) -> Self::Accum {
        self.map(|v| v as f32 / 255.0 * weight)
    }
    fn add_accum(accum: &mut Self::Accum, value: Self, weight: f32) {
        for i in 0..4 { accum[i] += value[i] as f32 / 255.0 * weight; }
    }
    fn from_accum(accum: Self::Accum, total_weight: f32) -> Self {
        if total_weight == 0.0 { return [0; 4]; }
        accum.map(|v| (v / total_weight * 255.0).round().clamp(0.0, 255.0) as u8)
    }
}
/// Mix two values: `(1-factor)*a + factor*b`.
pub fn mix2<T: Mix>(factor: f32, a: T, b: T) -> T {
    let mut accum = a.to_accum(1.0 - factor);
    T::add_accum(&mut accum, b, factor);
    T::from_accum(accum, 1.0)
}
/// Mix three values with barycentric weights.
pub fn mix3<T: Mix>(weights: [f32; 3], v0: T, v1: T, v2: T) -> T {
    let mut accum = v0.to_accum(weights[0]);
    T::add_accum(&mut accum, v1, weights[1]);
    T::add_accum(&mut accum, v2, weights[2]);
    T::from_accum(accum, weights[0] + weights[1] + weights[2])
}
/// Mix four values with bilinear weights.
pub fn mix4<T: Mix>(weights: [f32; 4], v0: T, v1: T, v2: T, v3: T) -> T {
    let mut accum = v0.to_accum(weights[0]);
    T::add_accum(&mut accum, v1, weights[1]);
    T::add_accum(&mut accum, v2, weights[2]);
    T::add_accum(&mut accum, v3, weights[3]);
    T::from_accum(accum, weights.iter().sum())
}
/// Accumulates weighted values into a buffer; `finalize` divides by
/// the total weight per element. Elements never mixed keep the
/// default value.
#[derive(Clone, Debug)]
pub struct SimpleMixer<T: Mix> {
    buffer: Vec<T::Accum>,
    default_value: T,
    total_weights: Vec<f32>,
    touched: Vec<bool>,
}
impl<T: Mix> SimpleMixer<T> {
    pub fn new(size: usize, default_value: T) -> Self {
        Self {
            buffer: vec![T::Accum::default(); size],
            default_value,
            total_weights: vec![0.0; size],
            touched: vec![false; size],
        }
    }
    /// Only initialize these indices; others stay invalid upstream.
    pub fn with_mask(size: usize, mask: &[usize], default_value: T) -> Self {
        let mut mixer = Self::new(size, default_value);
        for &i in mask {
            if i < size { mixer.touched[i] = false; }
        }
        mixer
    }
    /// Set a value into the element at `index`.
    pub fn set(&mut self, index: usize, value: T, weight: f32) {
        self.buffer[index] = value.to_accum(weight);
        self.total_weights[index] = weight;
        self.touched[index] = true;
    }
    /// Mix a value into the element at `index`.
    pub fn mix_in(&mut self, index: usize, value: T, weight: f32) {
        T::add_accum(&mut self.buffer[index], value, weight);
        self.total_weights[index] += weight;
        self.touched[index] = true;
    }
    /// Must be called before the buffer is used.
    pub fn finalize(self) -> Vec<T> {
        let mask: Vec<usize> = (0..self.buffer.len()).collect();
        self.finalize_mask(&mask)
    }
    pub fn finalize_mask(self, mask: &[usize]) -> Vec<T> {
        let mut out = vec![self.default_value; self.buffer.len()];
        for &i in mask {
            if i >= self.buffer.len() { continue; }
            let weight = self.total_weights[i];
            out[i] = if weight > 0.0 {
                T::from_accum(self.buffer[i], weight)
            } else {
                self.default_value
            };
        }
        out
    }
}
/// Default mixer for a type: SimpleMixer with identity conversions.
/// (Upstream specializes accumulation for quaternions/colors.)
pub type DefaultMixer<T> = SimpleMixer<T>;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixing() {
        assert_eq!(mix2(0.25, 0.0f32, 4.0), 1.0);
        assert_eq!(mix2(0.6, false, true), true);
        assert_eq!(mix2(0.5, 0i32, 3), 2);
        assert_eq!(mix3([0.5, 0.25, 0.25], [0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0]),
            [1.0, 1.0, 0.0]);
        assert_eq!(mix4([0.25; 4], 0.0f32, 4.0, 8.0, 12.0), 6.0);
        assert_eq!(mix2(0.5, [0u8, 0, 0, 255], [255, 255, 255, 255]), [128, 128, 128, 255]);
        let mut mixer = SimpleMixer::<f32>::new(2, -1.0);
        mixer.mix_in(0, 2.0, 1.0);
        mixer.mix_in(0, 4.0, 3.0);
        let out = mixer.finalize();
        assert_eq!(out, vec![3.5, -1.0]);
        assert_eq!(to_static_type_attr(AttrType::Float3, |t| t), Some(AttrType::Float3));
        assert_eq!(to_static_type_attr(AttrType::String, |t| t), None);
    }
}
