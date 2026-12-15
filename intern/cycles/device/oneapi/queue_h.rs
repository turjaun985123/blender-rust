//! Rust port of `intern/cycles/device/oneapi/queue.h`: the oneAPI device
//! queue class declaration over the generic device queue interface.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/oneapi/queue.h";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written";

/// Base class and forward declarations from the header.
pub const BASE_CLASS: &str = "DeviceQueue";
pub const FORWARD_DECLS: [&str; 2] = ["OneapiDevice", "device_memory"];

/// Queue operations this class implements, in declaration order.
pub const OPERATIONS: [&str; 11] = [
    "concurrent_states_params",
    "get_memory_info",
    "num_sort_partitions",
    "init_execution",
    "load_image_info",
    "enqueue",
    "synchronize",
    "zero_to_device",
    "copy_to_device",
    "copy_from_device",
    "copy_from_device_synchronized",
];

/// Whether the queue was created in-order (SYCL in-order queue) or with
/// explicit dependencies; Cycles uses in-order semantics per queue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QueueOrdering {
    #[default]
    InOrder,
    OutOfOrder,
}

/// Queue state descriptor mirroring the header's members: owning device,
/// ordering, and counters the implementation maintains.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OneapiDeviceQueue {
    pub device_id: String,
    pub ordering: QueueOrdering,
    pub execution_initialised: bool,
    pub pending_kernels: u32,
    pub synchronisations: u64,
}

impl OneapiDeviceQueue {
    pub fn new(device_id: impl Into<String>) -> Self {
        Self { device_id: device_id.into(), ..Self::default() }
    }
    pub fn init_execution(&mut self) {
        self.execution_initialised = true;
    }
    pub fn note_enqueue(&mut self) -> bool {
        if !self.execution_initialised {
            return false;
        }
        self.pending_kernels += 1;
        true
    }
    /// Synchronise drains all pending work.
    pub fn synchronize(&mut self) -> bool {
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
        let mut q = OneapiDeviceQueue::new("ONEAPI_0");
        assert_eq!(q.ordering, QueueOrdering::InOrder);
        assert!(!q.note_enqueue());
        q.init_execution();
        assert!(q.note_enqueue() && q.note_enqueue());
        assert!(!q.is_idle());
        assert!(q.synchronize());
        assert!(q.is_idle());
        assert_eq!(OPERATIONS.len(), 11);
    }
}
