//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_shader_interface_type.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_shader_interface_type.hh";
pub const ORIGINAL_LINES: u32 = 368;
pub const STATUS: &str = "written";

//! Metal interface data types (reflection types) with size/alignment
//! tables and mapping from GPU vertex/uniform types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MtlInterfaceDataType {
    Char,
    Char2,
    Char3,
    Char4,
    Uchar,
    Uchar2,
    Uchar3,
    Uchar4,
    Bool,
    Bool2,
    Bool3,
    Bool4,
    Short,
    Short2,
    Short3,
    Short4,
    Ushort,
    Ushort2,
    Ushort3,
    Ushort4,
    Int,
    Int2,
    Int3,
    Int4,
    Uint,
    Uint2,
    Uint3,
    Uint4,
    Float,
    Float2,
    Float3,
    Float4,
    Long,
    Long2,
    Long3,
    Long4,
    Ulong,
    Ulong2,
    Ulong3,
    Ulong4,
    PackedFloat2,
    PackedFloat3,
    Half2x2,
    Half2x3,
    Half2x4,
    Half3x2,
    Half3x3,
    Half3x4,
    Half4x2,
    Half4x3,
    Half4x4,
    Float2x2,
    Float2x3,
    Float2x4,
    Float3x2,
    Float3x3,
    Float3x4,
    Float4x2,
    Float4x3,
    Float4x4,
    Uint1010102Norm,
    Int1010102Norm
}
use MtlInterfaceDataType as T;

pub fn mtl_get_data_type_size(ty: MtlInterfaceDataType) -> u32 {
    match ty {
        T::Char => 1,
        T::Char2 => 2,
        T::Char3 => 4,
        T::Char4 => 4,
        T::Uchar => 1,
        T::Uchar2 => 2,
        T::Uchar3 => 4,
        T::Uchar4 => 4,
        T::Bool => 1,
        T::Bool2 => 2,
        T::Bool3 => 4,
        T::Bool4 => 4,
        T::Short => 2,
        T::Short2 => 4,
        T::Short3 => 8,
        T::Short4 => 8,
        T::Ushort => 2,
        T::Ushort2 => 4,
        T::Ushort3 => 8,
        T::Ushort4 => 8,
        T::Int => 4,
        T::Int2 => 8,
        T::Int3 => 16,
        T::Int4 => 16,
        T::Uint => 4,
        T::Uint2 => 8,
        T::Uint3 => 16,
        T::Uint4 => 16,
        T::Float => 4,
        T::Float2 => 8,
        T::Float3 => 16,
        T::Float4 => 16,
        T::Long => 8,
        T::Long2 => 16,
        T::Long3 => 32,
        T::Long4 => 32,
        T::Ulong => 8,
        T::Ulong2 => 16,
        T::Ulong3 => 32,
        T::Ulong4 => 32,
        T::PackedFloat2 => 8,
        T::PackedFloat3 => 12,
        T::Half2x2 => 8,
        T::Half2x3 => 16,
        T::Half2x4 => 16,
        T::Half3x2 => 12,
        T::Half3x3 => 24,
        T::Half3x4 => 24,
        T::Half4x2 => 16,
        T::Half4x3 => 32,
        T::Half4x4 => 32,
        T::Float2x2 => 16,
        T::Float2x3 => 32,
        T::Float2x4 => 32,
        T::Float3x2 => 24,
        T::Float3x3 => 48,
        T::Float3x4 => 48,
        T::Float4x2 => 32,
        T::Float4x3 => 64,
        T::Float4x4 => 64,
        T::Uint1010102Norm => 16,
        T::Int1010102Norm => 16,
    }
}
pub fn mtl_get_data_type_alignment(ty: MtlInterfaceDataType) -> u32 {
    match ty {
        T::Char => 1,
        T::Char2 => 2,
        T::Char3 => 4,
        T::Char4 => 4,
        T::Uchar => 1,
        T::Uchar2 => 2,
        T::Uchar3 => 4,
        T::Uchar4 => 4,
        T::Bool => 1,
        T::Bool2 => 2,
        T::Bool3 => 4,
        T::Bool4 => 4,
        T::Short => 2,
        T::Short2 => 4,
        T::Short3 => 8,
        T::Short4 => 8,
        T::Ushort => 2,
        T::Ushort2 => 4,
        T::Ushort3 => 8,
        T::Ushort4 => 8,
        T::Int => 4,
        T::Int2 => 8,
        T::Int3 => 16,
        T::Int4 => 16,
        T::Uint => 4,
        T::Uint2 => 8,
        T::Uint3 => 16,
        T::Uint4 => 16,
        T::Float => 4,
        T::Float2 => 8,
        T::Float3 => 16,
        T::Float4 => 16,
        T::Long => 8,
        T::Long2 => 16,
        T::Long3 => 16,
        T::Long4 => 16,
        T::Ulong => 8,
        T::Ulong2 => 16,
        T::Ulong3 => 16,
        T::Ulong4 => 16,
        T::PackedFloat2 => 8,
        T::PackedFloat3 => 8,
        T::Half2x2 => 8,
        T::Half2x3 => 16,
        T::Half2x4 => 16,
        T::Half3x2 => 8,
        T::Half3x3 => 16,
        T::Half3x4 => 16,
        T::Half4x2 => 16,
        T::Half4x3 => 16,
        T::Half4x4 => 16,
        T::Float2x2 => 16,
        T::Float2x3 => 16,
        T::Float2x4 => 16,
        T::Float3x2 => 16,
        T::Float3x3 => 16,
        T::Float3x4 => 16,
        T::Float4x2 => 16,
        T::Float4x3 => 16,
        T::Float4x4 => 16,
        T::Uint1010102Norm => 16,
        T::Int1010102Norm => 16,
    }
}
/// Component count (matrix = columns*rows, packed counts its elements).
pub fn component_count(ty: MtlInterfaceDataType) -> u32 {
    let name = format!("{ty:?}");
    if let Some((c, r)) = name.rsplit_once('x') {
        if let (Some(c), Ok(r)) = (c.chars().last().and_then(|d| d.to_digit(10)),
                                   r.parse::<u32>()) { return c * r; }
    }
    match name.chars().last().and_then(|d| d.to_digit(10)) {
        Some(n) if (2..=4).contains(&n) => n, _ => 1 }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuDataType { Bool, Int, Uint, Float, Vec2, Vec3, Vec4,
    IVec2, IVec3, IVec4, UVec2, UVec3, UVec4, Mat3, Mat4 }
pub fn gpu_type_to_mtl_type(t: GpuDataType) -> MtlInterfaceDataType {
    use GpuDataType as G;
    match t { G::Bool => T::Bool, G::Int => T::Int, G::Uint => T::Uint,
        G::Float => T::Float, G::Vec2 => T::Float2, G::Vec3 => T::Float3,
        G::Vec4 => T::Float4, G::IVec2 => T::Int2, G::IVec3 => T::Int3,
        G::IVec4 => T::Int4, G::UVec2 => T::Uint2, G::UVec3 => T::Uint3,
        G::UVec4 => T::Uint4, G::Mat3 => T::Float3x3, G::Mat4 => T::Float4x4 }
}
/// Reverse mapping where one exists (vertex fetch formats).
pub fn to_mtl_type_name(ty: MtlInterfaceDataType) -> &'static str {
    match ty { T::Float => "float", T::Float2 => "float2", T::Float3 => "float3",
        T::Float4 => "float4", T::Int => "int", T::Uint => "uint",
        T::Bool => "bool", T::Float3x3 => "float3x3", T::Float4x4 => "float4x4",
        _ => "unknown" }
}
pub fn is_matrix(ty: MtlInterfaceDataType) -> bool {
    matches!(ty, T::Half2x2|T::Half2x3|T::Half2x4|T::Half3x2|T::Half3x3|T::Half3x4
        |T::Half4x2|T::Half4x3|T::Half4x4|T::Float2x2|T::Float2x3|T::Float2x4
        |T::Float3x2|T::Float3x3|T::Float3x4|T::Float4x2|T::Float4x3|T::Float4x4)
}
pub fn is_packed(ty: MtlInterfaceDataType) -> bool {
    matches!(ty, T::PackedFloat2 | T::PackedFloat3) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn sizes() {
        assert_eq!(mtl_get_data_type_size(T::Float), 4);
        assert_eq!(mtl_get_data_type_size(T::Float3), 16); // vec3 pads to vec4
        assert_eq!(mtl_get_data_type_size(T::PackedFloat3), 12);
        assert_eq!(mtl_get_data_type_size(T::Float4x4), 64);
        assert_eq!(mtl_get_data_type_size(T::Float3x3), 48);
        assert_eq!(mtl_get_data_type_alignment(T::Float3), 16);
        assert_eq!(component_count(T::Float3x3), 9);
        assert_eq!(gpu_type_to_mtl_type(GpuDataType::Vec3), T::Float3);
        assert!(is_matrix(T::Half2x2) && !is_matrix(T::Float2));
    }
}
