//! Rust port of `intern/cycles/device/cuda/device_impl.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cuda/device_impl.h";
pub const ORIGINAL_LINES: u32 = 115;
pub const STATUS: &str = "written";

/// Recorded CUDA device operation (declaration surface).
#[derive(Clone, Debug, PartialEq)]
pub enum CudaDeviceOp {
    SetError { message: String },
    CheckPeerAccess { peer: u32 },
    CompileKernel { name: String, optix: bool },
    LoadKernels { kernel_features: u64 },
    ReserveLocalMemory { kernel_features: u64 },
    MemAlloc,
    MemCopyTo,
    MemMoveToHost,
    MemCopyFrom,
    MemZero,
    MemFree,
    MemAllocSubPtr { offset: usize },
    GlobalAlloc,
    GlobalCopyTo,
    GlobalFree,
    ImageAlloc,
    ImageCopyTo,
    ImageFree,
    ConstCopyTo { name: String, size: usize },
    CreateQueue,
}

/// CUDA device declaration state.
#[derive(Clone, Debug, PartialEq)]
pub struct CudaDevice {
    pub device_ordinal: i32,
    pub architecture: i32,
    pub integrated_gpu: bool,
    pub pitch_alignment: i32,
    pub max_shared_mem_bytes: i32,
    pub first_error: bool,
    pub scene_max_shaders: i32,
    pub context_set: bool,
    pub module_loaded: bool,
    pub error_msg: String,
    pub ops: Vec<CudaDeviceOp>,
}

impl CudaDevice {
    pub fn new(device_ordinal: i32, architecture: i32) -> Self {
        Self {
            device_ordinal,
            architecture,
            integrated_gpu: false,
            pitch_alignment: 0,
            max_shared_mem_bytes: 0,
            first_error: true,
            scene_max_shaders: 0,
            context_set: false,
            module_loaded: false,
            error_msg: String::new(),
            ops: Vec::new(),
        }
    }
    /// CUDA devices always build the packed BVH2 layout.
    pub fn get_bvh_layout_mask(&self) -> i32 {
        1 << 1
    }
    pub fn record(&mut self, op: CudaDeviceOp) {
        self.ops.push(op);
    }
    pub fn have_error(&self) -> bool {
        !self.error_msg.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_state() {
        let mut device = CudaDevice::new(0, 86);
        assert_eq!(device.get_bvh_layout_mask(), 2);
        device.record(CudaDeviceOp::LoadKernels { kernel_features: 1 });
        assert_eq!(device.ops.len(), 1);
        assert!(!device.have_error());
    }
}
