//! Rust equivalent of the public XR window-manager declarations.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/xr/wm_xr.hh";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct BContext { pub has_window_manager: bool }

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub captures: Vec<XrLocationScoutingCapture>,
    pub active_capture: Option<usize>,
}

pub type WmXrSessionExitFn = fn(&WmXrData);

#[derive(Clone, Debug, Default)]
pub struct WmXrData {
    pub runtime_created: bool,
    pub session_running: bool,
    pub session_ready: bool,
    pub exit_fn: Option<WmXrSessionExitFn>,
}

#[derive(Clone, Debug, Default)]
pub struct WmWindowManager { pub xr: WmXrData, pub window_count: usize }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrLocationScoutingCapture {
    pub position: [f32; 3],
    pub orientation_quat: [f32; 4],
    pub lens_focal: f32,
    pub dof_enabled: bool,
    pub dof_distance: f32,
    pub dof_fstop: f32,
}
impl Default for XrLocationScoutingCapture {
    fn default() -> Self {
        Self { position: [0.0; 3], orientation_quat: [1.0, 0.0, 0.0, 0.0],
               lens_focal: 50.0, dof_enabled: false, dof_distance: 0.0, dof_fstop: 0.0 }
    }
}

pub fn wm_xr_init(ctx: &BContext, wm: &mut WmWindowManager) -> bool {
    if !ctx.has_window_manager { return false; }
    wm.xr.runtime_created = true;
    true
}
pub fn wm_xr_exit(wm: &mut WmWindowManager) {
    if wm.xr.session_running {
        if let Some(exit) = wm.xr.exit_fn { exit(&wm.xr); }
    }
    wm.xr = WmXrData::default();
}
pub fn wm_xr_session_toggle(wm: &mut WmWindowManager, exit_fn: Option<WmXrSessionExitFn>) {
    if wm.xr.session_running {
        wm.xr.session_running = false;
        wm.xr.session_ready = false;
        if let Some(exit) = wm.xr.exit_fn { exit(&wm.xr); }
    } else if wm.xr.runtime_created {
        wm.xr.session_running = true;
        wm.xr.exit_fn = exit_fn;
    }
}
/// True while a session runs, so the main loop must not sleep.
pub fn wm_xr_events_handle(wm: &mut WmWindowManager) -> bool {
    wm.xr.runtime_created && wm.xr.session_running
}
pub fn wm_xr_operatortypes_register() -> &'static [&'static str] {
    &["WM_OT_xr_session_toggle", "WM_OT_xr_navigation_grab",
      "WM_OT_xr_navigation_fly", "WM_OT_xr_navigation_teleport",
      "WM_OT_xr_navigation_reset", "WM_OT_xr_navigation_swap_hands"]
}
pub fn wm_xr_location_scouting_is_captures_empty(scene: &Scene) -> bool {
    scene.captures.is_empty()
}
pub fn wm_xr_location_scouting_get_active_capture(
    scene: &Scene) -> Option<XrLocationScoutingCapture> {
    scene.active_capture.and_then(|i| scene.captures.get(i).copied())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_toggle_exit() {
        let mut wm = WmWindowManager::default();
        assert!(!wm_xr_init(&BContext::default(), &mut wm));
        assert!(wm_xr_init(&BContext { has_window_manager: true }, &mut wm));
        wm_xr_session_toggle(&mut wm, None);
        assert!(wm_xr_events_handle(&mut wm));
        wm_xr_session_toggle(&mut wm, None);
        assert!(!wm_xr_events_handle(&mut wm));
        wm_xr_exit(&mut wm);
        assert!(!wm.xr.runtime_created);
        assert_eq!(wm_xr_operatortypes_register().len(), 6);
    }
    #[test]
    fn captures() {
        let mut scene = Scene::default();
        assert!(wm_xr_location_scouting_is_captures_empty(&scene));
        scene.captures.push(XrLocationScoutingCapture::default());
        assert!(wm_xr_location_scouting_get_active_capture(&scene).is_none());
        scene.active_capture = Some(0);
        assert_eq!(wm_xr_location_scouting_get_active_capture(&scene).unwrap().lens_focal, 50.0);
    }
}
