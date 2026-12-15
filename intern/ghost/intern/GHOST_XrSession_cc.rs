//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_XrSession.cc`.
//!
//! XR session implementation logic: lifecycle, frame timing, view location, action sync, haptics routing.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_XrSession.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1121;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenXR session/frame loop (xrWaitFrame/xrBeginFrame/xrEndFrame, locate views) recorded as actions, not executed";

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
pub enum RecordedAction { BeginSession, EndSession, WaitFrame, BeginFrame, EndFrame, LocateViews, SyncActions, ApplyHaptics }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::BeginSession=>"BeginSession", RecordedAction::EndSession=>"EndSession", RecordedAction::WaitFrame=>"WaitFrame", RecordedAction::BeginFrame=>"BeginFrame", RecordedAction::EndFrame=>"EndFrame", RecordedAction::LocateViews=>"LocateViews", RecordedAction::SyncActions=>"SyncActions", RecordedAction::ApplyHaptics=>"ApplyHaptics" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrSessionImplError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for XrSessionImplError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for XrSessionImplError {}

/// Converted `XrSessionImpl`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct XrSessionImpl {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl XrSessionImpl {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), XrSessionImplError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), XrSessionImplError> {
        if !self.lifecycle.can_transition_to(next) { return Err(XrSessionImplError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), XrSessionImplError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), XrSessionImplError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), XrSessionImplError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(XrSessionImplError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), XrSessionImplError> {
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
pub enum SessionLife { Idle, Ready, Running, Stopping, Exiting }
pub fn next_life(cur:SessionLife, ready:bool, stopping:bool)->SessionLife{
    match cur { SessionLife::Idle if ready=>SessionLife::Ready,
      SessionLife::Ready=>SessionLife::Running,
      SessionLife::Running if stopping=>SessionLife::Stopping,
      SessionLife::Stopping=>SessionLife::Exiting, other=>other } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameTiming { pub predicted_display_time:i64, pub should_render:bool }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = XrSessionImpl::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::BeginSession).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::BeginSession), Err(XrSessionImplError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { let p=XrPose::default(); assert!(p.is_identity()); assert_eq!(p.translated([1.0,0.0,0.0]).position[0],1.0); assert_eq!(next_life(SessionLife::Idle,true,false),SessionLife::Ready); assert_eq!(next_life(SessionLife::Running,false,true),SessionLife::Stopping); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_XrSession.cc");
        assert_eq!(ORIGINAL_LINES, 1121);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
