//! Std140/Std430 memory-layout tests over local layout rules.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/tests/vk_memory_layout_test.cc";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderType {
    Float, Float2, Float3, Float4,
    Int, Int2, Int3, Int4,
    Uint, Uint2, Uint3, Uint4,
    Bool, Float3x3, Float4x4,
}
impl ShaderType {
    pub fn glsl_name(self) -> &'static str {
        match self {
            Self::Float => "float",
            Self::Float2 => "vec2",
            Self::Float3 => "vec3",
            Self::Float4 => "vec4",
            Self::Int => "int",
            Self::Int2 => "ivec2",
            Self::Int3 => "ivec3",
            Self::Int4 => "ivec4",
            Self::Uint => "uint",
            Self::Uint2 => "uvec2",
            Self::Uint3 => "uvec3",
            Self::Uint4 => "uvec4",
            Self::Bool => "bool",
            Self::Float3x3 => "mat3",
            Self::Float4x4 => "mat4",
        }
    }
    fn components(self) -> u32 {
        match self {
            Self::Float | Self::Int | Self::Uint | Self::Bool => 1,
            Self::Float2 | Self::Int2 | Self::Uint2 => 2,
            Self::Float3 | Self::Int3 | Self::Uint3 => 3,
            Self::Float4 | Self::Int4 | Self::Uint4 => 4,
            Self::Float3x3 => 12,
            Self::Float4x4 => 16,
        }
    }
    fn is_scalar(self) -> bool { self.components() == 1 }
    fn is_vec2(self) -> bool { self.components() == 2 }
    fn is_matrix(self) -> bool { matches!(self, Self::Float3x3 | Self::Float4x4) }
}

pub trait MemoryLayout {
    /// Bytes per component; always 4 for the supported types.
    fn component_mem_size(_shader_type: ShaderType) -> u32 { 4 }
    fn element_alignment(shader_type: ShaderType, is_array: bool) -> u32;
    fn element_components_len(shader_type: ShaderType) -> u32 {
        shader_type.components()
    }
    fn array_components_len(shader_type: ShaderType) -> u32;
    fn inner_row_padding(shader_type: ShaderType) -> u32 {
        if shader_type == ShaderType::Float3x3 { 3 } else { 0 }
    }
    fn element_stride(shader_type: ShaderType) -> u32 {
        Self::element_components_len(shader_type) * Self::component_mem_size(shader_type)
    }
    fn array_stride(shader_type: ShaderType) -> u32 {
        Self::array_components_len(shader_type) * Self::component_mem_size(shader_type)
    }
    fn align(offset: u32, shader_type: ShaderType, is_array: bool) -> u32 {
        let alignment = Self::element_alignment(shader_type, is_array);
        offset.div_ceil(alignment) * alignment
    }
    fn reserve(offset: u32, shader_type: ShaderType, array_size: u32) -> u32 {
        if array_size == 0 {
            offset + Self::element_stride(shader_type)
        } else {
            offset + Self::array_stride(shader_type) * array_size
        }
    }
    fn align_end_of_struct(offset: u32) -> u32 {
        Self::align(offset, ShaderType::Float4, false)
    }
}

pub struct Std430;
impl MemoryLayout for Std430 {
    fn element_alignment(shader_type: ShaderType, _is_array: bool) -> u32 {
        if shader_type.is_scalar() {
            4
        } else if shader_type.is_vec2() {
            8
        } else {
            16
        }
    }
    fn array_components_len(shader_type: ShaderType) -> u32 {
        match shader_type {
            ShaderType::Float3 | ShaderType::Int3 | ShaderType::Uint3 => 4,
            other => other.components(),
        }
    }
}

pub struct Std140;
impl MemoryLayout for Std140 {
    fn element_alignment(shader_type: ShaderType, is_array: bool) -> u32 {
        if is_array {
            16
        } else {
            Std430::element_alignment(shader_type, false)
        }
    }
    fn array_components_len(shader_type: ShaderType) -> u32 {
        if shader_type.is_matrix() {
            shader_type.components()
        } else {
            4
        }
    }
}

/// Running struct layout builder (offset cursor).
#[derive(Clone, Copy, Debug, Default)]
pub struct LayoutCursor {
    pub offset: u32,
}
impl LayoutCursor {
    pub fn def_attr<L: MemoryLayout>(
        &mut self,
        shader_type: ShaderType,
        array_size: u32,
    ) -> (u32, u32) {
        self.offset = L::align(self.offset, shader_type, array_size != 0);
        let aligned = self.offset;
        self.offset = L::reserve(self.offset, shader_type, array_size);
        (aligned, self.offset)
    }
    pub fn end_of_struct<L: MemoryLayout>(&self) -> u32 {
        L::align_end_of_struct(self.offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check<L: MemoryLayout>(
        members: &[(ShaderType, u32, u32, u32)],
        expected_end: u32,
    ) {
        let mut cursor = LayoutCursor::default();
        for &(shader_type, array_size, aligned, reserved) in members {
            assert_eq!(cursor.def_attr::<L>(shader_type, array_size), (aligned, reserved));
        }
        assert_eq!(cursor.end_of_struct::<L>(), expected_end);
    }
    use ShaderType::*;

    #[test]
    fn std140_fl() { check::<Std140>(&[(Float, 0, 0, 4)], 16); }
    #[test]
    fn std140_2fl() { check::<Std140>(&[(Float, 0, 0, 4), (Float, 0, 4, 8)], 16); }
    #[test]
    fn std140_3fl() {
        check::<Std140>(&[(Float, 0, 0, 4), (Float, 0, 4, 8), (Float, 0, 8, 12)], 16);
    }
    #[test]
    fn std140_4fl() {
        check::<Std140>(
            &[(Float, 0, 0, 4), (Float, 0, 4, 8), (Float, 0, 8, 12), (Float, 0, 12, 16)],
            16,
        );
    }
    #[test]
    fn std140_fl2() { check::<Std140>(&[(Float, 2, 0, 32)], 32); }
    #[test]
    fn std140_fl_fl2() {
        check::<Std140>(&[(Float, 0, 0, 4), (Float, 2, 16, 48)], 48);
    }
    #[test]
    fn std140_fl_vec2() {
        check::<Std140>(&[(Float, 0, 0, 4), (Float2, 0, 8, 16)], 16);
    }
    #[test]
    fn std140_gpu_shader_2d_widget_base() {
        check::<Std140>(
            &[
                (Float4, 12, 0, 192),
                (Float4x4, 0, 192, 256),
                (Float3, 0, 256, 268),
                (Bool, 0, 268, 272),
            ],
            272,
        );
    }
    #[test]
    fn std430_overlay_grid() {
        check::<Std430>(&[(Float3, 0, 0, 12), (Int, 0, 12, 16)], 16);
    }
    #[test]
    fn std430_simple_lighting() {
        check::<Std430>(&[(Float4x4, 0, 0, 64), (Float3x3, 0, 64, 112)], 112);
    }
    #[test]
    fn std430_compositor_cryptomatte_matte_compute() {
        check::<Std430>(
            &[(Float2, 0, 0, 8), (Float, 0, 8, 12), (Float, 32, 12, 140)],
            144,
        );
    }
}
