//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_WindowViewCocoa.hh`.
//!
//! Cocoa window view: key/mouse/tablet event handling and IME composition state.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_WindowViewCocoa.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 528;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: NSView/NSTextInputClient Objective-C implementation recorded as actions; NSEvent handling not executed";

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
pub enum RecordedAction { KeyDown, MouseEvent, TabletEvent, DrawRect, InsertText, SetMarkedText, UnmarkText, BeginIme, EndIme, SetImeCandidatePosition, ProcessImeEvent }
impl RecordedAction {
    pub fn name(&self) -> &'static str { match self { RecordedAction::KeyDown=>"KeyDown", RecordedAction::MouseEvent=>"MouseEvent", RecordedAction::TabletEvent=>"TabletEvent", RecordedAction::DrawRect=>"DrawRect", RecordedAction::InsertText=>"InsertText", RecordedAction::SetMarkedText=>"SetMarkedText", RecordedAction::UnmarkText=>"UnmarkText", RecordedAction::BeginIme=>"BeginIme", RecordedAction::EndIme=>"EndIme", RecordedAction::SetImeCandidatePosition=>"SetImeCandidatePosition", RecordedAction::ProcessImeEvent=>"ProcessImeEvent", } }
}

/// Text range stand-in (`NSRange`); `NOT_FOUND` mirrors `NSNotFound`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextRange { pub location: usize, pub length: usize }
pub const NOT_FOUND: usize = usize::MAX;
impl TextRange {
    pub fn not_found() -> Self { Self { location: NOT_FOUND, length: 0 } }
    pub fn is_not_found(&self) -> bool { self.location == NOT_FOUND }
}
/// IME composition state held by the view.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImeState {
    pub composing: bool, pub marked_text: String, pub result: String,
    pub selected: TextRange, pub enabled: bool, pub candidate_rect: Rect,
}
impl Default for TextRange {
    fn default() -> Self { Self::not_found() }
}
impl ImeState {
    pub fn has_marked_text(&self) -> bool { !self.marked_text.is_empty() }
    pub fn set_marked_text(&mut self, text: &str, selected: TextRange) {
        self.marked_text = text.into(); self.selected = selected; self.composing = true;
    }
    pub fn unmark(&mut self) {
        self.marked_text.clear(); self.selected = TextRange::not_found(); self.composing = false;
    }
    pub fn insert_text(&mut self, text: &str) {
        self.result = text.into(); self.unmark();
    }
    pub fn marked_range(&self) -> TextRange {
        if self.has_marked_text() {
            TextRange { location: 0, length: self.marked_text.chars().count() }
        } else { TextRange::not_found() }
    }
}
/// Event categories routed by the view's handler macros.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewEvent { Key, Mouse, Tablet, Scroll, Magnify, Rotate, Swipe }
pub fn route_event(event: ViewEvent) -> &'static str {
    match event {
        ViewEvent::Key => "keyboard", ViewEvent::Mouse => "mouse",
        ViewEvent::Tablet => "tablet", ViewEvent::Scroll => "wheel",
        ViewEvent::Magnify | ViewEvent::Rotate | ViewEvent::Swipe => "trackpad",
    }
}
#[derive(Clone, Debug, Default)]
pub struct WindowViewCocoa {
    ime: ImeState, first_responder: bool, opaque: bool, actions: Vec<RecordedAction>,
}
impl WindowViewCocoa {
    pub fn new() -> Self { Self { opaque: true, ..Self::default() } }
    pub fn accepts_first_responder(&self) -> bool { true }
    pub fn accepts_first_mouse(&self) -> bool { true }
    pub fn is_opaque(&self) -> bool { self.opaque }
    pub fn become_first_responder(&mut self) { self.first_responder = true; }
    pub fn is_first_responder(&self) -> bool { self.first_responder }
    pub fn begin_ime(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.ime.enabled = true;
        self.ime.candidate_rect = Rect { left: x, top: y, right: x + w, bottom: y + h };
        self.actions.push(RecordedAction::BeginIme);
    }
    pub fn end_ime(&mut self) {
        self.ime.enabled = false; self.ime.unmark();
        self.actions.push(RecordedAction::EndIme);
    }
    pub fn ime(&self) -> &ImeState { &self.ime }
    pub fn ime_mut(&mut self) -> &mut ImeState { &mut self.ime }
    pub fn is_composing(&self) -> bool { self.ime.composing }
    pub fn record(&mut self, a: RecordedAction) { self.actions.push(a); }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_cocoa_logic() {
        let mut v = WindowViewCocoa::new();
        assert!(v.accepts_first_responder() && v.is_opaque());
        v.begin_ime(10, 20, 100, 30);
        v.ime_mut().set_marked_text("abc", TextRange { location: 3, length: 0 });
        assert!(v.is_composing());
        assert_eq!(v.ime().marked_range().length, 3);
        v.ime_mut().insert_text("abc");
        assert!(!v.is_composing());
        assert_eq!(route_event(ViewEvent::Tablet), "tablet");
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_WindowViewCocoa.hh");
        assert_eq!(ORIGINAL_LINES, 528);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
