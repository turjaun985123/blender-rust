//! Translation lookup and per-category gating.
//!
//! `pgettext` resolves a (context, msgid) pair through the message
//! catalog first, then through Python-registered translations; any
//! miss yields the msgid itself. The `translate_do*` family adds the
//! gates: translation only happens on the main thread, and each
//! category (interface, tooltips, reports, new data names) must be
//! enabled in user preferences. Without `WITH_INTERNATIONAL` every
//! gate is closed and strings pass through unchanged.

pub const ORIGINAL_PATH: &str = "source/blender/blentranslation/intern/blt_translation.cc";
pub const ORIGINAL_LINES: u32 = 251;
pub const STATUS: &str = "written";

/// The bpy/RNA spelling of the default context. Detection uses only
/// the first character, for speed.
pub const I18NCONTEXT_DEFAULT_BPYRNA: &str = "*";

/// Preference flag bits (`eUserpref_Translation_Flags` in DNA).
pub const USER_TR_TOOLTIPS: u32 = 1 << 0;
pub const USER_TR_IFACE: u32 = 1 << 1;
pub const USER_TR_REPORTS: u32 = 1 << 2;
pub const USER_TR_NEWDATANAME: u32 = 1 << 8;
/// Default `transopts`: all four categories on.
pub const USER_TR_DEFAULT: u32 =
    USER_TR_TOOLTIPS | USER_TR_IFACE | USER_TR_REPORTS | USER_TR_NEWDATANAME;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TranslateCategory {
    Iface,
    Tooltip,
    Report,
    NewDataname,
}

impl TranslateCategory {
    pub fn user_flag(self) -> u32 {
        match self {
            TranslateCategory::Tooltip => USER_TR_TOOLTIPS,
            TranslateCategory::Iface => USER_TR_IFACE,
            TranslateCategory::Report => USER_TR_REPORTS,
            TranslateCategory::NewDataname => USER_TR_NEWDATANAME,
        }
    }
}

/// Empty context, or one starting with the bpy/RNA marker character,
/// is the default (void) context. Note `""` and the null context are
/// distinct at catalog level; this test normalises both to null.
pub fn is_default_context(msgctxt: &str) -> bool {
    msgctxt.is_empty() || msgctxt.starts_with(I18NCONTEXT_DEFAULT_BPYRNA)
}

/// Normalised context handed to the catalog: `None` for the default
/// context, otherwise the context unchanged.
pub fn normalize_context(msgctxt: &str) -> Option<&str> {
    if is_default_context(msgctxt) {
        None
    } else {
        Some(msgctxt)
    }
}

/// External lookup actions: the `.mo` catalog (domain 0) and the
/// Python translation registry. Either may miss.
pub trait TranslationBackend {
    fn catalog_translate(&self, context: Option<&str>, msgid: &str) -> Option<String>;
    fn python_pgettext(&self, context: Option<&str>, msgid: &str) -> Option<String> {
        let _ = (context, msgid);
        None
    }
}

/// Runtime state the gates read: build switch, main-thread check and
/// the user's `transopts`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TranslateState {
    pub with_international: bool,
    pub with_python: bool,
    pub is_main_thread: bool,
    pub transopts: u32,
}

impl Default for TranslateState {
    fn default() -> Self {
        Self {
            with_international: true,
            with_python: true,
            is_main_thread: true,
            transopts: USER_TR_DEFAULT,
        }
    }
}

impl TranslateState {
    /// Master gate: compiled in and on the main thread.
    pub fn translate(&self) -> bool {
        self.with_international && self.is_main_thread
    }
    pub fn translate_category(&self, category: TranslateCategory) -> bool {
        self.translate() && (self.transopts & category.user_flag()) != 0
    }
    pub fn translate_iface(&self) -> bool {
        self.translate_category(TranslateCategory::Iface)
    }
    pub fn translate_tooltips(&self) -> bool {
        self.translate_category(TranslateCategory::Tooltip)
    }
    pub fn translate_reports(&self) -> bool {
        self.translate_category(TranslateCategory::Report)
    }
    pub fn translate_new_dataname(&self) -> bool {
        self.translate_category(TranslateCategory::NewDataname)
    }
}

/// Raw lookup with fallback chain. Empty msgid never translates;
/// without international support nothing does.
pub fn pgettext(
    state: &TranslateState,
    backend: &dyn TranslationBackend,
    msgctxt: &str,
    msgid: &str,
) -> Option<String> {
    if !state.with_international || msgid.is_empty() {
        return None;
    }
    let context = normalize_context(msgctxt);
    if let Some(hit) = backend.catalog_translate(context, msgid) {
        return Some(hit);
    }
    if state.with_python {
        return backend.python_pgettext(context, msgid);
    }
    None
}

/// `BLT_pgettext`: translation, or the msgid itself on a miss.
pub fn blt_pgettext(
    state: &TranslateState,
    backend: &dyn TranslationBackend,
    msgctxt: &str,
    msgid: &str,
) -> String {
    pgettext(state, backend, msgctxt, msgid).unwrap_or_else(|| msgid.to_string())
}

/// Ungated-by-category form: only the master gate applies.
pub fn translate_do(
    state: &TranslateState,
    backend: &dyn TranslationBackend,
    msgctxt: &str,
    msgid: &str,
) -> String {
    if state.translate() {
        blt_pgettext(state, backend, msgctxt, msgid)
    } else {
        msgid.to_string()
    }
}

/// Category-gated form behind `IFACE_`/`TIP_`/`RPT_`/`DATA_` and their
/// `CTX_` variants.
pub fn translate_do_category(
    state: &TranslateState,
    backend: &dyn TranslationBackend,
    category: TranslateCategory,
    msgctxt: &str,
    msgid: &str,
) -> String {
    if state.translate_category(category) {
        blt_pgettext(state, backend, msgctxt, msgid)
    } else {
        msgid.to_string()
    }
}

pub fn translate_do_iface(
    state: &TranslateState,
    backend: &dyn TranslationBackend,
    msgctxt: &str,
    msgid: &str,
) -> String {
    translate_do_category(state, backend, TranslateCategory::Iface, msgctxt, msgid)
}
pub fn translate_do_tooltip(
    state: &TranslateState,
    backend: &dyn TranslationBackend,
    msgctxt: &str,
    msgid: &str,
) -> String {
    translate_do_category(state, backend, TranslateCategory::Tooltip, msgctxt, msgid)
}
pub fn translate_do_report(
    state: &TranslateState,
    backend: &dyn TranslationBackend,
    msgctxt: &str,
    msgid: &str,
) -> String {
    translate_do_category(state, backend, TranslateCategory::Report, msgctxt, msgid)
}
pub fn translate_do_new_dataname(
    state: &TranslateState,
    backend: &dyn TranslationBackend,
    msgctxt: &str,
    msgid: &str,
) -> String {
    translate_do_category(state, backend, TranslateCategory::NewDataname, msgctxt, msgid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct Fake {
        catalog: HashMap<(Option<String>, String), String>,
        python: HashMap<(Option<String>, String), String>,
    }
    impl TranslationBackend for Fake {
        fn catalog_translate(&self, ctx: Option<&str>, id: &str) -> Option<String> {
            self.catalog.get(&(ctx.map(str::to_string), id.to_string())).cloned()
        }
        fn python_pgettext(&self, ctx: Option<&str>, id: &str) -> Option<String> {
            self.python.get(&(ctx.map(str::to_string), id.to_string())).cloned()
        }
    }
    fn fake() -> Fake {
        let mut catalog = HashMap::new();
        catalog.insert((None, "Cube".to_string()), "Cubo".to_string());
        catalog.insert((Some("Object".to_string()), "Cube".to_string()), "Objeto Cubo".to_string());
        let mut python = HashMap::new();
        python.insert((None, "Addon".to_string()), "Complemento".to_string());
        Fake { catalog, python }
    }

    #[test]
    fn default_context_detection() {
        assert!(is_default_context(""));
        assert!(is_default_context("*"));
        assert!(is_default_context("*anything"));
        assert!(!is_default_context("Object"));
        assert_eq!(normalize_context("*"), None);
        assert_eq!(normalize_context("Object"), Some("Object"));
    }

    #[test]
    fn lookup_chain() {
        let st = TranslateState::default();
        let f = fake();
        assert_eq!(blt_pgettext(&st, &f, "", "Cube"), "Cubo");
        assert_eq!(blt_pgettext(&st, &f, "*", "Cube"), "Cubo");
        assert_eq!(blt_pgettext(&st, &f, "Object", "Cube"), "Objeto Cubo");
        // Catalog miss falls through to Python translations.
        assert_eq!(blt_pgettext(&st, &f, "", "Addon"), "Complemento");
        // Total miss and empty msgid return the msgid.
        assert_eq!(blt_pgettext(&st, &f, "", "Sphere"), "Sphere");
        assert_eq!(blt_pgettext(&st, &f, "", ""), "");
        // Without Python, the Python registry is not consulted.
        let no_py = TranslateState { with_python: false, ..st };
        assert_eq!(blt_pgettext(&no_py, &f, "", "Addon"), "Addon");
        // Without international support, nothing translates.
        let no_intl = TranslateState { with_international: false, ..st };
        assert_eq!(blt_pgettext(&no_intl, &f, "", "Cube"), "Cube");
    }

    #[test]
    fn category_gates() {
        let f = fake();
        let st = TranslateState { transopts: USER_TR_IFACE, ..Default::default() };
        assert!(st.translate_iface());
        assert!(!st.translate_tooltips());
        assert_eq!(translate_do_iface(&st, &f, "", "Cube"), "Cubo");
        assert_eq!(translate_do_tooltip(&st, &f, "", "Cube"), "Cube");
        assert_eq!(translate_do_report(&st, &f, "", "Cube"), "Cube");
        assert_eq!(translate_do_new_dataname(&st, &f, "", "Cube"), "Cube");
        // Master gate ignores category flags but not the thread rule.
        assert_eq!(translate_do(&st, &f, "", "Cube"), "Cubo");
        let worker = TranslateState { is_main_thread: false, ..TranslateState::default() };
        assert!(!worker.translate());
        assert_eq!(translate_do(&worker, &f, "", "Cube"), "Cube");
        assert_eq!(translate_do_iface(&worker, &f, "", "Cube"), "Cube");
    }
}
