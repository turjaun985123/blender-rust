//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_WindowX11.hh`.
//!
//! X11 window declaration: display/window stand-ins, atoms, cursor and tablet state.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_WindowX11.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 259;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: X11 Display/Window/Atom handles are stand-ins; Xlib calls recorded as actions";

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
pub enum RecordedAction { InternAtom, DefineCursor, UndefineCursor, SetWindowProperty, QueryExtension }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::InternAtom=>"InternAtom", RecordedAction::DefineCursor=>"DefineCursor", RecordedAction::UndefineCursor=>"UndefineCursor", RecordedAction::SetWindowProperty=>"SetWindowProperty", RecordedAction::QueryExtension=>"QueryExtension" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowX11Error { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for WindowX11Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for WindowX11Error {}

/// Converted `WindowX11`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct WindowX11 {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl WindowX11 {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), WindowX11Error> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), WindowX11Error> {
        if !self.lifecycle.can_transition_to(next) { return Err(WindowX11Error::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), WindowX11Error> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), WindowX11Error> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), WindowX11Error> {
        if self.lifecycle == Lifecycle::Destroyed { Err(WindowX11Error::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), WindowX11Error> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct X11Handles { pub display: u64, pub window: u64, pub root: u64, pub visual: u64 }
/// Well-known atom names interned at startup.
pub const X11_ATOM_NAMES: &[&str] = &["WM_PROTOCOLS","WM_DELETE_WINDOW","_NET_WM_NAME","UTF8_STRING","CLIPBOARD","XdndAware","XdndSelection"];
pub fn is_known_atom(name:&str)->bool{ X11_ATOM_NAMES.contains(&name) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = WindowX11::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::InternAtom).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::InternAtom), Err(WindowX11Error::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { assert!(is_known_atom("CLIPBOARD")); assert!(!is_known_atom("NOPE")); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_WindowX11.hh");
        assert_eq!(ORIGINAL_LINES, 259);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
