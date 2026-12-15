//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_XrContext.cc`.
//!
//! XR context implementation logic: runtime identification, extension negotiation, session ownership.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_XrContext.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 723;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenXR instance/system creation, extension enumeration and runtime loading recorded as actions, not executed";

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
pub enum RecordedAction { CreateInstance, DestroyInstance, GetSystem, EnumerateExtensions, EnumerateViewConfigs, CreateSession }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::CreateInstance=>"CreateInstance", RecordedAction::DestroyInstance=>"DestroyInstance", RecordedAction::GetSystem=>"GetSystem", RecordedAction::EnumerateExtensions=>"EnumerateExtensions", RecordedAction::EnumerateViewConfigs=>"EnumerateViewConfigs", RecordedAction::CreateSession=>"CreateSession" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrContextImplError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for XrContextImplError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for XrContextImplError {}

/// Converted `XrContextImpl`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct XrContextImpl {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl XrContextImpl {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), XrContextImplError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), XrContextImplError> {
        if !self.lifecycle.can_transition_to(next) { return Err(XrContextImplError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), XrContextImplError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), XrContextImplError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), XrContextImplError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(XrContextImplError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), XrContextImplError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XrRuntimeId { Unknown, SteamVr, Oculus, Monado, Wmr, Vive }
pub fn runtime_from_name(name:&str)->XrRuntimeId{
    let n=name.to_ascii_lowercase();
    if n.contains("steamvr")||n.contains("openvr") {XrRuntimeId::SteamVr}
    else if n.contains("oculus")||n.contains("meta") {XrRuntimeId::Oculus}
    else if n.contains("monado") {XrRuntimeId::Monado}
    else if n.contains("mixed reality")||n.contains("wmr") {XrRuntimeId::Wmr}
    else if n.contains("vive") {XrRuntimeId::Vive} else {XrRuntimeId::Unknown} }
pub fn negotiate_extensions(requested:&[&str], available:&[&str])->Vec<String>{
    requested.iter().filter(|r| available.contains(r)).map(|s| s.to_string()).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = XrContextImpl::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::CreateInstance).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::CreateInstance), Err(XrContextImplError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { assert_eq!(runtime_from_name("SteamVR/OpenXR"),XrRuntimeId::SteamVr); assert_eq!(negotiate_extensions(&["a","b"],&["b"]),vec!["b".to_string()]); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_XrContext.cc");
        assert_eq!(ORIGINAL_LINES, 723);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
