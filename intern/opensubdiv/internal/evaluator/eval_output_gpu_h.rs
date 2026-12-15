//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/eval_output_gpu.h` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/eval_output_gpu.h";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written-partial: gpu::StorageBuf/VertBuf and GPUPatchTable/GPUVertexBuffer/GPUComputeEvaluator are stand-ins; forwarding logic ported";

//! GpuEvalOutput: VolatileEvalOutput<GPUVertexBuffer, GPUVertexBuffer,
//! GPUStencilTableSSBO, GPUPatchTable, GPUComputeEvaluator> plus GPU
//! buffer accessors forwarded to the patch table / source buffers.

/// Opaque GPU buffer handle stand-ins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorageBufHandle(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VertBufHandle(pub u64);

/// Osd::PatchArray stand-in; byte size drives storage-buffer allocation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchArrayInfo {
    pub descriptor: i32,
    pub reg_descriptor: i32,
    pub num_patches: i32,
    pub index_base: i32,
    pub stride: i32,
    pub primitive_id_base: i32,
}
impl PatchArrayInfo {
    /// sizeof(PatchArray) as used upstream for the SSBO size; six i32
    /// fields in this stand-in.
    pub const BYTE_SIZE: usize = 24;
    pub fn is_adaptive(&self) -> bool { self.descriptor & 1 != 0 }
}

/// GPUPatchTable stand-in with the accessors GpuEvalOutput forwards to.
#[derive(Clone, Debug, Default)]
pub struct GpuPatchTableStandIn {
    pub patch_arrays: Vec<PatchArrayInfo>,
    pub patch_index_buffer: Option<StorageBufHandle>,
    pub patch_param_buffer: Option<StorageBufHandle>,
    pub fvar_patch_arrays: Vec<Vec<PatchArrayInfo>>,
    pub fvar_index_buffers: Vec<Option<StorageBufHandle>>,
    pub fvar_param_buffers: Vec<Option<StorageBufHandle>>,
}
impl GpuPatchTableStandIn {
    pub fn get_patch_arrays(&self) -> &[PatchArrayInfo] { &self.patch_arrays }
    pub fn get_patch_index_buffer(&self) -> Option<StorageBufHandle> {
        self.patch_index_buffer
    }
    pub fn get_patch_param_buffer(&self) -> Option<StorageBufHandle> {
        self.patch_param_buffer
    }
    pub fn get_fvar_patch_arrays(&self, ch: usize) -> &[PatchArrayInfo] {
        &self.fvar_patch_arrays[ch]
    }
    pub fn get_fvar_patch_index_buffer(&self, ch: usize) -> Option<StorageBufHandle> {
        self.fvar_index_buffers[ch]
    }
    pub fn get_fvar_patch_param_buffer(&self, ch: usize) -> Option<StorageBufHandle> {
        self.fvar_param_buffers[ch]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StencilTableInfo { pub num_control_vertices: i32, pub num_stencils: i32 }

/// GPUVertexBuffer stand-in: wrapped VertBuf handle + element count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuVertexBufferStandIn {
    pub vert_buf: VertBufHandle,
    pub element_count: i32,
    pub num_vertices: i32,
}
impl GpuVertexBufferStandIn {
    pub fn get_vertex_buffer(&self) -> VertBufHandle { self.vert_buf }
}

/// EvaluatorCacheT<GPUComputeEvaluator> stand-in.
#[derive(Clone, Debug, Default)]
pub struct GpuEvaluatorCache { pub num_cached_evaluators: usize }

#[derive(Clone, Debug)]
pub struct GpuEvalOutput {
    pub patch_table: GpuPatchTableStandIn,
    pub src_buffer: GpuVertexBufferStandIn,
    pub src_vertex_data_buffer: Option<GpuVertexBufferStandIn>,
    pub fvar_src_buffers: Vec<GpuVertexBufferStandIn>,
    pub face_varying_width: i32,
    pub evaluator_cache_present: bool,
}

impl GpuEvalOutput {
    pub fn new(vertex_stencils: StencilTableInfo,
               _varying_stencils: Option<StencilTableInfo>,
               all_face_varying_stencils: &[StencilTableInfo],
               face_varying_width: i32,
               patch_table: GpuPatchTableStandIn,
               evaluator_cache_present: bool) -> Self {
        let total = vertex_stencils.num_control_vertices + vertex_stencils.num_stencils;
        Self {
            patch_table,
            src_buffer: GpuVertexBufferStandIn {
                vert_buf: VertBufHandle(1), element_count: 3, num_vertices: total },
            src_vertex_data_buffer: None,
            fvar_src_buffers: all_face_varying_stencils.iter().enumerate().map(|(i, s)| {
                GpuVertexBufferStandIn {
                    vert_buf: VertBufHandle(100 + i as u64), element_count: 2,
                    num_vertices: s.num_control_vertices + s.num_stencils }
            }).collect(),
            face_varying_width,
            evaluator_cache_present,
        }
    }
    /// create_patch_arrays_buf is defined in the .cc (allocates SSBO).
    pub fn patch_arrays_byte_size(&self) -> usize {
        PatchArrayInfo::BYTE_SIZE * self.patch_table.get_patch_arrays().len()
    }
    pub fn get_patch_index_buf(&self) -> Option<StorageBufHandle> {
        self.patch_table.get_patch_index_buffer()
    }
    pub fn get_patch_param_buf(&self) -> Option<StorageBufHandle> {
        self.patch_table.get_patch_param_buffer()
    }
    pub fn get_source_buf(&self) -> VertBufHandle {
        self.src_buffer.get_vertex_buffer()
    }
    pub fn get_source_data_buf(&self) -> Option<VertBufHandle> {
        self.src_vertex_data_buffer.map(|b| b.get_vertex_buffer())
    }
    pub fn get_face_varying_patch_index_buf(&self, ch: i32) -> Option<StorageBufHandle> {
        self.patch_table.get_fvar_patch_index_buffer(ch as usize)
    }
    pub fn get_face_varying_patch_param_buf(&self, ch: i32) -> Option<StorageBufHandle> {
        self.patch_table.get_fvar_patch_param_buffer(ch as usize)
    }
    pub fn get_face_varying_source_buf(&self, ch: i32) -> VertBufHandle {
        self.fvar_src_buffers[ch as usize].get_vertex_buffer()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forwarding() {
        let mut table = GpuPatchTableStandIn::default();
        table.patch_arrays = vec![PatchArrayInfo::default(); 2];
        table.patch_index_buffer = Some(StorageBufHandle(7));
        let out = GpuEvalOutput::new(
            StencilTableInfo { num_control_vertices: 4, num_stencils: 5 }, None,
            &[StencilTableInfo::default()], 2, table, true);
        assert_eq!(out.patch_arrays_byte_size(), 48);
        assert_eq!(out.get_patch_index_buf(), Some(StorageBufHandle(7)));
        assert_eq!(out.src_buffer.num_vertices, 9);
    }
}
