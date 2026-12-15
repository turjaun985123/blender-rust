//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/eval_output_gpu.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/eval_output_gpu.cc";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written-partial: GPU_storagebuf_create_ex allocation is a stand-in handle; size/name/usage logic ported";

//! GpuEvalOutput constructor forwarding and patch-array SSBO creation.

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

/// GPU_USAGE_STATIC stand-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuUsage { Static, Dynamic }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageBufAlloc {
    pub byte_size: usize,
    pub usage: GpuUsage,
    pub name: &'static str,
    pub handle: StorageBufHandle,
}

static NEXT_HANDLE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// create_patch_array_buffer: sizeof(PatchArray) * count bytes, static
/// usage, name "osd_patch_array" (verified).
pub fn create_patch_array_buffer(patch_arrays: &[PatchArrayInfo]) -> StorageBufAlloc {
    let byte_size = PatchArrayInfo::BYTE_SIZE * patch_arrays.len();
    let handle = StorageBufHandle(
        NEXT_HANDLE.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    StorageBufAlloc { byte_size, usage: GpuUsage::Static, name: "osd_patch_array", handle }
}

#[derive(Clone, Debug, Default)]
pub struct GpuEvalOutputCc {
    pub patch_table: GpuPatchTableStandIn,
}
impl GpuEvalOutputCc {
    pub fn create_patch_arrays_buf(&self) -> StorageBufAlloc {
        create_patch_array_buffer(self.patch_table.get_patch_arrays())
    }
    pub fn create_face_varying_patch_array_buf(&self, channel: i32) -> StorageBufAlloc {
        create_patch_array_buffer(
            self.patch_table.get_fvar_patch_arrays(channel as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alloc_size_and_name() {
        let alloc = create_patch_array_buffer(&[PatchArrayInfo::default(); 3]);
        assert_eq!(alloc.byte_size, 72);
        assert_eq!(alloc.name, "osd_patch_array");
        assert_eq!(alloc.usage, GpuUsage::Static);
    }
}
