//! Rust port of `intern/cycles/device/oneapi/graphics_interop.cpp`:
//! importing a graphics buffer as SYCL external memory so the path
//! tracer can write the display buffer without a host round-trip.
//! The external allocation is a CPU byte buffer stand-in.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/oneapi/graphics_interop.cpp";
pub const ORIGINAL_LINES: u32 = 168;
pub const STATUS: &str = "written";

/// How the graphics buffer was shared (file descriptor / Win32 handle /
/// opaque pointer in the original platform branches).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShareKind {
    FileDescriptor,
    Win32Handle,
    OpaquePointer,
}

/// Graphics buffer handed over for import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphicsBuffer {
    pub handle: u64,
    pub size_bytes: usize,
    pub share_kind: ShareKind,
}

/// Interop object owning the imported allocation.
#[derive(Clone, Debug, Default)]
pub struct OneapiDeviceGraphicsInterop {
    pub device_id: String,
    pub queue_id: String,
    buffer: Option<GraphicsBuffer>,
    storage: Vec<u8>,
    mapped: bool,
    pub error: String,
}

impl OneapiDeviceGraphicsInterop {
    pub fn new(device_id: impl Into<String>, queue_id: impl Into<String>) -> Self {
        Self { device_id: device_id.into(), queue_id: queue_id.into(), ..Self::default() }
    }
    /// Import `buffer` as external memory. Replacing a buffer frees the
    /// previous import first; a zero-size or null-handle buffer fails
    /// and records why.
    pub fn set_buffer(&mut self, buffer: GraphicsBuffer) -> bool {
        if self.mapped {
            self.error = "cannot replace graphics buffer while mapped".into();
            return false;
        }
        if buffer.handle == 0 || buffer.size_bytes == 0 {
            self.error = "invalid graphics buffer for oneAPI interop".into();
            return false;
        }
        self.free();
        self.storage = vec![0u8; buffer.size_bytes];
        self.buffer = Some(buffer);
        self.error.clear();
        true
    }
    pub fn has_buffer(&self) -> bool {
        self.buffer.is_some()
    }
    pub fn size_bytes(&self) -> usize {
        self.buffer.as_ref().map(|b| b.size_bytes).unwrap_or(0)
    }
    /// Map for device access; returns the writable view. Mapping twice
    /// or without a buffer yields `None`.
    pub fn map(&mut self) -> Option<&mut [u8]> {
        if self.buffer.is_none() || self.mapped {
            return None;
        }
        self.mapped = true;
        Some(&mut self.storage)
    }
    pub fn unmap(&mut self) {
        self.mapped = false;
    }
    pub fn is_mapped(&self) -> bool {
        self.mapped
    }
    /// Release the imported allocation. Safe to call repeatedly and
    /// while mapped (unmaps first), like the original destructor path.
    pub fn free(&mut self) {
        self.mapped = false;
        self.buffer = None;
        self.storage = Vec::new();
    }
    /// Copy rendered pixels into the shared buffer, truncating/padding
    /// to its size; returns bytes written.
    pub fn write_pixels(&mut self, pixels: &[u8]) -> usize {
        let Some(view) = self.map() else { return 0 };
        let n = pixels.len().min(view.len());
        view[..n].copy_from_slice(&pixels[..n]);
        self.unmap();
        n
    }
    pub fn read_back(&self) -> &[u8] {
        &self.storage
    }
}

impl Drop for OneapiDeviceGraphicsInterop {
    fn drop(&mut self) {
        self.free();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn buf(size: usize) -> GraphicsBuffer {
        GraphicsBuffer { handle: 9, size_bytes: size, share_kind: ShareKind::FileDescriptor }
    }
    #[test]
    fn import_map_free_cycle() {
        let mut g = OneapiDeviceGraphicsInterop::new("ONEAPI_0", "q0");
        assert!(g.map().is_none());
        assert!(g.set_buffer(buf(16)));
        assert_eq!(g.size_bytes(), 16);
        {
            let view = g.map().unwrap();
            view[0] = 255;
        }
        assert!(g.is_mapped());
        assert!(!g.set_buffer(buf(8)));
        g.unmap();
        assert_eq!(g.read_back()[0], 255);
        g.free();
        assert!(!g.has_buffer());
        g.free();
    }
    #[test]
    fn invalid_buffer_rejected() {
        let mut g = OneapiDeviceGraphicsInterop::new("ONEAPI_0", "q0");
        let bad = GraphicsBuffer { handle: 0, size_bytes: 16, share_kind: ShareKind::OpaquePointer };
        assert!(!g.set_buffer(bad));
        assert!(!g.error.is_empty());
        assert!(g.set_buffer(buf(4)));
        assert_eq!(g.write_pixels(&[1, 2, 3, 4, 5]), 4);
        assert_eq!(g.read_back(), [1, 2, 3, 4]);
    }
}
