//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_utildefines.hh`.
//!
//! Utility macros as functions: UNPACK2/3/4 and the _EX variants over slices/arrays.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_utildefines.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 119;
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
pub enum RecordedAction { Unpack }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::Unpack=>"Unpack" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UtilDefinesError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for UtilDefinesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for UtilDefinesError {}

/// Converted `UtilDefines`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct UtilDefines {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl UtilDefines {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), UtilDefinesError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), UtilDefinesError> {
        if !self.lifecycle.can_transition_to(next) { return Err(UtilDefinesError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), UtilDefinesError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), UtilDefinesError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), UtilDefinesError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(UtilDefinesError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), UtilDefinesError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

pub fn unpack2<T:Copy>(a:[T;2])->(T,T){ (a[0],a[1]) }
pub fn unpack3<T:Copy>(a:[T;3])->(T,T,T){ (a[0],a[1],a[2]) }
pub fn unpack4<T:Copy>(a:[T;4])->(T,T,T,T){ (a[0],a[1],a[2],a[3]) }
pub fn unpack2_ex<T:Copy,U>(a:[T;2], mut pre:impl FnMut(T)->U)->(U,U){ (pre(a[0]),pre(a[1])) }
pub fn unpack3_ex<T:Copy,U>(a:[T;3], mut pre:impl FnMut(T)->U)->(U,U,U){ (pre(a[0]),pre(a[1]),pre(a[2])) }
pub fn unpack4_ex<T:Copy,U>(a:[T;4], mut pre:impl FnMut(T)->U)->(U,U,U,U){ (pre(a[0]),pre(a[1]),pre(a[2]),pre(a[3])) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = UtilDefines::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::Unpack).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::Unpack), Err(UtilDefinesError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { assert_eq!(unpack3([1,2,3]),(1,2,3)); assert_eq!(unpack2_ex([1,2],|v| v*10),(10,20)); assert_eq!(unpack4([1,2,3,4]).3,4); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_utildefines.hh");
        assert_eq!(ORIGINAL_LINES, 119);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
