//! Rust port of `intern/cycles/device/hiprt/queue.h`: the HIP-RT
//! queue, a HIP queue that overrides concurrent-state sizing and
//! intersection-kernel enqueue.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hiprt/queue.h";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

pub const BASE_CLASS: &str = "HIPDeviceQueue";
pub const FORWARD_DECLS: [&str; 1] = ["HIPRTDevice"];
pub const OPERATIONS: [&str; 2] = ["num_concurrent_states", "enqueue"];

/// Per-thread traversal stack entries for HIP-RT intersection.
pub const HIPRT_THREAD_STACK_SIZE: usize = 64;
/// Threads per work group for intersection kernels.
pub const HIPRT_THREAD_GROUP_SIZE: i32 = 256;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HiprtDeviceQueue {
    pub device_id: i32,
    pub stream: u64,
    pub pending_kernels: u32,
}

impl HiprtDeviceQueue {
    pub fn new(device_id: i32, stream: u64) -> Self {
        Self { device_id, stream, ..Self::default() }
    }
    /// State size charged per concurrent path, including the global
    /// traversal stack each path carries.
    pub fn effective_state_size(state_size: usize) -> usize {
        state_size + HIPRT_THREAD_STACK_SIZE * 4
    }
    /// Blocks for an intersection launch at the fixed group size.
    pub fn intersection_blocks(work_size: i32) -> i32 {
        if work_size <= 0 {
            return 0;
        }
        (work_size + HIPRT_THREAD_GROUP_SIZE - 1) / HIPRT_THREAD_GROUP_SIZE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor() {
        let q = HiprtDeviceQueue::new(0, 3);
        assert_eq!(q.stream, 3);
        assert_eq!(HiprtDeviceQueue::effective_state_size(100), 100 + 256);
        assert_eq!(HiprtDeviceQueue::intersection_blocks(1000), 4);
        assert_eq!(HiprtDeviceQueue::intersection_blocks(0), 0);
        assert_eq!(OPERATIONS.len(), 2);
    }
}
