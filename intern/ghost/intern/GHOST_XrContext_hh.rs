//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_XrContext.hh`.
//!
//! XR context declaration: create-info, enabled graphics-binding types, custom functions.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_XrContext.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 142;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenXR instance handle and custom-func table are stand-ins; runtime calls recorded as actions";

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
pub enum RecordedAction { Initialize, Shutdown, BeginSession, EndSession }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::Initialize=>"Initialize", RecordedAction::Shutdown=>"Shutdown", RecordedAction::BeginSession=>"BeginSession", RecordedAction::EndSession=>"EndSession" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrContextError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for XrContextError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for XrContextError {}

/// Converted `XrContext`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct XrContext {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl XrContext {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), XrContextError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), XrContextError> {
        if !self.lifecycle.can_transition_to(next) { return Err(XrContextError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), XrContextError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), XrContextError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), XrContextError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(XrContextError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), XrContextError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XrGraphicsBindingType { OpenGl, Vulkan, D3d11, D3d12, Metal }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct XrContextCreateInfo { pub application_name:String, pub enabled_bindings:Vec<XrGraphicsBindingType> }
impl XrContextCreateInfo { pub fn supports(&self,t:XrGraphicsBindingType)->bool{ self.enabled_bindings.contains(&t) } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = XrContext::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::Initialize).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::Initialize), Err(XrContextError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { let c=XrContextCreateInfo{application_name:"Blender".into(),enabled_bindings:vec![XrGraphicsBindingType::Vulkan]}; assert!(c.supports(XrGraphicsBindingType::Vulkan)); assert!(!c.supports(XrGraphicsBindingType::Metal)); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_XrContext.hh");
        assert_eq!(ORIGINAL_LINES, 142);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
