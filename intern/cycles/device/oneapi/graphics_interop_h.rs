//! Rust port of `intern/cycles/device/oneapi/graphics_interop.h`: class
//! declaration for sharing a graphics (OpenGL/Vulkan) buffer with the
//! SYCL device through external-memory import.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/oneapi/graphics_interop.h";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written";

/// Base class and forward declarations from the header.
pub const BASE_CLASS: &str = "DeviceGraphicsInterop";
pub const FORWARD_DECLS: [&str; 2] = ["OneapiDevice", "OneapiDeviceQueue"];

/// Operations the interop object provides.
pub const OPERATIONS: [&str; 3] = ["set_buffer", "map", "free"];

/// State of the imported external memory object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InteropState {
    #[default]
    Empty,
    BufferSet,
    Mapped,
    Freed,
}

/// Descriptor mirroring the header's members: owning device/queue ids,
/// the external-memory handle presence, size, and map state. The SYCL
/// external memory object itself is represented by `has_external_mem`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OneapiDeviceGraphicsInterop {
    pub device_id: String,
    pub queue_id: String,
    pub state: InteropState,
    pub size_bytes: usize,
    pub has_external_mem: bool,
}

impl OneapiDeviceGraphicsInterop {
    pub fn new(device_id: impl Into<String>, queue_id: impl Into<String>) -> Self {
        Self {
            device_id: device_id.into(),
            queue_id: queue_id.into(),
            ..Self::default()
        }
    }
    pub fn set_buffer(&mut self, size_bytes: usize) -> bool {
        if size_bytes == 0 || self.state == InteropState::Mapped {
            return false;
        }
        self.size_bytes = size_bytes;
        self.has_external_mem = true;
        self.state = InteropState::BufferSet;
        true
    }
    pub fn map(&mut self) -> bool {
        if self.state != InteropState::BufferSet {
            return false;
        }
        self.state = InteropState::Mapped;
        true
    }
    pub fn free(&mut self) {
        self.state = InteropState::Freed;
        self.has_external_mem = false;
        self.size_bytes = 0;
    }
    pub fn is_mapped(&self) -> bool {
        self.state == InteropState::Mapped
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn state_machine() {
        let mut g = OneapiDeviceGraphicsInterop::new("ONEAPI_0", "q0");
        assert!(!g.map());
        assert!(g.set_buffer(4096));
        assert!(g.map() && g.is_mapped());
        assert!(!g.set_buffer(8192));
        g.free();
        assert_eq!(g.state, InteropState::Freed);
        assert!(!g.has_external_mem);
    }
}
