//! Message catalogs adapted from boost::locale: locale-name parsing
//! (`Info`), the GNU `.mo` binary reader (`MOFile`), and per-domain
//! catalog lookup (`MOMessages`) with language-folder fallback.
//!
//! File reading, environment lookup (`LC_ALL`/`LANG`), the macOS and
//! Windows system-locale probes, and logging are recorded as injected
//! actions; parsing, path derivation and lookup rules live here.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blentranslation/intern/messages.cc";
pub const ORIGINAL_LINES: u32 = 643;
pub const STATUS: &str = "written";
pub const LOG_CATEGORY: &str = "translation";

/// `.mo` magic, native and byte-swapped spellings.
pub const MO_MAGIC: u32 = 0x9504_12de;
pub const MO_MAGIC_SWAPPED: u32 = 0xde12_0495;
/// Gettext context/msgid separator inside stored keys.
pub const CONTEXT_SEPARATOR: char = '\u{4}';

// ---- ASCII case helpers (intentionally ASCII-only) ----------------------

pub const fn is_upper_ascii(c: u8) -> bool {
    c.is_ascii_uppercase()
}
pub const fn is_lower_ascii(c: u8) -> bool {
    c.is_ascii_lowercase()
}
pub const fn is_numeric_ascii(c: u8) -> bool {
    c.is_ascii_digit()
}
/// Lowercase in place; returns whether the byte changed.
pub fn make_lower_ascii(c: &mut u8) -> bool {
    if is_upper_ascii(*c) {
        *c += b'a' - b'A';
        true
    } else {
        false
    }
}
pub fn make_upper_ascii(c: &mut u8) -> bool {
    if is_lower_ascii(*c) {
        *c += b'A' - b'a';
        true
    } else {
        false
    }
}
fn lower_ascii(s: &str) -> String {
    // ASCII-only case mapping; non-ASCII bytes pass through unchanged.
    s.to_ascii_lowercase()
}
fn upper_ascii(s: &str) -> String {
    s.to_ascii_uppercase()
}

// ---- Locale info parsing -------------------------------------------------

/// Parsed locale: language (default `"C"`), optional script, country
/// and variant. Encoding (`.UTF-8`) is accepted and ignored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    pub language: String,
    pub script: String,
    pub country: String,
    pub variant: String,
}

impl Default for Info {
    fn default() -> Self {
        Self {
            language: "C".to_string(),
            script: String::new(),
            country: String::new(),
            variant: String::new(),
        }
    }
}

/// System-locale probe actions, in the order `Info` consults them when
/// no locale name is given: macOS locale, `LC_ALL`, `LANG`, then the
/// Windows user locale (language + region, with the zh script rule).
#[derive(Clone, Debug, Default)]
pub struct SystemLocaleProbes {
    pub macos_user_locale: Option<String>,
    pub lc_all: Option<String>,
    pub lang: Option<String>,
    /// Windows: (ISO 639 language, ISO 3166 region).
    pub windows_user_locale: Option<(String, String)>,
}

impl SystemLocaleProbes {
    pub fn resolve(&self, requested: &str) -> String {
        if !requested.is_empty() {
            return requested.to_string();
        }
        if let Some(v) = &self.macos_user_locale {
            if !v.is_empty() {
                return v.clone();
            }
        }
        if let Some(v) = &self.lc_all {
            return v.clone();
        }
        if let Some(v) = &self.lang {
            return v.clone();
        }
        if let Some((language, region)) = &self.windows_user_locale {
            if language == "zh" {
                // Traditional for Taiwan/Hong Kong/Macau, else Simplified.
                let script = if matches!(region.as_str(), "TW" | "HK" | "MO") {
                    "HANT"
                } else {
                    "HANS"
                };
                return format!("zh_{script}");
            }
            return format!("{language}_{region}");
        }
        String::new()
    }
}

impl Info {
    pub fn new(locale_full_name: &str, probes: &SystemLocaleProbes) -> Self {
        let mut info = Info::default();
        let name = probes.resolve(locale_full_name);
        info.parse_from_lang(&name);
        info
    }

    pub fn parse(locale_full_name: &str) -> Self {
        Self::new(locale_full_name, &SystemLocaleProbes::default())
    }

    /// `language[_script][_country][@variant]`.
    pub fn to_full_name(&self) -> String {
        let mut result = self.language.clone();
        if !self.script.is_empty() {
            result.push('_');
            result.push_str(&self.script);
        }
        if !self.country.is_empty() {
            result.push('_');
            result.push_str(&self.country);
        }
        if !self.variant.is_empty() {
            result.push('@');
            result.push_str(&self.variant);
        }
        result
    }

    fn parse_from_variant(&mut self, input: &str) -> bool {
        if self.language == "C" || input.is_empty() {
            return false;
        }
        self.variant = lower_ascii(input);
        true
    }

    fn parse_from_encoding(&mut self, input: &str) -> bool {
        let end = input.find('@').unwrap_or(input.len());
        if input[..end].is_empty() {
            return false;
        }
        // Encoding itself is ignored.
        if end >= input.len() {
            return true;
        }
        self.parse_from_variant(&input[end + 1..])
    }

    fn parse_from_country(&mut self, input: &str) -> bool {
        if self.language == "C" {
            return false;
        }
        let end = input.find(['@', '.']).unwrap_or(input.len());
        let mut tmp = upper_ascii(&input[..end]);
        if tmp.is_empty() {
            return false;
        }
        if !tmp.bytes().all(is_upper_ascii) {
            // Special cases: en_US_POSIX is an alias for C; M49 codes
            // are exactly three digits.
            if self.language == "en" && tmp == "US_POSIX" {
                self.language = "C".to_string();
                tmp.clear();
            } else if tmp.len() != 3 || !tmp.bytes().all(is_numeric_ascii) {
                return false;
            }
        }
        self.country = tmp;
        if end >= input.len() {
            return true;
        }
        if input.as_bytes()[end] == b'.' {
            return self.parse_from_encoding(&input[end + 1..]);
        }
        self.parse_from_variant(&input[end + 1..])
    }

    fn parse_from_script(&mut self, input: &str) -> bool {
        let end = input.find(['-', '_', '@', '.']).unwrap_or(input.len());
        let tmp = &input[..end];
        // Script is exactly four ASCII letters, else it is not present
        // and the segment is reinterpreted as the country.
        if tmp.len() != 4 || !tmp.bytes().all(|b| b.is_ascii_alphabetic()) {
            return self.parse_from_country(input);
        }
        let mut script = lower_ascii(tmp);
        let first = script.as_bytes()[0];
        let mut b = first;
        make_upper_ascii(&mut b);
        script.replace_range(0..1, &(b as char).to_string());
        self.script = script;
        if end >= input.len() {
            return true;
        }
        match input.as_bytes()[end] {
            b'-' | b'_' => self.parse_from_country(&input[end + 1..]),
            b'.' => self.parse_from_encoding(&input[end + 1..]),
            _ => self.parse_from_variant(&input[end + 1..]),
        }
    }

    fn parse_from_lang(&mut self, input: &str) -> bool {
        let end = input.find(['-', '_', '@', '.']).unwrap_or(input.len());
        let tmp = &input[..end];
        if tmp.is_empty() || !tmp.bytes().all(|b| b.is_ascii_alphabetic()) {
            return false;
        }
        let lang = lower_ascii(tmp);
        if lang != "c" && lang != "posix" {
            self.language = lang;
        }
        if end >= input.len() {
            return true;
        }
        match input.as_bytes()[end] {
            b'-' | b'_' => self.parse_from_script(&input[end + 1..]),
            b'.' => self.parse_from_encoding(&input[end + 1..]),
            _ => self.parse_from_variant(&input[end + 1..]),
        }
    }
}

// ---- .mo file reader ------------------------------------------------------

/// In-memory `.mo` catalog. Constructing from bytes is the pure part;
/// reading the file (and its failure modes) is the caller's action.
#[derive(Clone, Debug, Default)]
pub struct MoFile {
    data: Vec<u8>,
    keys_offset: u32,
    translations_offset: u32,
    native_byteorder: bool,
    size: usize,
    error: String,
}

impl MoFile {
    pub fn from_bytes(data: Vec<u8>) -> Self {
        let mut mo = MoFile { data, ..Default::default() };
        mo.read_data();
        mo
    }
    /// File could not be opened at all: empty, and notably *no* error
    /// (a missing catalog is a normal fallback step upstream).
    pub fn missing() -> Self {
        MoFile::default()
    }
    pub fn size(&self) -> usize {
        self.size
    }
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
    pub fn error(&self) -> &str {
        &self.error
    }

    fn read_data(&mut self) {
        if self.data.len() < 4 {
            self.error = "Invalid 'mo' file format - the file is too short".to_string();
            return;
        }
        let magic = u32::from_ne_bytes(self.data[0..4].try_into().unwrap());
        if magic == MO_MAGIC {
            self.native_byteorder = true;
        } else if magic == MO_MAGIC_SWAPPED {
            self.native_byteorder = false;
        } else {
            self.error = "Invalid file format - invalid magic number".to_string();
            return;
        }
        self.size = self.get(8) as usize;
        self.keys_offset = self.get(12);
        self.translations_offset = self.get(16);
    }

    fn get(&mut self, offset: usize) -> u32 {
        if offset + 4 > self.data.len() {
            self.error = "Bad mo-file format".to_string();
            return 0;
        }
        let mut v = u32::from_ne_bytes(self.data[offset..offset + 4].try_into().unwrap());
        if !self.native_byteorder {
            v = v.swap_bytes();
        }
        v
    }
    fn get_ref(&self, offset: usize) -> Option<u32> {
        let bytes = self.data.get(offset..offset + 4)?;
        let mut v = u32::from_ne_bytes(bytes.try_into().unwrap());
        if !self.native_byteorder {
            v = v.swap_bytes();
        }
        Some(v)
    }

    /// Stored key string for entry `id` (NUL-terminated in the file;
    /// may embed the context separator). `None` on a corrupt offset.
    pub fn key(&self, id: usize) -> Option<&str> {
        let off = self.get_ref(self.keys_offset as usize + id * 8 + 4)? as usize;
        let bytes = self.data.get(off..)?;
        let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
        std::str::from_utf8(&bytes[..end]).ok()
    }

    /// Translation string for entry `id`; bounds-checked like upstream.
    pub fn value(&mut self, id: usize) -> &str {
        let len = self.get(self.translations_offset as usize + id * 8) as usize;
        let off = self.get(self.translations_offset as usize + id * 8 + 4) as usize;
        if len > self.data.len() || off > self.data.len() - len {
            self.error = "Bad mo-file format".to_string();
            return "";
        }
        std::str::from_utf8(&self.data[off..off + len]).unwrap_or("")
    }
}

// ---- Message keys ---------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct MessageKey {
    pub context: String,
    pub string: String,
}

impl MessageKey {
    /// Split a stored key at the context separator, if present.
    pub fn from_stored(stored: &str) -> Self {
        match stored.find(CONTEXT_SEPARATOR) {
            Some(pos) => Self {
                context: stored[..pos].to_string(),
                string: stored[pos + CONTEXT_SEPARATOR.len_utf8()..].to_string(),
            },
            None => Self { context: String::new(), string: stored.to_string() },
        }
    }
    pub fn new(context: &str, string: &str) -> Self {
        Self { context: context.to_string(), string: string.to_string() }
    }
}

// ---- Catalog set ----------------------------------------------------------

pub type Catalog = HashMap<MessageKey, String>;

#[derive(Clone, Debug, Default)]
pub struct MoMessages {
    catalogs: Vec<Catalog>,
    error: String,
}

impl MoMessages {
    /// Load one catalog per domain: for each, the first search path
    /// whose `<domain>.mo` loads successfully wins. `load` is the file
    /// IO action returning file bytes, or `None` when unreadable.
    pub fn new(
        info: &Info,
        domains: &[String],
        paths: &[String],
        load: &dyn Fn(&str) -> Option<Vec<u8>>,
    ) -> Self {
        let catalog_paths = Self::catalog_paths(info, paths);
        let mut messages = MoMessages::default();
        for domain_name in domains {
            let filename = format!("{domain_name}.mo");
            let mut catalog = Catalog::new();
            for path in &catalog_paths {
                if messages.load_file(&format!("{path}/{filename}"), &mut catalog, load) {
                    break;
                }
            }
            messages.catalogs.push(catalog);
        }
        messages
    }

    pub fn translate(&self, domain: i32, context: &str, string: &str) -> Option<&str> {
        let catalog = self.catalogs.get(usize::try_from(domain).ok()?)?;
        catalog.get(&MessageKey::new(context, string)).map(String::as_str)
    }

    pub fn error(&self) -> &str {
        &self.error
    }
    pub fn domain_count(&self) -> usize {
        self.catalogs.len()
    }
    pub fn entry_count(&self, domain: usize) -> usize {
        self.catalogs.get(domain).map_or(0, HashMap::len)
    }

    /// Language folders from most to least specific, crossed with the
    /// search paths, each suffixed `/LC_MESSAGES`. Blender's
    /// non-standard uppercase script (`zh_HANS`) is tried after the
    /// standard capitalised form (`zh_Hans`).
    pub fn catalog_paths(info: &Info, paths: &[String]) -> Vec<String> {
        if info.language.is_empty() {
            return Vec::new();
        }
        let mut scripts = vec![info.script.clone()];
        if !info.script.is_empty() {
            scripts.push(upper_ascii(&info.script));
        }
        let mut lang_folders = Vec::new();
        for script in &scripts {
            let mut language = info.language.clone();
            if !script.is_empty() {
                language.push('_');
                language.push_str(script);
            }
            if !info.variant.is_empty() && !info.country.is_empty() {
                lang_folders.push(format!("{language}_{}@{}", info.country, info.variant));
            }
            if !info.variant.is_empty() {
                lang_folders.push(format!("{language}@{}", info.variant));
            }
            if !info.country.is_empty() {
                lang_folders.push(format!("{language}_{}", info.country));
            }
            lang_folders.push(language);
        }
        let mut result = Vec::with_capacity(lang_folders.len() * paths.len());
        for folder in &lang_folders {
            for path in paths {
                result.push(format!("{path}/{folder}/LC_MESSAGES"));
            }
        }
        result
    }

    fn load_file(
        &mut self,
        filepath: &str,
        catalog: &mut Catalog,
        load: &dyn Fn(&str) -> Option<Vec<u8>>,
    ) -> bool {
        let Some(bytes) = load(filepath) else {
            return false; // Missing file: silent, try next path.
        };
        let mut mo = MoFile::from_bytes(bytes);
        if !mo.error().is_empty() {
            self.error = mo.error().to_string();
            return false;
        }
        if mo.is_empty() {
            return false;
        }
        // Only UTF-8 catalogs, as produced by the msgfmt tool.
        let header = mo.value(0).to_string();
        let encoding = extract(&header, "charset=", " \r\n;");
        if encoding.is_empty() {
            self.error = "Invalid mo-format, encoding is not specified".to_string();
            return false;
        }
        if encoding != "UTF-8" {
            self.error = "supported mo-format, encoding must be UTF-8".to_string();
            return false;
        }
        for i in 0..mo.size() {
            if let Some(stored) = mo.key(i).map(str::to_string) {
                let value = mo.value(i).to_string();
                catalog.insert(MessageKey::from_stored(&stored), value);
            }
        }
        true
    }
}

/// Value following `key` in a metadata block, up to any separator.
pub fn extract(meta: &str, key: &str, separators: &str) -> String {
    let Some(pos) = meta.find(key) else {
        return String::new();
    };
    let rest = &meta[pos + key.len()..];
    let end = rest.find(|c| separators.contains(c)).unwrap_or(rest.len());
    rest[..end].to_string()
}

// ---- Global state ---------------------------------------------------------

/// The module globals: current catalogs plus the full locale name.
/// Re-initialising with the same full name is a no-op; a load error
/// logs and frees everything.
#[derive(Clone, Debug, Default)]
pub struct LocaleGlobal {
    messages: Option<MoMessages>,
    full_name: String,
}

impl LocaleGlobal {
    pub fn init(
        &mut self,
        locale_full_name: &str,
        domains: &[String],
        paths: &[String],
        probes: &SystemLocaleProbes,
        load: &dyn Fn(&str) -> Option<Vec<u8>>,
    ) {
        let info = Info::new(locale_full_name, probes);
        if self.full_name == info.to_full_name() {
            return;
        }
        let messages = MoMessages::new(&info, domains, paths, load);
        self.full_name = info.to_full_name();
        if messages.error().is_empty() {
            self.messages = Some(messages);
        } else {
            self.messages = Some(messages);
            self.free();
        }
    }

    pub fn free(&mut self) {
        self.messages = None;
        self.full_name.clear();
    }

    pub fn translate(&self, domain: i32, context: &str, key: &str) -> Option<&str> {
        self.messages.as_ref()?.translate(domain, context, key)
    }

    pub fn full_name(&self) -> &str {
        &self.full_name
    }
    pub fn is_initialised(&self) -> bool {
        self.messages.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_helpers() {
        let mut c = b'A';
        assert!(make_lower_ascii(&mut c));
        assert_eq!(c, b'a');
        assert!(!make_lower_ascii(&mut c));
        assert!(make_upper_ascii(&mut c));
        assert_eq!(c, b'A');
        assert!(is_numeric_ascii(b'7'));
        assert!(!is_numeric_ascii(b'x'));
    }

    #[test]
    fn info_parsing() {
        let i = Info::parse("pt_BR.UTF-8");
        assert_eq!((i.language.as_str(), i.country.as_str()), ("pt", "BR"));
        assert_eq!(i.to_full_name(), "pt_BR");

        let i = Info::parse("zh_Hans_CN");
        assert_eq!(i.script, "Hans");
        assert_eq!(i.country, "CN");
        assert_eq!(i.to_full_name(), "zh_Hans_CN");
        // Blender's uppercase script spelling normalises the same way.
        assert_eq!(Info::parse("zh_HANS").script, "Hans");

        let i = Info::parse("de_DE@euro");
        assert_eq!(i.variant, "euro");
        assert_eq!(i.to_full_name(), "de_DE@euro");
        // Variant is lowercased.
        assert_eq!(Info::parse("ca_ES@VALENCIA").variant, "valencia");

        // C / POSIX stay the default; en_US_POSIX aliases to C.
        assert_eq!(Info::parse("C").language, "C");
        assert_eq!(Info::parse("POSIX").to_full_name(), "C");
        assert_eq!(Info::parse("en_US_POSIX").language, "C");
        // M49 numeric country.
        assert_eq!(Info::parse("es_419").country, "419");
        // Hyphen separators work too.
        assert_eq!(Info::parse("en-US").country, "US");
        // Bare language, empty, garbage.
        assert_eq!(Info::parse("ur").to_full_name(), "ur");
        assert_eq!(Info::parse("").language, "C");
        assert_eq!(Info::parse("123").language, "C");
    }

    #[test]
    fn system_probe_order() {
        let probes = SystemLocaleProbes {
            lc_all: Some("fr_FR".into()),
            lang: Some("de_DE".into()),
            ..Default::default()
        };
        assert_eq!(Info::new("", &probes).language, "fr");
        assert_eq!(Info::new("ja_JP", &probes).language, "ja");
        let win = SystemLocaleProbes {
            windows_user_locale: Some(("zh".into(), "TW".into())),
            ..Default::default()
        };
        assert_eq!(Info::new("", &win).to_full_name(), "zh_Hant");
        let win = SystemLocaleProbes {
            windows_user_locale: Some(("zh".into(), "CN".into())),
            ..Default::default()
        };
        assert_eq!(Info::new("", &win).to_full_name(), "zh_Hans");
        let mac = SystemLocaleProbes {
            macos_user_locale: Some("ko_KR.UTF-8".into()),
            lc_all: Some("fr_FR".into()),
            ..Default::default()
        };
        assert_eq!(Info::new("", &mac).to_full_name(), "ko_KR");
    }

    /// Build a minimal native-endian .mo image in memory.
    fn mo_bytes(entries: &[(&str, &str)]) -> Vec<u8> {
        let n = entries.len() as u32;
        let idx_key = 28u32;
        let idx_val = idx_key + 8 * n;
        let key_start = idx_val + 8 * n;
        let keys_len: u32 = entries.iter().map(|(k, _)| k.len() as u32 + 1).sum();
        let val_start = key_start + keys_len;
        let mut out = Vec::new();
        let mut push = |v: u32, out: &mut Vec<u8>| out.extend_from_slice(&v.to_ne_bytes());
        push(MO_MAGIC, &mut out);
        push(0, &mut out);
        push(n, &mut out);
        push(idx_key, &mut out);
        push(idx_val, &mut out);
        push(0, &mut out);
        push(0, &mut out);
        let mut off = key_start;
        for (k, _) in entries {
            push(k.len() as u32, &mut out);
            push(off, &mut out);
            off += k.len() as u32 + 1;
        }
        let mut off = val_start;
        for (_, v) in entries {
            push(v.len() as u32, &mut out);
            push(off, &mut out);
            off += v.len() as u32 + 1;
        }
        for (k, _) in entries {
            out.extend_from_slice(k.as_bytes());
            out.push(0);
        }
        for (_, v) in entries {
            out.extend_from_slice(v.as_bytes());
            out.push(0);
        }
        out
    }

    #[test]
    fn mo_reader_and_catalog() {
        let bytes = mo_bytes(&[
            ("", "Content-Type: text/plain; charset=UTF-8\n"),
            ("Cube", "Cubo"),
            ("Object\u{4}Cube", "Objeto Cubo"),
        ]);
        let mut mo = MoFile::from_bytes(bytes.clone());
        assert_eq!(mo.size(), 3);
        assert!(mo.error().is_empty());
        assert_eq!(mo.key(1), Some("Cube"));
        assert_eq!(mo.value(2), "Objeto Cubo");

        assert_eq!(MoFile::from_bytes(vec![1, 2, 3, 4]).error(),
                   "Invalid file format - invalid magic number");
        assert!(MoFile::missing().error().is_empty());
        assert!(MoFile::missing().is_empty());

        let info = Info::parse("pt_BR");
        let load = |path: &str| -> Option<Vec<u8>> {
            (path == "/data/pt_BR/LC_MESSAGES/blender.mo").then(|| bytes.clone())
        };
        let msgs = MoMessages::new(&info, &["blender".to_string()], &["/data".to_string()], &load);
        assert_eq!(msgs.translate(0, "", "Cube"), Some("Cubo"));
        assert_eq!(msgs.translate(0, "Object", "Cube"), Some("Objeto Cubo"));
        assert_eq!(msgs.translate(0, "", "Sphere"), None);
        assert_eq!(msgs.translate(1, "", "Cube"), None);
        assert_eq!(msgs.translate(-1, "", "Cube"), None);
        assert_eq!(msgs.entry_count(0), 3);
    }

    #[test]
    fn catalog_path_fallback_order() {
        let info = Info::parse("zh_Hans_CN@x");
        let paths = MoMessages::catalog_paths(&info, &["/d".to_string()]);
        assert_eq!(paths[0], "/d/zh_Hans_CN@x/LC_MESSAGES");
        assert!(paths.contains(&"/d/zh_Hans_CN/LC_MESSAGES".to_string()));
        assert!(paths.contains(&"/d/zh_Hans/LC_MESSAGES".to_string()));
        // Uppercase-script folders come after the standard spelling.
        assert!(paths.contains(&"/d/zh_HANS_CN/LC_MESSAGES".to_string()));
        let pos_std = paths.iter().position(|p| p.contains("zh_Hans_CN/")).unwrap();
        let pos_up = paths.iter().position(|p| p.contains("zh_HANS_CN/")).unwrap();
        assert!(pos_std < pos_up);
    }

    #[test]
    fn encoding_gate_and_extract() {
        assert_eq!(extract("a; charset=UTF-8\n", "charset=", " \r\n;"), "UTF-8");
        assert_eq!(extract("nothing", "charset=", " "), "");
        let bad = mo_bytes(&[("", "charset=ISO-8859-1"), ("Cube", "Cubo")]);
        let info = Info::parse("pt_BR");
        let load = |_: &str| Some(bad.clone());
        let msgs = MoMessages::new(&info, &["blender".to_string()], &["/d".to_string()], &load);
        assert_eq!(msgs.error(), "supported mo-format, encoding must be UTF-8");
        assert_eq!(msgs.entry_count(0), 0);
    }

    #[test]
    fn global_init_free() {
        let bytes = mo_bytes(&[("", "charset=UTF-8"), ("Cube", "Cubo")]);
        let load = |_: &str| Some(bytes.clone());
        let mut g = LocaleGlobal::default();
        assert_eq!(g.translate(0, "", "Cube"), None);
        g.init("pt_BR", &["blender".into()], &["/d".into()], &SystemLocaleProbes::default(), &load);
        assert_eq!(g.full_name(), "pt_BR");
        assert_eq!(g.translate(0, "", "Cube"), Some("Cubo"));
        g.free();
        assert_eq!(g.full_name(), "");
        assert!(!g.is_initialised());
    }
}
