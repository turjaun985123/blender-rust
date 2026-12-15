//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_XrControllerModel.cc`.
//!
//! XR controller model logic: node tree, animation state values, visibility.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_XrControllerModel.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 603;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenXR controller-model extension and glTF loading recorded as actions; mesh data is a stand-in";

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
pub enum RecordedAction { LoadModel, QueryModelKey, UpdateAnimation, DestroyModel }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::LoadModel=>"LoadModel", RecordedAction::QueryModelKey=>"QueryModelKey", RecordedAction::UpdateAnimation=>"UpdateAnimation", RecordedAction::DestroyModel=>"DestroyModel" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrControllerModelImplError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for XrControllerModelImplError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for XrControllerModelImplError {}

/// Converted `XrControllerModelImpl`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct XrControllerModelImpl {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl XrControllerModelImpl {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), XrControllerModelImplError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), XrControllerModelImplError> {
        if !self.lifecycle.can_transition_to(next) { return Err(XrControllerModelImplError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), XrControllerModelImplError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), XrControllerModelImplError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), XrControllerModelImplError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(XrControllerModelImplError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), XrControllerModelImplError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ControllerModelNode { pub name:String, pub parent:Option<usize>, pub visible:bool, pub animation_value:f32 }
pub fn root_nodes(nodes:&[ControllerModelNode])->Vec<usize>{
    nodes.iter().enumerate().filter(|(_,n)| n.parent.is_none()).map(|(i,_)| i).collect() }
pub fn clamp_animation(v:f32)->f32{ v.clamp(0.0,1.0) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = XrControllerModelImpl::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::LoadModel).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::LoadModel), Err(XrControllerModelImplError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { let ns=vec![ControllerModelNode{name:"root".into(),parent:None,visible:true,animation_value:0.0},ControllerModelNode{name:"trigger".into(),parent:Some(0),visible:true,animation_value:2.0}]; assert_eq!(root_nodes(&ns),vec![0]); assert_eq!(clamp_animation(2.0),1.0); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_XrControllerModel.cc");
        assert_eq!(ORIGINAL_LINES, 603);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
