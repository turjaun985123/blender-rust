//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/gpu_patch_table.hh` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/gpu_patch_table.hh";
pub const ORIGINAL_LINES: u32 = 100;
pub const STATUS: &str = "written-partial: gpu::StorageBuf handles are stand-ins; GPUPatchTable layout/accessors ported (NonCopyable upstream)";

//! GPUPatchTable: GPU storage buffers mirroring a Far::PatchTable.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorageBufHandle(pub u64);

/// Osd::PatchArray stand-in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchArrayInfo {
    pub descriptor: i32, pub reg_descriptor: i32, pub num_patches: i32,
    pub index_base: i32, pub stride: i32, pub primitive_id_base: i32,
}
impl PatchArrayInfo { pub const BYTE_SIZE: usize = 24; }
/// Far::PatchParam stand-in (face/depth/uv packed upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchParamInfo { pub face_id: i32, pub depth: i32, pub u: i32, pub v: i32 }
impl PatchParamInfo { pub const BYTE_SIZE: usize = 16; }

/// CpuPatchTable view over a Far::PatchTable: the arrays/buffers
/// GPUPatchTable::allocate copies to GPU storage buffers.
#[derive(Clone, Debug, Default)]
pub struct CpuPatchTableStandIn {
    pub patch_arrays: Vec<PatchArrayInfo>,
    pub patch_index: Vec<i32>,
    pub patch_params: Vec<PatchParamInfo>,
    pub varying_patch_arrays: Vec<PatchArrayInfo>,
    pub varying_patch_index: Vec<u32>,
    /// Per face-varying channel.
    pub fvar_patch_arrays: Vec<Vec<PatchArrayInfo>>,
    pub fvar_patch_index: Vec<Vec<i32>>,
    pub fvar_patch_params: Vec<Vec<PatchParamInfo>>,
}
impl CpuPatchTableStandIn {
    pub fn num_patch_arrays(&self) -> usize { self.patch_arrays.len() }
    pub fn num_fvar_channels(&self) -> usize { self.fvar_patch_arrays.len() }
}

/// Non-copyable upstream (Osd::NonCopyable); no Clone derive here.
#[derive(Debug, Default)]
pub struct GpuPatchTable {
    pub patch_arrays: Vec<PatchArrayInfo>,
    pub patch_index_buffer: Option<StorageBufHandle>,
    pub patch_param_buffer: Option<StorageBufHandle>,
    pub varying_patch_arrays: Vec<PatchArrayInfo>,
    pub varying_index_buffer: Option<StorageBufHandle>,
    pub fvar_patch_arrays: Vec<Vec<PatchArrayInfo>>,
    pub fvar_index_buffers: Vec<Option<StorageBufHandle>>,
    pub fvar_param_buffers: Vec<Option<StorageBufHandle>>,
}

impl GpuPatchTable {
    pub fn get_patch_arrays(&self) -> &[PatchArrayInfo] { &self.patch_arrays }
    pub fn get_patch_index_buffer(&self) -> Option<StorageBufHandle> {
        self.patch_index_buffer
    }
    pub fn get_patch_param_buffer(&self) -> Option<StorageBufHandle> {
        self.patch_param_buffer
    }
    pub fn get_varying_patch_arrays(&self) -> &[PatchArrayInfo] {
        &self.varying_patch_arrays
    }
    pub fn get_varying_patch_index_buffer(&self) -> Option<StorageBufHandle> {
        self.varying_index_buffer
    }
    pub fn get_num_fvar_channels(&self) -> i32 { self.fvar_patch_arrays.len() as i32 }
    pub fn get_fvar_patch_arrays(&self, channel: usize) -> &[PatchArrayInfo] {
        &self.fvar_patch_arrays[channel]
    }
    pub fn get_fvar_patch_index_buffer(&self, channel: usize)
        -> Option<StorageBufHandle> { self.fvar_index_buffers[channel] }
    pub fn get_fvar_patch_param_buffer(&self, channel: usize)
        -> Option<StorageBufHandle> { self.fvar_param_buffers[channel] }
    /// Default channel-0 forms of the fvar accessors.
    pub fn get_fvar_patch_arrays_default(&self) -> &[PatchArrayInfo] {
        self.get_fvar_patch_arrays(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accessors() {
        let mut t = GpuPatchTable::default();
        t.fvar_patch_arrays = vec![vec![PatchArrayInfo::default()]];
        t.fvar_index_buffers = vec![Some(StorageBufHandle(3))];
        t.fvar_param_buffers = vec![None];
        assert_eq!(t.get_num_fvar_channels(), 1);
        assert_eq!(t.get_fvar_patch_index_buffer(0), Some(StorageBufHandle(3)));
    }
}
