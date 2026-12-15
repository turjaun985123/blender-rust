//! Rust port of upstream Blender file `source/blender/gpu/GPU_common_types.hh`.
//! Upstream commit: 7d892b4e. Load/store/attachment enums, shader stages, shader value types and specialization constants.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_common_types.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 292;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// What happens to an attachment's contents when a pass begins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GpuLoadOp {
    #[default]
    Clear = 0,
    Load = 1,
    DontCare = 2,
}
impl GpuLoadOp {
    pub fn usable_with_memoryless(self) -> bool { self != Self::Load }
}

/// What happens to an attachment's contents when a pass ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GpuStoreOp {
    #[default]
    Store = 0,
    DontCare = 1,
}
impl GpuStoreOp {
    pub fn usable_with_memoryless(self) -> bool { self != Self::Store }
}

/// Role of an attachment during a sub-pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GpuAttachmentState {
    #[default]
    Ignore = 0,
    Write = 1,
    Read = 2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GpuFrontFace {
    #[default]
    Clockwise = 0,
    CounterClockwise = 1,
}
impl GpuFrontFace {
    pub fn flipped(self) -> Self {
        match self { Self::Clockwise => Self::CounterClockwise, Self::CounterClockwise => Self::Clockwise }
    }
}

/// Bitmask of shader stages a resource is visible to. Note the upstream
/// numbering: vertex 1, fragment 2, compute 4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ShaderStage(pub u8);
impl ShaderStage {
    pub const NONE: Self = Self(0);
    pub const VERTEX: Self = Self(1 << 0);
    pub const FRAGMENT: Self = Self(1 << 1);
    pub const COMPUTE: Self = Self(2 << 1);
    pub const ANY: Self = Self(Self::VERTEX.0 | Self::FRAGMENT.0 | Self::COMPUTE.0);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
    pub fn is_empty(self) -> bool { self.0 == 0 }
}
impl std::ops::BitOr for ShaderStage {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitAnd for ShaderStage {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl std::ops::BitOrAssign for ShaderStage {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}

/// Value type usable in shader interfaces, in upstream order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum ShaderType {
    Float = 0,
    Float2 = 1,
    Float3 = 2,
    Float4 = 3,
    Float3x3 = 4,
    Float4x4 = 5,
    Uint = 6,
    Uint2 = 7,
    Uint3 = 8,
    Uint4 = 9,
    Int = 10,
    Int2 = 11,
    Int3 = 12,
    Int4 = 13,
    Bool = 14,
    Float3_10_10_10_2 = 15,
    Uchar = 16,
    Uchar2 = 17,
    Uchar3 = 18,
    Uchar4 = 19,
    Char = 20,
    Char2 = 21,
    Char3 = 22,
    Char4 = 23,
    Ushort = 24,
    Ushort2 = 25,
    Ushort3 = 26,
    Ushort4 = 27,
    Short = 28,
    Short2 = 29,
    Short3 = 30,
    Short4 = 31,
}
impl ShaderType {
    /// Scalar components in one value of this type (matrices flattened,
    /// packed 10/10/10/2 counts as the vec3 it presents as).
    pub fn component_count(self) -> i32 {
        match self {
            Self::Float => 1,
            Self::Float2 => 2,
            Self::Float3 => 3,
            Self::Float4 => 4,
            Self::Float3x3 => 9,
            Self::Float4x4 => 16,
            Self::Uint => 1,
            Self::Uint2 => 2,
            Self::Uint3 => 3,
            Self::Uint4 => 4,
            Self::Int => 1,
            Self::Int2 => 2,
            Self::Int3 => 3,
            Self::Int4 => 4,
            Self::Bool => 1,
            Self::Float3_10_10_10_2 => 3,
            Self::Uchar => 1,
            Self::Uchar2 => 2,
            Self::Uchar3 => 3,
            Self::Uchar4 => 4,
            Self::Char => 1,
            Self::Char2 => 2,
            Self::Char3 => 3,
            Self::Char4 => 4,
            Self::Ushort => 1,
            Self::Ushort2 => 2,
            Self::Ushort3 => 3,
            Self::Ushort4 => 4,
            Self::Short => 1,
            Self::Short2 => 2,
            Self::Short3 => 3,
            Self::Short4 => 4,
        }
    }
    pub fn is_matrix(self) -> bool { matches!(self, Self::Float3x3 | Self::Float4x4) }
    pub fn is_float_family(self) -> bool {
        matches!(self, Self::Float | Self::Float2 | Self::Float3 | Self::Float4
            | Self::Float3x3 | Self::Float4x4 | Self::Float3_10_10_10_2)
    }
    pub fn is_integer_family(self) -> bool { !self.is_float_family() && self != Self::Bool }
    /// Byte size of one component, where a plain component exists.
    pub fn component_bytes(self) -> Option<usize> {
        Some(match self {
            Self::Uchar | Self::Uchar2 | Self::Uchar3 | Self::Uchar4
            | Self::Char | Self::Char2 | Self::Char3 | Self::Char4 | Self::Bool => 1,
            Self::Ushort | Self::Ushort2 | Self::Ushort3 | Self::Ushort4
            | Self::Short | Self::Short2 | Self::Short3 | Self::Short4 => 2,
            Self::Float3_10_10_10_2 => return None,
            _ => 4,
        })
    }
}

/// One specialization-constant payload: a single 32-bit word viewed as
/// unsigned, signed or float, exactly like the upstream union.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ConstantValue(pub u32);
impl ConstantValue {
    pub fn from_u32(v: u32) -> Self { Self(v) }
    pub fn from_i32(v: i32) -> Self { Self(v as u32) }
    pub fn from_f32(v: f32) -> Self { Self(v.to_bits()) }
    pub fn from_bool(v: bool) -> Self { Self(u32::from(v)) }
    pub fn as_u32(self) -> u32 { self.0 }
    pub fn as_i32(self) -> i32 { self.0 as i32 }
    pub fn as_f32(self) -> f32 { f32::from_bits(self.0) }
    pub fn as_bool(self) -> bool { self.0 != 0 }
    pub fn hash(self) -> u64 { u64::from(self.0) }
}

/// A named, typed specialization constant declared by a shader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecializationConstant {
    pub ty: ShaderType,
    pub name: String,
    pub value: ConstantValue,
}
impl SpecializationConstant {
    pub fn new_u32(name: impl Into<String>, v: u32) -> Self {
        Self { ty: ShaderType::Uint, name: name.into(), value: ConstantValue::from_u32(v) }
    }
    pub fn new_i32(name: impl Into<String>, v: i32) -> Self {
        Self { ty: ShaderType::Int, name: name.into(), value: ConstantValue::from_i32(v) }
    }
    pub fn new_f32(name: impl Into<String>, v: f32) -> Self {
        Self { ty: ShaderType::Float, name: name.into(), value: ConstantValue::from_f32(v) }
    }
    pub fn new_bool(name: impl Into<String>, v: bool) -> Self {
        Self { ty: ShaderType::Bool, name: name.into(), value: ConstantValue::from_bool(v) }
    }
}

/// Parallel type/value arrays holding the live values for one shader
/// interface; setters refuse (return false) on a type mismatch instead
/// of asserting, so misuse is recoverable in safe code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpecializationConstants {
    pub types: Vec<ShaderType>,
    pub values: Vec<ConstantValue>,
}
impl SpecializationConstants {
    pub fn from_declared(declared: &[SpecializationConstant]) -> Self {
        Self {
            types: declared.iter().map(|c| c.ty).collect(),
            values: declared.iter().map(|c| c.value).collect(),
        }
    }
    pub fn is_empty(&self) -> bool { self.types.is_empty() }
    pub fn len(&self) -> usize { self.types.len() }
    fn set(&mut self, index: usize, ty: ShaderType, value: ConstantValue) -> bool {
        if self.types.get(index) != Some(&ty) { return false; }
        self.values[index] = value;
        true
    }
    pub fn set_u32(&mut self, index: usize, v: u32) -> bool {
        self.set(index, ShaderType::Uint, ConstantValue::from_u32(v))
    }
    pub fn set_i32(&mut self, index: usize, v: i32) -> bool {
        self.set(index, ShaderType::Int, ConstantValue::from_i32(v))
    }
    pub fn set_f32(&mut self, index: usize, v: f32) -> bool {
        self.set(index, ShaderType::Float, ConstantValue::from_f32(v))
    }
    pub fn set_bool(&mut self, index: usize, v: bool) -> bool {
        self.set(index, ShaderType::Bool, ConstantValue::from_bool(v))
    }
}

/// A constant baked in at compilation time rather than specialized.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompilationConstant {
    pub ty: ShaderType,
    pub name: String,
    pub value: ConstantValue,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn component_counts() {
        assert_eq!(ShaderType::Float4x4.component_count(), 16);
        assert_eq!(ShaderType::Float3_10_10_10_2.component_count(), 3);
        assert_eq!(ShaderType::Uchar3.component_count(), 3);
    }
    #[test]
    fn stage_bits_and_typed_setters() {
        assert_eq!(ShaderStage::ANY.0, 0b111);
        let mut c = SpecializationConstants::from_declared(&[
            SpecializationConstant::new_f32("scale", 1.0)]);
        assert!(c.set_f32(0, 2.5));
        assert!(!c.set_i32(0, 3));
        assert_eq!(c.values[0].as_f32(), 2.5);
    }
}
