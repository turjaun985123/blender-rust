//! Rust port of `intern/cycles/device/cuda/graphics_interop.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cuda/graphics_interop.cpp";
pub const ORIGINAL_LINES: u32 = 186;
pub const STATUS: &str = "written-partial: native OpenGL/Vulkan external-memory registration and mapping calls omitted; buffer replacement, handle-ownership, need-zero, map/unmap and free decisions modelled over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteropKind {
    OpenGl,
    Vulkan,
    Metal,
    None,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InteropBufferStandIn {
    pub kind: InteropKind,
    pub empty: bool,
    pub has_new_handle: bool,
    pub take_zero: bool,
    pub size: usize,
    pub handle: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum InteropAction {
    Free,
    RegisterOpenGlBuffer { handle: i64 },
    ImportExternalMemoryFd { handle: i64, size: usize },
    ImportExternalMemoryWin32 { handle: i64, size: usize },
    GetMappedBuffer { size: usize },
    CloseHandle { handle: i64 },
    LogError { message: &'static str },
    MapGraphicsResource,
    GetMappedPointer,
    MemsetAsync { size: usize },
    UnmapGraphicsResource,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CudaDeviceGraphicsInterop {
    pub buffer_size: usize,
    pub need_zero: bool,
    pub has_graphics_resource: bool,
    pub external_memory_ptr_set: bool,
    pub vulkan_windows_handle: i64,
    pub windows: bool,
    pub actions: Vec<InteropAction>,
}

impl CudaDeviceGraphicsInterop {
    pub fn new(windows: bool) -> Self {
        Self {
            buffer_size: 0,
            need_zero: false,
            has_graphics_resource: false,
            external_memory_ptr_set: false,
            vulkan_windows_handle: 0,
            windows,
            actions: Vec::new(),
        }
    }

    pub fn free(&mut self) {
        self.actions.push(InteropAction::Free);
        self.buffer_size = 0;
        self.has_graphics_resource = false;
        self.external_memory_ptr_set = false;
        if self.vulkan_windows_handle != 0 {
            self.actions.push(InteropAction::CloseHandle { handle: self.vulkan_windows_handle });
            self.vulkan_windows_handle = 0;
        }
    }

    /// Bind a new destination buffer: empty clears, unchanged handle
    /// keeps the registration (but still accumulates need-zero), a
    /// new handle frees and re-registers by graphics API.
    pub fn set_buffer(&mut self, buffer: &InteropBufferStandIn, register_ok: bool, map_ok: bool) {
        if buffer.empty {
            self.free();
            return;
        }
        self.need_zero |= buffer.take_zero;
        if !buffer.has_new_handle {
            return;
        }
        self.free();
        match buffer.kind {
            InteropKind::OpenGl => {
                self.actions.push(InteropAction::RegisterOpenGlBuffer { handle: buffer.handle });
                if register_ok {
                    self.has_graphics_resource = true;
                    self.buffer_size = buffer.size;
                } else {
                    self.actions.push(InteropAction::LogError {
                        message: "Error registering OpenGL buffer",
                    });
                }
            }
            InteropKind::Vulkan => {
                if self.windows {
                    // Import does not take ownership on Windows.
                    self.vulkan_windows_handle = buffer.handle;
                    self.actions.push(InteropAction::ImportExternalMemoryWin32 {
                        handle: buffer.handle,
                        size: buffer.size,
                    });
                } else {
                    // Import takes ownership of the fd.
                    self.actions.push(InteropAction::ImportExternalMemoryFd {
                        handle: buffer.handle,
                        size: buffer.size,
                    });
                }
                if !register_ok {
                    self.actions.push(InteropAction::CloseHandle { handle: buffer.handle });
                    self.vulkan_windows_handle = 0;
                    self.actions.push(InteropAction::LogError {
                        message: "Error importing Vulkan memory",
                    });
                    return;
                }
                self.buffer_size = buffer.size;
                self.actions.push(InteropAction::GetMappedBuffer { size: buffer.size });
                if map_ok {
                    self.external_memory_ptr_set = true;
                } else {
                    self.actions.push(InteropAction::LogError {
                        message: "Error mapping Vulkan memory",
                    });
                }
            }
            InteropKind::Metal | InteropKind::None => {}
        }
    }

    /// OpenGL buffers map on demand; Vulkan buffers are always mapped.
    /// A pending zero request memsets once, on first map.
    pub fn map(&mut self) -> bool {
        let mapped = if self.has_graphics_resource {
            self.actions.push(InteropAction::MapGraphicsResource);
            self.actions.push(InteropAction::GetMappedPointer);
            true
        } else {
            self.external_memory_ptr_set
        };
        if mapped && self.need_zero {
            self.actions.push(InteropAction::MemsetAsync { size: self.buffer_size });
            self.need_zero = false;
        }
        mapped
    }

    pub fn unmap(&mut self) {
        if self.has_graphics_resource {
            self.actions.push(InteropAction::UnmapGraphicsResource);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn buffer(kind: InteropKind) -> InteropBufferStandIn {
        InteropBufferStandIn {
            kind, empty: false, has_new_handle: true, take_zero: true, size: 1024, handle: 7,
        }
    }
    #[test]
    fn opengl_register_map_zero_once() {
        let mut interop = CudaDeviceGraphicsInterop::new(false);
        interop.set_buffer(&buffer(InteropKind::OpenGl), true, true);
        assert!(interop.map());
        assert!(!interop.need_zero);
        let memsets = interop
            .actions
            .iter()
            .filter(|a| matches!(a, InteropAction::MemsetAsync { .. }))
            .count();
        assert!(interop.map());
        assert_eq!(
            interop.actions.iter().filter(|a| matches!(a, InteropAction::MemsetAsync { .. })).count(),
            memsets
        );
        interop.unmap();
    }
    #[test]
    fn vulkan_windows_handle_ownership() {
        let mut interop = CudaDeviceGraphicsInterop::new(true);
        interop.set_buffer(&buffer(InteropKind::Vulkan), true, true);
        assert_eq!(interop.vulkan_windows_handle, 7);
        assert!(interop.map());
        interop.free();
        assert_eq!(interop.vulkan_windows_handle, 0);
        let mut empty = buffer(InteropKind::Vulkan);
        empty.empty = true;
        interop.set_buffer(&empty, true, true);
        assert_eq!(interop.buffer_size, 0);
    }
}
