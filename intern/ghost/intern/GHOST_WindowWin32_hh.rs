//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_WindowWin32.hh`.
//!
//! Win32 window declaration: handle stand-ins, cursor/tablet/IME state, message-plan recording.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_WindowWin32.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 420;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Win32 HWND/HDC creation, WndProc dispatch, DPI and IME calls recorded as actions, not executed";

/// Lifecycle of the converted object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lifecycle { #[default] Created, Active, Suspended, Destroyed }

impl Lifecycle {
    pub fn is_usable(&self) -> bool { matches!(self, Lifecycle::Created | Lifecycle::Active) }
    pub fn can_transition_to(&self, next: Lifecycle) -> bool {
        use Lifecycle::*;
        matches!((self, next),
            (Created, Active) | (Created, Destroyed) | (Active, Suspended)
            | (Active, Destroyed) | (Suspended, Active) | (Suspended, Destroyed))
    }
}

/// A platform/runtime operation recorded instead of executed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedAction { CreateWindow, DestroyWindow, SetWindowText, ShowWindow, SetCursor, CaptureMouse, ReleaseCapture, SetImePosition, QueryDpi, InvalidateRect }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::CreateWindow=>"CreateWindow", RecordedAction::DestroyWindow=>"DestroyWindow", RecordedAction::SetWindowText=>"SetWindowText", RecordedAction::ShowWindow=>"ShowWindow", RecordedAction::SetCursor=>"SetCursor", RecordedAction::CaptureMouse=>"CaptureMouse", RecordedAction::ReleaseCapture=>"ReleaseCapture", RecordedAction::SetImePosition=>"SetImePosition", RecordedAction::QueryDpi=>"QueryDpi", RecordedAction::InvalidateRect=>"InvalidateRect" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowWin32Error { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for WindowWin32Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for WindowWin32Error {}

/// Converted `WindowWin32`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct WindowWin32 {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl WindowWin32 {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), WindowWin32Error> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), WindowWin32Error> {
        if !self.lifecycle.can_transition_to(next) { return Err(WindowWin32Error::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), WindowWin32Error> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), WindowWin32Error> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), WindowWin32Error> {
        if self.lifecycle == Lifecycle::Destroyed { Err(WindowWin32Error::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), WindowWin32Error> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

/// Win32 handle stand-ins (never real OS handles).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Win32Handles { pub hwnd: u64, pub hdc: u64, pub hinstance: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Win32Cursor { Arrow, Cross, Hand, Text, Wait, Custom(u32) }
/// Message categories the WndProc would route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Win32Message { Paint, Size, Move, KeyDown, KeyUp, MouseMove, MouseButton, Wheel, Close, DpiChanged, TabletPacket, ImeComposition }
pub fn route_message(m: Win32Message) -> &'static str {
    match m { Win32Message::Paint=>"paint", Win32Message::Size|Win32Message::Move=>"geometry",
      Win32Message::KeyDown|Win32Message::KeyUp=>"keyboard", Win32Message::MouseMove|Win32Message::MouseButton|Win32Message::Wheel=>"mouse",
      Win32Message::Close=>"close", Win32Message::DpiChanged=>"dpi", Win32Message::TabletPacket=>"tablet", Win32Message::ImeComposition=>"ime" }
}
/// DPI scale relative to the 96-DPI baseline.
pub fn dpi_scale(dpi: u32) -> f32 { if dpi==0 {1.0} else {dpi as f32/96.0} }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = WindowWin32::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::CreateWindow).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::CreateWindow), Err(WindowWin32Error::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { assert_eq!(route_message(Win32Message::Wheel),"mouse"); assert!((dpi_scale(192)-2.0).abs()<1e-6); assert_eq!(dpi_scale(0),1.0); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_WindowWin32.hh");
        assert_eq!(ORIGINAL_LINES, 420);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
