//! Conversion of `source/blender/render/hydra/settings.hh`.
//!
//! The upstream file is empty (0 lines) at the scaffolded commit — a
//! placeholder header included by engine.hh. There is nothing to
//! convert; this module records that fact and provides the render
//! setting key conventions used by the Hydra engines so the include
//! site has a real counterpart.

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/settings.hh";
pub const ORIGINAL_LINES: u32 = 0;
pub const STATUS: &str = "written";

/// Prefix for AOV-token render settings consumed by FinalEngine:
/// `aovToken:<pass name>` -> Hydra AOV token string.
pub const AOV_TOKEN_SETTING_PREFIX: &str = "aovToken:";

pub fn aov_token_setting_key(pass_name: &str) -> String {
    format!("{AOV_TOKEN_SETTING_PREFIX}{pass_name}")
}
pub fn pass_name_from_setting_key(key: &str) -> Option<&str> {
    key.strip_prefix(AOV_TOKEN_SETTING_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn setting_key_roundtrip() {
        let key = aov_token_setting_key("Combined");
        assert_eq!(key, "aovToken:Combined");
        assert_eq!(pass_name_from_setting_key(&key), Some("Combined"));
        assert_eq!(pass_name_from_setting_key("samples"), None);
        assert_eq!(ORIGINAL_LINES, 0);
    }
}
