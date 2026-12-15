//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_shader.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_shader.hh";
pub const ORIGINAL_LINES: u32 = 499;
pub const STATUS: &str = "written-partial: PSO cache/locking internals condensed to vectors; format table and declaration surface mirrored";

//! Shader declaration: pipeline-state instances, compute common state,
//! the shader object surface, compiler, and vertex-format translation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MtlVertexFormat {
    Invalid,
    Char,
    Char2,
    Char3,
    Char4,
    CharNormalized,
    Char2Normalized,
    Char3Normalized,
    Char4Normalized,
    Uchar,
    Uchar2,
    Uchar3,
    Uchar4,
    UcharNormalized,
    Uchar2Normalized,
    Uchar3Normalized,
    Uchar4Normalized,
    Short,
    Short2,
    Short3,
    Short4,
    ShortNormalized,
    Short2Normalized,
    Short3Normalized,
    Short4Normalized,
    Ushort,
    Ushort2,
    Ushort3,
    Ushort4,
    UshortNormalized,
    Ushort2Normalized,
    Ushort3Normalized,
    Ushort4Normalized,
    Half,
    Half2,
    Half3,
    Half4,
    Float,
    Float2,
    Float3,
    Float4,
    Int,
    Int2,
    Int3,
    Int4,
    Uint,
    Uint2,
    Uint3,
    Uint4,
    Int1010102Normalized,
    Uint1010102Normalized,
    FloatRG11B10,
    FloatRGB9E5
}
use MtlVertexFormat as F;
/// Same format family with a different component count.
pub fn format_resize_comp(format: MtlVertexFormat, components: u32) -> MtlVertexFormat {
    match format {
        F::Char | F::Char2 | F::Char3 | F::Char4 => match components {
            1 => F::Char,
            2 => F::Char2,
            3 => F::Char3,
            4 => F::Char4,
            _ => F::Invalid,
        }
        F::CharNormalized | F::Char2Normalized | F::Char3Normalized | F::Char4Normalized => match components {
            1 => F::CharNormalized,
            2 => F::Char2Normalized,
            3 => F::Char3Normalized,
            4 => F::Char4Normalized,
            _ => F::Invalid,
        }
        F::Uchar | F::Uchar2 | F::Uchar3 | F::Uchar4 => match components {
            1 => F::Uchar,
            2 => F::Uchar2,
            3 => F::Uchar3,
            4 => F::Uchar4,
            _ => F::Invalid,
        }
        F::UcharNormalized | F::Uchar2Normalized | F::Uchar3Normalized | F::Uchar4Normalized => match components {
            1 => F::UcharNormalized,
            2 => F::Uchar2Normalized,
            3 => F::Uchar3Normalized,
            4 => F::Uchar4Normalized,
            _ => F::Invalid,
        }
        F::Short | F::Short2 | F::Short3 | F::Short4 => match components {
            1 => F::Short,
            2 => F::Short2,
            3 => F::Short3,
            4 => F::Short4,
            _ => F::Invalid,
        }
        F::ShortNormalized | F::Short2Normalized | F::Short3Normalized | F::Short4Normalized => match components {
            1 => F::ShortNormalized,
            2 => F::Short2Normalized,
            3 => F::Short3Normalized,
            4 => F::Short4Normalized,
            _ => F::Invalid,
        }
        F::Ushort | F::Ushort2 | F::Ushort3 | F::Ushort4 => match components {
            1 => F::Ushort,
            2 => F::Ushort2,
            3 => F::Ushort3,
            4 => F::Ushort4,
            _ => F::Invalid,
        }
        F::UshortNormalized | F::Ushort2Normalized | F::Ushort3Normalized | F::Ushort4Normalized => match components {
            1 => F::UshortNormalized,
            2 => F::Ushort2Normalized,
            3 => F::Ushort3Normalized,
            4 => F::Ushort4Normalized,
            _ => F::Invalid,
        }
        F::Half | F::Half2 | F::Half3 | F::Half4 => match components {
            1 => F::Half,
            2 => F::Half2,
            3 => F::Half3,
            4 => F::Half4,
            _ => F::Invalid,
        }
        F::Float | F::Float2 | F::Float3 | F::Float4 => match components {
            1 => F::Float,
            2 => F::Float2,
            3 => F::Float3,
            4 => F::Float4,
            _ => F::Invalid,
        }
        F::Int | F::Int2 | F::Int3 | F::Int4 => match components {
            1 => F::Int,
            2 => F::Int2,
            3 => F::Int3,
            4 => F::Int4,
            _ => F::Invalid,
        }
        F::Uint | F::Uint2 | F::Uint3 | F::Uint4 => match components {
            1 => F::Uint,
            2 => F::Uint2,
            3 => F::Uint3,
            4 => F::Uint4,
            _ => F::Invalid,
        }
        _ => F::Invalid,
    }
}
pub fn format_get_component_type(format: MtlVertexFormat) -> MtlVertexFormat {
    format_resize_comp(format, 1)
}
pub fn mtl_format_component_len(format: MtlVertexFormat) -> u32 {
    match format {
        F::Char | F::CharNormalized | F::Uchar | F::UcharNormalized | F::Short | F::ShortNormalized | F::Ushort | F::UshortNormalized | F::Half | F::Float | F::Int | F::Uint => 1,
        F::Char2 | F::Char2Normalized | F::Uchar2 | F::Uchar2Normalized | F::Short2 | F::Short2Normalized | F::Ushort2 | F::Ushort2Normalized | F::Half2 | F::Float2 | F::Int2 | F::Uint2 => 2,
        F::Char3 | F::Char3Normalized | F::Uchar3 | F::Uchar3Normalized | F::Short3 | F::Short3Normalized | F::Ushort3 | F::Ushort3Normalized | F::Half3 | F::Float3 | F::Int3 | F::Uint3 => 3,
        F::Char4 | F::Char4Normalized | F::Uchar4 | F::Uchar4Normalized | F::Short4 | F::Short4Normalized | F::Ushort4 | F::Ushort4Normalized | F::Half4 | F::Float4 | F::Int4 | F::Uint4 => 4,
        F::Int1010102Normalized | F::Uint1010102Normalized => 4,
        _ => 0,
    }
}
pub fn mtl_format_is_normalized(format: MtlVertexFormat) -> bool {
    format!("{format:?}").contains("Normalized")
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuVertCompType { I8, U8, I16, U16, I32, U32, F32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuVertFetchMode { Float, Int, IntToFloat, IntToFloatUnit }
/// Component type + count + fetch mode -> Metal vertex format. Integer
/// fetch keeps integer formats; unit conversion selects Normalized.
pub fn to_mtl(comp: GpuVertCompType, len: u32, fetch: GpuVertFetchMode)
    -> MtlVertexFormat {
    use GpuVertCompType as C; use GpuVertFetchMode as M;
    let base = match (comp, fetch) {
        (C::I8, M::IntToFloatUnit) => F::CharNormalized,
        (C::I8, _) => F::Char,
        (C::U8, M::IntToFloatUnit) => F::UcharNormalized,
        (C::U8, _) => F::Uchar,
        (C::I16, M::IntToFloatUnit) => F::ShortNormalized,
        (C::I16, _) => F::Short,
        (C::U16, M::IntToFloatUnit) => F::UshortNormalized,
        (C::U16, _) => F::Ushort,
        (C::I32, _) => F::Int, (C::U32, _) => F::Uint, (C::F32, _) => F::Float,
    };
    format_resize_comp(base, len)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MtlRenderPipelineStateInstance {
    pub vert: u64, pub frag: u64, pub pso: u64, pub shader_pso_index: u32,
    pub null_attribute_buffer_index: i32, pub prim_type: u32,
    pub used_buf_vert_mask: u32, pub used_buf_frag_mask: u32,
    pub used_ima_vert_mask: u16, pub used_ima_frag_mask: u16,
    pub used_tex_vert_mask: u64, pub used_tex_frag_mask: u64,
}
/// Reflection data distilled to binding masks (stand-in for the native
/// reflection object): (stage_is_vertex, kind, index) triples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReflectionKind { Buffer, Texture, Image }
impl MtlRenderPipelineStateInstance {
    pub fn parse_reflection_data(&mut self, entries: &[(bool, ReflectionKind, u32)]) {
        for &(vertex, kind, index) in entries {
            match (vertex, kind) {
                (true, ReflectionKind::Buffer) => self.used_buf_vert_mask |= 1 << index.min(30),
                (false, ReflectionKind::Buffer) => self.used_buf_frag_mask |= 1 << index.min(30),
                (true, ReflectionKind::Texture) => self.used_tex_vert_mask |= 1u64 << index.min(62),
                (false, ReflectionKind::Texture) => self.used_tex_frag_mask |= 1u64 << index.min(62),
                (true, ReflectionKind::Image) => self.used_ima_vert_mask |= 1 << index.min(14),
                (false, ReflectionKind::Image) => self.used_ima_frag_mask |= 1 << index.min(14),
            }
        }
    }
    pub fn is_baked(&self) -> bool { self.pso != 0 }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MtlComputePipelineStateCommon {
    pub threadgroup_x_len: i32, pub threadgroup_y_len: i32, pub threadgroup_z_len: i32,
}
impl Default for MtlComputePipelineStateCommon {
    fn default() -> Self { Self { threadgroup_x_len: 1, threadgroup_y_len: 1,
        threadgroup_z_len: 1 } }
}
impl MtlComputePipelineStateCommon {
    pub fn set_compute_workgroup_size(&mut self, x: i32, y: i32, z: i32) {
        self.threadgroup_x_len = x.max(1); self.threadgroup_y_len = y.max(1);
        self.threadgroup_z_len = z.max(1);
    }
    pub fn threads_per_threadgroup(&self) -> i32 {
        self.threadgroup_x_len * self.threadgroup_y_len * self.threadgroup_z_len }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MtlComputePipelineStateInstance {
    pub shader_pso_index: u32, pub compute: u64, pub pso: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage { Vertex, Fragment, Compute }

#[derive(Clone, Debug)]
pub struct MtlShader {
    pub context: u64, pub name: String, pub push_constant_buf: u64,
    pub shader_library_vert: u64, pub shader_library_frag: u64,
    pub shader_library_comp: u64, pub valid: bool, pub parent_shader: u64,
    pub atomic_workaround_ssbo_mask: u16,
    pub compute_pso_common_state: MtlComputePipelineStateCommon,
    pub interface_name: String,
    pub render_pso_cache: Vec<MtlRenderPipelineStateInstance>,
    pub compute_pso_cache: Vec<MtlComputePipelineStateInstance>,
    pub bound: bool,
}
impl MtlShader {
    pub fn new(context: u64, name: &str) -> Self { Self { context, name: name.into(),
        push_constant_buf: 0, shader_library_vert: 0, shader_library_frag: 0,
        shader_library_comp: 0, valid: false, parent_shader: 0,
        atomic_workaround_ssbo_mask: 0,
        compute_pso_common_state: MtlComputePipelineStateCommon::default(),
        interface_name: String::new(), render_pso_cache: Vec::new(),
        compute_pso_cache: Vec::new(), bound: false } }
    pub fn init(&mut self, _is_codegen_only: bool) {}
    pub fn atomic_workaround_ssbo_mask(&self) -> u16 { self.atomic_workaround_ssbo_mask }
    pub fn is_valid(&self) -> bool { self.valid }
    pub fn has_compute_shader_lib(&self) -> bool { self.shader_library_comp != 0 }
    pub fn has_parent_shader(&self) -> bool { self.parent_shader != 0 }
    pub fn get_push_constant_buf(&self) -> Option<u64> {
        (self.push_constant_buf != 0).then_some(self.push_constant_buf) }
    pub fn get_compute_common_state(&self) -> &MtlComputePipelineStateCommon {
        &self.compute_pso_common_state }
    // Declaration generation is empty on Metal: MSL is generated whole.
    pub fn resources_declare(&self) -> String { String::new() }
    pub fn vertex_interface_declare(&self) -> String { String::new() }
    pub fn fragment_interface_declare(&self) -> String { String::new() }
    pub fn geometry_interface_declare(&self) -> String { String::new() }
    pub fn geometry_layout_declare(&self) -> String { String::new() }
    pub fn compute_layout_declare(&self) -> String { String::new() }
    pub fn entry_point_name_get(&self, stage: ShaderStage) -> String {
        let suffix = match stage { ShaderStage::Vertex => "_vert",
            ShaderStage::Fragment => "_frag", ShaderStage::Compute => "_comp" };
        format!("{}{suffix}", self.name)
    }
    pub fn bind(&mut self) { self.bound = true; }
    pub fn unbind(&mut self) { self.bound = false; }
}
#[derive(Clone, Debug, Default)]
pub struct MtlShaderCompiler { pub compiled: u32, pub specialized: u32 }
impl MtlShaderCompiler {
    pub fn new() -> Self { Self::default() }
    pub fn compile_shader(&mut self, context: u64, name: &str) -> MtlShader {
        self.compiled += 1; MtlShader::new(context, name) }
    pub fn specialize_shader(&mut self) { self.specialized += 1; }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn format_translation() {
        assert_eq!(to_mtl(GpuVertCompType::F32, 3, GpuVertFetchMode::Float), F::Float3);
        assert_eq!(to_mtl(GpuVertCompType::U8, 4, GpuVertFetchMode::IntToFloatUnit),
            F::Uchar4Normalized);
        assert_eq!(to_mtl(GpuVertCompType::I32, 2, GpuVertFetchMode::Int), F::Int2);
        assert_eq!(format_get_component_type(F::Float4), F::Float);
        assert_eq!(mtl_format_component_len(F::Ushort3), 3);
        assert!(mtl_format_is_normalized(F::Char2Normalized));
        assert_eq!(format_resize_comp(F::Invalid, 2), F::Invalid);
    }
    #[test] fn reflection_masks_and_shader() {
        let mut pso = MtlRenderPipelineStateInstance::default();
        pso.parse_reflection_data(&[(true, ReflectionKind::Buffer, 30),
            (false, ReflectionKind::Texture, 5), (false, ReflectionKind::Image, 1)]);
        assert_eq!(pso.used_buf_vert_mask, 1 << 30);
        assert_eq!(pso.used_tex_frag_mask, 1 << 5);
        assert_eq!(pso.used_ima_frag_mask, 1 << 1);
        let mut c = MtlShaderCompiler::new();
        let mut s = c.compile_shader(1, "main");
        assert_eq!(s.entry_point_name_get(ShaderStage::Fragment), "main_frag");
        assert!(s.resources_declare().is_empty() && !s.has_compute_shader_lib());
        s.bind(); assert!(s.bound);
    }
}
