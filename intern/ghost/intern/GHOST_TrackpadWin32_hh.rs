//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_TrackpadWin32.hh`.
//!
//! Win32 trackpad declaration: DirectManipulation helper, viewport handler, pinch factor.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_TrackpadWin32.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 140;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: DirectManipulation COM manager/viewport and registry listener are stand-ins; calls recorded as actions";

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
pub enum RecordedAction { CreateDirectManipulation, UpdateManager, PointerHitTest, ReadScrollDirectionRegistry, RegisterScrollDirectionListener, ResetViewport }
impl RecordedAction {
    pub fn name(&self) -> &'static str { match self { RecordedAction::CreateDirectManipulation=>"CreateDirectManipulation", RecordedAction::UpdateManager=>"UpdateManager", RecordedAction::PointerHitTest=>"PointerHitTest", RecordedAction::ReadScrollDirectionRegistry=>"ReadScrollDirectionRegistry", RecordedAction::RegisterScrollDirectionListener=>"RegisterScrollDirectionListener", RecordedAction::ResetViewport=>"ResetViewport", } }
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

#[derive(Clone, Debug)]
pub struct DirectManipulationHelper { hwnd: u64, handler: ViewportEventHandler,
    scroll_inverted: bool, actions: Vec<RecordedAction> }
impl DirectManipulationHelper {
    pub fn create(hwnd: u64, dpi: u16) -> Self {
        Self { hwnd, handler: ViewportEventHandler::new(dpi), scroll_inverted: false,
               actions: vec![RecordedAction::CreateDirectManipulation] }
    }
    pub fn hwnd(&self) -> u64 { self.hwnd }
    pub fn update(&mut self) { self.actions.push(RecordedAction::UpdateManager); }
    pub fn on_pointer_hit_test(&mut self, _pointer_id: u32) {
        self.actions.push(RecordedAction::PointerHitTest);
    }
    pub fn set_dpi(&mut self, dpi: u16) { self.handler.set_dpi(dpi); }
    pub fn set_scroll_inverted(&mut self, v: bool) { self.scroll_inverted = v; }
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
    fn trackpad_logic() {
        assert_eq!(PINCH_SCALE_FACTOR, 125.0);
        let mut h = DirectManipulationHelper::create(1, 96);
        h.handler_mut().on_transform(1.0, 10.0, -4.0);
        assert_eq!(h.handler_mut().gesture(), GestureState::Pan);
        let info = h.trackpad_info();
        assert_eq!((info.x, info.y), (10, -4));
        let mut v = ViewportEventHandler::new(96);
        v.on_transform(1.2, 0.0, 0.0);
        assert_eq!(v.gesture(), GestureState::Pinch);
        assert_eq!(v.take_accumulated(false).scale, 25);
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_TrackpadWin32.hh");
        assert_eq!(ORIGINAL_LINES, 140);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
