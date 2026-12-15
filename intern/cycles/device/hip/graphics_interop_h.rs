//! Rust port of `intern/cycles/device/hip/graphics_interop.h`: the
//! HIP graphics-interop object declaration. Non-copyable and
//! non-movable in the original; the descriptor mirrors its members.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hip/graphics_interop.h";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";

pub const BASE_CLASS: &str = "DeviceGraphicsInterop";
pub const FORWARD_DECLS: [&str; 2] = ["HIPDevice", "HIPDeviceQueue"];
pub const OPERATIONS: [&str; 3] = ["set_buffer", "map", "unmap"];

/// Interop state: owning queue/device ids, registered buffer size,
/// pending clear request, and the two native handles (registered
/// graphics resource, external-memory pointer). Zero means absent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HipDeviceGraphicsInterop {
    pub queue_id: i32,
    pub device_id: i32,
    pub buffer_size: usize,
    pub need_zero: bool,
    pub hip_graphics_resource: u64,
    pub hip_external_memory_ptr: u64,
}

impl HipDeviceGraphicsInterop {
    pub fn new(queue_id: i32, device_id: i32) -> Self {
        Self { queue_id, device_id, ..Self::default() }
    }
    pub fn has_buffer(&self) -> bool {
        self.hip_graphics_resource != 0 || self.hip_external_memory_ptr != 0
    }
    /// Pointer `map` would return before any clear: the mapped
    /// resource pointer when registered, else the always-mapped
    /// external pointer.
    pub fn mapped_pointer(&self, resource_pointer: u64) -> u64 {
        if self.hip_graphics_resource != 0 {
            resource_pointer
        } else {
            self.hip_external_memory_ptr
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor() {
        let mut interop = HipDeviceGraphicsInterop::new(1, 0);
        assert!(!interop.has_buffer());
        assert_eq!(interop.mapped_pointer(99), 0);
        interop.hip_external_memory_ptr = 55;
        assert!(interop.has_buffer());
        assert_eq!(interop.mapped_pointer(99), 55);
        interop.hip_graphics_resource = 7;
        assert_eq!(interop.mapped_pointer(99), 99);
        assert_eq!(OPERATIONS, ["set_buffer", "map", "unmap"]);
    }
}
