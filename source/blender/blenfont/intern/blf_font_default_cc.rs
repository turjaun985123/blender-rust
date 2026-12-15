//! Rust port of upstream Blender `source/blender/blenfont/intern/blf_font_default.cc`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! Built-in proportional/mono fonts and the fallback font stack:
//! loaded lazily on first use, kept until exit. Directory listing and
//! actual loading are injected; path/extension logic is real.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/intern/blf_font_default.cc";
pub const ORIGINAL_LINES: u32 = 152;
pub const STATUS: &str = "written-partial: BKE_appdir datafiles lookup and blf_load_ex are injected callbacks; no real font files opened";

pub const DATAFILES_FONTS_DIR: &str = "fonts";
pub const DEFAULT_PROPORTIONAL_FONT: &str = "Inter.woff2";
pub const DEFAULT_MONOSPACED_FONT: &str = "DejaVuSansMono.woff2";

// FontPropertyFlagsBLF bits.
pub const PROP_NONE: i32 = 0;
pub const PROP_MONOSPACED: i32 = 1 << 0;
pub const PROP_DEFAULT: i32 = 1 << 1;
pub const PROP_LAST_RESORT: i32 = 1 << 2;

pub const FONT_EXTENSIONS: &[&str] = &[".ttf", ".otf", ".woff", ".woff2"];

pub fn has_font_extension(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    FONT_EXTENSIONS.iter().any(|ext| lower.ends_with(ext))
}

pub fn join_path(dir: &str, file: &str) -> String {
    if dir.is_empty() {
        file.to_string()
    } else if dir.ends_with('/') || dir.ends_with('\\') {
        format!("{dir}{file}")
    } else {
        format!("{dir}/{file}")
    }
}

/// Lazily-loaded built-ins + fallback stack state.
#[derive(Clone, Debug, Default)]
pub struct BuiltinFonts {
    proportional: Option<i32>,
    mono: Option<i32>,
    font_stack_loaded: bool,
}

impl BuiltinFonts {
    pub fn new() -> Self { Self::default() }

    /// Load one default font file from the datafiles fonts dir.
    /// `fonts_dir` None = data path not found (upstream logs, -1).
    fn load_default(
        fonts_dir: Option<&str>,
        filename: &str,
        flags: i32,
        load_ex: &mut impl FnMut(&str, i32) -> i32,
    ) -> i32 {
        match fonts_dir {
            None => -1,
            Some(dir) => load_ex(&join_path(dir, filename), flags),
        }
    }

    fn builtin_get(
        slot: &mut Option<i32>,
        fonts_dir: Option<&str>,
        filename: &str,
        flags: i32,
        load_ex: &mut impl FnMut(&str, i32) -> i32,
    ) -> i32 {
        if slot.is_none() {
            *slot = Some(Self::load_default(fonts_dir, filename, flags, load_ex));
        }
        slot.unwrap()
    }

    pub fn builtin_font(&mut self, fonts_dir: Option<&str>,
                        load_ex: &mut impl FnMut(&str, i32) -> i32) -> i32 {
        Self::builtin_get(&mut self.proportional, fonts_dir,
                          DEFAULT_PROPORTIONAL_FONT, PROP_DEFAULT, load_ex)
    }

    pub fn builtin_mono_font(&mut self, fonts_dir: Option<&str>,
                             load_ex: &mut impl FnMut(&str, i32) -> i32) -> i32 {
        Self::builtin_get(&mut self.mono, fonts_dir,
                          DEFAULT_MONOSPACED_FONT, PROP_DEFAULT | PROP_MONOSPACED, load_ex)
    }

    /// Built-in plus an extra reference the caller must unload.
    pub fn load_default_font(&mut self, fonts_dir: Option<&str>,
                             load_ex: &mut impl FnMut(&str, i32) -> i32,
                             add_reference: &mut impl FnMut(i32)) -> i32 {
        let id = self.builtin_font(fonts_dir, load_ex);
        add_reference(id);
        id
    }

    pub fn load_mono_default(&mut self, fonts_dir: Option<&str>,
                             load_ex: &mut impl FnMut(&str, i32) -> i32,
                             add_reference: &mut impl FnMut(i32)) -> i32 {
        let id = self.builtin_mono_font(fonts_dir, load_ex);
        add_reference(id);
        id
    }

    /// Load every font file in the datafiles dir as fallback (once).
    /// Returns ids that failed to load (-1 entries are reported by
    /// path in `failures`), mirroring upstream's stderr notes.
    pub fn load_font_stack(
        &mut self,
        fonts_dir: Option<&str>,
        entries: &[(String, bool)], // (path, is_dir)
        load_ex: &mut impl FnMut(&str, i32) -> i32,
    ) -> Vec<String> {
        self.builtin_font(fonts_dir, load_ex);
        self.builtin_mono_font(fonts_dir, load_ex);
        if self.font_stack_loaded {
            return Vec::new();
        }
        self.font_stack_loaded = true;
        if fonts_dir.is_none() {
            return Vec::new();
        }
        let mut failures = Vec::new();
        for (path, is_dir) in entries {
            if *is_dir || !has_font_extension(path) {
                continue;
            }
            if load_ex(path, PROP_DEFAULT) == -1 {
                failures.push(path.clone());
            }
        }
        failures
    }

    /// Forget built-ins at exit (fonts freed elsewhere).
    pub fn exit(&mut self) {
        self.proportional = None;
        self.mono = None;
        self.font_stack_loaded = false;
    }

    pub fn font_stack_loaded(&self) -> bool { self.font_stack_loaded }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lazy_builtins_and_stack() {
        let mut fonts = BuiltinFonts::new();
        let mut loads: Vec<(String, i32)> = Vec::new();
        let mut next = 0;
        let mut load_ex = |path: &str, flags: i32| {
            loads.push((path.to_string(), flags));
            let id = next;
            next += 1;
            if path.contains("bad") { -1 } else { id }
        };
        assert_eq!(fonts.builtin_font(Some("data/fonts"), &mut load_ex), 0);
        assert_eq!(fonts.builtin_font(Some("data/fonts"), &mut load_ex), 0, "cached");
        assert_eq!(loads.len(), 1);
        assert_eq!(loads[0].0, "data/fonts/Inter.woff2");
        assert_eq!(fonts.builtin_mono_font(Some("data/fonts"), &mut load_ex), 1);
        assert_eq!(loads[1].1, PROP_DEFAULT | PROP_MONOSPACED);

        let entries = vec![
            ("data/fonts/Extra.ttf".to_string(), false),
            ("data/fonts/readme.txt".to_string(), false),
            ("data/fonts/sub".to_string(), true),
            ("data/fonts/bad.otf".to_string(), false),
        ];
        let failures = fonts.load_font_stack(Some("data/fonts"), &entries, &mut load_ex);
        assert_eq!(failures, vec!["data/fonts/bad.otf".to_string()]);
        assert!(fonts.load_font_stack(Some("data/fonts"), &entries, &mut load_ex).is_empty(),
                "stack loads once");
        fonts.exit();
        assert!(!fonts.font_stack_loaded());
        // Missing datafiles dir: -1, and that failure is cached.
        let mut fonts2 = BuiltinFonts::new();
        assert_eq!(fonts2.builtin_font(None, &mut load_ex), -1);
    }
    #[test]
    fn extensions() {
        assert!(has_font_extension("A.WOFF2"));
        assert!(!has_font_extension("a.woff2.bak"));
        assert_eq!(join_path("a/", "b"), "a/b");
    }
}
