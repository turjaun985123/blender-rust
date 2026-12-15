//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_TrackpadWin32.cc`.
//!
//! Win32 trackpad implementation: viewport transform classification and accumulation.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_TrackpadWin32.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 353;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: DirectManipulation COM creation, registry read and change-event wait recorded as actions, not executed";

/// Mirrors `GHOST_TSuccess` (`GHOST_kFailure = 0`, `GHOST_kSuccess = 1`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Success { #[default] Failure = 0, Success = 1 }
impl Success { pub fn is_success(self) -> bool { self == Success::Success } }
/// Mirrors `GHOST_TWindowState` values 0..=3.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum WindowState { #[default] Normal = 0, Maximized = 1, Minimized = 2, FullScreen = 3 }
/// Axis-aligned bounds stand-in for `GHOST_Rect` (left/top/right/bottom).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }
impl Rect {
    pub fn new(left: i32, top: i32, width: u32, height: u32) -> Self {
        Self { left, top, right: left + width as i32, bottom: top + height as i32 }
    }
    pub fn width(&self) -> i32 { self.right - self.left }
    pub fn height(&self) -> i32 { self.bottom - self.top }
    pub fn is_inside(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
    pub fn screen_to_client(&self, x: i32, y: i32) -> (i32, i32) { (x - self.left, y - self.top) }
    pub fn client_to_screen(&self, x: i32, y: i32) -> (i32, i32) { (x + self.left, y + self.top) }
}

/// A platform/runtime operation recorded instead of executed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedAction { CoCreateManager, CreateViewport, SetViewportConfiguration, ReadRegistry, WaitScrollDirectionChange, UpdateManager, PointerHitTest }
impl RecordedAction {
    pub fn name(&self) -> &'static str { match self { RecordedAction::CoCreateManager=>"CoCreateManager", RecordedAction::CreateViewport=>"CreateViewport", RecordedAction::SetViewportConfiguration=>"SetViewportConfiguration", RecordedAction::ReadRegistry=>"ReadRegistry", RecordedAction::WaitScrollDirectionChange=>"WaitScrollDirectionChange", RecordedAction::UpdateManager=>"UpdateManager", RecordedAction::PointerHitTest=>"PointerHitTest", } }
}

/// `PINCH_SCALE_FACTOR` verified against the original header.
pub const PINCH_SCALE_FACTOR: f32 = 125.0;
/// Epsilon for unchanged-transform detection in the original `.cc`.
pub const TRANSFORM_EPS: f32 = 3e-5;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GestureState { #[default] None, Pan, Pinch }
/// `GHOST_TTrackpadInfo` stand-in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrackpadInfo { pub x: i32, pub y: i32, pub scale: i32,
    pub is_scroll_direction_inverted: bool }
/// Viewport event-handler state: last transform + accumulated deltas.
#[derive(Clone, Debug)]
pub struct ViewportEventHandler {
    gesture: GestureState, last_x: f32, last_y: f32, last_scale: f32,
    accumulated: TrackpadInfo, dpi: u16,
}
impl ViewportEventHandler {
    pub fn new(dpi: u16) -> Self {
        Self { gesture: GestureState::None, last_x: 0.0, last_y: 0.0,
               last_scale: PINCH_SCALE_FACTOR, accumulated: TrackpadInfo::default(), dpi }
    }
    pub fn reset_viewport(&mut self) {
        self.gesture = GestureState::None;
        self.last_x = 0.0; self.last_y = 0.0; self.last_scale = PINCH_SCALE_FACTOR;
    }
    pub fn gesture(&self) -> GestureState { self.gesture }
    pub fn set_dpi(&mut self, dpi: u16) { if dpi > 0 { self.dpi = dpi; } }
    /// Feed a DirectManipulation transform (scale, tx, ty); accumulates
    /// pan/pinch deltas exactly as the original handler classifies them.
    pub fn on_transform(&mut self, transform_scale: f32, tx: f32, ty: f32) {
        let device_scale = f32::from(self.dpi.max(1)) / 96.0;
        let scale = transform_scale * PINCH_SCALE_FACTOR;
        let x = tx / device_scale;
        let y = ty / device_scale;
        let unchanged = (scale - self.last_scale).abs() <= TRANSFORM_EPS
            && (x - self.last_x).abs() <= TRANSFORM_EPS
            && (y - self.last_y).abs() <= TRANSFORM_EPS;
        if unchanged || scale == 0.0 { return; }
        if self.gesture == GestureState::None {
            self.gesture = if (scale - PINCH_SCALE_FACTOR).abs() > TRANSFORM_EPS {
                GestureState::Pinch
            } else { GestureState::Pan };
        }
        match self.gesture {
            GestureState::Pinch => {
                let dscale = (scale - self.last_scale).round() as i32;
                self.last_scale += dscale as f32;
                self.accumulated.scale += dscale;
            }
            GestureState::Pan => {
                let dx = (x - self.last_x).round() as i32;
                let dy = (y - self.last_y).round() as i32;
                self.last_x += dx as f32; self.last_y += dy as f32;
                self.accumulated.x += dx; self.accumulated.y += dy;
            }
            GestureState::None => {}
        }
    }
    pub fn take_accumulated(&mut self, inverted: bool) -> TrackpadInfo {
        let mut info = std::mem::take(&mut self.accumulated);
        info.is_scroll_direction_inverted = inverted;
        info
    }
}

/// Registry value name for the scroll-direction setting (stand-in label).
pub const SCROLL_DIRECTION_VALUE: &str = "ScrollDirection";
/// Interpret the registry DWORD: non-zero means inverted (natural) scrolling
/// as modelled here; the real read is a recorded action.
pub fn scroll_direction_from_reg_value(value: Option<u32>) -> bool {
    matches!(value, Some(v) if v != 0)
}
#[derive(Clone, Debug)]
pub struct DirectManipulationHelper { hwnd: u64, handler: ViewportEventHandler,
    scroll_inverted: bool, cookie: u32, actions: Vec<RecordedAction> }
impl DirectManipulationHelper {
    pub fn create(hwnd: u64, dpi: u16, reg_value: Option<u32>) -> Self {
        Self { hwnd, handler: ViewportEventHandler::new(dpi),
               scroll_inverted: scroll_direction_from_reg_value(reg_value), cookie: 1,
               actions: vec![RecordedAction::CoCreateManager, RecordedAction::CreateViewport,
                             RecordedAction::ReadRegistry] }
    }
    pub fn hwnd(&self) -> u64 { self.hwnd }
    pub fn cookie(&self) -> u32 { self.cookie }
    pub fn update(&mut self) { self.actions.push(RecordedAction::UpdateManager); }
    pub fn on_pointer_hit_test(&mut self, _pointer_id: u32) {
        self.actions.push(RecordedAction::PointerHitTest);
    }
    pub fn set_dpi(&mut self, dpi: u16) { self.handler.set_dpi(dpi); }
    pub fn on_viewport_status_changed(&mut self, running: bool) {
        if !running { self.handler.reset_viewport(); }
    }
    pub fn trackpad_info(&mut self) -> TrackpadInfo {
        self.handler.take_accumulated(self.scroll_inverted)
    }
    pub fn handler_mut(&mut self) -> &mut ViewportEventHandler { &mut self.handler }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trackpad_cc_logic() {
        assert!(scroll_direction_from_reg_value(Some(1)));
        assert!(!scroll_direction_from_reg_value(None));
        let mut h = DirectManipulationHelper::create(2, 192, Some(0));
        // At 192 DPI the device scale is 2, so 20 device px = 10 logical px.
        h.handler_mut().on_transform(1.0, 20.0, 0.0);
        assert_eq!(h.trackpad_info().x, 10);
        h.on_viewport_status_changed(false);
        assert_eq!(h.handler_mut().gesture(), GestureState::None);
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_TrackpadWin32.cc");
        assert_eq!(ORIGINAL_LINES, 353);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
