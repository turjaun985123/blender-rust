//! Conversion of upstream Blender file `intern/ghost/GHOST_IContext.hh`.
//!
//! Drawing-context interface (OpenGL/Vulkan/Metal/D3D backends, plus
//! off-screen contexts from `GHOST_ISystem::createOffscreenContext`).
//! Ghost convention: stand-in handles, GPU calls recorded as actions.

pub const ORIGINAL_PATH: &str = "intern/ghost/GHOST_IContext.hh";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written";

/// `GHOST_TSuccess` (verified: failure = 0, success = 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Success {
    Failure = 0,
    Success = 1,
}
impl Success {
    pub fn is_success(self) -> bool { self == Success::Success }
    pub fn from_bool(ok: bool) -> Self {
        if ok { Success::Success } else { Success::Failure }
    }
}

pub type ContextId = u64;
/// Stand-in Vulkan handles (`GHOST_VulkanHandles`): opaque ids, same for a
/// given context; non-Vulkan contexts leave them untouched / fail.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VulkanHandles {
    pub instance: u64,
    pub physical_device: u64,
    pub device: u64,
    pub queue: u64,
}
/// Stand-in `GHOST_VulkanSwapChainData`: surface format + framebuffer size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VulkanSwapChainData {
    pub format: i32,
    pub width: u32,
    pub height: u32,
}
/// Stand-in `GHOST_VulkanOpenXRData`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VulkanOpenXrData {
    pub image_index: u32,
}
/// Swap-buffer callbacks (`WITH_VULKAN_BACKEND` upstream). Upstream uses
/// `std::function`; plain fn pointers are the stand-in here.
pub type SwapBufferDrawCallback = fn(data: Option<&VulkanSwapChainData>, acquired: bool);
pub type SwapBufferAcquiredCallback = fn();
pub type OpenXrFramebufferCallback = fn(data: &mut VulkanOpenXrData);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextAction {
    Activate,
    Release,
    SwapBufferAcquire,
    SwapBufferRelease,
}

/// `GHOST_IContext` interface. Vulkan methods exist unconditionally here
/// (upstream: only under `WITH_VULKAN_BACKEND`); non-Vulkan stand-ins
/// return `Failure` and leave outputs untouched, per upstream contract.
pub trait IContext {
    fn activate_drawing_context(&mut self) -> Success;
    fn release_drawing_context(&mut self) -> Success;
    /// OpenGL framebuffer id associated with the context.
    fn default_framebuffer(&self) -> u32;
    fn swap_buffer_acquire(&mut self) -> Success;
    fn swap_buffer_release(&mut self) -> Success;
    fn vulkan_handles(&self, out: &mut VulkanHandles) -> Success;
    fn vulkan_swap_chain_format(&self, out: &mut VulkanSwapChainData) -> Success;
    fn set_vulkan_swap_buffers_callbacks(
        &mut self,
        draw: Option<SwapBufferDrawCallback>,
        acquired: Option<SwapBufferAcquiredCallback>,
        openxr_acquire: Option<OpenXrFramebufferCallback>,
        openxr_release: Option<OpenXrFramebufferCallback>,
    ) -> Success;
}

/// Thread-active-context registry stand-in
/// (`GHOST_IContext::getActiveDrawingContext` upstream is thread-local).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveContext {
    pub current: Option<ContextId>,
}
impl ActiveContext {
    pub fn activate(&mut self, id: ContextId) -> Option<ContextId> {
        self.current.replace(id)
    }
    pub fn release(&mut self, id: ContextId) -> Success {
        if self.current == Some(id) {
            self.current = None;
            Success::Success
        } else {
            Success::Failure
        }
    }
}

/// Stand-in context recording its actions.
#[derive(Clone, Debug, Default)]
pub struct FakeContext {
    pub id: ContextId,
    pub framebuffer: u32,
    pub active: bool,
    pub acquired: bool,
    pub vulkan: Option<(VulkanHandles, VulkanSwapChainData)>,
    pub actions: Vec<ContextAction>,
    pub draw_callback: Option<SwapBufferDrawCallback>,
    pub acquired_callback: Option<SwapBufferAcquiredCallback>,
    pub openxr_acquire_callback: Option<OpenXrFramebufferCallback>,
    pub openxr_release_callback: Option<OpenXrFramebufferCallback>,
}
impl FakeContext {
    pub fn new(id: ContextId) -> Self {
        Self { id, ..Self::default() }
    }
}
impl IContext for FakeContext {
    fn activate_drawing_context(&mut self) -> Success {
        self.active = true;
        self.actions.push(ContextAction::Activate);
        Success::Success
    }
    fn release_drawing_context(&mut self) -> Success {
        self.active = false;
        self.actions.push(ContextAction::Release);
        Success::Success
    }
    fn default_framebuffer(&self) -> u32 { self.framebuffer }
    fn swap_buffer_acquire(&mut self) -> Success {
        self.acquired = true;
        self.actions.push(ContextAction::SwapBufferAcquire);
        if let Some(cb) = self.acquired_callback { cb(); }
        Success::Success
    }
    fn swap_buffer_release(&mut self) -> Success {
        if !self.acquired {
            return Success::Failure;
        }
        self.acquired = false;
        self.actions.push(ContextAction::SwapBufferRelease);
        if let Some(cb) = self.draw_callback {
            let data = self.vulkan.map(|(_, d)| d);
            cb(data.as_ref(), true);
        }
        Success::Success
    }
    fn vulkan_handles(&self, out: &mut VulkanHandles) -> Success {
        match self.vulkan {
            Some((handles, _)) => { *out = handles; Success::Success }
            None => Success::Failure, // out left unmodified, as upstream
        }
    }
    fn vulkan_swap_chain_format(&self, out: &mut VulkanSwapChainData) -> Success {
        match self.vulkan {
            Some((_, data)) => { *out = data; Success::Success }
            None => Success::Failure,
        }
    }
    fn set_vulkan_swap_buffers_callbacks(
        &mut self,
        draw: Option<SwapBufferDrawCallback>,
        acquired: Option<SwapBufferAcquiredCallback>,
        openxr_acquire: Option<OpenXrFramebufferCallback>,
        openxr_release: Option<OpenXrFramebufferCallback>,
    ) -> Success {
        self.draw_callback = draw;
        self.acquired_callback = acquired;
        self.openxr_acquire_callback = openxr_acquire;
        self.openxr_release_callback = openxr_release;
        Success::from_bool(self.vulkan.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_vulkan_contract() {
        let mut ctx = FakeContext::new(5);
        assert_eq!(ctx.activate_drawing_context(), Success::Success);
        assert_eq!(ctx.swap_buffer_release(), Success::Failure); // not acquired
        assert_eq!(ctx.swap_buffer_acquire(), Success::Success);
        assert_eq!(ctx.swap_buffer_release(), Success::Success);
        let mut handles = VulkanHandles { instance: 77, ..Default::default() };
        assert_eq!(ctx.vulkan_handles(&mut handles), Success::Failure);
        assert_eq!(handles.instance, 77); // untouched
        ctx.vulkan = Some((VulkanHandles { instance: 1, ..Default::default() },
                           VulkanSwapChainData { format: 44, width: 800, height: 600 }));
        assert_eq!(ctx.vulkan_handles(&mut handles), Success::Success);
        assert_eq!(handles.instance, 1);
        let mut active = ActiveContext::default();
        assert_eq!(active.activate(5), None);
        assert_eq!(active.release(9), Success::Failure);
        assert_eq!(active.release(5), Success::Success);
    }
}
