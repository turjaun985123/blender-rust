//! Rust port of `intern/cycles/device/graphics_interop.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/graphics_interop.h";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

/// Destination graphics resource description handed to the device.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphicsInteropBuffer {
    pub width: u32,
    pub height: u32,
    pub need_zero: bool,
    pub handle: u64,
}

/// Device-side graphics interoperability contract: bind a destination
/// buffer, map it for device writes, unmap when done.
pub trait DeviceGraphicsInterop {
    fn set_buffer(&mut self, interop_buffer: &GraphicsInteropBuffer);
    /// Returns the device pointer (0 when unmapped/unavailable).
    fn map(&mut self) -> u64;
    fn unmap(&mut self);
}

/// Simple in-memory implementation used as the stand-in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NullGraphicsInterop {
    pub buffer: Option<GraphicsInteropBuffer>,
    pub mapped: bool,
}

impl DeviceGraphicsInterop for NullGraphicsInterop {
    fn set_buffer(&mut self, interop_buffer: &GraphicsInteropBuffer) {
        self.buffer = Some(interop_buffer.clone());
    }
    fn map(&mut self) -> u64 {
        match &self.buffer {
            Some(buffer) => {
                self.mapped = true;
                buffer.handle
            }
            None => 0,
        }
    }
    fn unmap(&mut self) {
        self.mapped = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_unmap_cycle() {
        let mut interop = NullGraphicsInterop::default();
        assert_eq!(interop.map(), 0);
        interop.set_buffer(&GraphicsInteropBuffer { width: 4, height: 4, need_zero: true, handle: 77 });
        assert_eq!(interop.map(), 77);
        interop.unmap();
        assert!(!interop.mapped);
    }
}
