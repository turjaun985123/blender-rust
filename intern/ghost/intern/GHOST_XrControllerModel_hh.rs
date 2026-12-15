//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_XrControllerModel.hh`.
//!
//! XR controller model declaration: model key and node identifiers.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_XrControllerModel.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 47;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: controller model handle is a stand-in; runtime calls recorded as actions";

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
pub enum RecordedAction { CreateModel, ReleaseModel }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::CreateModel=>"CreateModel", RecordedAction::ReleaseModel=>"ReleaseModel" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrControllerModelError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for XrControllerModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for XrControllerModelError {}

/// Converted `XrControllerModel`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct XrControllerModel {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl XrControllerModel {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), XrControllerModelError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), XrControllerModelError> {
        if !self.lifecycle.can_transition_to(next) { return Err(XrControllerModelError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), XrControllerModelError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), XrControllerModelError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), XrControllerModelError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(XrControllerModelError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), XrControllerModelError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ControllerModelKey(pub u64);
impl ControllerModelKey { pub fn is_valid(&self)->bool{ self.0!=0 } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = XrControllerModel::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::CreateModel).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::CreateModel), Err(XrControllerModelError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { assert!(ControllerModelKey(1).is_valid()); assert!(!ControllerModelKey(0).is_valid()); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_XrControllerModel.hh");
        assert_eq!(ORIGINAL_LINES, 47);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
