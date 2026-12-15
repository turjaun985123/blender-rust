//! Rust port of `intern/cycles/device/metal/graphics_interop.mm`:
//! adopting an externally-owned display buffer into the residency
//! set, clearing it on first map when requested. Unmap is a no-op:
//! unified memory needs no mapping dance.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/graphics_interop.mm";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InteropBuffer {
    pub empty: bool,
    pub zero_requested: bool,
    pub has_new_handle: bool,
    pub handle: u64,
    pub size: usize,
}

#[derive(Clone, Debug, Default)]
pub struct MetalDeviceGraphicsInterop {
    pub mtl_buffer: u64,
    pub size: usize,
    pub need_zero: bool,
    pub actions: Vec<String>,
}

impl MetalDeviceGraphicsInterop {
    pub fn new() -> Self {
        Self::default()
    }

    fn remove_from_residency_set(&mut self) {
        if self.mtl_buffer != 0 {
            self.actions.push(format!("remove_from_residency_set({})", self.mtl_buffer));
        }
    }

    /// Adopt a display buffer. Empty releases residency and clears
    /// state; an unchanged handle only accumulates the clear request;
    /// a new handle replaces residency membership. The buffer is
    /// externally owned, so it bypasses the device allocator and its
    /// statistics.
    pub fn set_buffer(&mut self, buffer: &InteropBuffer) {
        if buffer.empty {
            self.remove_from_residency_set();
            self.mtl_buffer = 0;
            self.size = 0;
            return;
        }
        self.need_zero |= buffer.zero_requested;
        if !buffer.has_new_handle {
            return;
        }
        self.remove_from_residency_set();
        self.mtl_buffer = buffer.handle;
        self.size = buffer.size;
        if self.mtl_buffer != 0 {
            self.actions.push(format!("add_to_residency_set({})", self.mtl_buffer));
        }
    }

    /// Map returns the memory record; a pending clear zeroes the
    /// buffer contents once, on the CPU side of unified memory.
    pub fn map(&mut self) -> &'static str {
        if self.mtl_buffer != 0 && self.need_zero {
            self.actions.push(format!("memset(contents, 0, {})", self.size));
            self.need_zero = false;
        }
        "device_ptr(&mem_)"
    }

    pub fn unmap(&mut self) {}

    /// Destructor removes the buffer from the residency set.
    pub fn destroy(&mut self) {
        self.remove_from_residency_set();
        self.mtl_buffer = 0;
        self.size = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn buffer(zero: bool, new_handle: bool, handle: u64) -> InteropBuffer {
        InteropBuffer { empty: false, zero_requested: zero, has_new_handle: new_handle, handle, size: 2048 }
    }
    #[test]
    fn residency_and_clear() {
        let mut interop = MetalDeviceGraphicsInterop::new();
        interop.set_buffer(&buffer(true, true, 7));
        assert_eq!(interop.mtl_buffer, 7);
        assert!(interop.actions.iter().any(|a| a == "add_to_residency_set(7)"));
        interop.map();
        assert!(interop.actions.iter().any(|a| a == "memset(contents, 0, 2048)"));
        interop.map();
        assert_eq!(interop.actions.iter().filter(|a| a.contains("memset")).count(), 1);
        interop.unmap();
        // New handle swaps residency membership.
        interop.set_buffer(&buffer(false, true, 8));
        assert!(interop.actions.iter().any(|a| a == "remove_from_residency_set(7)"));
        assert!(interop.actions.iter().any(|a| a == "add_to_residency_set(8)"));
        interop.destroy();
        assert_eq!(interop.mtl_buffer, 0);
    }
    #[test]
    fn empty_and_unchanged() {
        let mut interop = MetalDeviceGraphicsInterop::new();
        interop.set_buffer(&buffer(false, true, 7));
        interop.set_buffer(&buffer(true, false, 9));
        assert_eq!(interop.mtl_buffer, 7);
        assert!(interop.need_zero);
        let mut empty = buffer(false, false, 0);
        empty.empty = true;
        interop.set_buffer(&empty);
        assert_eq!(interop.mtl_buffer, 0);
        assert_eq!(interop.size, 0);
    }
}
