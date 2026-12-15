//! macOS system-locale probe (`macos_user_locale`), compiled only on
//! Apple platforms without headless/SDL ghost. The Cocoa call itself is
//! a platform action; the string assembly rules are modelled here.

pub const ORIGINAL_PATH: &str = "source/blender/blentranslation/intern/messages_apple.mm";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

/// Build conditions under which the original function exists at all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AppleLocaleBuild {
    pub apple: bool,
    pub with_headless: bool,
    pub with_ghost_sdl: bool,
}

impl AppleLocaleBuild {
    pub fn is_compiled(&self) -> bool {
        self.apple && !self.with_headless && !self.with_ghost_sdl
    }
}

/// What `NSLocale` hands back: separate language and country codes.
/// (The combined `localeIdentifier` is deliberately not used: recent
/// macOS produces gettext-invalid forms like `ko-Kore_KR` instead of
/// `ko_KR`.)
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NsLocaleParts {
    pub language_code: String,
    pub country_code: String,
}

/// Assemble the gettext locale name: `language_country` when both
/// codes are present, otherwise just the language code, always with
/// the `.UTF-8` encoding suffix appended.
pub fn macos_user_locale(parts: &NsLocaleParts) -> String {
    let mut result = parts.language_code.clone();
    if !parts.language_code.is_empty() && !parts.country_code.is_empty() {
        result.push('_');
        result.push_str(&parts.country_code);
    }
    result.push_str(".UTF-8");
    result
}

/// Recorded platform action: copy the current `CFLocale`, read its
/// language/country codes inside an autorelease pool, then assemble
/// with [`macos_user_locale`]. Returns `None` where not compiled.
pub fn probe_system_locale(
    build: &AppleLocaleBuild,
    read_ns_locale: impl FnOnce() -> NsLocaleParts,
) -> Option<String> {
    build.is_compiled().then(|| macos_user_locale(&read_ns_locale()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assembly_rules() {
        let ko = NsLocaleParts { language_code: "ko".into(), country_code: "KR".into() };
        assert_eq!(macos_user_locale(&ko), "ko_KR.UTF-8");
        let lang_only = NsLocaleParts { language_code: "en".into(), country_code: String::new() };
        assert_eq!(macos_user_locale(&lang_only), "en.UTF-8");
        // Empty language: no underscore join, suffix still appended.
        let empty = NsLocaleParts::default();
        assert_eq!(macos_user_locale(&empty), ".UTF-8");
        let country_only =
            NsLocaleParts { language_code: String::new(), country_code: "KR".into() };
        assert_eq!(macos_user_locale(&country_only), ".UTF-8");
    }

    #[test]
    fn build_gating() {
        let parts = || NsLocaleParts { language_code: "ja".into(), country_code: "JP".into() };
        let mac = AppleLocaleBuild { apple: true, ..Default::default() };
        assert_eq!(probe_system_locale(&mac, parts).as_deref(), Some("ja_JP.UTF-8"));
        let headless = AppleLocaleBuild { apple: true, with_headless: true, ..Default::default() };
        assert_eq!(probe_system_locale(&headless, parts), None);
        let sdl = AppleLocaleBuild { apple: true, with_ghost_sdl: true, ..Default::default() };
        assert_eq!(probe_system_locale(&sdl, parts), None);
        assert_eq!(probe_system_locale(&AppleLocaleBuild::default(), parts), None);
    }
}
