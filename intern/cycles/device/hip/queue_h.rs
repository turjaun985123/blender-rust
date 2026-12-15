//! Rust port of `intern/cycles/device/hip/queue.h`: the HIP device
//! queue class declaration over the generic device queue interface.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hip/queue.h";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";

pub const BASE_CLASS: &str = "DeviceQueue";
pub const FORWARD_DECLS: [&str; 2] = ["HIPDevice", "device_memory"];

/// Queue operations this class implements, in declaration order.
pub const OPERATIONS: [&str; 11] = [
    "init_execution",
    "load_image_info",
    "enqueue",
    "synchronize",
    "zero_to_device",
    "copy_to_device",
    "copy_from_device",
    "copy_from_device_synchronized",
    "stream",
    "graphics_interop_create",
    "concurrent_states_params",
];

/// Queue descriptor mirroring the header's members: owning device and
/// the non-blocking HIP stream handle (0 until created).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HipDeviceQueue {
    pub device_id: i32,
    pub hip_stream: u64,
    pub execution_initialised: bool,
    pub pending_kernels: u32,
    pub synchronisations: u64,
}

impl HipDeviceQueue {
    pub fn new(device_id: i32, hip_stream: u64) -> Self {
        Self { device_id, hip_stream, ..Self::default() }
    }
    pub fn stream(&self) -> u64 {
        self.hip_stream
    }
    pub fn init_execution(&mut self) {
        self.execution_initialised = true;
    }
    /// Enqueue is only meaningful on a live stream after init.
    pub fn note_enqueue(&mut self) -> bool {
        if self.hip_stream == 0 || !self.execution_initialised {
            return false;
        }
        self.pending_kernels += 1;
        true
    }
    pub fn synchronize(&mut self) -> bool {
        if self.hip_stream == 0 {
            return false;
        }
        self.pending_kernels = 0;
        self.synchronisations += 1;
        true
    }
    pub fn is_idle(&self) -> bool {
        self.pending_kernels == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queue_lifecycle() {
        let mut q = HipDeviceQueue::new(0, 42);
        assert_eq!(q.stream(), 42);
        assert!(!q.note_enqueue());
        q.init_execution();
        assert!(q.note_enqueue() && q.note_enqueue());
        assert!(!q.is_idle());
        assert!(q.synchronize());
        assert!(q.is_idle());
        assert_eq!(OPERATIONS.len(), 11);
        assert!(!HipDeviceQueue::default().synchronize());
    }
}
