//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_WindowWayland.cc`.
//!
//! Wayland window implementation: configure/state handling, scale, CSD geometry and outputs.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_WindowWayland.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 3018;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Wayland/xdg-shell/CSD rendering, fractional-scale and decoration protocol implementation recorded as actions, not executed";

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
pub enum RecordedAction { CreateSurface, CreateXdgToplevel, SetTitle, SetAppId, SetMinSize, SetMaxSize, CommitSurface, DestroySurface, SetCursorShape, SetCursorVisibility, BeginIme, EndIme, Activate, Deactivate, Close, NotifySize, NotifyDecorRedraw, CursorShapeRefresh, SwapBufferRelease, ConfigureAck, SetWindowGeometry, DrawCsdFrame, SetDecorationMode, RequestActivation, SetIcon }
impl RecordedAction {
    pub fn name(&self) -> &'static str { match self { RecordedAction::CreateSurface=>"CreateSurface", RecordedAction::CreateXdgToplevel=>"CreateXdgToplevel", RecordedAction::SetTitle=>"SetTitle", RecordedAction::SetAppId=>"SetAppId", RecordedAction::SetMinSize=>"SetMinSize", RecordedAction::SetMaxSize=>"SetMaxSize", RecordedAction::CommitSurface=>"CommitSurface", RecordedAction::DestroySurface=>"DestroySurface", RecordedAction::SetCursorShape=>"SetCursorShape", RecordedAction::SetCursorVisibility=>"SetCursorVisibility", RecordedAction::BeginIme=>"BeginIme", RecordedAction::EndIme=>"EndIme", RecordedAction::Activate=>"Activate", RecordedAction::Deactivate=>"Deactivate", RecordedAction::Close=>"Close", RecordedAction::NotifySize=>"NotifySize", RecordedAction::NotifyDecorRedraw=>"NotifyDecorRedraw", RecordedAction::CursorShapeRefresh=>"CursorShapeRefresh", RecordedAction::SwapBufferRelease=>"SwapBufferRelease", RecordedAction::ConfigureAck=>"ConfigureAck", RecordedAction::SetWindowGeometry=>"SetWindowGeometry", RecordedAction::DrawCsdFrame=>"DrawCsdFrame", RecordedAction::SetDecorationMode=>"SetDecorationMode", RecordedAction::RequestActivation=>"RequestActivation", RecordedAction::SetIcon=>"SetIcon", } }
}

/// Converted `WindowWayland`: window state plus the recorded platform-action plan.
#[derive(Clone, Debug)]
pub struct WindowWayland {
    title: String, bounds: Rect, state: WindowState, valid: bool,
    is_dialog: bool, cursor_visible: bool, dpi_hint: u16,
    actions: Vec<RecordedAction>,
    outputs: Vec<u64>, scale: i32, tiled_edges: u32, csd: CsdEventState, pending_actions: u32,
}
impl WindowWayland {
    pub fn new(title: impl Into<String>, left: i32, top: i32, width: u32, height: u32,
               state: WindowState, is_dialog: bool) -> Self {
        Self { title: title.into(), bounds: Rect::new(left, top, width, height), state,
               valid: width > 0 && height > 0, is_dialog, cursor_visible: true,
               dpi_hint: 96, actions: Vec::new(),
               outputs: Vec::new(), scale: 1, tiled_edges: 0, csd: CsdEventState::default(), pending_actions: 0, }
    }
    pub fn get_valid(&self) -> bool { self.valid }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into(); self.actions.push(RecordedAction::CreateSurface);
    }
    pub fn get_state(&self) -> WindowState { self.state }
    pub fn set_state(&mut self, state: WindowState) -> Success {
        if !self.valid { return Success::Failure; }
        self.state = state; Success::Success
    }
    pub fn is_dialog(&self) -> bool { self.is_dialog }
    pub fn window_bounds(&self) -> Rect { self.bounds }
    pub fn client_bounds(&self) -> Rect { self.bounds }
    pub fn set_client_width(&mut self, width: u32) -> Success { self.set_client_size(width, self.bounds.height().max(0) as u32) }
    pub fn set_client_height(&mut self, height: u32) -> Success { self.set_client_size(self.bounds.width().max(0) as u32, height) }
    pub fn set_client_size(&mut self, width: u32, height: u32) -> Success {
        if width == 0 || height == 0 { return Success::Failure; }
        self.bounds.right = self.bounds.left + width as i32;
        self.bounds.bottom = self.bounds.top + height as i32;
        Success::Success
    }
    pub fn screen_to_client(&self, x: i32, y: i32) -> (i32, i32) { self.bounds.screen_to_client(x, y) }
    pub fn client_to_screen(&self, x: i32, y: i32) -> (i32, i32) { self.bounds.client_to_screen(x, y) }
    pub fn set_cursor_visibility(&mut self, visible: bool) -> Success {
        self.cursor_visible = visible; Success::Success
    }
    pub fn cursor_visible(&self) -> bool { self.cursor_visible }
    pub fn dpi_hint(&self) -> u16 { self.dpi_hint }
    pub fn set_dpi_hint(&mut self, dpi: u16) { if dpi > 0 { self.dpi_hint = dpi; } }
    /// DPI scale relative to the 96-DPI baseline.
    pub fn dpi_scale(&self) -> f32 { self.dpi_hint as f32 / 96.0 }
    pub fn invalidate(&mut self) -> Success {
        if self.valid { Success::Success } else { Success::Failure }
    }
    pub fn record(&mut self, action: RecordedAction) { self.actions.push(action); }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }

    pub fn scale_get(&self) -> i32 { self.scale }
    pub fn outputs_enter(&mut self, output: u64) -> bool {
        if self.outputs.contains(&output) { return false; }
        self.outputs.push(output); self.pending_actions |= pending::SCALE; true
    }
    pub fn outputs_leave(&mut self, output: u64) -> bool {
        let before = self.outputs.len();
        self.outputs.retain(|o| *o != output);
        if self.outputs.len() < before { self.pending_actions |= pending::SCALE; true } else { false }
    }
    pub fn notify_size(&mut self) -> Success {
        self.pending_actions |= pending::SIZE; Success::Success
    }
    pub fn notify_decor_redraw(&mut self) -> Success {
        self.pending_actions |= pending::DECOR_REDRAW; Success::Success
    }
    pub fn pending_actions_handle(&mut self) -> u32 {
        let handled = self.pending_actions;
        self.pending_actions = pending::NONE;
        handled
    }
    pub fn apply_xdg_states(&mut self, states: u32) {
        self.state = window_state_from_xdg(states);
        self.tiled_edges = tiled_edges_from_xdg(states);
    }
    pub fn tiled_edges(&self) -> u32 { self.tiled_edges }
    pub fn begin_ime(&mut self) { self.record(RecordedAction::BeginIme); }
    pub fn end_ime(&mut self) { self.record(RecordedAction::EndIme); }

}

/// Tiled-edge flags (`GHOST_TWindowTiledFlag` bits).
pub mod tiled {
    pub const NONE: u32 = 0; pub const LEFT: u32 = 1 << 0; pub const RIGHT: u32 = 1 << 1;
    pub const TOP: u32 = 1 << 2; pub const BOTTOM: u32 = 1 << 3;
}
/// CSD button-action history entry (history capacity 3 in the original).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CsdButtonAction { pub csd_type: u32, pub xy: [i32; 2], pub serial: u32,
    pub ms: u64, pub is_press: bool }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CsdEventState { pub event_xy: [i32; 2],
    pub history: [CsdButtonAction; 3], pub history_num: usize }
impl CsdEventState {
    pub fn push_action(&mut self, action: CsdButtonAction) {
        if self.history_num < 3 {
            self.history[self.history_num] = action;
            self.history_num += 1;
        } else {
            self.history.rotate_left(1);
            self.history[2] = action;
        }
    }
}
/// Fractional-scale conversion: wl_fixed is 24.8 fixed point.
pub fn wl_fixed_from_int(v: i32) -> i32 { v << 8 }
pub fn wl_fixed_to_int(v: i32) -> i32 { v >> 8 }
/// Scale a logical size to physical pixels (rounded).
pub fn logical_to_physical(logical: u32, scale_num: u32, scale_den: u32) -> u32 {
    if scale_den == 0 { return logical; }
    (logical * scale_num + scale_den / 2) / scale_den
}

/// Pending window actions bitflags modelled from the implementation.
pub mod pending {
    pub const NONE: u32 = 0; pub const SIZE: u32 = 1 << 0; pub const DECOR_REDRAW: u32 = 1 << 1;
    pub const CURSOR_SHAPE: u32 = 1 << 2; pub const SCALE: u32 = 1 << 3;
}
/// xdg-toplevel state bits (maximized/fullscreen/resizing/activated/tiled).
pub mod xdg_state {
    pub const MAXIMIZED: u32 = 1 << 0; pub const FULLSCREEN: u32 = 1 << 1;
    pub const RESIZING: u32 = 1 << 2; pub const ACTIVATED: u32 = 1 << 3;
    pub const TILED_LEFT: u32 = 1 << 4; pub const TILED_RIGHT: u32 = 1 << 5;
    pub const TILED_TOP: u32 = 1 << 6; pub const TILED_BOTTOM: u32 = 1 << 7;
    pub const SUSPENDED: u32 = 1 << 8;
}
pub fn window_state_from_xdg(states: u32) -> WindowState {
    if states & xdg_state::FULLSCREEN != 0 { WindowState::FullScreen }
    else if states & xdg_state::MAXIMIZED != 0 { WindowState::Maximized }
    else { WindowState::Normal }
}
pub fn tiled_edges_from_xdg(states: u32) -> u32 {
    let mut edges = tiled::NONE;
    if states & xdg_state::TILED_LEFT != 0 { edges |= tiled::LEFT; }
    if states & xdg_state::TILED_RIGHT != 0 { edges |= tiled::RIGHT; }
    if states & xdg_state::TILED_TOP != 0 { edges |= tiled::TOP; }
    if states & xdg_state::TILED_BOTTOM != 0 { edges |= tiled::BOTTOM; }
    edges
}
/// CSD margin geometry: window size grown by the margin on both sides.
pub fn csd_margin_window_size(client: (i32, i32), margin: i32) -> (i32, i32) {
    (client.0 + margin * 2, client.1 + margin * 2)
}
/// Base DPI for CSD fractional scaling (`GHOST_CSD_DPI_FRACTIONAL_BASE`).
pub const CSD_DPI_FRACTIONAL_BASE: u32 = 96;


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_logic() {
        let mut w = WindowWayland::new("Blender", 10, 20, 800, 600, WindowState::Normal, false);
        assert!(w.get_valid()); assert_eq!(w.client_bounds().width(), 800);
        assert_eq!(w.screen_to_client(15, 25), (5, 5));
        assert_eq!(w.client_to_screen(5, 5), (15, 25));
        assert_eq!(w.set_client_size(0, 10), Success::Failure);
        assert_eq!(w.set_client_size(1024, 768), Success::Success);
        assert_eq!(w.set_state(WindowState::Maximized), Success::Success);
        w.record(RecordedAction::SetTitle);
        assert!(!w.drain_actions()[0].name().is_empty());
        assert_eq!(WindowState::FullScreen as i32, 3);
        assert_eq!(window_state_from_xdg(xdg_state::MAXIMIZED), WindowState::Maximized);
        assert_eq!(csd_margin_window_size((800, 600), 10), (820, 620));
        assert_eq!(CSD_DPI_FRACTIONAL_BASE, 96);
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_WindowWayland.cc");
        assert_eq!(ORIGINAL_LINES, 3018);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
