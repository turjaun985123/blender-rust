//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_XrSession.hh`.
//!
//! XR session declaration: life-expectancy, draw info, action/haptic entry points.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_XrSession.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 123;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: XrSession/XrSpace handles are stand-ins; OpenXR calls recorded as actions";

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
pub enum RecordedAction { CreateSession, DestroySession, DrawSession }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::CreateSession=>"CreateSession", RecordedAction::DestroySession=>"DestroySession", RecordedAction::DrawSession=>"DrawSession" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrSessionError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for XrSessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for XrSessionError {}

/// Converted `XrSession`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct XrSession {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl XrSession {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), XrSessionError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), XrSessionError> {
        if !self.lifecycle.can_transition_to(next) { return Err(XrSessionError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), XrSessionError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), XrSessionError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), XrSessionError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(XrSessionError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), XrSessionError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrPose { pub position:[f32;3], pub orientation:[f32;4] }
impl Default for XrPose { fn default()->Self{ Self{position:[0.0;3], orientation:[0.0,0.0,0.0,1.0]} } }
impl XrPose { pub fn is_identity(&self)->bool{ self.position==[0.0;3] && self.orientation==[0.0,0.0,0.0,1.0] }
  pub fn translated(&self,d:[f32;3])->Self{ Self{position:[self.position[0]+d[0],self.position[1]+d[1],self.position[2]+d[2]],orientation:self.orientation} } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LifeExpectancy { Short, Long }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = XrSession::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::CreateSession).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::CreateSession), Err(XrSessionError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { let p=XrPose::default(); assert!(p.is_identity()); assert_eq!(p.translated([1.0,0.0,0.0]).position[0],1.0); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_XrSession.hh");
        assert_eq!(ORIGINAL_LINES, 123);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
