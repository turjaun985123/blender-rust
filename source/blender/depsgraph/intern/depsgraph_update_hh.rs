//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_update.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_update.hh";
pub const ORIGINAL_LINES: usize = 23;
pub const STATUS: &str = "written";

/// Context handed to editor update callbacks (duplicated locally).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EditorUpdateContext {
    pub graph_id: u64,
    pub time_changed: bool,
}
pub type IdIndex = usize;

/// Callbacks the editor layer installs so depsgraph tagging can refresh
/// editor state. Either callback may be absent.
#[derive(Default)]
pub struct EditorUpdateCallbacks {
    pub on_id_update: Option<Box<dyn FnMut(&EditorUpdateContext, IdIndex)>>,
    pub on_scene_update: Option<Box<dyn FnMut(&EditorUpdateContext, bool)>>,
}
impl EditorUpdateCallbacks {
    pub fn deg_editors_id_update(&mut self, ctx: &EditorUpdateContext, id: IdIndex) {
        if let Some(cb) = self.on_id_update.as_mut() { cb(ctx, id); }
    }
    pub fn deg_editors_scene_update(&mut self, ctx: &EditorUpdateContext, updated: bool) {
        if let Some(cb) = self.on_scene_update.as_mut() { cb(ctx, updated); }
    }
    pub fn has_any(&self) -> bool {
        self.on_id_update.is_some() || self.on_scene_update.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[test]
    fn callbacks_fire_when_set() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let s = seen.clone();
        let mut cbs = EditorUpdateCallbacks {
            on_id_update: Some(Box::new(move |_ctx, id| s.borrow_mut().push(id))),
            on_scene_update: None,
        };
        let ctx = EditorUpdateContext::default();
        cbs.deg_editors_id_update(&ctx, 42);
        cbs.deg_editors_scene_update(&ctx, true);
        assert_eq!(*seen.borrow(), vec![42]);
        assert!(cbs.has_any());
    }
}
