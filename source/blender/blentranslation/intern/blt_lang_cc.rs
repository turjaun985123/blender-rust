//! Locale list construction, current-locale state, and locale-string
//! explosion.
//!
//! `fill_locales` parses the script-generated `languages` data file
//! (lines of `id:Name:locale_code:progress`, `#` comments and blank
//! lines skipped) into two parallel structures: `locales[id]` giving
//! the code for a user-preference language id, and the RNA menu items.
//! File reading, environment access, `setlocale` probing and catalog
//! initialisation are recorded as injected actions; parsing and state
//! rules are implemented here.

pub const ORIGINAL_PATH: &str = "source/blender/blentranslation/intern/blt_lang.cc";
pub const ORIGINAL_LINES: u32 = 343;
pub const STATUS: &str = "written";

pub const ULANGUAGE_AUTO: u32 = 0;
pub const ULANGUAGE_ENGLISH: u32 = 1;
pub const TEXT_DOMAIN_NAME: &str = "blender";
pub const LOG_CATEGORY: &str = "translation";
/// Tooltip of the Automatic (id 0) menu entry; kept in sync with the
/// RNA default-items description upstream.
pub const AUTOMATIC_DESCRIPTION: &str =
    "Automatically choose the system-defined language if available, or fall-back to English (US)";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: String,
    pub icon: i32,
    pub name: String,
    pub description: String,
}

/// Parsed locale table. `locales` is indexed by language id and may
/// contain holes (`None`) for ids the file never defined; a null
/// table upstream is the "invalid" marker, mirrored by `is_valid`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocaleTable {
    pub locales: Vec<Option<String>>,
    pub menu: Vec<EnumPropertyItem>,
}

impl LocaleTable {
    pub fn is_valid(&self) -> bool {
        !self.locales.is_empty()
    }
    pub fn num_locales(&self) -> usize {
        self.locales.len()
    }
    /// `LOCALE(id)` upstream: code for an id, `""` when the table is
    /// absent or the slot is a hole.
    pub fn locale_code(&self, id: u32) -> &str {
        self.locales
            .get(id as usize)
            .and_then(|slot| slot.as_deref())
            .unwrap_or("")
    }
    pub fn free(&mut self) {
        self.locales.clear();
        self.menu.clear();
    }
}

fn is_skipped_line(line: &str) -> bool {
    line.is_empty() || line.starts_with('#')
}

/// Leading integer of a line, `atoi`-style: optional sign, then digits;
/// no digits means 0.
fn atoi_prefix(s: &str) -> i32 {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut sign = 1i32;
    if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
        if bytes[i] == b'-' {
            sign = -1;
        }
        i += 1;
    }
    let mut value = 0i32;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        value = value.saturating_mul(10).saturating_add((bytes[i] - b'0') as i32);
        i += 1;
    }
    sign * value
}

/// Parse `languages` file lines into a locale table, following the
/// original two passes: first find the highest id (table size) and the
/// menu count, then fill. Malformed lines (missing separators) still
/// count in pass one but produce no menu item in pass two, exactly as
/// upstream; the final menu is truncated to the items actually filled.
pub fn fill_locales<'a>(lines: impl IntoIterator<Item = &'a str>) -> LocaleTable {
    let lines: Vec<&str> = lines.into_iter().collect();
    let mut num_locales: i32 = 0;
    let mut num_menu: usize = 0;
    for line in &lines {
        if is_skipped_line(line) {
            continue;
        }
        let t = atoi_prefix(line);
        if t >= num_locales {
            num_locales = t + 1;
        }
        num_menu += 1;
    }
    let _ = num_menu; // Capacity hint upstream; final count is filled items.
    let mut table = LocaleTable::default();
    if num_locales <= 0 {
        return table;
    }
    table.locales = vec![None; num_locales as usize];
    for line in &lines {
        if is_skipped_line(line) {
            continue;
        }
        let id = atoi_prefix(line);
        // Fields after the id: name : locale [: progress]. The name is
        // everything up to the first ':' after the id's separator.
        let Some(sep1) = line.find(':') else { continue };
        let rest = &line[sep1 + 1..];
        let Some(sep2_rel) = rest.find(':') else { continue };
        let name = &rest[..sep2_rel];
        let after_name = &rest[sep2_rel + 1..];
        let (loc, description) = match after_name.find(':') {
            Some(sep3_rel) => {
                let loc = &after_name[..sep3_rel];
                let progress = &after_name[sep3_rel + 1..];
                (loc, format!("Locale code: {loc}. Translation progress: {progress}"))
            }
            None => (after_name, after_name.to_string()),
        };
        let mut item = EnumPropertyItem {
            value: id,
            identifier: loc.to_string(),
            icon: 0,
            name: name.to_string(),
            description,
        };
        if id == 0 {
            if !loc.is_empty() {
                // Automatic entry: stored code is "", fixed tooltip.
                if let Some(slot) = table.locales.get_mut(0) {
                    *slot = Some(String::new());
                }
                item.description = AUTOMATIC_DESCRIPTION.to_string();
            }
            // Empty code at id 0 is a menu label only, not stored.
        } else if id > 0 {
            if let Some(slot) = table.locales.get_mut(id as usize) {
                *slot = Some(loc.to_string());
            }
        }
        table.menu.push(item);
    }
    table
}

/// User-preference language id, clamped: out-of-range falls back to
/// English (id 1).
pub fn lang_from_userdef(language: u32, num_locales: usize) -> u32 {
    if (language as usize) < num_locales {
        language
    } else {
        ULANGUAGE_ENGLISH
    }
}

/// Outcome of the non-Windows `LANG` sanity check in `BLT_lang_init`:
/// if `setlocale(LC_ALL, LANG)` fails, `LANG` is forced to `"C"` so
/// later `std::locale` use cannot throw; the previous locale is always
/// restored afterwards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LangEnvAction {
    /// No `LANG` set, or Windows: nothing to do.
    None,
    /// `LANG` accepted by setlocale; restore previous locale.
    Keep { restore_locale: String },
    /// `LANG` rejected: setenv `LANG=C`, warn, restore previous locale.
    FallbackToC { restore_locale: String },
}

pub fn check_lang_env(
    is_windows: bool,
    lang: Option<&str>,
    old_locale: &str,
    setlocale_accepts: impl Fn(&str) -> bool,
) -> LangEnvAction {
    if is_windows {
        return LangEnvAction::None;
    }
    match lang {
        None => LangEnvAction::None,
        Some(lang) if setlocale_accepts(lang) => {
            LangEnvAction::Keep { restore_locale: old_locale.to_string() }
        }
        Some(_) => LangEnvAction::FallbackToC { restore_locale: old_locale.to_string() },
    }
}

/// Recorded catalog-initialisation action from `BLT_lang_set`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocaleInitAction {
    pub locale_name: String,
    pub domains: Vec<String>,
    pub message_paths: Vec<String>,
}

/// Whole-module state (the original's file-scope globals plus the
/// catalog full-name reported through `locale::full_name()`).
#[derive(Clone, Debug, Default)]
pub struct LangState {
    pub with_international: bool,
    pub table: LocaleTable,
    /// `U.language` from user preferences.
    pub user_language: u32,
    /// Whether translation is currently enabled (main thread etc.).
    pub translate_enabled: bool,
    /// Full name of the catalog locale actually loaded.
    pub catalog_full_name: String,
}

impl LangState {
    pub fn rna_enum_properties(&self) -> &[EnumPropertyItem] {
        if self.with_international {
            &self.table.menu
        } else {
            &[]
        }
    }

    /// `BLT_lang_free`: drop catalogs and the locale table.
    pub fn lang_free(&mut self) {
        if self.with_international {
            self.catalog_full_name.clear();
            self.table.free();
        }
    }

    /// `BLT_lang_set`: explicit locale wins, otherwise the code for
    /// the preference id. Returns the catalog init action to perform
    /// (message path may be empty when the datafiles folder is
    /// missing), or `None` in non-international builds.
    pub fn lang_set(
        &self,
        explicit: Option<&str>,
        message_path: Option<&str>,
    ) -> Option<LocaleInitAction> {
        if !self.with_international {
            return None;
        }
        let ulang = lang_from_userdef(self.user_language, self.table.num_locales());
        let locale_name = explicit
            .map(str::to_string)
            .unwrap_or_else(|| self.table.locale_code(ulang).to_string());
        Some(LocaleInitAction {
            locale_name,
            domains: vec![TEXT_DOMAIN_NAME.to_string()],
            message_paths: vec![message_path.unwrap_or("").to_string()],
        })
    }

    /// `BLT_lang_get`: preference locale code; for Automatic (empty
    /// code) the catalog's resolved full name; `"en_US"` when
    /// translation is disabled; `""` without international support.
    pub fn lang_get(&self) -> &str {
        if !self.with_international {
            return "";
        }
        if self.translate_enabled {
            let ulang = lang_from_userdef(self.user_language, self.table.num_locales());
            let locale = self.table.locale_code(ulang);
            if locale.is_empty() {
                return &self.catalog_full_name;
            }
            return locale;
        }
        "en_US"
    }
}

/// Elements of an exploded locale; absent parts are `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocaleExploded {
    pub language: Option<String>,
    pub country: Option<String>,
    pub variant: Option<String>,
    pub language_country: Option<String>,
    pub language_variant: Option<String>,
}

/// Split `language[_country][@variant]`. Faithful to the original,
/// including its quirks: `language_variant` reuses the language part
/// only when a country separator exists, and a variant-only locale
/// yields the whole string as `language_variant`.
pub fn lang_locale_explode(locale: &str) -> LocaleExploded {
    let m1 = locale.find('_');
    let m2 = locale.find('@');
    let language_part: Option<String> = match (m1, m2) {
        (Some(i), _) => Some(locale[..i].to_string()),
        (None, Some(j)) => Some(locale[..j].to_string()),
        (None, None) => None,
    };
    let language = match &language_part {
        Some(part) => Some(part.clone()),
        None => Some(locale.to_string()),
    };
    let country = m1.map(|i| match m2 {
        Some(j) if j > i => locale[i + 1..j].to_string(),
        _ => locale[i + 1..].to_string(),
    });
    let variant = m2.map(|j| locale[j + 1..].to_string());
    let language_country = m1.map(|_| match m2 {
        Some(j) => locale[..j].to_string(),
        None => locale.to_string(),
    });
    let language_variant = m2.map(|j| match (&language_part, m1) {
        (Some(part), Some(_)) => format!("{part}{}", &locale[j..]),
        _ => locale.to_string(),
    });
    LocaleExploded { language, country, variant, language_country, language_variant }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANGUAGES: &str = "\
# id:Name:code:progress
0:Automatic:default:100%
1:English (US):en_US:100%
2:Português (Brasil):pt_BR:87%
5:日本語:ja_JP
malformed line without separators
3:Deutsch:de_DE:95%
";

    #[test]
    fn fill_locales_parses_table_and_menu() {
        let table = fill_locales(LANGUAGES.lines());
        assert!(table.is_valid());
        // Highest id is 5, so six slots; id 4 is a hole.
        assert_eq!(table.num_locales(), 6);
        assert_eq!(table.locale_code(0), "");
        assert_eq!(table.locale_code(1), "en_US");
        assert_eq!(table.locale_code(2), "pt_BR");
        assert_eq!(table.locale_code(4), "");
        assert_eq!(table.locale_code(99), "");
        // Malformed line counted in pass one, absent from the menu.
        assert_eq!(table.menu.len(), 5);
        assert_eq!(table.menu[0].description, AUTOMATIC_DESCRIPTION);
        assert_eq!(table.menu[0].identifier, "default");
        assert_eq!(
            table.menu[2].description,
            "Locale code: pt_BR. Translation progress: 87%"
        );
        // No progress field: description is the bare code.
        assert_eq!(table.menu[3].description, "ja_JP");
        assert_eq!(table.menu[3].value, 5);
    }

    #[test]
    fn fill_locales_empty_and_label_only() {
        assert!(!fill_locales(["# only comments", ""].into_iter()).is_valid());
        let table = fill_locales(["0:Languages::"].into_iter());
        assert_eq!(table.menu.len(), 1);
        assert_eq!(table.menu[0].description, "Locale code: . Translation progress: ");
        // Label-only id 0 stores nothing.
        assert_eq!(table.locales[0], None);
    }

    #[test]
    fn userdef_clamping() {
        assert_eq!(lang_from_userdef(0, 6), 0);
        assert_eq!(lang_from_userdef(5, 6), 5);
        assert_eq!(lang_from_userdef(6, 6), ULANGUAGE_ENGLISH);
        assert_eq!(lang_from_userdef(3, 0), ULANGUAGE_ENGLISH);
    }

    #[test]
    fn lang_env_check() {
        assert_eq!(check_lang_env(true, Some("xx"), "C", |_| false), LangEnvAction::None);
        assert_eq!(check_lang_env(false, None, "C", |_| false), LangEnvAction::None);
        assert_eq!(
            check_lang_env(false, Some("pt_BR.UTF-8"), "C", |_| true),
            LangEnvAction::Keep { restore_locale: "C".into() }
        );
        assert_eq!(
            check_lang_env(false, Some("bogus"), "en_US", |_| false),
            LangEnvAction::FallbackToC { restore_locale: "en_US".into() }
        );
    }

    #[test]
    fn set_and_get() {
        let mut st = LangState {
            with_international: true,
            table: fill_locales(LANGUAGES.lines()),
            user_language: 2,
            translate_enabled: true,
            catalog_full_name: "pt_BR".into(),
        };
        assert_eq!(st.lang_get(), "pt_BR");
        let action = st.lang_set(None, Some("/data/locale")).unwrap();
        assert_eq!(action.locale_name, "pt_BR");
        assert_eq!(action.domains, vec!["blender"]);
        assert_eq!(action.message_paths, vec!["/data/locale"]);
        // Explicit locale and missing message path.
        let action = st.lang_set(Some("ja_JP"), None).unwrap();
        assert_eq!(action.locale_name, "ja_JP");
        assert_eq!(action.message_paths, vec![""]);
        // Automatic resolves through the catalog full name.
        st.user_language = 0;
        assert_eq!(st.lang_get(), "pt_BR");
        // Disabled translation reports en_US; no-intl reports "".
        st.translate_enabled = false;
        assert_eq!(st.lang_get(), "en_US");
        st.with_international = false;
        assert_eq!(st.lang_get(), "");
        assert!(st.lang_set(None, None).is_none());
        assert!(st.rna_enum_properties().is_empty());
    }

    #[test]
    fn explode_variants() {
        let e = lang_locale_explode("pt_BR");
        assert_eq!(e.language.as_deref(), Some("pt"));
        assert_eq!(e.country.as_deref(), Some("BR"));
        assert_eq!(e.variant, None);
        assert_eq!(e.language_country.as_deref(), Some("pt_BR"));
        assert_eq!(e.language_variant, None);

        let e = lang_locale_explode("de_DE@euro");
        assert_eq!(e.language.as_deref(), Some("de"));
        assert_eq!(e.country.as_deref(), Some("DE"));
        assert_eq!(e.variant.as_deref(), Some("euro"));
        assert_eq!(e.language_country.as_deref(), Some("de_DE"));
        assert_eq!(e.language_variant.as_deref(), Some("de@euro"));

        let e = lang_locale_explode("ur");
        assert_eq!(e.language.as_deref(), Some("ur"));
        assert_eq!(e.country, None);
        assert_eq!(e.language_country, None);

        let e = lang_locale_explode("ca@valencia");
        assert_eq!(e.language.as_deref(), Some("ca"));
        assert_eq!(e.country, None);
        assert_eq!(e.variant.as_deref(), Some("valencia"));
        assert_eq!(e.language_variant.as_deref(), Some("ca@valencia"));
    }
}
