//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_Xr.cc`.
//!
//! XR top-level logic: result checking (CHECK_XR), extension-function table, pose conversion helpers.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_Xr.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 276;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenXR loader entry-point resolution recorded as actions, not executed";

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
pub enum RecordedAction { LoadLoader, ResolveExtensionFunction, CheckResult }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::LoadLoader=>"LoadLoader", RecordedAction::ResolveExtensionFunction=>"ResolveExtensionFunction", RecordedAction::CheckResult=>"CheckResult" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrImplError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for XrImplError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for XrImplError {}

/// Converted `XrImpl`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct XrImpl {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl XrImpl {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), XrImplError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), XrImplError> {
        if !self.lifecycle.can_transition_to(next) { return Err(XrImplError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), XrImplError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), XrImplError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), XrImplError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(XrImplError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), XrImplError> {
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
pub struct XrResult(pub i32);
impl XrResult { pub fn succeeded(&self)->bool{ self.0>=0 } pub fn failed(&self)->bool{ self.0<0 } }
/// CHECK_XR equivalent: map a result to Ok/Err with context.
pub fn check_xr(r:XrResult, context:&str)->Result<(),String>{
    if r.succeeded() {Ok(())} else {Err(format!("{context}: XrResult({})",r.0))} }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = XrImpl::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::LoadLoader).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::LoadLoader), Err(XrImplError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { let p=XrPose::default(); assert!(p.is_identity()); assert_eq!(p.translated([1.0,0.0,0.0]).position[0],1.0); assert!(check_xr(XrResult(0),"x").is_ok()); assert!(check_xr(XrResult(-1),"xrCreate").unwrap_err().contains("xrCreate")); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_Xr.cc");
        assert_eq!(ORIGINAL_LINES, 276);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
