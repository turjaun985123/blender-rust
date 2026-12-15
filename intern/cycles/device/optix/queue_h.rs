//! Rust port of `intern/cycles/device/optix/queue.h`: the OptiX device
//! queue class declaration, a CUDA queue specialised for OptiX launches.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/optix/queue.h";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

/// Base class in the original hierarchy.
pub const BASE_CLASS: &str = "CUDADeviceQueue";
/// Forward-declared owner type.
pub const OWNER_CLASS: &str = "OptiXDevice";

/// Methods the queue overrides relative to the generic device queue.
pub const OVERRIDES: [&str; 2] = ["init_execution", "enqueue"];

/// Queue state descriptor: which device owns it and whether execution
/// has been initialised (launch parameters bound) yet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OptixDeviceQueue {
    pub device_id: String,
    pub execution_initialised: bool,
    pub kernels_enqueued: u64,
}

impl OptixDeviceQueue {
    pub fn new(device_id: impl Into<String>) -> Self {
        Self { device_id: device_id.into(), execution_initialised: false, kernels_enqueued: 0 }
    }
    pub fn init_execution(&mut self) {
        self.execution_initialised = true;
    }
    /// Enqueue is only valid after init; returns acceptance.
    pub fn note_enqueue(&mut self) -> bool {
        if !self.execution_initialised {
            return false;
        }
        self.kernels_enqueued += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enqueue_requires_init() {
        let mut q = OptixDeviceQueue::new("OPTIX_0");
        assert!(!q.note_enqueue());
        q.init_execution();
        assert!(q.note_enqueue());
        assert_eq!(q.kernels_enqueued, 1);
        assert_eq!(BASE_CLASS, "CUDADeviceQueue");
    }
}
