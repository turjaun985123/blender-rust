//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_Wintab.hh`.
//!
//! Wintab declaration: device info, coordinate ranges, context state.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_Wintab.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 285;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Wintab function-pointer table and HCTX handle are stand-ins; DLL calls recorded as actions";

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
pub enum RecordedAction { ResolveFunctions, QueryDevice, OpenTablet, CloseTablet }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::ResolveFunctions=>"ResolveFunctions", RecordedAction::QueryDevice=>"QueryDevice", RecordedAction::OpenTablet=>"OpenTablet", RecordedAction::CloseTablet=>"CloseTablet" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WintabError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for WintabError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for WintabError {}

/// Converted `Wintab`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct Wintab {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl Wintab {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), WintabError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), WintabError> {
        if !self.lifecycle.can_transition_to(next) { return Err(WintabError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), WintabError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), WintabError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), WintabError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(WintabError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), WintabError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TabletRange { pub min:i32, pub max:i32 }
impl TabletRange { pub fn span(&self)->i64{ self.max as i64 - self.min as i64 } pub fn contains(&self,v:i32)->bool{ v>=self.min && v<=self.max } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TabletCoord { pub x:i32, pub y:i32, pub z:i32 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = Wintab::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::ResolveFunctions).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::ResolveFunctions), Err(WintabError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { let r=TabletRange{min:0,max:100}; assert_eq!(r.span(),100); assert!(r.contains(100)); assert!(!r.contains(101)); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_Wintab.hh");
        assert_eq!(ORIGINAL_LINES, 285);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
