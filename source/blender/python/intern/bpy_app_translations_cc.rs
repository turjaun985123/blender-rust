//! Conversion of upstream Blender file `source/blender/python/intern/bpy_app_translations.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_app_translations.cc";
pub const ORIGINAL_LINES: u32 = 1045;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); BLT translation engine, locale tables and C context descriptors";

use std::collections::HashMap;
pub const TYPE_NAME: &str = "bpy_app_translations";
pub const CONTEXTS_NAME: &str = "bpy.app.translations.contexts";
pub const CONTEXTS_DOC: &str = "This named tuple contains all predefined translation contexts";
pub const METHODS: &[&str] = &[
    "register", "unregister", "pgettext", "pgettext_n", "pgettext_iface",
    "pgettext_tip", "pgettext_rpt", "pgettext_data", "locale_explode",
];
pub const MEMBERS: &[&str] = &["contexts", "contexts_C_to_py"];
pub const GETSET: &[&str] = &["locale", "locales"];
pub const PGETTEXT_KEYWORDS: &[&str] = &["msgid", "msgctxt"];
/// Default contexts are stored under the bpy-RNA default context id.
pub const DEFAULT_BPYRNA_CONTEXT: &str = "*"; // BLT_I18NCONTEXT_DEFAULT_BPYRNA
pub fn normalize_context<'a>(msgctxt: &'a str, is_default: impl Fn(&str) -> bool) -> &'a str {
    if is_default(msgctxt) { DEFAULT_BPYRNA_CONTEXT } else { msgctxt }
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MessageKey { pub context: String, pub msgid: String }
/// Registered Python dicts: module -> locale -> (context, msgid) -> text.
/// First registered match wins when the cache is built.
pub type PyMessages = Vec<(String, HashMap<String, HashMap<MessageKey, String>>)>;
#[derive(Clone, Debug, Default)]
pub struct Translations {
    pub py_messages: PyMessages,
    pub cache: Option<HashMap<MessageKey, String>>,
    pub cache_locale: String,
    pub contexts: Vec<(String, Option<String>)>, // (C id, py id or None)
}
/// Locale fallback order: full, language_country, language_variant, language.
pub fn locale_fallbacks(locale: &str) -> Vec<String> {
    let (lang, country, variant, lang_country, lang_variant) = locale_explode(locale);
    let mut out = vec![locale.to_string()];
    for cand in [lang_country, lang_variant, lang] {
        if let Some(c) = cand { if !out.contains(&c) { out.push(c); } }
    }
    let _ = (country, variant);
    out
}
impl Translations {
    pub fn clear_cache(&mut self) { self.cache = None; }
    /// `register`: duplicate module name is an error; clears the cache.
    pub fn register(&mut self, module_name: &str,
                    dict: HashMap<String, HashMap<MessageKey, String>>) -> Result<(), String> {
        if self.py_messages.iter().any(|(m, _)| m == module_name) {
            return Err(format!(
                "bpy.app.translations.register: translations message cache already \
                 contains some data for module '{}'", module_name));
        }
        self.py_messages.push((module_name.to_string(), dict));
        self.clear_cache();
        Ok(())
    }
    /// `unregister`: missing module is silently ignored; cache cleared
    /// only when something was removed.
    pub fn unregister(&mut self, module_name: &str) -> bool {
        let before = self.py_messages.len();
        self.py_messages.retain(|(m, _)| m != module_name);
        let removed = self.py_messages.len() != before;
        if removed { self.clear_cache(); }
        removed
    }
    fn build_cache(&mut self, locale: &str) {
        let mut cache: HashMap<MessageKey, String> = HashMap::new();
        for (_module, by_locale) in &self.py_messages {
            for cand in locale_fallbacks(locale) {
                if let Some(messages) = by_locale.get(&cand) {
                    for (key, text) in messages {
                        cache.entry(key.clone()).or_insert_with(|| text.clone());
                    }
                    break;
                }
            }
        }
        self.cache = Some(cache);
        self.cache_locale = locale.to_string();
    }
    /// `BPY_app_translations_py_pgettext`: rebuilds cache on locale change.
    pub fn py_pgettext(&mut self, msgctxt: &str, msgid: &str, locale: &str) -> Option<String> {
        if locale.is_empty() { return None; }
        if self.cache.is_none() || self.cache_locale != locale {
            self.build_cache(locale);
        }
        let key = MessageKey { context: msgctxt.to_string(), msgid: msgid.to_string() };
        self.cache.as_ref().and_then(|c| c.get(&key).cloned())
    }
    /// contexts_C_to_py: readonly mapping of C ids to py ids.
    pub fn contexts_c_to_py(&self) -> Vec<(&str, Option<&str>)> {
        self.contexts.iter().map(|(c, p)| (c.as_str(), p.as_deref())).collect()
    }
}
/// pgettext family: without international support the msgid is returned;
/// `pgettext_n` always returns the msgid (marks strings for extraction).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PgettextKind { Plain, Noop, Iface, Tip, Report, Data }
pub fn pgettext(kind: PgettextKind, msgid: &str, translated: Option<String>,
                international: bool) -> String {
    if kind == PgettextKind::Noop || !international {
        return msgid.to_string();
    }
    translated.unwrap_or_else(|| msgid.to_string())
}
/// `locale_explode("sr_RS@latin") == ("sr", "RS", "latin", "sr_RS", "sr@latin")`;
/// missing components are None.
pub fn locale_explode(locale: &str)
    -> (Option<String>, Option<String>, Option<String>, Option<String>, Option<String>) {
    let (main, variant) = match locale.split_once('@') {
        Some((m, v)) => (m, Some(v.to_string())),
        None => (locale, None),
    };
    let (language, country) = match main.split_once('_') {
        Some((l, c)) => (Some(l.to_string()), Some(c.to_string())),
        None if main.is_empty() => (None, None),
        None => (Some(main.to_string()), None),
    };
    let lang_country = match (&language, &country) {
        (Some(l), Some(c)) => Some(format!("{}_{}", l, c)),
        _ => None,
    };
    let lang_variant = match (&language, &variant) {
        (Some(l), Some(v)) => Some(format!("{}@{}", l, v)),
        _ => None,
    };
    (language, country, variant, lang_country, lang_variant)
}
/// Singleton lifecycle: struct creation disables tp_new afterwards and
/// uses pointer hash; `end` frees the singleton (cache + dicts).
pub const USER_CREATABLE: bool = false;
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn explode() {
        let e = locale_explode("sr_RS@latin");
        assert_eq!(e.0.as_deref(), Some("sr"));
        assert_eq!(e.3.as_deref(), Some("sr_RS"));
        assert_eq!(e.4.as_deref(), Some("sr@latin"));
        assert_eq!(locale_fallbacks("sr_RS@latin"),
                   vec!["sr_RS@latin", "sr_RS", "sr@latin", "sr"]);
    }
    #[test] fn register_and_lookup() {
        let mut t = Translations::default();
        let key = MessageKey { context: "*".into(), msgid: "Open".into() };
        let mut by_locale = HashMap::new();
        by_locale.insert("fr".to_string(),
                         HashMap::from([(key, "Ouvrir".to_string())]));
        t.register("addon", by_locale).unwrap();
        assert!(t.register("addon", HashMap::new()).is_err());
        assert_eq!(t.py_pgettext("*", "Open", "fr_FR").as_deref(), Some("Ouvrir"));
        assert!(t.unregister("addon"));
        assert_eq!(pgettext(PgettextKind::Noop, "Open", Some("X".into()), true), "Open");
    }
}
