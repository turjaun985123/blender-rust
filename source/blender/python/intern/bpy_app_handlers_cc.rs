//! Conversion of upstream Blender file `source/blender/python/intern/bpy_app_handlers.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_app_handlers.cc";
pub const ORIGINAL_LINES: u32 = 555;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); BKE callback registry (BKE_callback_add) and RNA pointer wrapping";

pub const STRUCT_NAME: &str = "bpy.app.handlers";
pub const PERSISTENT_ID: &str = "_bpy_persistent"; // PERMINENT_CB_ID in upstream
pub const APP_CB_OTHER_FIELDS: usize = 1;
/// Handler lists in `app_cb_info_fields` order; last field is `persistent`.
pub const FIELDS: &[&str] = &[
    "frame_change_pre", "frame_change_post", "render_pre", "render_post", "render_write",
    "render_stats", "render_init", "render_complete", "render_cancel", "load_pre", "load_post",
    "load_post_fail", "save_pre", "save_post", "save_post_fail", "undo_pre", "undo_post",
    "redo_pre", "redo_post", "depsgraph_update_pre", "depsgraph_update_post", "version_update",
    "load_factory_preferences_post", "load_factory_startup_post", "xr_session_start_pre",
    "annotation_pre", "annotation_post", "object_bake_pre", "object_bake_complete",
    "object_bake_cancel", "composite_pre", "composite_post", "composite_cancel",
    "animation_playback_pre", "animation_playback_post", "translation_update_post",
    "_extension_repos_update_pre", "_extension_repos_update_post", "_extension_repos_sync",
    "_extension_repos_files_clear", "blend_import_pre", "blend_import_post", "exit_pre",
    "persistent",
];
/// `BKE_CB_EVT_TOT`: every field except the trailing `persistent` decorator.
pub const CB_EVT_TOT: usize = FIELDS.len() - APP_CB_OTHER_FIELDS;
pub const N_IN_SEQUENCE: usize = CB_EVT_TOT;
pub const FRAME_CHANGE_PRE: usize = 0;
pub const FRAME_CHANGE_POST: usize = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handler {
    pub id: u64,
    pub is_function: bool,
    pub arg_count: usize,
    /// Marked via `@bpy.app.handlers.persistent` (dict carries PERSISTENT_ID).
    pub persistent: bool,
}
/// `bpy_app_handlers_persistent_new`: only functions may be marked.
pub fn mark_persistent(handler: &mut Handler) -> Result<(), String> {
    if !handler.is_function {
        return Err("bpy.app.handlers.persistent expected a function".to_string());
    }
    handler.persistent = true;
    Ok(())
}

#[derive(Clone, Debug, Default)]
pub struct AppHandlers { pub lists: Vec<Vec<Handler>> }
impl AppHandlers {
    pub fn new() -> Self { Self { lists: vec![Vec::new(); CB_EVT_TOT] } }
    pub fn field_index(name: &str) -> Option<usize> {
        FIELDS[..CB_EVT_TOT].iter().position(|f| *f == name)
    }
    /// `BPY_app_handlers_reset`: all, or only non-persistent handlers.
    pub fn reset(&mut self, do_all: bool) {
        for list in &mut self.lists {
            if do_all { list.clear(); } else { list.retain(|h| h.persistent); }
        }
    }
    /// `BPY_app_handlers_frame_change_identity`: None when no frame-change
    /// handlers; otherwise a hash of both lists (sizes + identities).
    pub fn frame_change_identity(&self, python_initialized: bool) -> Option<u64> {
        if !python_initialized { return None; }
        let (pre, post) = (&self.lists[FRAME_CHANGE_PRE], &self.lists[FRAME_CHANGE_POST]);
        if pre.is_empty() && post.is_empty() { return None; }
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for h in pre.iter().chain(post.iter()) {
            hash = (hash ^ h.id).wrapping_mul(0x0000_0100_0000_01b3);
        }
        Some(hash ^ ((pre.len() as u64) << 32) ^ post.len() as u64)
    }
}

/// `choose_arguments`: 1-arg functions get the single-arg tuple, else both.
pub fn choose_arguments(handler: &Handler) -> usize {
    if handler.is_function && handler.arg_count == 1 { 1 } else { 2 }
}
/// Argument tuples built by the generic callback: two slots padded with
/// None; the single tuple holds the first pointer or None.
pub fn build_arguments(pointers: &[Option<String>]) -> ([Option<String>; 2], [Option<String>; 1]) {
    let first = pointers.first().cloned().flatten();
    let second = pointers.get(1).cloned().flatten();
    ([first.clone(), second], [first])
}
/// `bpy_app_generic_callback` dispatch over one list. The callback returns
/// true when it removed itself; appending during iteration is supported,
/// removing others is warned about upstream (recorded in `warnings`).
pub fn generic_callback(
    list: &mut Vec<Handler>,
    pointers: &[Option<String>],
    mut call: impl FnMut(&Handler, &[Option<String>]) -> Result<bool, String>,
) -> Vec<String> {
    let mut errors = Vec::new();
    if list.is_empty() { return errors; }
    let (args_all, args_single) = build_arguments(pointers);
    let mut pos = 0usize;
    while pos < list.len() {
        let handler = list[pos].clone();
        let args: &[Option<String>] = if choose_arguments(&handler) == 1 {
            &args_single
        } else { &args_all };
        match call(&handler, args) {
            Ok(true) => { list.remove(pos); continue; }
            Ok(false) => {}
            Err(_) => errors.push(format!("Error in bpy.app.handlers[{}]:", pos)),
        }
        pos += 1;
    }
    errors
}
#[cfg(test)]
mod tests {
    use super::*;
    fn h(id: u64, persistent: bool) -> Handler {
        Handler { id, is_function: true, arg_count: 1, persistent }
    }
    #[test] fn fields() {
        assert_eq!(FIELDS.len(), 45);
        assert_eq!(CB_EVT_TOT, 44);
        assert_eq!(AppHandlers::field_index("exit_pre"), Some(43));
        assert_eq!(AppHandlers::field_index("persistent"), None);
    }
    #[test] fn reset_keeps_persistent() {
        let mut a = AppHandlers::new();
        a.lists[0] = vec![h(1, true), h(2, false)];
        assert!(a.frame_change_identity(true).is_some());
        a.reset(false);
        assert_eq!(a.lists[0].len(), 1);
        a.reset(true);
        assert!(a.frame_change_identity(true).is_none());
        assert!(a.frame_change_identity(false).is_none());
    }
    #[test] fn dispatch_self_removal() {
        let mut list = vec![h(1, false), h(2, false)];
        let errs = generic_callback(&mut list, &[Some("Scene".into())], |handler, args| {
            assert_eq!(args.len(), 1);
            Ok(handler.id == 1)
        });
        assert!(errs.is_empty());
        assert_eq!(list.len(), 1);
    }
}
