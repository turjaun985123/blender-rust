//! Workspace listener: validates the stored viewer path on notifiers.
//! Original logic re-expressed over stand-ins; no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/workspace_listen.cc";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written-partial: live bContext/Geometry Nodes viewer update and WM notifier dispatch omitted";

/// Result of checking whether the active Geometry Nodes viewer is still valid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewerUpdateResult { StillActive, Updated, NotActive }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewerPath { pub elements: Vec<String> }
impl ViewerPath {
    pub fn is_empty(&self) -> bool { self.elements.is_empty() }
    pub fn clear(&mut self) { self.elements.clear(); }
    pub fn push(&mut self, e: impl Into<String>) { self.elements.push(e.into()); }
}

#[derive(Clone, Debug, Default)]
pub struct WorkSpace { pub name: String, pub viewer_path: ViewerPath }

/// Notifier categories relevant here (NC_VIEWER_PATH in upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotifierCategory { ViewerPath, Other(u32) }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notifier { pub category: NotifierCategory }

/// Outcome of `validate_viewer_paths`, mirroring the upstream switch:
/// empty path and StillActive are silent; Updated keeps the (mutated) path
/// and notifies; NotActive clears the path and notifies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidateOutcome { NoChange, UpdatedAndNotify, ClearedAndNotify }

pub fn validate_viewer_paths<F>(workspace: &mut WorkSpace, update: F) -> ValidateOutcome
where F: FnOnce(&mut ViewerPath) -> ViewerUpdateResult {
    if workspace.viewer_path.is_empty() { return ValidateOutcome::NoChange; }
    match update(&mut workspace.viewer_path) {
        ViewerUpdateResult::StillActive => ValidateOutcome::NoChange,
        ViewerUpdateResult::Updated => ValidateOutcome::UpdatedAndNotify,
        ViewerUpdateResult::NotActive => {
            workspace.viewer_path.clear();
            ValidateOutcome::ClearedAndNotify
        }
    }
}

/// `ED_workspace_do_listen`: note content is ignored upstream; validation
/// always runs so the workspace path is ground truth before other editors.
pub fn ed_workspace_do_listen<F>(
    workspace: Option<&mut WorkSpace>,
    _note: Option<&Notifier>,
    update: F,
    notifiers: &mut Vec<Notifier>,
) -> ValidateOutcome
where F: FnOnce(&mut ViewerPath) -> ViewerUpdateResult {
    let Some(ws) = workspace else { return ValidateOutcome::NoChange };
    let outcome = validate_viewer_paths(ws, update);
    if outcome != ValidateOutcome::NoChange {
        notifiers.push(Notifier { category: NotifierCategory::ViewerPath });
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ws() -> WorkSpace { let mut w = WorkSpace::default(); w.viewer_path.push("Node"); w }
    #[test] fn empty_path_skips_update() {
        let mut w = WorkSpace::default();
        assert_eq!(validate_viewer_paths(&mut w, |_| panic!("must not run")), ValidateOutcome::NoChange);
    }
    #[test] fn still_active_silent() {
        let mut w = ws(); let mut n = Vec::new();
        assert_eq!(ed_workspace_do_listen(Some(&mut w), None, |_| ViewerUpdateResult::StillActive, &mut n), ValidateOutcome::NoChange);
        assert!(n.is_empty()); assert!(!w.viewer_path.is_empty());
    }
    #[test] fn not_active_clears_and_notifies() {
        let mut w = ws(); let mut n = Vec::new();
        assert_eq!(ed_workspace_do_listen(Some(&mut w), None, |_| ViewerUpdateResult::NotActive, &mut n), ValidateOutcome::ClearedAndNotify);
        assert!(w.viewer_path.is_empty()); assert_eq!(n.len(), 1);
    }
    #[test] fn updated_keeps_path_and_notifies() {
        let mut w = ws(); let mut n = Vec::new();
        let out = ed_workspace_do_listen(Some(&mut w), None,
            |p| { p.push("Viewer"); ViewerUpdateResult::Updated }, &mut n);
        assert_eq!(out, ValidateOutcome::UpdatedAndNotify);
        assert_eq!(w.viewer_path.elements.len(), 2); assert_eq!(n.len(), 1);
    }
    #[test] fn no_workspace_no_change() {
        let mut n = Vec::new();
        assert_eq!(ed_workspace_do_listen(None, None, |_| ViewerUpdateResult::Updated, &mut n), ValidateOutcome::NoChange);
    }
}
