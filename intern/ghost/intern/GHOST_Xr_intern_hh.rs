//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_Xr_intern.hh`.
//!
//! XR internal shared declarations: instance/session/swapchain data shapes.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_Xr_intern.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 70;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenXR internal structs are stand-ins; runtime calls recorded as actions";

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
pub enum RecordedAction { InitInternals, FreeInternals }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::InitInternals=>"InitInternals", RecordedAction::FreeInternals=>"FreeInternals" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrInternError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for XrInternError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for XrInternError {}

/// Converted `XrIntern`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct XrIntern {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl XrIntern {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), XrInternError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), XrInternError> {
        if !self.lifecycle.can_transition_to(next) { return Err(XrInternError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), XrInternError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), XrInternError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), XrInternError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(XrInternError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), XrInternError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenXrInstanceData { pub instance:u64, pub system_id:u64, pub extensions:Vec<String> }
impl OpenXrInstanceData { pub fn has_extension(&self,name:&str)->bool{ self.extensions.iter().any(|e| e==name) } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = XrIntern::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::InitInternals).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::InitInternals), Err(XrInternError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { let d=OpenXrInstanceData{instance:1,system_id:2,extensions:vec!["XR_KHR_vulkan_enable".into()]}; assert!(d.has_extension("XR_KHR_vulkan_enable")); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_Xr_intern.hh");
        assert_eq!(ORIGINAL_LINES, 70);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
