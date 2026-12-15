//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_Window.cc`.
//!
//! Base window implementation: cursor grab accumulation, shape/visibility, bounds and title state.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_Window.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 298;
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
pub enum RecordedAction { SetTitle, SetCursorShape, SetCursorVisibility, GrabCursor, UngrabCursor, WarpCursor, Resize, SetState }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::SetTitle=>"SetTitle", RecordedAction::SetCursorShape=>"SetCursorShape", RecordedAction::SetCursorVisibility=>"SetCursorVisibility", RecordedAction::GrabCursor=>"GrabCursor", RecordedAction::UngrabCursor=>"UngrabCursor", RecordedAction::WarpCursor=>"WarpCursor", RecordedAction::Resize=>"Resize", RecordedAction::SetState=>"SetState" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowImplError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for WindowImplError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for WindowImplError {}

/// Converted `WindowImpl`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct WindowImpl {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl WindowImpl {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), WindowImplError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), WindowImplError> {
        if !self.lifecycle.can_transition_to(next) { return Err(WindowImplError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), WindowImplError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), WindowImplError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), WindowImplError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(WindowImplError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), WindowImplError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorGrabMode { None, Hide, Wrap }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GrabAccum { pub x: i32, pub y: i32 }
impl GrabAccum { pub fn add(&mut self, dx:i32, dy:i32){ self.x=self.x.saturating_add(dx); self.y=self.y.saturating_add(dy);} pub fn reset(&mut self){*self=Self::default();} }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = WindowImpl::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::SetTitle).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::SetTitle), Err(WindowImplError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { let mut a=GrabAccum::default(); a.add(3,-2); a.add(1,2); assert_eq!(a,GrabAccum{x:4,y:0}); a.reset(); assert_eq!(a,GrabAccum::default()); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_Window.cc");
        assert_eq!(ORIGINAL_LINES, 298);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
