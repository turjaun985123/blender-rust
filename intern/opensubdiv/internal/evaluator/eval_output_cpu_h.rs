//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/eval_output_cpu.h` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/eval_output_cpu.h";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written-partial: OpenSubdiv CpuVertexBuffer/CpuPatchTable/CpuEvaluator types are stand-ins; CpuEvalOutput is the VolatileEvalOutput instantiation over them";

//! CpuEvalOutput: VolatileEvalOutput<CpuVertexBuffer, CpuVertexBuffer,
//! StencilTable, CpuPatchTable, CpuEvaluator>. A named class (not typedef)
//! upstream so it can be forward-declared anonymously.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferDescriptor { pub offset: i32, pub length: i32, pub stride: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StencilTableInfo { pub num_control_vertices: i32, pub num_stencils: i32 }

/// CpuVertexBuffer stand-in.
#[derive(Clone, Debug, Default)]
pub struct CpuVertexBuffer { pub element_count: i32, pub data: Vec<f32> }
impl CpuVertexBuffer {
    pub fn create(element_count: i32, num_vertices: i32) -> Self {
        Self { element_count,
               data: vec![0.0; (element_count.max(0) * num_vertices.max(0)) as usize] }
    }
    pub fn num_vertices(&self) -> i32 {
        if self.element_count == 0 { 0 } else { self.data.len() as i32 / self.element_count }
    }
    pub fn update_data(&mut self, src: &[f32], start_vertex: i32, num_vertices: i32) {
        let start = (start_vertex * self.element_count) as usize;
        let len = (num_vertices * self.element_count) as usize;
        let n = len.min(src.len()).min(self.data.len().saturating_sub(start));
        if start < self.data.len() { self.data[start..start + n].copy_from_slice(&src[..n]); }
    }
}

/// CpuPatchTable stand-in (patch arrays + adaptivity of the first).
#[derive(Clone, Debug, Default)]
pub struct CpuPatchTable {
    pub num_patch_arrays: usize,
    pub first_array_is_adaptive: bool,
}

/// EvaluatorCacheT<CpuEvaluator> stand-in.
#[derive(Clone, Debug, Default)]
pub struct CpuEvaluatorCache { pub num_cached_evaluators: usize }

#[derive(Clone, Debug)]
pub struct CpuEvalOutput {
    pub src_data: CpuVertexBuffer,
    pub src_varying_data: CpuVertexBuffer,
    pub num_coarse_vertices: i32,
    pub face_varying_width: i32,
    pub num_face_varying_channels: usize,
    pub patch_table: CpuPatchTable,
    pub evaluator_cache: Option<CpuEvaluatorCache>,
    pub is_adaptive: bool,
}

impl CpuEvalOutput {
    pub fn new(vertex_stencils: StencilTableInfo,
               _varying_stencils: Option<StencilTableInfo>,
               all_face_varying_stencils: &[StencilTableInfo],
               face_varying_width: i32,
               patch_table: CpuPatchTable,
               evaluator_cache: Option<CpuEvaluatorCache>) -> Self {
        let total = vertex_stencils.num_control_vertices + vertex_stencils.num_stencils;
        let is_adaptive = patch_table.first_array_is_adaptive;
        Self {
            src_data: CpuVertexBuffer::create(3, total),
            src_varying_data: CpuVertexBuffer::create(3, total),
            num_coarse_vertices: vertex_stencils.num_control_vertices,
            face_varying_width,
            num_face_varying_channels: all_face_varying_stencils.len(),
            patch_table, evaluator_cache, is_adaptive,
        }
    }
    pub fn src_desc(&self) -> BufferDescriptor {
        BufferDescriptor { offset: 0, length: 3, stride: 3 }
    }
    /// GPU buffer accessors stay None on the CPU path (base defaults).
    pub fn get_source_buf(&self) -> Option<u64> { None }
    pub fn get_patch_index_buf(&self) -> Option<u64> { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cpu_output_shape() {
        let out = CpuEvalOutput::new(
            StencilTableInfo { num_control_vertices: 4, num_stencils: 5 }, None,
            &[StencilTableInfo::default()], 2,
            CpuPatchTable { num_patch_arrays: 1, first_array_is_adaptive: true }, None);
        assert_eq!(out.src_data.num_vertices(), 9);
        assert!(out.is_adaptive);
        assert!(out.get_source_buf().is_none());
    }
}
