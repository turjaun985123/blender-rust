//! Conversion of upstream Blender file `source/blender/python/BPY_extern.hh` (commit 7d892b4e).
//! Python bridge logic over stand-ins; the CPython C-API runtime itself
//! is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/BPY_extern.hh";
pub const ORIGINAL_LINES: u32 = 166;
pub const STATUS: &str =
    "written-partial: CPython C-API runtime (GIL thread save/restore, Py_DECREF, driver expression evaluation, RNA callback/context plumbing, translations pgettext)";

use std::collections::HashMap;

// Forward-declared upstream types, as opaque stand-ins.
macro_rules! opaque {
    ($($name:ident),* $(,)?) => {$(
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub struct $name { pub id: u64 }
    )*};
}
opaque!(
    ARegionType, AnimationEvalContext, ChannelDriver, Id, ListBase, Object,
    PathResolvedRna, Text, BConstraint, BConstraintOb, BConstraintTarget,
    BContext, BContextDataResult, StructRna, WmWindowManager
);

/// `BPy_ThreadStatePtr` (`void*` upstream): saved interpreter state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThreadStatePtr {
    pub id: u64,
    pub gil_held: bool,
}

/// GIL bookkeeping behind `BPY_thread_save`/`BPY_thread_restore`
/// (analogues of `PyEval_SaveThread`/`PyEval_RestoreThread`) and the
/// `BPy_BEGIN/END_ALLOW_THREADS` macro pair.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GilState {
    pub held: bool,
    next_id: u64,
}
impl GilState {
    pub fn new() -> Self {
        Self { held: true, next_id: 1 }
    }
    /// `BPY_thread_save`: release the GIL, return the saved state.
    pub fn thread_save(&mut self) -> ThreadStatePtr {
        let state = ThreadStatePtr { id: self.next_id, gil_held: self.held };
        self.next_id += 1;
        self.held = false;
        state
    }
    /// `BPY_thread_restore`: re-acquire the GIL from a saved state.
    pub fn thread_restore(&mut self, state: ThreadStatePtr) {
        self.held = state.gil_held;
    }
    /// Scoped `BPy_BEGIN_ALLOW_THREADS` … `BPy_END_ALLOW_THREADS`.
    pub fn allow_threads<R>(&mut self, f: impl FnOnce() -> R) -> R {
        let saved = self.thread_save();
        let out = f();
        self.thread_restore(saved);
        out
    }
    /// `BPY_thread_backtrace_print`: safe from anywhere; nothing is
    /// printed without a valid thread state.
    pub fn backtrace_print(&self, frames: &[&str]) -> String {
        if !self.held {
            return String::new();
        }
        frames.iter().map(|f| format!("  {f}\n")).collect()
    }
}

/// Text-block compiled-code cache (`BPY_text_free_code`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextCodeCache {
    pub compiled: HashMap<u64, String>,
}
impl TextCodeCache {
    pub fn store(&mut self, text: Text, code: &str) {
        self.compiled.insert(text.id, code.to_string());
    }
    pub fn free_code(&mut self, text: Text) -> bool {
        self.compiled.remove(&text.id).is_some()
    }
}

/// Module/context bookkeeping: `BPY_modules_update`,
/// `BPY_modules_load_user`, `BPY_context_set/update`,
/// `BPY_context_member_get`, `BPY_context_dict_clear_members_array`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModuleContextState {
    pub main_id: u64,
    pub context: Option<BContext>,
    pub user_modules_loaded: bool,
    pub members: HashMap<String, String>,
}
impl ModuleContextState {
    /// Keep `bpy.data`'s Main pointer current.
    pub fn modules_update(&mut self, main_id: u64) {
        self.main_id = main_id;
    }
    pub fn modules_load_user(&mut self, _context: BContext) {
        self.user_modules_loaded = true;
    }
    /// `BPY_context_set`: context may be null in rare cases.
    pub fn context_set(&mut self, context: Option<BContext>) {
        self.context = context;
    }
    /// `BPY_context_update`: same, while a script runs (file load).
    pub fn context_update(&mut self, context: Option<BContext>) {
        self.context = context;
    }
    pub fn context_member_get(&self, member: &str) -> Option<&str> {
        self.members.get(member).map(|s| s.as_str())
    }
    /// Clear named members from the context dict, but only when the
    /// dict is a copy (differs from the original), mirroring the
    /// upstream guard against overriding `CTX_*_set` values (#66256).
    pub fn context_dict_clear_members(&mut self, is_copy: bool, members: &[&str]) {
        if !is_copy {
            return;
        }
        for member in members {
            self.members.remove(*member);
        }
    }
}

/// Frame-change handler identity + reset (`BPY_app_handlers_*`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppHandlers {
    pub frame_change: Vec<String>,
    pub other: Vec<String>,
}
impl AppHandlers {
    /// Identity hash of the frame-change lists, or `None` when empty.
    pub fn frame_change_identity(&self) -> Option<u64> {
        if self.frame_change.is_empty() {
            return None;
        }
        // FNV-1a over the handler names, order-sensitive.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for name in &self.frame_change {
            for byte in name.bytes().chain(std::iter::once(0)) {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        Some(hash)
    }
    pub fn reset(&mut self, do_all: bool) {
        self.frame_change.clear();
        if do_all {
            self.other.clear();
        }
    }
}

/// Driver namespace (`bpy.app.driver_namespace`): `BPY_driver_reset`
/// drops it (new .blend), `BPY_driver_exit` frees it on exit, and
/// `BPY_driver_exec` recreates it on demand.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriverNamespace {
    pub vars: Option<HashMap<String, f64>>,
    pub exited: bool,
}
impl DriverNamespace {
    pub fn reset(&mut self) {
        self.vars = None;
    }
    pub fn exit(&mut self) {
        self.vars = None;
        self.exited = true;
    }
    /// Evaluate a driver expression stand-in: a variable name, or a
    /// numeric literal; anything else yields 0.0 (upstream reports the
    /// Python error and returns 0).
    pub fn exec(
        &mut self,
        _anim_rna: PathResolvedRna,
        driver: ChannelDriver,
        _driver_orig: ChannelDriver,
        _eval_ctx: AnimationEvalContext,
        expression: &str,
    ) -> f32 {
        let _ = driver;
        let vars = self.vars.get_or_insert_with(HashMap::new);
        if let Some(value) = vars.get(expression.trim()) {
            return *value as f32;
        }
        expression.trim().parse::<f64>().unwrap_or(0.0) as f32
    }
}

/// Refcount ledger behind `BPY_DECREF` / `BPY_DECREF_RNA_INVALIDATE` /
/// `BPY_id_release` / `BPY_free_srna_pytype`: each decref acquires the
/// GIL upstream; here counts and invalidation are tracked explicitly.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefLedger {
    pub counts: HashMap<u64, i64>,
    pub invalidated: Vec<u64>,
    pub freed_srna_pytypes: Vec<u64>,
}
impl RefLedger {
    pub fn incref(&mut self, pyob: u64) {
        *self.counts.entry(pyob).or_insert(0) += 1;
    }
    /// Returns true when the count reached zero (object freed).
    pub fn decref(&mut self, pyob: u64) -> bool {
        let count = self.counts.entry(pyob).or_insert(0);
        *count -= 1;
        *count <= 0
    }
    pub fn decref_rna_invalidate(&mut self, pyob: u64) -> bool {
        self.invalidated.push(pyob);
        self.decref(pyob)
    }
    pub fn id_release(&mut self, id: Id) -> bool {
        self.decref(id.id)
    }
    pub fn free_srna_pytype(&mut self, srna: StructRna) {
        self.freed_srna_pytypes.push(srna.id);
    }
}

/// Python keywords for `BPY_string_is_keyword` (avoids duplicating the
/// keyword list at call sites).
pub const PYTHON_KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break",
    "class", "continue", "def", "del", "elif", "else", "except", "finally",
    "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal",
    "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];
pub fn string_is_keyword(s: &str) -> bool {
    PYTHON_KEYWORDS.contains(&s)
}

/// `BPY_python_current_file_and_line`: `filename.py:123` formatting.
pub fn current_file_and_line(file: Option<&str>, line: Option<u32>) -> Option<String> {
    match (file, line) {
        (Some(file), Some(line)) => Some(format!("{file}:{line}")),
        _ => None,
    }
}

/// RNA callback registries (`BPY_callback_screen_free`,
/// `BPY_callback_wm_free`): freeing drops every callback owned by the
/// region type / window manager.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CallbackRegistry {
    pub screen: HashMap<u64, Vec<String>>,
    pub wm: HashMap<u64, Vec<String>>,
}
impl CallbackRegistry {
    pub fn screen_free(&mut self, art: ARegionType) -> usize {
        self.screen.remove(&art.id).map(|v| v.len()).unwrap_or(0)
    }
    pub fn wm_free(&mut self, wm: WmWindowManager) -> usize {
        self.wm.remove(&wm.id).map(|v| v.len()).unwrap_or(0)
    }
}

/// `BPY_app_translations_py_pgettext` (WITH_INTERNATIONAL): look up
/// `(msgctxt, msgid)`, falling back to the untranslated `msgid` only
/// when a translation table entry exists upstream — `None` otherwise,
/// so callers can distinguish "no translation".
pub fn translations_pgettext(
    table: &HashMap<(String, String), String>,
    msgctxt: &str,
    msgid: &str,
) -> Option<String> {
    table.get(&(msgctxt.to_string(), msgid.to_string())).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gil_save_restore_and_allow_threads() {
        let mut gil = GilState::new();
        let saved = gil.thread_save();
        assert!(!gil.held);
        assert_eq!(gil.backtrace_print(&["f"]), "");
        gil.thread_restore(saved);
        assert!(gil.held);
        let out = gil.allow_threads(|| 42);
        assert_eq!(out, 42);
        assert!(gil.held);
    }
    #[test]
    fn context_members_clear_only_copies() {
        let mut state = ModuleContextState::default();
        state.members.insert("active_object".into(), "Cube".into());
        state.context_dict_clear_members(false, &["active_object"]);
        assert!(state.context_member_get("active_object").is_some());
        state.context_dict_clear_members(true, &["active_object"]);
        assert!(state.context_member_get("active_object").is_none());
        state.context_set(None);
        assert_eq!(state.context, None);
    }
    #[test]
    fn handlers_driver_and_refs() {
        let mut handlers = AppHandlers::default();
        assert_eq!(handlers.frame_change_identity(), None);
        handlers.frame_change.push("on_frame".into());
        let id1 = handlers.frame_change_identity();
        assert!(id1.is_some());
        handlers.reset(false);
        assert_eq!(handlers.frame_change_identity(), None);

        let mut driver = DriverNamespace::default();
        let (rna, drv, ctx) = (PathResolvedRna::default(), ChannelDriver::default(), AnimationEvalContext::default());
        assert_eq!(driver.exec(rna, drv, drv, ctx, "2.5"), 2.5);
        assert_eq!(driver.exec(rna, drv, drv, ctx, "missing"), 0.0);
        driver.reset();
        assert!(driver.vars.is_none());

        let mut refs = RefLedger::default();
        refs.incref(9);
        assert!(refs.decref_rna_invalidate(9));
        assert_eq!(refs.invalidated, vec![9]);
    }
    #[test]
    fn keywords_and_location() {
        assert!(string_is_keyword("lambda"));
        assert!(!string_is_keyword("bpy"));
        assert_eq!(
            current_file_and_line(Some("addon.py"), Some(123)).as_deref(),
            Some("addon.py:123")
        );
        assert_eq!(current_file_and_line(None, Some(1)), None);
    }
}
