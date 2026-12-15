//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_memory_layout.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_memory_layout.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 218;
/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderType {
    Float, Uint, Int, Bool, Float2, Uint2, Int2, Float3, Uint3, Int3,
    Float4, Uint4, Int4, Float3x3, Float4x4,
}

fn base_alignment(ty: ShaderType) -> u32 {
    match ty {
        ShaderType::Float | ShaderType::Uint | ShaderType::Int | ShaderType::Bool => 4,
        ShaderType::Float2 | ShaderType::Uint2 | ShaderType::Int2 => 8,
        _ => 16,
    }
}
fn element_components(ty: ShaderType) -> u32 {
    match ty {
        ShaderType::Float | ShaderType::Uint | ShaderType::Int | ShaderType::Bool => 1,
        ShaderType::Float2 | ShaderType::Uint2 | ShaderType::Int2 => 2,
        ShaderType::Float3 | ShaderType::Uint3 | ShaderType::Int3 => 3,
        ShaderType::Float4 | ShaderType::Uint4 | ShaderType::Int4 => 4,
        ShaderType::Float3x3 => 12,
        ShaderType::Float4x4 => 16,
    }
}

/// std430 layout rules.
pub struct Std430;
impl Std430 {
    pub fn component_mem_size(_ty: ShaderType) -> u32 { 4 }
    pub fn element_alignment(ty: ShaderType, _is_array: bool) -> u32 { base_alignment(ty) }
    pub fn element_components_len(ty: ShaderType) -> u32 { element_components(ty) }
    pub fn array_components_len(ty: ShaderType) -> u32 {
        match ty {
            ShaderType::Float3 | ShaderType::Uint3 | ShaderType::Int3 => 4,
            other => element_components(other),
        }
    }
    pub fn inner_row_padding(ty: ShaderType) -> u32 {
        if ty == ShaderType::Float3x3 { 3 } else { 0 }
    }
}

/// std140 layout rules: arrays always align/stride to vec4.
pub struct Std140;
impl Std140 {
    pub fn component_mem_size(_ty: ShaderType) -> u32 { 4 }
    pub fn element_alignment(ty: ShaderType, is_array: bool) -> u32 {
        if is_array { 16 } else { base_alignment(ty) }
    }
    pub fn element_components_len(ty: ShaderType) -> u32 { element_components(ty) }
    pub fn array_components_len(ty: ShaderType) -> u32 {
        match ty {
            ShaderType::Float3x3 => 12,
            ShaderType::Float4x4 => 16,
            _ => 4,
        }
    }
    pub fn inner_row_padding(ty: ShaderType) -> u32 {
        if ty == ShaderType::Float3x3 { 3 } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn std430_values() {
        assert_eq!(Std430::element_alignment(ShaderType::Float2, false), 8);
        assert_eq!(Std430::element_alignment(ShaderType::Float3, true), 16);
        assert_eq!(Std430::array_components_len(ShaderType::Float3), 4);
        assert_eq!(Std430::array_components_len(ShaderType::Float), 1);
        assert_eq!(Std430::inner_row_padding(ShaderType::Float3x3), 3);
    }
    #[test]
    fn std140_values() {
        assert_eq!(Std140::element_alignment(ShaderType::Float, true), 16);
        assert_eq!(Std140::element_alignment(ShaderType::Float, false), 4);
        assert_eq!(Std140::array_components_len(ShaderType::Float2), 4);
        assert_eq!(Std140::element_components_len(ShaderType::Float4x4), 16);
    }
}
