//! Internal message-catalog API (`blender::locale`, adapted from
//! boost::locale): initialise catalogs for a locale from `.mo` search
//! paths, look messages up by domain/context/key, and report the full
//! locale name actually in use. Implementation: `messages.cc` (plus
//! `messages_apple.mm` for the macOS system locale).

pub const ORIGINAL_PATH: &str = "source/blender/blentranslation/intern/messages.hh";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";

/// Gettext context/msgid separator byte stored inside `.mo` keys.
pub const CONTEXT_SEPARATOR: char = '\u{4}';

/// Everything needed to (re)initialise the catalogs. Re-initialising
/// with a locale whose full name is unchanged is a no-op upstream.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocaleInit {
    /// Local name, e.g. `pt_BR`; empty means "ask the system".
    pub locale_full_name: String,
    /// Application/text domains, e.g. `["blender"]`; the domain index
    /// passed to `translate` refers to this list.
    pub domains: Vec<String>,
    /// Search paths under which `<locale>/LC_MESSAGES/<domain>.mo`
    /// files are looked for.
    pub paths: Vec<String>,
}

impl LocaleInit {
    pub fn new(
        locale_full_name: impl Into<String>,
        domains: Vec<String>,
        paths: Vec<String>,
    ) -> Self {
        Self { locale_full_name: locale_full_name.into(), domains, paths }
    }
    /// Candidate catalog file paths for one domain, in search order,
    /// given the language folders derived from the locale (most
    /// specific first). Pure path arithmetic; existence is an IO action.
    pub fn catalog_candidates(&self, domain: usize, lang_folders: &[String]) -> Vec<String> {
        let Some(domain_name) = self.domains.get(domain) else {
            return Vec::new();
        };
        let filename = format!("{domain_name}.mo");
        let mut out = Vec::with_capacity(lang_folders.len() * self.paths.len());
        for folder in lang_folders {
            for path in &self.paths {
                out.push(format!("{path}/{folder}/LC_MESSAGES/{filename}"));
            }
        }
        out
    }
}

/// The declared functions as a trait. `init`/`free` own catalog state;
/// file reading and environment lookup are actions behind them.
pub trait LocaleMessages {
    fn init(&mut self, init: &LocaleInit);
    fn free(&mut self);
    /// Translated string, or `None` when uninitialised, the domain is
    /// out of range, or the (context, key) pair is not in the catalog.
    fn translate(&self, domain: i32, context: &str, key: &str) -> Option<&str>;
    /// Full name of the locale in use (`""` when freed/never set).
    fn full_name(&self) -> &str;
    /// macOS only (non-headless, non-SDL): system locale such as
    /// `ko_KR.UTF-8`. Other platforms return `None`.
    fn macos_user_locale(&self) -> Option<String> {
        None
    }
}

/// Join a context and msgid the way `.mo` keys store them; an empty
/// context stores the bare msgid.
pub fn catalog_key(context: &str, msgid: &str) -> String {
    if context.is_empty() {
        msgid.to_string()
    } else {
        format!("{context}{CONTEXT_SEPARATOR}{msgid}")
    }
}

/// Inverse of [`catalog_key`]: split a stored key at the first
/// separator into (context, msgid); no separator means empty context.
pub fn split_catalog_key(key: &str) -> (&str, &str) {
    match key.find(CONTEXT_SEPARATOR) {
        Some(pos) => (&key[..pos], &key[pos + CONTEXT_SEPARATOR.len_utf8()..]),
        None => ("", key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_round_trip() {
        assert_eq!(catalog_key("", "Cube"), "Cube");
        assert_eq!(split_catalog_key("Cube"), ("", "Cube"));
        let k = catalog_key("Object", "Cube");
        assert_eq!(split_catalog_key(&k), ("Object", "Cube"));
    }

    #[test]
    fn candidates_in_search_order() {
        let init =
            LocaleInit::new("pt_BR", vec!["blender".into()], vec!["/a".into(), "/b".into()]);
        let folders = vec!["pt_BR".to_string(), "pt".to_string()];
        assert_eq!(
            init.catalog_candidates(0, &folders),
            vec![
                "/a/pt_BR/LC_MESSAGES/blender.mo",
                "/b/pt_BR/LC_MESSAGES/blender.mo",
                "/a/pt/LC_MESSAGES/blender.mo",
                "/b/pt/LC_MESSAGES/blender.mo",
            ]
        );
        assert!(init.catalog_candidates(1, &folders).is_empty());
    }
}
