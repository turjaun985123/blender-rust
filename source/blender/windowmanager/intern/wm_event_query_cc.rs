//! Rust port of upstream Blender file `source/blender/windowmanager/intern/wm_event_query.cc` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_event_query.cc";
pub const ORIGINAL_LINES: u32 = 696;
pub const STATUS: &str = "written";

//! Event classification and motion/drag/tablet/NDOF queries over a stand-in
//! wmEvent record; user preferences are explicit parameters.
pub const LEFTMOUSE: i32 = 0x0001; pub const MIDDLEMOUSE: i32 = 0x0002;
pub const RIGHTMOUSE: i32 = 0x0003; pub const MOUSEMOVE: i32 = 0x0004;
pub const BUTTON4MOUSE: i32 = 0x0007; pub const BUTTON5MOUSE: i32 = 0x0008;
pub const WHEELUPMOUSE: i32 = 0x000a; pub const WHEELDOWNMOUSE: i32 = 0x000b;
pub const WHEELINMOUSE: i32 = 0x000c; pub const WHEELOUTMOUSE: i32 = 0x000d;
pub const MOUSEPAN: i32 = 0x000e; pub const MOUSEZOOM: i32 = 0x000f;
pub const MOUSEROTATE: i32 = 0x0010; pub const INBETWEEN_MOUSEMOVE: i32 = 0x0011;
pub const BUTTON6MOUSE: i32 = 0x0012; pub const BUTTON7MOUSE: i32 = 0x0013;
pub const WHEELLEFTMOUSE: i32 = 0x0014; pub const WHEELRIGHTMOUSE: i32 = 0x0015;
pub const MOUSESMARTZOOM: i32 = 0x0017;
pub const EVT_OSKEY: i32 = 0x00ac; pub const EVT_HYPER: i32 = 0x00b3;
pub const EVT_LEFTCTRLKEY: i32 = 0x00d4; pub const EVT_LEFTSHIFTKEY: i32 = 0x00d9;
pub const EVT_SPACEKEY: i32 = 0x00dd; pub const EVT_F1KEY: i32 = 0x012c; pub const EVT_F24KEY: i32 = 0x0143;
pub const NDOF_MOTION: i32 = 0x0190; pub const NDOF_BUTTON_MENU: i32 = 0x0191;
pub const NDOF_BUTTON_SAVE_V3: i32 = 0x01c0; pub const WINDEACTIVATE: i32 = 0x0104;
pub const EVT_ACTIONZONE_AREA: i32 = 0x5000; pub const EVT_ACTIONZONE_REGION: i32 = 0x5001;
pub const EVT_ACTIONZONE_REGION_QUAD: i32 = 0x5002; pub const EVT_XR_ACTION: i32 = 0x5030;
pub const EVT_DATA_XR: i32 = 5;
pub const EVT_TABLET_NONE: i32 = 0; pub const EVT_TABLET_STYLUS: i32 = 1; pub const EVT_TABLET_ERASER: i32 = 2;
pub const KM_SHIFT: i32 = 1 << 0; pub const KM_CTRL: i32 = 1 << 1;
pub const KM_ALT: i32 = 1 << 2; pub const KM_OSKEY: i32 = 1 << 3;
pub const KM_PRESS: i32 = 1; pub const KM_RELEASE: i32 = 2; pub const KM_PRESS_DRAG: i32 = 5;
pub const KM_DIRECTION_N: i32 = 1; pub const KM_DIRECTION_NE: i32 = 2; pub const KM_DIRECTION_E: i32 = 3;
pub const KM_DIRECTION_SE: i32 = 4; pub const KM_DIRECTION_S: i32 = 5; pub const KM_DIRECTION_SW: i32 = 6;
pub const KM_DIRECTION_W: i32 = 7; pub const KM_DIRECTION_NW: i32 = 8;
pub const EVT_TYPE_MASK_KEYBOARD_MODIFIER: u32 = 1 << 0;
pub const EVT_TYPE_MASK_KEYBOARD: u32 = 1 << 1;
pub const EVT_TYPE_MASK_MOUSE_WHEEL: u32 = 1 << 2;
pub const EVT_TYPE_MASK_MOUSE_GESTURE: u32 = 1 << 3;
pub const EVT_TYPE_MASK_MOUSE_BUTTON: u32 = 1 << 4;
pub const EVT_TYPE_MASK_MOUSE: u32 = 1 << 5;
pub const EVT_TYPE_MASK_NDOF: u32 = 1 << 6;
pub const EVT_TYPE_MASK_ACTIONZONE: u32 = 1 << 7;
pub const WM_EVENT_SCROLL_INVERT: u32 = 1 << 0;
pub const NDOF_SWAP_YZ_AXIS: u32 = 1 << 7;
pub const NDOF_ROTX_INVERT_AXIS: u32 = 1 << 9; pub const NDOF_ROTY_INVERT_AXIS: u32 = 1 << 10;
pub const NDOF_ROTZ_INVERT_AXIS: u32 = 1 << 11; pub const NDOF_PANX_INVERT_AXIS: u32 = 1 << 12;
pub const NDOF_PANY_INVERT_AXIS: u32 = 1 << 13; pub const NDOF_PANZ_INVERT_AXIS: u32 = 1 << 14;
pub const NDOF_NAVIGATION_MODE_OBJECT: i32 = 0;
pub fn is_keyboard(t: i32) -> bool { (0x0020..=0x00ff).contains(&t) || (EVT_F1KEY..=EVT_F24KEY).contains(&t) }
pub fn is_key_modifier(t: i32) -> bool { (EVT_LEFTCTRLKEY..=EVT_LEFTSHIFTKEY).contains(&t) || t == EVT_OSKEY || t == EVT_HYPER }
pub fn is_mouse(t: i32) -> bool { (0x0001..=0x0015).contains(&t) }
pub fn is_mouse_motion(t: i32) -> bool { t == MOUSEMOVE || t == INBETWEEN_MOUSEMOVE }
pub fn is_mouse_button(t: i32) -> bool { matches!(t, LEFTMOUSE | MIDDLEMOUSE | RIGHTMOUSE | BUTTON4MOUSE | BUTTON5MOUSE | BUTTON6MOUSE | BUTTON7MOUSE) }
pub fn is_mouse_wheel(t: i32) -> bool { (WHEELUPMOUSE..=WHEELOUTMOUSE).contains(&t) || t == WHEELLEFTMOUSE || t == WHEELRIGHTMOUSE }
pub fn is_mouse_gesture(t: i32) -> bool { (MOUSEPAN..=MOUSESMARTZOOM).contains(&t) }
pub fn is_ndof(t: i32) -> bool { (NDOF_MOTION..=NDOF_BUTTON_SAVE_V3).contains(&t) }
pub fn is_ndof_button(t: i32) -> bool { (NDOF_BUTTON_MENU..=NDOF_BUTTON_SAVE_V3).contains(&t) }
pub fn is_keyboard_or_button(t: i32) -> bool { is_mouse_button(t) || is_keyboard(t) || is_ndof_button(t) }
pub fn is_actionzone(t: i32) -> bool { matches!(t, EVT_ACTIONZONE_AREA | EVT_ACTIONZONE_REGION | EVT_ACTIONZONE_REGION_QUAD) || t == 0x5003 }
/// Note upstream else-if chaining: keyboard mask shadows modifier mask,
/// mouse mask shadows wheel/gesture masks.
pub fn event_type_mask_test(event_type: i32, mask: u32) -> bool {
    if mask & EVT_TYPE_MASK_KEYBOARD != 0 { if is_keyboard(event_type) { return true; } }
    else if mask & EVT_TYPE_MASK_KEYBOARD_MODIFIER != 0 { if is_key_modifier(event_type) { return true; } }
    if mask & EVT_TYPE_MASK_MOUSE != 0 { if is_mouse(event_type) { return true; } }
    else if mask & EVT_TYPE_MASK_MOUSE_WHEEL != 0 { if is_mouse_wheel(event_type) { return true; } }
    else if mask & EVT_TYPE_MASK_MOUSE_GESTURE != 0 { if is_mouse_gesture(event_type) { return true; } }
    if mask & EVT_TYPE_MASK_NDOF != 0 && is_ndof(event_type) { return true; }
    if mask & EVT_TYPE_MASK_ACTIONZONE != 0 && is_actionzone(event_type) { return true; }
    false
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NdofMotion { pub tvec: [f32; 3], pub rvec: [f32; 3], pub time_delta: f32, pub progress: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmEvent {
    pub event_type: i32, pub val: i32, pub modifier: i32, pub xy: [i32; 2], pub prev_xy: [i32; 2],
    pub prev_press_xy: [i32; 2], pub prev_press_type: i32, pub flag: u32, pub custom: i32,
    pub utf8_buf: String, pub tablet_active: i32, pub tablet_pressure: f32, pub tablet_tilt: [f32; 2],
    pub ndof: Option<NdofMotion>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UserPrefs { pub release_confirm: bool, pub wheel_zoom_dir: bool,
    pub drag_threshold: i32, pub drag_threshold_mouse: i32, pub drag_threshold_tablet: i32,
    pub move_threshold: f32, pub ui_scale: f32, pub ndof_flag: u32, pub ndof_navigation_mode: i32,
    pub pressure_threshold_max: f32, pub pressure_softness: f32 }
impl WmEvent {
    pub fn is_modal_drag_exit(&self, init_type: i32, init_val: i32, u: &UserPrefs) -> bool {
        if u.release_confirm {
            if self.val == KM_RELEASE { return init_val == KM_PRESS_DRAG && self.event_type == init_type; }
            return init_val != KM_PRESS_DRAG;
        }
        self.val != KM_RELEASE
    }
    pub fn is_mouse_drag(&self) -> bool { is_mouse_button(self.event_type) && self.val == KM_PRESS_DRAG }
    pub fn is_mouse_drag_or_press(&self) -> bool {
        self.is_mouse_drag() || (is_mouse_button(self.event_type) && self.val == KM_PRESS)
    }
    pub fn drag_direction(&self) -> i32 {
        let d = [self.xy[0] - self.prev_press_xy[0], self.xy[1] - self.prev_press_xy[1]];
        let theta = (4.0 * (d[1] as f32).atan2(d[0] as f32) / std::f32::consts::PI).round() as i32;
        match theta { 0 => KM_DIRECTION_E, 1 => KM_DIRECTION_NE, 2 => KM_DIRECTION_N, 3 => KM_DIRECTION_NW,
            -1 => KM_DIRECTION_SE, -2 => KM_DIRECTION_S, -3 => KM_DIRECTION_SW, _ => KM_DIRECTION_W }
    }
    pub fn consecutive_gesture_test(&self) -> bool { is_mouse_gesture(self.event_type) || self.event_type == NDOF_MOTION }
    pub fn consecutive_gesture_test_break(&self, gesture_xy: [i32; 2], u: &UserPrefs) -> bool {
        if is_mouse_motion(self.event_type) {
            let manhattan = (self.xy[0] - gesture_xy[0]).abs() + (self.xy[1] - gesture_xy[1]).abs();
            return manhattan as f32 > u.move_threshold * u.ui_scale;
        }
        if is_keyboard_or_button(self.event_type) { return !is_key_modifier(self.event_type); }
        self.event_type == WINDEACTIVATE
    }
    pub fn is_tablet(&self) -> bool { self.tablet_active != EVT_TABLET_NONE }
    pub fn drag_threshold(&self, u: &UserPrefs) -> i32 {
        debug_assert_ne!(self.prev_press_type, MOUSEMOVE);
        let t = if is_mouse_button(self.prev_press_type) {
            if self.is_tablet() { u.drag_threshold_tablet } else { u.drag_threshold_mouse }
        } else { u.drag_threshold };
        (t as f32 * u.ui_scale) as i32
    }
    pub fn drag_test_with_delta(&self, delta: [i32; 2], u: &UserPrefs) -> bool {
        let t = self.drag_threshold(u); delta[0].abs() > t || delta[1].abs() > t
    }
    pub fn drag_test(&self, prev_xy: [i32; 2], u: &UserPrefs) -> bool {
        self.drag_test_with_delta([prev_xy[0] - self.xy[0], prev_xy[1] - self.xy[1]], u)
    }
    pub fn drag_start_xy(&self) -> [i32; 2] { if self.val == KM_PRESS_DRAG { self.prev_press_xy } else { self.xy } }
    pub fn drag_start_mval(&self, region_xmin: i32, region_ymin: i32) -> [i32; 2] {
        let xy = self.drag_start_xy(); [xy[0] - region_xmin, xy[1] - region_ymin]
    }
    pub fn utf8_to_ascii(&self) -> u8 {
        let b = self.utf8_buf.as_bytes(); if b.len() == 1 { b[0] } else { 0 }
    }
    pub fn is_xr(&self) -> bool { self.event_type == EVT_XR_ACTION && self.custom == EVT_DATA_XR }
    pub fn tablet_data(&self) -> (f32, bool, [f32; 2]) {
        (self.tablet_pressure, self.tablet_active == EVT_TABLET_ERASER, self.tablet_tilt)
    }
    pub fn absolute_delta_x(&self) -> i32 {
        let dx = self.xy[0] - self.prev_xy[0]; if self.flag & WM_EVENT_SCROLL_INVERT == 0 { -dx } else { dx }
    }
    pub fn absolute_delta_y(&self) -> i32 {
        let dy = self.xy[1] - self.prev_xy[1]; if self.flag & WM_EVENT_SCROLL_INVERT == 0 { -dy } else { dy }
    }
    pub fn is_ime_switch(&self) -> bool {
        self.val == KM_PRESS && self.event_type == EVT_SPACEKEY
            && self.modifier & (KM_CTRL | KM_OSKEY | KM_ALT) != 0
    }
    pub fn print(&self) -> String {
        let mut s = format!("event type:{} val:{} xy:{:?}", self.event_type, self.val, self.xy);
        if is_ndof(self.event_type) { if let Some(n) = &self.ndof {
            s += &format!(", ndof: time_delta:{:.4} rvec:{:?} tvec:{:?} progress:{}", n.time_delta, n.rvec, n.tvec, n.progress); } }
        if self.is_tablet() { s += &format!(", tablet: active:{} pressure:{:.4} tilt:{:?}", self.tablet_active, self.tablet_pressure, self.tablet_tilt); }
        s
    }
}
pub struct CursorMotionTracker { pub prev: [i32; 2] }
impl Default for CursorMotionTracker { fn default() -> Self { Self { prev: [-1, -1] } } }
impl CursorMotionTracker {
    pub fn test_motion_and_update(&mut self, mval: [i32; 2], threshold: f32) -> bool {
        let manhattan = (mval[0] - self.prev[0]).abs() + (mval[1] - self.prev[1]).abs();
        let use_cycle = manhattan as f32 <= threshold;
        self.prev = mval; !use_cycle
    }
}
pub fn userdef_event_map(kmitype: i32, u: &UserPrefs) -> i32 {
    match kmitype { WHEELOUTMOUSE => if u.wheel_zoom_dir { WHEELUPMOUSE } else { WHEELDOWNMOUSE },
        WHEELINMOUSE => if u.wheel_zoom_dir { WHEELDOWNMOUSE } else { WHEELUPMOUSE }, _ => kmitype }
}
pub fn userdef_event_type_from_keymap_type(kmitype: i32, u: &UserPrefs) -> i32 { userdef_event_map(kmitype, u) }
fn ndof_with_sign(v: [f32; 3], mut flag: u32, invert: [u32; 3], swap_toggle: u32, sign: f32) -> [f32; 3] {
    if flag & NDOF_SWAP_YZ_AXIS != 0 { flag ^= swap_toggle; }
    let (y, z) = if flag & NDOF_SWAP_YZ_AXIS != 0 { (2, 1) } else { (1, 2) };
    let s = |i: usize, inv: u32| v[i] * if flag & inv != 0 { -sign } else { sign };
    [s(0, invert[0]), s(y, invert[1]), s(z, invert[2])]
}
pub fn ndof_translation_get(n: &NdofMotion, u: &UserPrefs) -> [f32; 3] {
    ndof_with_sign(n.tvec, u.ndof_flag, [NDOF_PANX_INVERT_AXIS, NDOF_PANY_INVERT_AXIS, NDOF_PANZ_INVERT_AXIS], NDOF_PANY_INVERT_AXIS, 1.0)
}
pub fn ndof_rotation_get(n: &NdofMotion, u: &UserPrefs) -> [f32; 3] {
    ndof_with_sign(n.rvec, u.ndof_flag, [NDOF_ROTX_INVERT_AXIS, NDOF_ROTY_INVERT_AXIS, NDOF_ROTZ_INVERT_AXIS], NDOF_ROTY_INVERT_AXIS, 1.0)
}
fn nav_sign(u: &UserPrefs) -> f32 { if u.ndof_navigation_mode == NDOF_NAVIGATION_MODE_OBJECT { -1.0 } else { 1.0 } }
pub fn ndof_translation_get_for_navigation(n: &NdofMotion, u: &UserPrefs) -> [f32; 3] {
    ndof_with_sign(n.tvec, u.ndof_flag, [NDOF_PANX_INVERT_AXIS, NDOF_PANY_INVERT_AXIS, NDOF_PANZ_INVERT_AXIS], NDOF_PANY_INVERT_AXIS, nav_sign(u))
}
pub fn ndof_rotation_get_for_navigation(n: &NdofMotion, u: &UserPrefs) -> [f32; 3] {
    ndof_with_sign(n.rvec, u.ndof_flag, [NDOF_ROTX_INVERT_AXIS, NDOF_ROTY_INVERT_AXIS, NDOF_ROTZ_INVERT_AXIS], NDOF_ROTY_INVERT_AXIS, nav_sign(u))
}
pub fn ndof_rotation_axis_angle(rvec: [f32; 3]) -> (f32, [f32; 3]) {
    let l = (rvec[0]*rvec[0] + rvec[1]*rvec[1] + rvec[2]*rvec[2]).sqrt();
    if l == 0.0 { (0.0, [0.0; 3]) } else { (l, [rvec[0]/l, rvec[1]/l, rvec[2]/l]) }
}
pub fn ndof_translation_has_pan(n: &NdofMotion, u: &UserPrefs) -> bool {
    if u.ndof_flag & NDOF_SWAP_YZ_AXIS != 0 { n.tvec[0] != 0.0 || n.tvec[2] != 0.0 }
    else { n.tvec[0] != 0.0 || n.tvec[1] != 0.0 }
}
pub fn ndof_translation_has_zoom(n: &NdofMotion, u: &UserPrefs) -> bool {
    n.tvec[if u.ndof_flag & NDOF_SWAP_YZ_AXIS != 0 { 1 } else { 2 }] != 0.0
}
pub fn pressure_curve(mut raw: f32, u: &UserPrefs) -> f32 {
    if u.pressure_threshold_max != 0.0 { raw /= u.pressure_threshold_max; }
    raw = raw.clamp(0.0, 1.0);
    if u.pressure_softness != 0.0 { raw = raw.powf(4.0f32.powf(-u.pressure_softness)); }
    raw
}
pub fn flag_identifiers(flag: u32, pairs: &[(u32, &str)]) -> String {
    pairs.iter().filter(|(f, _)| flag & f != 0).map(|(_, n)| *n).collect::<Vec<_>>().join("|")
}
#[cfg(test)]
mod tests {
    use super::*;
    fn prefs() -> UserPrefs { UserPrefs { drag_threshold: 3, drag_threshold_mouse: 5, drag_threshold_tablet: 10, ui_scale: 2.0, move_threshold: 5.0, ..Default::default() } }
    #[test] fn masks() { assert!(event_type_mask_test(LEFTMOUSE, EVT_TYPE_MASK_MOUSE));
        assert!(event_type_mask_test(0x61, EVT_TYPE_MASK_KEYBOARD));
        assert!(!event_type_mask_test(EVT_LEFTCTRLKEY, EVT_TYPE_MASK_KEYBOARD | EVT_TYPE_MASK_KEYBOARD_MODIFIER) == false);
        assert!(event_type_mask_test(NDOF_MOTION, EVT_TYPE_MASK_NDOF)); }
    #[test] fn drag() { let e = WmEvent { event_type: MOUSEMOVE, val: KM_PRESS_DRAG, xy: [100, 0], prev_press_xy: [0, 0], prev_press_type: LEFTMOUSE, ..Default::default() };
        assert_eq!(e.drag_direction(), KM_DIRECTION_E); assert_eq!(e.drag_threshold(&prefs()), 10);
        assert!(e.drag_test([0, 0], &prefs())); }
    #[test] fn modal_exit_and_wheel() { let u = UserPrefs { release_confirm: true, wheel_zoom_dir: true, ..Default::default() };
        let e = WmEvent { event_type: LEFTMOUSE, val: KM_RELEASE, ..Default::default() };
        assert!(e.is_modal_drag_exit(LEFTMOUSE, KM_PRESS_DRAG, &u));
        assert_eq!(userdef_event_map(WHEELOUTMOUSE, &u), WHEELUPMOUSE); }
    #[test] fn ndof_and_pressure() { let n = NdofMotion { tvec: [1.0, 2.0, 3.0], ..Default::default() };
        let u = UserPrefs { ndof_flag: NDOF_SWAP_YZ_AXIS, pressure_threshold_max: 2.0, ..Default::default() };
        assert!(ndof_translation_has_zoom(&n, &u)); assert_eq!(pressure_curve(1.0, &u), 0.5); }
}
