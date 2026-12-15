//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_callbacks.hh` (commit 7d892b4e).
//! Application handler callbacks (frame change, render, load, ...).
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_callbacks.hh";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written-partial: PointerRNA reduced to a typed pointer stand-in; registry thread-local";

use std::cell::RefCell;
/// Callback event (upstream `eCbEvent`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum CbEvent {
    FrameChangePre, FrameChangePost, RenderPre, RenderPost, RenderWrite,
    RenderStats, RenderInit, RenderComplete, RenderCancel, LoadPre,
    LoadPost, LoadPostFail, SavePre, SavePost, SavePostFail, UndoPre,
    UndoPost, RedoPre, RedoPost, DepsgraphUpdatePre, DepsgraphUpdatePost,
    VersionUpdate, LoadFactoryUserdefPost, LoadFactoryStartupPost,
    XrSessionStartPre, AnnotationPre, AnnotationPost, ObjectBakePre,
    ObjectBakeComplete, ObjectBakeCancel, CompositePre, CompositePost,
    CompositeCancel, AnimationPlaybackPre, AnimationPlaybackPost,
    TranslationUpdatePost, ExtensionReposUpdatePre, ExtensionReposUpdatePost,
    ExtensionReposSync, ExtensionReposFilesClear, BlendImportPre,
    BlendImportPost, ExitPre,
}
pub const BKE_CB_EVT_TOT: usize = 44;
impl CbEvent {
    pub const ALL: [CbEvent; BKE_CB_EVT_TOT] = [
        Self::FrameChangePre, Self::FrameChangePost, Self::RenderPre, Self::RenderPost,
        Self::RenderWrite, Self::RenderStats, Self::RenderInit, Self::RenderComplete,
        Self::RenderCancel, Self::LoadPre, Self::LoadPost, Self::LoadPostFail,
        Self::SavePre, Self::SavePost, Self::SavePostFail, Self::UndoPre,
        Self::UndoPost, Self::RedoPre, Self::RedoPost, Self::DepsgraphUpdatePre,
        Self::DepsgraphUpdatePost, Self::VersionUpdate, Self::LoadFactoryUserdefPost,
        Self::LoadFactoryStartupPost, Self::XrSessionStartPre, Self::AnnotationPre,
        Self::AnnotationPost, Self::ObjectBakePre, Self::ObjectBakeComplete,
        Self::ObjectBakeCancel, Self::CompositePre, Self::CompositePost,
        Self::CompositeCancel, Self::AnimationPlaybackPre, Self::AnimationPlaybackPost,
        Self::TranslationUpdatePost, Self::ExtensionReposUpdatePre,
        Self::ExtensionReposUpdatePost, Self::ExtensionReposSync,
        Self::ExtensionReposFilesClear, Self::BlendImportPre, Self::BlendImportPost,
        Self::ExitPre,
    ];
}
#[derive(Clone, Debug, Default)]
pub struct Main { pub filepath: String }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Id { pub name: String }
#[derive(Clone, Debug, Default)]
pub struct Depsgraph { pub frame_current: f32 }
/// RNA pointer stand-in: type name plus optional payload.
#[derive(Clone, Debug, PartialEq)]
pub enum PointerRna {
    Id(Id),
    Depsgraph { frame_current: f32 },
    Bool(bool),
    String(String),
    Null,
}
/// One registered callback (upstream `bCallbackFuncStore`).
pub struct BCallbackFuncStore {
    pub func: fn(&Main, &[PointerRna], usize),
    pub arg: usize,
    pub alloc: bool,
}
thread_local! {
    static CALLBACKS: RefCell<Vec<(CbEvent, BCallbackFuncStore)>> = const { RefCell::new(Vec::new()) };
}
pub fn bke_callback_exec(bmain: &Main, pointers: &[PointerRna], evt: CbEvent) {
    CALLBACKS.with(|c| {
        for (event, store) in c.borrow().iter() {
            if *event == evt { (store.func)(bmain, pointers, store.arg); }
        }
    });
}
pub fn bke_callback_exec_null(bmain: &Main, evt: CbEvent) {
    bke_callback_exec(bmain, &[], evt);
}
pub fn bke_callback_exec_id(bmain: &Main, id: &Id, evt: CbEvent) {
    bke_callback_exec(bmain, &[PointerRna::Id(id.clone())], evt);
}
pub fn bke_callback_exec_id_depsgraph(bmain: &Main, id: &Id, depsgraph: &Depsgraph, evt: CbEvent) {
    bke_callback_exec(bmain, &[
        PointerRna::Id(id.clone()),
        PointerRna::Depsgraph { frame_current: depsgraph.frame_current },
    ], evt);
}
pub fn bke_callback_exec_boolean(bmain: &Main, value: bool, evt: CbEvent) {
    bke_callback_exec(bmain, &[PointerRna::Bool(value)], evt);
}
pub fn bke_callback_exec_string(bmain: &Main, string: &str, evt: CbEvent) {
    bke_callback_exec(bmain, &[PointerRna::String(string.to_owned())], evt);
}
pub fn bke_callback_add(funcstore: BCallbackFuncStore, evt: CbEvent) {
    CALLBACKS.with(|c| c.borrow_mut().push((evt, funcstore)));
}
/// Remove callbacks for `evt` whose function and arg match `funcstore`.
pub fn bke_callback_remove(funcstore: &BCallbackFuncStore, evt: CbEvent) {
    CALLBACKS.with(|c| c.borrow_mut().retain(|(event, store)| {
        !(*event == evt && store.func as usize == funcstore.func as usize && store.arg == funcstore.arg)
    }));
}
pub fn bke_callback_global_init() {
    CALLBACKS.with(|c| c.borrow_mut().clear());
}
pub fn bke_callback_global_finalize() {
    CALLBACKS.with(|c| c.borrow_mut().clear());
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static SEEN: AtomicUsize = AtomicUsize::new(0);
    fn on_frame(_m: &Main, pointers: &[PointerRna], arg: usize) {
        SEEN.fetch_add(pointers.len() + arg, Ordering::SeqCst);
    }
    #[test]
    fn exec_and_remove() {
        bke_callback_global_init();
        assert_eq!(CbEvent::ALL.len(), BKE_CB_EVT_TOT);
        bke_callback_add(BCallbackFuncStore { func: on_frame, arg: 10, alloc: false },
            CbEvent::FrameChangePost);
        let main = Main::default();
        bke_callback_exec_id(&main, &Id { name: "OBCube".into() }, CbEvent::FrameChangePost);
        assert_eq!(SEEN.load(Ordering::SeqCst), 11);
        bke_callback_remove(&BCallbackFuncStore { func: on_frame, arg: 10, alloc: false },
            CbEvent::FrameChangePost);
        bke_callback_exec_null(&main, CbEvent::FrameChangePost);
        assert_eq!(SEEN.load(Ordering::SeqCst), 11);
        bke_callback_global_finalize();
    }
}
