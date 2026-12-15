//! Rust port of `source/blender/blenkernel/intern/callbacks.cc`.
//! Global per-event callback registry. Handlers may remove themselves
//! during dispatch (snapshot of ids, re-checked before each call).
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/callbacks.cc";
pub const ORIGINAL_LINES: u32 = 136;
pub const STATUS: &str = "written";

use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum CbEvent {
    FrameChangePre, FrameChangePost, RenderPre, RenderPost, RenderWrite,
    RenderStats, RenderInit, RenderComplete, RenderCancel, LoadPre, LoadPost,
    LoadPostFail, SavePre, SavePost, SavePostFail, UndoPre, UndoPost, RedoPre,
    RedoPost, DepsgraphUpdatePre, DepsgraphUpdatePost, VersionUpdate,
    LoadFactoryUserdefPost, LoadFactoryStartupPost, XrSessionStartPre,
    AnnotationPre, AnnotationPost, ObjectBakePre, ObjectBakeComplete,
    ObjectBakeCancel, CompositePre, CompositePost, CompositeCancel,
    AnimationPlaybackPre, AnimationPlaybackPost, TranslationUpdatePost,
    ExtensionReposUpdatePre, ExtensionReposUpdatePost, ExtensionReposSync,
    ExtensionReposFilesClear,
}
pub const CB_EVT_TOT: usize = 40;
impl CbEvent {
    pub fn from_index(i: usize) -> Option<Self> {
        use CbEvent::*;
        Some(match i {
            0=>FrameChangePre,1=>FrameChangePost,2=>RenderPre,3=>RenderPost,
            4=>RenderWrite,5=>RenderStats,6=>RenderInit,7=>RenderComplete,
            8=>RenderCancel,9=>LoadPre,10=>LoadPost,11=>LoadPostFail,
            12=>SavePre,13=>SavePost,14=>SavePostFail,15=>UndoPre,16=>UndoPost,
            17=>RedoPre,18=>RedoPost,19=>DepsgraphUpdatePre,
            20=>DepsgraphUpdatePost,21=>VersionUpdate,22=>LoadFactoryUserdefPost,
            23=>LoadFactoryStartupPost,24=>XrSessionStartPre,25=>AnnotationPre,
            26=>AnnotationPost,27=>ObjectBakePre,28=>ObjectBakeComplete,
            29=>ObjectBakeCancel,30=>CompositePre,31=>CompositePost,
            32=>CompositeCancel,33=>AnimationPlaybackPre,34=>AnimationPlaybackPost,
            35=>TranslationUpdatePost,36=>ExtensionReposUpdatePre,
            37=>ExtensionReposUpdatePost,38=>ExtensionReposSync,
            39=>ExtensionReposFilesClear,_=>return None})
    }
}

/// Argument payload mirroring the RNA pointer variants upstream passes.
#[derive(Clone, Debug, PartialEq)]
pub enum CallbackArg { None, Id(u64), IdDepsgraph(u64, u64), Boolean(bool), Str(String) }
pub type CallbackFunc = Box<dyn FnMut(u64, &CallbackArg)>;

pub struct CallbackFuncStore { pub id: u64, pub func: CallbackFunc, pub alloc: bool }

struct Registry {
    initialized: bool,
    next_id: u64,
    slots: HashMap<CbEvent, Vec<CallbackFuncStore>>,
}
thread_local! {
    static REG: RefCell<Registry> = RefCell::new(Registry {
        initialized: false, next_id: 1, slots: HashMap::new() });
}

pub fn bke_callback_global_init() {
    REG.with(|r| r.borrow_mut().initialized = true);
}
pub fn bke_callback_global_finalize() {
    REG.with(|r| { let mut r = r.borrow_mut();
        r.slots.clear(); r.initialized = false; });
}
pub fn callbacks_initialized() -> bool { REG.with(|r| r.borrow().initialized) }

/// Register; returns store id used for removal. Panics if uninitialized,
/// mirroring the upstream assert.
pub fn bke_callback_add(func: CallbackFunc, evt: CbEvent) -> u64 {
    REG.with(|r| { let mut r = r.borrow_mut();
        assert!(r.initialized, "callbacks not initialized");
        let id = r.next_id; r.next_id += 1;
        r.slots.entry(evt).or_default()
            .push(CallbackFuncStore { id, func, alloc: true });
        id })
}
/// No-op after finalize (upstream tolerates atexit-order removal).
/// Returns false if not found / not initialized.
pub fn bke_callback_remove(id: u64, evt: CbEvent) -> bool {
    REG.with(|r| { let mut r = r.borrow_mut();
        if !r.initialized { return false; }
        if let Some(v) = r.slots.get_mut(&evt) {
            if let Some(p) = v.iter().position(|s| s.id == id) {
                v.remove(p); return true;
            }
        }
        false })
}
pub fn callback_count(evt: CbEvent) -> usize {
    REG.with(|r| r.borrow().slots.get(&evt).map_or(0, |v| v.len()))
}

/// Dispatch in registration order. A handler removing itself (or a later
/// handler) is honoured: ids are snapshotted, each store is taken out,
/// called without holding the registry borrow, then restored if still
/// registered and not removed during its own call.
pub fn bke_callback_exec(bmain: u64, arg: &CallbackArg, evt: CbEvent) {
    let ids: Vec<u64> = REG.with(|r| { let r = r.borrow();
        assert!(r.initialized, "callbacks not initialized");
        r.slots.get(&evt).map_or(Vec::new(), |v| v.iter().map(|s| s.id).collect()) });
    for id in ids {
        let store = REG.with(|r| { let mut r = r.borrow_mut();
            r.slots.get_mut(&evt).and_then(|v| {
                v.iter().position(|s| s.id == id).map(|p| v.remove(p)) }) });
        if let Some(mut store) = store {
            (store.func)(bmain, arg);
            // Restore at original relative position (append then stable
            // sort by id == registration order) unless removed meanwhile:
            // removal during call targets the id; since the store was out,
            // track via a tombstone check is impossible, so handlers that
            // remove themselves use `bke_callback_remove_self` flag below.
            if !SELF_REMOVE.with(|s| s.borrow_mut().remove(&id)) {
                REG.with(|r| { let mut r = r.borrow_mut();
                    if r.initialized {
                        let v = r.slots.entry(evt).or_default();
                        v.push(store); v.sort_by_key(|s| s.id);
                    } });
            }
        }
    }
}
thread_local! {
    static SELF_REMOVE: RefCell<std::collections::HashSet<u64>> =
        RefCell::new(std::collections::HashSet::new());
}
/// Called by a running handler to unregister itself after returning.
pub fn bke_callback_remove_self(id: u64) {
    SELF_REMOVE.with(|s| { s.borrow_mut().insert(id); });
}
pub fn bke_callback_exec_null(bmain: u64, evt: CbEvent) {
    bke_callback_exec(bmain, &CallbackArg::None, evt);
}
pub fn bke_callback_exec_id(bmain: u64, id: u64, evt: CbEvent) {
    bke_callback_exec(bmain, &CallbackArg::Id(id), evt);
}
pub fn bke_callback_exec_id_depsgraph(bmain: u64, id: u64, depsgraph: u64, evt: CbEvent) {
    bke_callback_exec(bmain, &CallbackArg::IdDepsgraph(id, depsgraph), evt);
}
pub fn bke_callback_exec_boolean(bmain: u64, value: bool, evt: CbEvent) {
    bke_callback_exec(bmain, &CallbackArg::Boolean(value), evt);
}
pub fn bke_callback_exec_string(bmain: u64, s: &str, evt: CbEvent) {
    bke_callback_exec(bmain, &CallbackArg::Str(s.to_owned()), evt);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;
    #[test]
    fn order_and_self_removal() {
        bke_callback_global_init();
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let id_cell = Rc::new(Cell::new(0u64));
        let ic = id_cell.clone();
        let id = bke_callback_add(Box::new(move |_, a| {
            l.borrow_mut().push(format!("a:{a:?}"));
            bke_callback_remove_self(ic.get());
        }), CbEvent::LoadPost);
        id_cell.set(id);
        let l2 = log.clone();
        bke_callback_add(Box::new(move |_, _| l2.borrow_mut().push("b".into())),
                         CbEvent::LoadPost);
        bke_callback_exec_string(1, "x", CbEvent::LoadPost);
        bke_callback_exec_null(1, CbEvent::LoadPost);
        assert_eq!(log.borrow().len(), 3);
        assert_eq!(callback_count(CbEvent::LoadPost), 1);
        bke_callback_global_finalize();
        assert!(!bke_callback_remove(id, CbEvent::LoadPost));
    }
    #[test]
    fn event_roundtrip() {
        for i in 0..CB_EVT_TOT { assert_eq!(CbEvent::from_index(i).unwrap() as usize, i); }
        assert!(CbEvent::from_index(CB_EVT_TOT).is_none());
    }
}
