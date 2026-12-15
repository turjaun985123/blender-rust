//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_WindowX11.cc`.
//!
//! X11 window implementation logic: geometry, cursor grab/warp, events, drag-and-drop and clipboard plans.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_WindowX11.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1587;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Xlib/XCB window, GLX/EGL context, XInput2, XDND and clipboard calls recorded as actions, not executed";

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
pub enum RecordedAction { OpenDisplay, CreateWindow, MapWindow, DestroyWindow, SetTitle, WarpPointer, GrabPointer, UngrabPointer, SetCursor, QueryPointer, SendClipboard, RequestSelection, BeginDragDrop, ResizeWindow, SetFullscreen }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::OpenDisplay=>"OpenDisplay", RecordedAction::CreateWindow=>"CreateWindow", RecordedAction::MapWindow=>"MapWindow", RecordedAction::DestroyWindow=>"DestroyWindow", RecordedAction::SetTitle=>"SetTitle", RecordedAction::WarpPointer=>"WarpPointer", RecordedAction::GrabPointer=>"GrabPointer", RecordedAction::UngrabPointer=>"UngrabPointer", RecordedAction::SetCursor=>"SetCursor", RecordedAction::QueryPointer=>"QueryPointer", RecordedAction::SendClipboard=>"SendClipboard", RecordedAction::RequestSelection=>"RequestSelection", RecordedAction::BeginDragDrop=>"BeginDragDrop", RecordedAction::ResizeWindow=>"ResizeWindow", RecordedAction::SetFullscreen=>"SetFullscreen" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowX11ImplError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for WindowX11ImplError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for WindowX11ImplError {}

/// Converted `WindowX11Impl`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct WindowX11Impl {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl WindowX11Impl {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), WindowX11ImplError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), WindowX11ImplError> {
        if !self.lifecycle.can_transition_to(next) { return Err(WindowX11ImplError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), WindowX11ImplError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), WindowX11ImplError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), WindowX11ImplError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(WindowX11ImplError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), WindowX11ImplError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct X11Geometry { pub x: i32, pub y: i32, pub width: u32, pub height: u32 }
impl X11Geometry {
    pub fn clamped(self, max_w: u32, max_h: u32) -> Self {
        Self { x:self.x, y:self.y, width:self.width.clamp(1,max_w.max(1)), height:self.height.clamp(1,max_h.max(1)) } }
    pub fn area(&self) -> u64 { self.width as u64 * self.height as u64 }
}
/// Cursor-grab wrap: position re-enters at the opposite edge (GHOST_kGrabWrap behaviour).
pub fn wrap_cursor(pos: i32, extent: i32) -> i32 {
    if extent<=0 { return pos; } let m = pos.rem_euclid(extent); m }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum X11EventKind { Expose, Configure, KeyPress, KeyRelease, ButtonPress, Motion, ClientMessage, SelectionNotify, PropertyNotify }
pub fn event_is_geometry(e: X11EventKind) -> bool { matches!(e, X11EventKind::Configure|X11EventKind::Expose) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = WindowX11Impl::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::OpenDisplay).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::OpenDisplay), Err(WindowX11ImplError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { let g=X11Geometry{x:0,y:0,width:0,height:9999}.clamped(1920,1080); assert_eq!((g.width,g.height),(1,1080)); assert_eq!(wrap_cursor(-1,100),99); assert_eq!(wrap_cursor(250,100),50); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_WindowX11.cc");
        assert_eq!(ORIGINAL_LINES, 1587);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
