//! Rust equivalent of the XR runtime lifecycle: lazy context
//! creation, error handling, event pumping and runtime teardown.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/xr/intern/wm_xr.cc";
pub const ORIGINAL_LINES: u32 = 228;
pub const STATUS: &str =
    "written-partial: GHOST/OpenXR context creation modelled as state, no runtime linked";

pub const XR_SESSION_USE_POSITION_TRACKING: i32 = 1 << 0;
pub const XR_SESSION_USE_ABSOLUTE_TRACKING: i32 = 1 << 1;
pub const XR_BASE_POSE_SCENE_CAMERA: i8 = 0;
pub const XR_BASE_POSE_OBJECT: i8 = 1;
pub const XR_BASE_POSE_CUSTOM: i8 = 2;
pub const XR_CONTROLLER_DRAW_DARK: i8 = 0;
pub const XR_CONTROLLER_DRAW_LIGHT: i8 = 1;
pub const XR_CONTROLLER_DRAW_DARK_RAY: i8 = 2;
pub const XR_CONTROLLER_DRAW_LIGHT_RAY: i8 = 3;
pub const XR_BOOLEAN_INPUT: i8 = 1;
pub const XR_FLOAT_INPUT: i8 = 2;
pub const XR_VECTOR2F_INPUT: i8 = 3;
pub const XR_POSE_INPUT: i8 = 4;
pub const XR_VIBRATION_OUTPUT: i8 = 100;
pub const XR_OP_PRESS: i16 = 0;
pub const XR_OP_RELEASE: i16 = 1;
pub const XR_OP_MODAL: i16 = 2;
pub const XR_ACTION_BIMANUAL: i16 = 1 << 0;
pub const XR_HAPTIC_MATCHUSERPATHS: i16 = 1 << 0;
pub const XR_HAPTIC_PRESS: i16 = 1 << 1;
pub const XR_HAPTIC_RELEASE: i16 = 1 << 2;
pub const XR_HAPTIC_REPEAT: i16 = 1 << 3;
pub const XR_AXIS0_POS: i16 = 1 << 0;
pub const XR_AXIS0_NEG: i16 = 1 << 1;
pub const XR_AXIS1_POS: i16 = 1 << 2;
pub const XR_AXIS1_NEG: i16 = 1 << 3;
pub const XR_POSE_GRIP: i16 = 1 << 0;
pub const XR_POSE_AIM: i16 = 1 << 1;
pub const XR_VIEWFINDER_HAND_LEFT: i32 = 0;
pub const XR_VIEWFINDER_HAND_RIGHT: i32 = 1;
pub const XR_VIEWFINDER_MODE_LIVE: i32 = 0;
pub const XR_VIEWFINDER_MODE_PLAYBACK: i32 = 1;
pub const XR_VIEWFINDER_MODE_CONFIRM: i32 = 2;
pub const XR_MAX_USER_PATH_LENGTH: usize = 64;
pub const XR_MAX_COMPONENT_PATH_LENGTH: usize = 192;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrPose {
    pub position: [f32; 3],
    pub orientation_quat: [f32; 4], // w, x, y, z
}
impl Default for XrPose {
    fn default() -> Self {
        Self { position: [0.0; 3], orientation_quat: [1.0, 0.0, 0.0, 0.0] }
    }
}
impl XrPose {
    pub fn new(position: [f32; 3], orientation_quat: [f32; 4]) -> Self {
        Self { position, orientation_quat }
    }
}

#[derive(Clone, Debug)]
pub struct XrSessionSettings {
    pub base_scale: f32,
    pub base_pose_type: i8,
    pub base_pose_object: Option<u64>,
    pub base_pose_location: [f32; 3],
    pub base_pose_angle: f32,
    pub draw_flags: i8,
    pub controller_draw_style: i8,
    pub viewfinder_enabled: bool,
    pub viewfinder_crosshair_enabled: bool,
    pub viewfinder_hand: i8,
    pub viewfinder_scale: f32,
    pub viewfinder_passepartout_overscan: f32,
    pub viewfinder_passepartout_opacity: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub flag: i32,
    pub object_type_exclude_viewport: i32,
    pub object_type_exclude_select: i32,
    pub fly_speed: f32,
    pub view_scale: f32,
}
impl Default for XrSessionSettings {
    fn default() -> Self {
        Self { base_scale: 0.0, base_pose_type: XR_BASE_POSE_SCENE_CAMERA,
               base_pose_object: None, base_pose_location: [0.0; 3],
               base_pose_angle: 0.0, draw_flags: 0, controller_draw_style: 0,
               viewfinder_enabled: false, viewfinder_crosshair_enabled: false,
               viewfinder_hand: 0, viewfinder_scale: 1.0,
               viewfinder_passepartout_overscan: 0.5,
               viewfinder_passepartout_opacity: 0.5,
               clip_start: 0.0, clip_end: 0.0, flag: 0,
               object_type_exclude_viewport: 0, object_type_exclude_select: 0,
               fly_speed: 0.0, view_scale: 1.0 }
    }
}

pub const GHOST_XR_GRAPHICS_UNKNOWN: i32 = 0;
pub const GHOST_XR_GRAPHICS_OPENGL: i32 = 1;
pub const GHOST_XR_GRAPHICS_VULKAN: i32 = 2;
pub const GHOST_XR_GRAPHICS_METAL: i32 = 3;
pub const GHOST_XR_GRAPHICS_OPENGL_D3D11: i32 = 5;
pub const GHOST_XR_GRAPHICS_VULKAN_D3D11: i32 = 6;
pub const GHOST_XR_CONTEXT_DEBUG: u32 = 1 << 0;
pub const GHOST_XR_CONTEXT_DEBUG_TIME: u32 = 1 << 1;
pub const GHOST_XR_CONTEXT_GPU_NVIDIA: u32 = 1 << 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuBackend { #[default] None, OpenGl, Vulkan, Metal }

/// Graphics-binding candidates for a backend, in preference order.
pub fn gpu_binding_candidates(backend: GpuBackend, windows: bool) -> Vec<i32> {
    match backend {
        GpuBackend::OpenGl => {
            let mut v = vec![GHOST_XR_GRAPHICS_OPENGL];
            if windows { v.push(GHOST_XR_GRAPHICS_OPENGL_D3D11); }
            v
        }
        GpuBackend::Vulkan => {
            let mut v = vec![GHOST_XR_GRAPHICS_VULKAN];
            if windows { v.push(GHOST_XR_GRAPHICS_VULKAN_D3D11); }
            v
        }
        GpuBackend::Metal => vec![GHOST_XR_GRAPHICS_METAL],
        GpuBackend::None => Vec::new(),
    }
}

#[derive(Clone, Debug, Default)]
pub struct XrRuntimeData {
    pub has_ghost_context: bool,
    pub has_b_context: bool,
    pub has_offscreen_area: bool,
    pub session_started: bool,
    pub session_ready: bool,
    pub actionmaps: Vec<String>,
    pub callbacks_registered: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WmXrData {
    pub runtime: Option<Box<XrRuntimeData>>,
    pub session_settings: XrSessionSettings,
}

#[derive(Clone, Debug, Default)]
pub struct WmWindowManager {
    pub xr: WmXrData,
    pub window_count: usize,
    pub reports: Vec<String>,
    pub report_banner_shown: bool,
}

#[derive(Clone, Debug, Default)]
pub struct BContext {
    pub has_window_manager: bool,
    pub gpu_backend: GpuBackend,
    pub debug_xr: bool,
    pub debug_xr_time: bool,
    pub windows_nvidia: bool,
}

#[derive(Clone, Debug, Default)]
pub struct GhostXrError {
    pub user_message: String,
}

/// Error path: report, show the banner, destroy the whole runtime.
pub fn wm_xr_error_handler(wm: &mut WmWindowManager, error: &GhostXrError) {
    wm.reports.clear();
    wm.reports.push(error.user_message.clone());
    wm.report_banner_shown = true;
    if wm.xr.runtime.is_some() {
        wm_xr_runtime_data_free(&mut wm.xr.runtime);
    }
}

pub fn xr_context_flags(ctx: &BContext) -> u32 {
    let mut flags = 0;
    if ctx.debug_xr { flags |= GHOST_XR_CONTEXT_DEBUG; }
    if ctx.debug_xr_time { flags |= GHOST_XR_CONTEXT_DEBUG_TIME; }
    if ctx.windows_nvidia { flags |= GHOST_XR_CONTEXT_GPU_NVIDIA; }
    flags
}

/// Lazily create the XR context; true if one exists afterwards.
/// `runtime_available` stands in for the OpenXR loader succeeding.
pub fn wm_xr_init(ctx: &BContext, wm: &mut WmWindowManager, runtime_available: bool) -> bool {
    if let Some(runtime) = &wm.xr.runtime {
        if runtime.has_ghost_context { return true; }
    }
    if !ctx.has_window_manager || !runtime_available {
        return false;
    }
    if gpu_binding_candidates(ctx.gpu_backend, ctx.windows_nvidia).is_empty() {
        return false;
    }
    let runtime = wm.xr.runtime.get_or_insert_with(|| {
        Box::new(wm_xr_runtime_data_create())
    });
    runtime.has_ghost_context = true;
    runtime.callbacks_registered = true;
    runtime.has_b_context = true;
    runtime.has_offscreen_area = true;
    true
}

pub fn wm_xr_exit(wm: &mut WmWindowManager) {
    if wm.xr.runtime.is_some() {
        wm_xr_runtime_data_free(&mut wm.xr.runtime);
    }
}

/// True while the runtime exists: the main loop must not sleep.
pub fn wm_xr_events_handle(wm: &mut WmWindowManager) -> bool {
    match &wm.xr.runtime {
        Some(runtime) if runtime.has_ghost_context => true,
        _ => false,
    }
}

pub fn wm_xr_runtime_data_create() -> XrRuntimeData {
    XrRuntimeData::default()
}

/// Guarded against recursive calls from the session-exit callback:
/// the ghost context is detached before teardown begins.
pub fn wm_xr_runtime_data_free(runtime: &mut Option<Box<XrRuntimeData>>) {
    if let Some(data) = runtime.as_mut() {
        data.has_ghost_context = false;
        data.session_started = false;
        data.session_ready = false;
        data.has_offscreen_area = false;
        data.has_b_context = false;
        data.actionmaps.clear();
    }
    *runtime = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> BContext {
        BContext { has_window_manager: true, gpu_backend: GpuBackend::Vulkan,
                   ..Default::default() }
    }
    #[test]
    fn init_events_exit() {
        let mut wm = WmWindowManager { window_count: 1, ..Default::default() };
        assert!(!wm_xr_events_handle(&mut wm));
        assert!(!wm_xr_init(&ctx(), &mut wm, false), "no runtime, no context");
        assert!(wm_xr_init(&ctx(), &mut wm, true));
        assert!(wm_xr_init(&ctx(), &mut wm, false), "existing context reused");
        assert!(wm_xr_events_handle(&mut wm));
        wm_xr_exit(&mut wm);
        assert!(wm.xr.runtime.is_none());
    }
    #[test]
    fn bindings_flags_and_error() {
        assert_eq!(gpu_binding_candidates(GpuBackend::OpenGl, true),
                   vec![GHOST_XR_GRAPHICS_OPENGL, GHOST_XR_GRAPHICS_OPENGL_D3D11]);
        assert!(gpu_binding_candidates(GpuBackend::None, false).is_empty());
        let mut c = ctx();
        c.debug_xr = true;
        c.debug_xr_time = true;
        assert_eq!(xr_context_flags(&c),
                   GHOST_XR_CONTEXT_DEBUG | GHOST_XR_CONTEXT_DEBUG_TIME);
        let mut wm = WmWindowManager::default();
        assert!(wm_xr_init(&ctx(), &mut wm, true));
        wm_xr_error_handler(&mut wm,
            &GhostXrError { user_message: "runtime lost".into() });
        assert_eq!(wm.reports, vec!["runtime lost"]);
        assert!(wm.report_banner_shown);
        assert!(wm.xr.runtime.is_none());
    }
}
