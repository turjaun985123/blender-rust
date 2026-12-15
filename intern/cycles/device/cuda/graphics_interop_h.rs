//! Rust port of `intern/cycles/device/cuda/graphics_interop.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cuda/graphics_interop.h";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";

/// Graphics API the destination buffer belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphicsInteropKind {
    OpenGl,
    Vulkan,
    Metal,
    None,
}

/// CUDA graphics-interop declaration state: queue/device ids, buffer
/// size, pending zero flag, and the registered resource handles.
#[derive(Clone, Debug, PartialEq)]
pub struct CudaDeviceGraphicsInterop {
    pub queue: u32,
    pub device: u32,
    pub buffer_size: usize,
    pub need_zero: bool,
    pub has_graphics_resource: bool,
    pub has_external_memory: bool,
    pub external_memory_ptr_set: bool,
    pub vulkan_windows_handle: i64,
}

impl CudaDeviceGraphicsInterop {
    pub fn new(queue: u32, device: u32) -> Self {
        Self {
            queue,
            device,
            buffer_size: 0,
            need_zero: false,
            has_graphics_resource: false,
            has_external_memory: false,
            external_memory_ptr_set: false,
            vulkan_windows_handle: 0,
        }
    }
    pub fn is_mapped_always(&self) -> bool {
        self.external_memory_ptr_set
    }
    pub fn free(&mut self) {
        self.buffer_size = 0;
        self.has_graphics_resource = false;
        self.has_external_memory = false;
        self.external_memory_ptr_set = false;
        self.vulkan_windows_handle = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn free_clears_handles() {
        let mut interop = CudaDeviceGraphicsInterop::new(0, 1);
        interop.has_graphics_resource = true;
        interop.buffer_size = 4096;
        interop.free();
        assert_eq!(interop.buffer_size, 0);
        assert!(!interop.has_graphics_resource);
    }
}
