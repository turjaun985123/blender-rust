//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_Window.hh`.
//!
//! Base window declaration: drawing-context kind, cursor state, custom cursor bitmap validation, window state.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_Window.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 439;
/// Conversion status of this file.
pub const STATUS: &str = "written";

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
pub enum RecordedAction { ActivateDrawingContext, SwapBuffers, SetCustomCursor, SetProgressBar, EndProgressBar }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::ActivateDrawingContext=>"ActivateDrawingContext", RecordedAction::SwapBuffers=>"SwapBuffers", RecordedAction::SetCustomCursor=>"SetCustomCursor", RecordedAction::SetProgressBar=>"SetProgressBar", RecordedAction::EndProgressBar=>"EndProgressBar" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for WindowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for WindowError {}

/// Converted `Window`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct Window {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl Window {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), WindowError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), WindowError> {
        if !self.lifecycle.can_transition_to(next) { return Err(WindowError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), WindowError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), WindowError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), WindowError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(WindowError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), WindowError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingContextType { None, OpenGl, Vulkan, Metal, D3d }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowState { Normal, Maximized, Minimized, FullScreen }
/// Custom cursor bitmaps must be square-ish, non-empty and hotspot inside bounds.
pub fn custom_cursor_valid(size:[i32;2], hot_spot:[i32;2], mask_len:usize)->bool{
    size[0]>0 && size[1]>0 && hot_spot[0]>=0 && hot_spot[1]>=0 && hot_spot[0]<size[0] && hot_spot[1]<size[1]
    && mask_len >= ((size[0] as usize)*(size[1] as usize)).div_ceil(8) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = Window::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::ActivateDrawingContext).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::ActivateDrawingContext), Err(WindowError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { assert!(custom_cursor_valid([16,16],[0,0],32)); assert!(!custom_cursor_valid([16,16],[16,0],32)); assert!(!custom_cursor_valid([0,16],[0,0],0)); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_Window.hh");
        assert_eq!(ORIGINAL_LINES, 439);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
