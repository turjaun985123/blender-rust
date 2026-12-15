//! Language/locale management declarations (`BLT_lang_*`).
//!
//! `BLT_lang_init` searches the datafiles `locale` folder and builds the
//! locale list plus its RNA menu from the generated `languages` text file;
//! the parsing/state logic lives in `intern/blt_lang.cc`. This header file
//! carries the shared stand-ins and the API surface.

pub const ORIGINAL_PATH: &str = "source/blender/blentranslation/BLT_lang.hh";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

/// User-preference language ids (`eUserpref_Language` in DNA): 0 is the
/// automatic/system choice, 1 is English; further ids index the locale
/// table built from the `languages` file.
pub const ULANGUAGE_AUTO: u32 = 0;
pub const ULANGUAGE_ENGLISH: u32 = 1;

/// Locale reported when translation is compiled in but disabled by
/// preference, and the empty string when it is not compiled in at all.
pub const DEFAULT_LOCALE_WHEN_DISABLED: &str = "en_US";
pub const LOCALE_WHEN_NOT_INTERNATIONAL: &str = "";

/// Stand-in for RNA's `EnumPropertyItem` as used for the language menu:
/// `value` is the locale id, `identifier` the locale code (`pt_BR`),
/// `name` the display name, `description` the tooltip text. An empty
/// identifier denotes a menu separator in RNA generally; here id 0 is
/// the Automatic entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: String,
    pub icon: i32,
    pub name: String,
    pub description: String,
}

impl EnumPropertyItem {
    pub fn new(value: i32, identifier: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            value,
            identifier: identifier.into(),
            icon: 0,
            name: name.into(),
            description: String::new(),
        }
    }
    pub fn is_separator(&self) -> bool {
        self.identifier.is_empty() && self.name.is_empty()
    }
}

/// Result of exploding a locale string such as `pt_BR@variant` into its
/// elements. Absent elements are `None` (the original leaves the
/// corresponding out-pointers null). Always available, even in
/// non-international builds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocaleExploded {
    pub language: Option<String>,
    pub country: Option<String>,
    pub variant: Option<String>,
    pub language_country: Option<String>,
    pub language_variant: Option<String>,
}

/// The declared functions, as a trait so the stateful implementation in
/// `intern/blt_lang.cc` and test doubles share one surface. File-system
/// search and environment access are actions behind `init`/`set`.
pub trait LangApi {
    /// Find locale files and build the locale list + menu.
    fn lang_init(&mut self);
    /// Free the locale list and menu built by `lang_init`.
    fn lang_free(&mut self);
    /// Set the current locale; `None` means "from user preferences".
    fn lang_set(&mut self, locale: Option<&str>);
    /// Current locale as a (partial) ISO code, e.g. `pt_BR`.
    fn lang_get(&self) -> &str;
    /// Menu items for the translations enum property.
    fn lang_rna_enum_properties(&self) -> &[EnumPropertyItem];
}

/// Whether a stored language id is usable against a table of
/// `num_locales` entries; out-of-range ids fall back to English.
pub fn resolve_language_id(language: u32, num_locales: usize) -> u32 {
    if (language as usize) < num_locales {
        language
    } else {
        ULANGUAGE_ENGLISH
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_id_resolution() {
        assert_eq!(resolve_language_id(ULANGUAGE_AUTO, 40), 0);
        assert_eq!(resolve_language_id(39, 40), 39);
        assert_eq!(resolve_language_id(40, 40), ULANGUAGE_ENGLISH);
        assert_eq!(resolve_language_id(7, 0), ULANGUAGE_ENGLISH);
    }

    #[test]
    fn menu_item_defaults() {
        let item = EnumPropertyItem::new(3, "pt_BR", "Português (Brasil)");
        assert_eq!(item.icon, 0);
        assert!(!item.is_separator());
        assert!(EnumPropertyItem::default().is_separator());
    }
}
