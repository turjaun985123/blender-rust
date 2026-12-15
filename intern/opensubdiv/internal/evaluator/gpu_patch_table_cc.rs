//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/gpu_patch_table.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/gpu_patch_table.cc";
pub const ORIGINAL_LINES: u32 = 113;
pub const STATUS: &str = "written-partial: GPU_storagebuf_create_ex/GPU_storagebuf_free and CpuPatchTable construction from Far::PatchTable are stand-ins; allocation sizes/names/order ported";

//! GPUPatchTable::Create/allocate/destructor. Buffer names verified:
//! osd_patch_index, osd_patch_param, osd_varying_index,
//! osd_face_varying_index, osd_face_varying_params.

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuUsage { Static, Dynamic }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageBufAlloc {
    pub byte_size: usize,
    pub usage: GpuUsage,
    pub name: &'static str,
    pub handle: StorageBufHandle,
}

#[derive(Debug, Default)]
pub struct GpuPatchTable {
    pub patch_arrays: Vec<PatchArrayInfo>,
    pub patch_index_buffer: Option<StorageBufAlloc>,
    pub patch_param_buffer: Option<StorageBufAlloc>,
    pub varying_patch_arrays: Vec<PatchArrayInfo>,
    pub varying_index_buffer: Option<StorageBufAlloc>,
    pub fvar_patch_arrays: Vec<Vec<PatchArrayInfo>>,
    pub fvar_index_buffers: Vec<Option<StorageBufAlloc>>,
    pub fvar_param_buffers: Vec<Option<StorageBufAlloc>>,
    next_handle: u64,
}

impl GpuPatchTable {
    /// Create(): allocate, delete and return None on failure. The
    /// stand-in allocation always succeeds, as upstream allocate()
    /// unconditionally returns true.
    pub fn create(far_patch_table: &CpuPatchTableStandIn) -> Option<Box<Self>> {
        let mut instance = Box::new(Self::default());
        if instance.allocate(far_patch_table) { Some(instance) } else { None }
    }

    fn alloc(&mut self, byte_size: usize, name: &'static str) -> StorageBufAlloc {
        self.next_handle += 1;
        StorageBufAlloc {
            byte_size, usage: GpuUsage::Static, name,
            handle: StorageBufHandle(self.next_handle),
        }
    }

    pub fn allocate(&mut self, patch_table: &CpuPatchTableStandIn) -> bool {
        let num_patch_arrays = patch_table.num_patch_arrays();
        self.patch_arrays = patch_table.patch_arrays[..num_patch_arrays].to_vec();
        self.patch_index_buffer = Some(self.alloc(
            patch_table.patch_index.len() * std::mem::size_of::<i32>(),
            "osd_patch_index"));
        self.patch_param_buffer = Some(self.alloc(
            patch_table.patch_params.len() * PatchParamInfo::BYTE_SIZE,
            "osd_patch_param"));
        self.varying_patch_arrays =
            patch_table.varying_patch_arrays[..num_patch_arrays.min(
                patch_table.varying_patch_arrays.len())].to_vec();
        self.varying_index_buffer = Some(self.alloc(
            patch_table.varying_patch_index.len() * std::mem::size_of::<u32>(),
            "osd_varying_index"));

        let num_channels = patch_table.num_fvar_channels();
        self.fvar_patch_arrays = vec![Vec::new(); num_channels];
        self.fvar_index_buffers = vec![None; num_channels];
        self.fvar_param_buffers = vec![None; num_channels];
        for index in 0..num_channels {
            // NOTE upstream quirk: every channel copies the *first*
            // channel's patch-array buffer (GetFVarPatchArrayBuffer()
            // without a channel argument). Preserved here.
            let arrays = if patch_table.fvar_patch_arrays.is_empty() {
                Vec::new()
            } else {
                patch_table.fvar_patch_arrays[0]
                    [..num_patch_arrays.min(patch_table.fvar_patch_arrays[0].len())]
                    .to_vec()
            };
            self.fvar_patch_arrays[index] = arrays;
            self.fvar_index_buffers[index] = Some(self.alloc(
                patch_table.fvar_patch_index[index].len()
                    * std::mem::size_of::<i32>(),
                "osd_face_varying_index"));
            self.fvar_param_buffers[index] = Some(self.alloc(
                patch_table.fvar_patch_params[index].len()
                    * PatchParamInfo::BYTE_SIZE,
                "osd_face_varying_params"));
        }
        true
    }

    /// Destructor: discard_buffer/discard_list order upstream.
    pub fn discard_all(&mut self) -> Vec<&'static str> {
        let mut freed = Vec::new();
        for buf in [&mut self.patch_index_buffer, &mut self.patch_param_buffer,
                    &mut self.varying_index_buffer] {
            if let Some(b) = buf.take() { freed.push(b.name); }
        }
        // discard_list pops from the back.
        while let Some(buf) = self.fvar_index_buffers.pop() {
            if let Some(b) = buf { freed.push(b.name); }
        }
        while let Some(buf) = self.fvar_param_buffers.pop() {
            if let Some(b) = buf { freed.push(b.name); }
        }
        freed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocate_sizes_names_and_discard_order() {
        let cpu = CpuPatchTableStandIn {
            patch_arrays: vec![PatchArrayInfo::default(); 2],
            patch_index: vec![0; 10],
            patch_params: vec![PatchParamInfo::default(); 4],
            varying_patch_arrays: vec![PatchArrayInfo::default(); 2],
            varying_patch_index: vec![0; 6],
            fvar_patch_arrays: vec![vec![PatchArrayInfo::default(); 2]],
            fvar_patch_index: vec![vec![0; 8]],
            fvar_patch_params: vec![vec![PatchParamInfo::default(); 4]],
        };
        let mut table = GpuPatchTable::create(&cpu).unwrap();
        assert_eq!(table.patch_index_buffer.as_ref().unwrap().byte_size, 40);
        assert_eq!(table.patch_param_buffer.as_ref().unwrap().name, "osd_patch_param");
        assert_eq!(table.fvar_index_buffers[0].as_ref().unwrap().byte_size, 32);
        let freed = table.discard_all();
        assert_eq!(freed[0], "osd_patch_index");
        assert_eq!(freed.len(), 5);
        assert!(table.patch_index_buffer.is_none());
    }
}
