//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_IXrGraphicsBinding.hh`.
//!
//! Abstract OpenXR graphics-binding interface. The upstream union of
//! platform binding structs (EGL/GLX/WGL/D3D11/Wayland/Vulkan/Metal) and
//! the OpenXR handles are stand-ins; the virtual surface becomes a trait
//! and calls are recorded as actions by the provided test double.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_IXrGraphicsBinding.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 97;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenXR binding union/handles and concrete binding factory are stand-ins; trait surface converted";

/// Which member of the `oxr_binding` union a build carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XrBindingKind {
    Egl,
    Glx,
    Wgl,
    D3d11,
    WaylandGl,
    Vulkan,
    Metal,
}

/// Stand-in for the `oxr_binding` union: kind plus opaque handle words
/// (display/context/device pointers upstream, never dereferenced here).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OxrBinding {
    pub kind: Option<XrBindingKind>,
    pub handles: [u64; 4],
}

/// Mirrors `GHOST_TXrGraphicsBinding` selection at factory time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XrGraphicsBindingType {
    OpenGl,
    Vulkan,
    Metal,
    D3d11,
}

/// Mirrors `GHOST_TXrSwapchainFormat` loosely (format class only).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum XrSwapchainFormat {
    #[default]
    Unknown,
    Srgb,
    Rgb,
    Depth,
}

/// Stand-ins for `XrInstance` / `XrSystemId` / `GHOST_Context`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct XrInstance(pub u64);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct XrSystemId(pub u64);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GhostContext(pub u64);

/// Stand-in for `GHOST_XrDrawViewInfo` (view index + pose summary).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct XrDrawViewInfo {
    pub view_index: u32,
    pub fov: [f32; 4],
}

/// Stand-in for `XrSwapchainImageBaseHeader*`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwapchainImage {
    pub handle: u64,
}

/// `GHOST_IXrGraphicsBinding` as a trait. Construction is factory-only
/// upstream (protected constructor); `create_from_type` mirrors that.
pub trait XrGraphicsBinding {
    fn binding(&self) -> &OxrBinding;
    /// Load extension function pointers for the instance; called before
    /// `check_version_requirements`. Stored per-instance upstream.
    fn load_extension_functions(&mut self, instance: XrInstance) -> bool;
    /// Does not require prior init; meant to be called first.
    /// `requirement_info` receives an informal debug string.
    fn check_version_requirements(
        &self,
        ctx: GhostContext,
        instance: XrInstance,
        system_id: XrSystemId,
        requirement_info: Option<&mut String>,
    ) -> bool;
    fn init_from_ghost_context(
        &mut self,
        ctx: GhostContext,
        instance: XrInstance,
        system_id: XrSystemId,
    );
    /// Pick a runtime format; returns the chosen raw format value.
    fn choose_swapchain_format(
        &self,
        runtime_formats: &[i64],
        format: &mut XrSwapchainFormat,
        is_rgb_format: &mut bool,
    ) -> Option<i64>;
    fn create_swapchain_images(&mut self, image_count: u32) -> Vec<SwapchainImage>;
    fn submit_to_swapchain_begin(&mut self);
    fn submit_to_swapchain_image(&mut self, image: &SwapchainImage, draw_info: &XrDrawViewInfo);
    fn submit_to_swapchain_end(&mut self);
    fn needs_upside_down_drawing(&self, ctx: GhostContext) -> bool;
}

/// Recorded action for the stand-in binding.
#[derive(Clone, Debug, PartialEq)]
pub enum XrAction {
    LoadExtensions(u64),
    InitFromContext(u64, u64),
    CreateImages(u32),
    SubmitBegin,
    SubmitImage(u64),
    SubmitEnd,
}

/// Minimal concrete binding used to exercise the trait surface.
#[derive(Clone, Debug, Default)]
pub struct StandInBinding {
    pub oxr_binding: OxrBinding,
    pub actions: Vec<XrAction>,
    pub extensions_loaded: bool,
}
impl XrGraphicsBinding for StandInBinding {
    fn binding(&self) -> &OxrBinding {
        &self.oxr_binding
    }
    fn load_extension_functions(&mut self, instance: XrInstance) -> bool {
        self.actions.push(XrAction::LoadExtensions(instance.0));
        self.extensions_loaded = true;
        true
    }
    fn check_version_requirements(
        &self,
        _ctx: GhostContext,
        _instance: XrInstance,
        _system_id: XrSystemId,
        requirement_info: Option<&mut String>,
    ) -> bool {
        if let Some(info) = requirement_info {
            info.push_str("stand-in binding: no version requirements");
        }
        true
    }
    fn init_from_ghost_context(&mut self, ctx: GhostContext, _i: XrInstance, _s: XrSystemId) {
        self.actions.push(XrAction::InitFromContext(ctx.0, _i.0));
    }
    fn choose_swapchain_format(
        &self,
        runtime_formats: &[i64],
        format: &mut XrSwapchainFormat,
        is_rgb_format: &mut bool,
    ) -> Option<i64> {
        let chosen = runtime_formats.first().copied()?;
        *format = XrSwapchainFormat::Srgb;
        *is_rgb_format = false;
        Some(chosen)
    }
    fn create_swapchain_images(&mut self, image_count: u32) -> Vec<SwapchainImage> {
        self.actions.push(XrAction::CreateImages(image_count));
        (0..image_count).map(|i| SwapchainImage { handle: i as u64 }).collect()
    }
    fn submit_to_swapchain_begin(&mut self) {
        self.actions.push(XrAction::SubmitBegin);
    }
    fn submit_to_swapchain_image(&mut self, image: &SwapchainImage, _d: &XrDrawViewInfo) {
        self.actions.push(XrAction::SubmitImage(image.handle));
    }
    fn submit_to_swapchain_end(&mut self) {
        self.actions.push(XrAction::SubmitEnd);
    }
    fn needs_upside_down_drawing(&self, _ctx: GhostContext) -> bool {
        false
    }
}

/// `GHOST_XrGraphicsBindingCreateFromType`: factory-only construction.
pub fn create_from_type(
    binding_type: XrGraphicsBindingType,
    _context: GhostContext,
) -> Box<dyn XrGraphicsBinding> {
    let kind = match binding_type {
        XrGraphicsBindingType::OpenGl => XrBindingKind::Glx,
        XrGraphicsBindingType::Vulkan => XrBindingKind::Vulkan,
        XrGraphicsBindingType::Metal => XrBindingKind::Metal,
        XrGraphicsBindingType::D3d11 => XrBindingKind::D3d11,
    };
    Box::new(StandInBinding {
        oxr_binding: OxrBinding { kind: Some(kind), handles: [0; 4] },
        ..StandInBinding::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trait_surface() {
        let mut b = create_from_type(XrGraphicsBindingType::Vulkan, GhostContext(1));
        assert_eq!(b.binding().kind, Some(XrBindingKind::Vulkan));
        assert!(b.load_extension_functions(XrInstance(2)));
        let mut fmt = XrSwapchainFormat::Unknown;
        let mut rgb = true;
        assert_eq!(b.choose_swapchain_format(&[29, 30], &mut fmt, &mut rgb), Some(29));
        assert_eq!(b.create_swapchain_images(3).len(), 3);
        b.submit_to_swapchain_begin();
        b.submit_to_swapchain_end();
        assert!(!b.needs_upside_down_drawing(GhostContext(1)));
    }
}
