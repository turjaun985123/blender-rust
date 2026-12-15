//! Rust port of `intern/cycles/device/metal/graphics_interop.h`:
//! the Metal graphics-interop object declaration. Non-copyable and
//! non-movable in the original; the descriptor mirrors its members.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/graphics_interop.h";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

pub const BASE_CLASS: &str = "DeviceGraphicsInterop";
pub const FORWARD_DECLS: [&str; 2] = ["MetalDevice", "MetalDeviceQueue"];
pub const OPERATIONS: [&str; 3] = ["set_buffer", "map", "unmap"];

/// The native memory record held for the interop buffer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MetalMem {
    pub pointer_index: i32,
    pub mtl_buffer: u64,
    pub mtl_texture: u64,
    pub offset: u64,
    pub size: u64,
}

impl MetalMem {
    pub fn new() -> Self {
        Self { pointer_index: -1, ..Self::default() }
    }
}

/// Interop state: owning queue/device ids, the native buffer record,
/// its size, and a pending clear request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetalDeviceGraphicsInterop {
    pub queue_id: i32,
    pub device_id: i32,
    pub mem: MetalMem,
    pub size: usize,
    pub need_zero: bool,
}

impl MetalDeviceGraphicsInterop {
    pub fn new(queue_id: i32, device_id: i32) -> Self {
        Self { queue_id, device_id, mem: MetalMem::new(), size: 0, need_zero: false }
    }
    pub fn has_buffer(&self) -> bool {
        self.mem.mtl_buffer != 0
    }
    /// `map` returns a pointer to the memory record itself, so it is
    /// valid even before a buffer is set.
    pub fn map_returns_record(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor() {
        let mut interop = MetalDeviceGraphicsInterop::new(1, 0);
        assert!(!interop.has_buffer());
        assert_eq!(interop.mem.pointer_index, -1);
        interop.mem.mtl_buffer = 42;
        interop.size = 1024;
        assert!(interop.has_buffer());
        assert!(interop.map_returns_record());
        assert_eq!(OPERATIONS, ["set_buffer", "map", "unmap"]);
    }
}
