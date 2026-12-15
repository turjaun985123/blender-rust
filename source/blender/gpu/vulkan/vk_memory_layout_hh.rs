//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_memory_layout.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_memory_layout.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 146;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Shader value types relevant to uniform/push-constant layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderType {
    Float, Uint, Int, Bool,
    Float2, Uint2, Int2,
    Float3, Uint3, Int3,
    Float4, Uint4, Int4,
    Float3x3, Float4x4,
}
impl ShaderType {
    pub fn components(self) -> u32 {
        match self {
            Self::Float | Self::Uint | Self::Int | Self::Bool => 1,
            Self::Float2 | Self::Uint2 | Self::Int2 => 2,
            Self::Float3 | Self::Uint3 | Self::Int3 => 3,
            Self::Float4 | Self::Uint4 | Self::Int4 => 4,
            Self::Float3x3 => 12,
            Self::Float4x4 => 16,
        }
    }
}

/// Layout rules shared by std140/std430 implementations.
pub trait MemoryLayout {
    fn component_mem_size(ty: ShaderType) -> u32;
    fn element_alignment(ty: ShaderType, is_array: bool) -> u32;
    fn element_components_len(ty: ShaderType) -> u32;
    fn array_components_len(ty: ShaderType) -> u32;
    fn inner_row_padding(ty: ShaderType) -> u32;
    fn element_stride(ty: ShaderType) -> u32 {
        Self::element_components_len(ty) * Self::component_mem_size(ty)
    }
    fn array_stride(ty: ShaderType) -> u32 {
        Self::array_components_len(ty) * Self::component_mem_size(ty)
    }
    fn align(ty: ShaderType, array_size: i32, offset: &mut u32) {
        let alignment = Self::element_alignment(ty, array_size != 0).max(1);
        *offset = offset.div_ceil(alignment) * alignment;
    }
    fn reserve(ty: ShaderType, array_size: i32, offset: &mut u32) {
        let size = if array_size == 0 {
            Self::element_stride(ty)
        } else {
            Self::array_stride(ty) * array_size as u32
        };
        *offset += size;
    }
    fn align_end_of_struct(offset: &mut u32) {
        Self::align(ShaderType::Float4, 0, offset);
    }
    /// Align + reserve one member, returning its offset.
    fn add_member(ty: ShaderType, array_size: i32, offset: &mut u32) -> u32 {
        Self::align(ty, array_size, offset);
        let at = *offset;
        Self::reserve(ty, array_size, offset);
        at
    }
}

pub struct Std140;
pub struct Std430;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int3 { pub x: i32, pub y: i32, pub z: i32 }

/// A sub-region of an image transfer, possibly split across buffers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransferRegion {
    pub offset: Int3,
    pub extent: Int3,
    pub layers_start: i32,
    pub layers_size: i32,
}
impl TransferRegion {
    pub fn sample_count(&self) -> i64 {
        self.extent.x as i64 * self.extent.y as i64 * self.extent.z as i64
            * self.layers_size as i64
    }
    pub fn result_offset(&self, sub_offset: Int3, layer: i32) -> i64 {
        let dx = (sub_offset.x - self.offset.x) as i64;
        let dy = (sub_offset.y - self.offset.y) as i64;
        let dz = (sub_offset.z - self.offset.z) as i64;
        let dl = (layer - self.layers_start) as i64;
        let (ex, ey, ez) = (self.extent.x as i64, self.extent.y as i64, self.extent.z as i64);
        dl * ex * ey * ez + dz * ex * ey + dy * ex + dx
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transfer_region() {
        let r = TransferRegion {
            offset: Int3 { x: 1, y: 2, z: 0 },
            extent: Int3 { x: 4, y: 4, z: 1 },
            layers_start: 0, layers_size: 2,
        };
        assert_eq!(r.sample_count(), 32);
        assert_eq!(r.result_offset(Int3 { x: 2, y: 3, z: 0 }, 1), 16 + 4 + 1);
    }
}
