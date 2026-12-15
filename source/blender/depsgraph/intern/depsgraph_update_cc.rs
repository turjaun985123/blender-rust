//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_update.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_update.cc";
pub const ORIGINAL_LINES: usize = 42;
pub const STATUS: &str = "written";

use std::sync::Mutex;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EditorUpdateContext {
    pub graph_id: u64,
    pub time_changed: bool,
}
pub type IdIndex = usize;
pub type EditorUpdateIdCb = fn(&EditorUpdateContext, IdIndex);
pub type EditorUpdateSceneCb = fn(&EditorUpdateContext, bool);

struct CallbackSlots {
    id_cb: Option<EditorUpdateIdCb>,
    scene_cb: Option<EditorUpdateSceneCb>,
}
static CALLBACKS: Mutex<CallbackSlots> =
    Mutex::new(CallbackSlots { id_cb: None, scene_cb: None });

/// Install (or clear, with `None`) the editor update callbacks.
pub fn deg_editors_set_update_cb(
    id_func: Option<EditorUpdateIdCb>,
    scene_func: Option<EditorUpdateSceneCb>,
) {
    let mut slots = CALLBACKS.lock().unwrap();
    slots.id_cb = id_func;
    slots.scene_cb = scene_func;
}
pub fn deg_editors_id_update(ctx: &EditorUpdateContext, id: IdIndex) {
    let cb = CALLBACKS.lock().unwrap().id_cb;
    if let Some(cb) = cb { cb(ctx, id); }
}
pub fn deg_editors_scene_update(ctx: &EditorUpdateContext, updated: bool) {
    let cb = CALLBACKS.lock().unwrap().scene_cb;
    if let Some(cb) = cb { cb(ctx, updated); }
}
pub fn editors_callbacks_installed() -> (bool, bool) {
    let slots = CALLBACKS.lock().unwrap();
    (slots.id_cb.is_some(), slots.scene_cb.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static ID_CALLS: AtomicUsize = AtomicUsize::new(0);
    static SCENE_CALLS: AtomicUsize = AtomicUsize::new(0);
    fn on_id(_ctx: &EditorUpdateContext, _id: IdIndex) {
        ID_CALLS.fetch_add(1, Ordering::SeqCst);
    }
    fn on_scene(_ctx: &EditorUpdateContext, _updated: bool) {
        SCENE_CALLS.fetch_add(1, Ordering::SeqCst);
    }
    #[test]
    fn set_and_dispatch() {
        let ctx = EditorUpdateContext::default();
        deg_editors_set_update_cb(None, None);
        deg_editors_id_update(&ctx, 1);
        assert_eq!(editors_callbacks_installed(), (false, false));
        deg_editors_set_update_cb(Some(on_id), Some(on_scene));
        deg_editors_id_update(&ctx, 1);
        deg_editors_scene_update(&ctx, true);
        assert!(ID_CALLS.load(Ordering::SeqCst) >= 1);
        assert!(SCENE_CALLS.load(Ordering::SeqCst) >= 1);
        deg_editors_set_update_cb(None, None);
    }
}
