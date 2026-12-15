//! Rust port of `intern/cycles/device/hip/graphics_interop.cpp`:
//! registering an OpenGL buffer with HIP, mapping it for kernel
//! access, honouring clear requests, and releasing both handles.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hip/graphics_interop.cpp";
pub const ORIGINAL_LINES: u32 = 120;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteropDeviceType {
    OpenGl,
    Vulkan,
    Metal,
    None,
}

/// The buffer handed over by the display driver, as the interop sees
/// it. `take_zero`/`has_new_handle` mirror the original's queries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InteropBuffer {
    pub empty: bool,
    pub zero_requested: bool,
    pub has_new_handle: bool,
    pub kind: InteropDeviceType,
    pub handle: u64,
    pub size: usize,
}

#[derive(Clone, Debug, Default)]
pub struct HipDeviceGraphicsInterop {
    pub buffer_size: usize,
    pub need_zero: bool,
    pub hip_graphics_resource: u64,
    pub hip_external_memory_ptr: u64,
    pub actions: Vec<String>,
    pub errors: Vec<String>,
}

impl HipDeviceGraphicsInterop {
    pub fn new() -> Self {
        Self::default()
    }

    fn free(&mut self) {
        if self.hip_graphics_resource != 0 {
            self.actions.push("hipGraphicsUnregisterResource".into());
            self.hip_graphics_resource = 0;
        }
        if self.hip_external_memory_ptr != 0 {
            self.actions.push("hipFree(external_memory)".into());
            self.hip_external_memory_ptr = 0;
        }
        self.buffer_size = 0;
        self.need_zero = false;
    }

    /// Adopt a new display buffer. Empty frees everything; an
    /// unchanged handle only accumulates the clear request; a new
    /// OpenGL handle is registered, other APIs are unsupported.
    /// `register` stands in for `hipGraphicsGLRegisterBuffer` and
    /// returns (result code, resource handle).
    pub fn set_buffer(
        &mut self,
        buffer: &InteropBuffer,
        register: impl Fn(u64) -> (i32, u64),
    ) {
        if buffer.empty {
            self.free();
            return;
        }
        self.need_zero |= buffer.zero_requested;
        if !buffer.has_new_handle {
            return;
        }
        self.free();
        // free() cleared the accumulated clear request along with the
        // old buffer; re-apply this buffer's request.
        self.need_zero = buffer.zero_requested;
        if buffer.kind == InteropDeviceType::OpenGl {
            let (result, resource) = register(buffer.handle);
            if result != 0 {
                self.errors.push(format!("Error registering OpenGL buffer: {result}"));
                return;
            }
            self.hip_graphics_resource = resource;
            self.buffer_size = buffer.size;
        }
        // Vulkan/Metal/none: no registration path yet.
    }

    /// Map for kernel access. Registered resources map/unmap on the
    /// stream; external memory is always mapped. A pending clear is
    /// issued once, asynchronously, on first map.
    pub fn map(&mut self, resource_pointer: u64) -> u64 {
        let pointer = if self.hip_graphics_resource != 0 {
            self.actions.push("hipGraphicsMapResources".into());
            self.actions.push("hipGraphicsResourceGetMappedPointer".into());
            resource_pointer
        } else {
            self.hip_external_memory_ptr
        };
        if pointer != 0 && self.need_zero {
            self.actions.push(format!("hipMemsetD8Async({} bytes)", self.buffer_size));
            self.need_zero = false;
        }
        pointer
    }

    pub fn unmap(&mut self) {
        if self.hip_graphics_resource != 0 {
            self.actions.push("hipGraphicsUnmapResources".into());
        }
    }

    /// Destructor path: release both handles under the context scope.
    pub fn destroy(&mut self) {
        self.free();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn gl_buffer(zero: bool, new_handle: bool) -> InteropBuffer {
        InteropBuffer {
            empty: false,
            zero_requested: zero,
            has_new_handle: new_handle,
            kind: InteropDeviceType::OpenGl,
            handle: 9,
            size: 4096,
        }
    }
    #[test]
    fn register_map_clear_unmap() {
        let mut interop = HipDeviceGraphicsInterop::new();
        interop.set_buffer(&gl_buffer(true, true), |_| (0, 77));
        assert_eq!(interop.hip_graphics_resource, 77);
        assert_eq!(interop.map(1234), 1234);
        assert!(interop.actions.iter().any(|a| a.contains("hipMemsetD8Async(4096")));
        // Clear happens once.
        interop.map(1234);
        assert_eq!(interop.actions.iter().filter(|a| a.contains("Memset")).count(), 1);
        interop.unmap();
        interop.destroy();
        assert_eq!(interop.hip_graphics_resource, 0);
        assert_eq!(interop.buffer_size, 0);
    }
    #[test]
    fn empty_unchanged_and_unsupported() {
        let mut interop = HipDeviceGraphicsInterop::new();
        interop.set_buffer(&gl_buffer(false, true), |_| (0, 5));
        interop.set_buffer(&gl_buffer(true, false), |_| (0, 6));
        assert_eq!(interop.hip_graphics_resource, 5);
        assert!(interop.need_zero);
        let mut empty = gl_buffer(false, false);
        empty.empty = true;
        interop.set_buffer(&empty, |_| (0, 6));
        assert_eq!(interop.hip_graphics_resource, 0);
        let mut vk = gl_buffer(false, true);
        vk.kind = InteropDeviceType::Vulkan;
        interop.set_buffer(&vk, |_| (0, 6));
        assert_eq!(interop.hip_graphics_resource, 0);
        interop.set_buffer(&gl_buffer(false, true), |_| (2, 0));
        assert_eq!(interop.errors.len(), 1);
    }
}
