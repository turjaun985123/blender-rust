//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_utildefines_variadic.hh`.
//!
//! Variadic utility macros as functions: _VA_ELEM2..17 membership tests.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_utildefines_variadic.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;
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
pub enum RecordedAction { VaElem }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::VaElem=>"VaElem" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UtilDefinesVariadicError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for UtilDefinesVariadicError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for UtilDefinesVariadicError {}

/// Converted `UtilDefinesVariadic`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct UtilDefinesVariadic {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl UtilDefinesVariadic {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), UtilDefinesVariadicError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), UtilDefinesVariadicError> {
        if !self.lifecycle.can_transition_to(next) { return Err(UtilDefinesVariadicError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), UtilDefinesVariadicError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), UtilDefinesVariadicError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), UtilDefinesVariadicError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(UtilDefinesVariadicError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), UtilDefinesVariadicError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

/// _VA_ELEM<n>: is `v` equal to any of the following elements?
pub fn va_elem<T:PartialEq>(v:&T, elems:&[T])->bool{ elems.iter().any(|e| e==v) }
#[macro_export] macro_rules! va_elem { ($v:expr, $($e:expr),+ $(,)?) => { [$($e),+].iter().any(|e| e==&$v) }; }
pub const VA_ELEM_MAX_ARITY: usize = 17;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = UtilDefinesVariadic::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::VaElem).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::VaElem), Err(UtilDefinesVariadicError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { assert!(va_elem(&2,&[1,2,3])); assert!(!va_elem(&9,&[1,2,3])); assert_eq!(VA_ELEM_MAX_ARITY,17); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_utildefines_variadic.hh");
        assert_eq!(ORIGINAL_LINES, 38);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
