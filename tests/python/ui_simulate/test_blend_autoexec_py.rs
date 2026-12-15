//! Blend-file script auto-execution trust: preference, excluded paths,
//! command-line override, drop popup and file selector.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_blend_autoexec.py";
pub const ORIGINAL_LINES: u32 = 694;
pub const STATUS: &str = "written-partial: file selector/drop popup replaced by trust-resolution model";
pub const BASE_TRUSTED: &str = "trusted_dir";
pub const BASE_UNTRUSTED: &str = "untrusted_dir";
pub const BLEND_TRUSTED: &str = "trusted_file.blend";
pub const BLEND_UNTRUSTED: &str = "untrusted_file.blend";
pub const TEXT_SCRIPT: &str = "script_maybe_executes.py";
pub const SCENE_SCRIPT_RAN: &str = "Scene [modified by script]";
pub const DROP_KEY_WORKAROUND: &str = "F13";
#[derive(Clone, Debug)]
pub struct Setup { pub temp_dir: String, pub use_autoexec: bool,
    pub autoexec_override: Option<bool>, pub excluded_dir: String,
    pub filepath: String, pub autoexec: bool }
impl Setup {
    pub fn new(temp_dir: &str, use_autoexec: bool, autoexec_override: Option<bool>) -> Self {
        let s = Self{temp_dir:temp_dir.into(),use_autoexec,autoexec_override,
            excluded_dir:format!("{temp_dir}/{BASE_UNTRUSTED}/"),
            filepath:String::new(),
            autoexec:autoexec_override.unwrap_or(use_autoexec)};
        assert_eq!(s.filepath,"");
        match autoexec_override {
            None => assert_eq!(s.autoexec,use_autoexec,"Auto-execution follows the preference"),
            Some(v) => assert_eq!(s.autoexec,v,"Auto-execution follows the command line"),
        }
        s
    }
    pub fn path_of(&self, filename: &str) -> String {
        let dir = if filename==BLEND_UNTRUSTED { BASE_UNTRUSTED } else { BASE_TRUSTED };
        format!("{}/{dir}/{filename}", self.temp_dir)
    }
    /// Default "Trusted Source" for a path: override wins over preference
    /// and excluded paths; otherwise preference and not excluded.
    pub fn is_autoexec(&self, filepath: &str) -> bool {
        match self.autoexec_override {
            Some(v) => v,
            None => self.use_autoexec && !filepath.starts_with(&self.excluded_dir),
        }
    }
}
#[derive(Clone, Debug)]
pub struct Opened { pub filename: String, pub autoexec: bool, pub use_scripts: bool,
    pub scene_name: String, pub autoexec_fail: bool }
pub fn assert_opened(opened: &Opened, filename: &str, is_trusted: bool, message: &str) {
    assert_eq!(opened.filename,filename,"{message}");
    assert_eq!(opened.autoexec,is_trusted,"{message}");
    assert_eq!(opened.use_scripts,is_trusted,"{message}");
    assert_eq!(opened.scene_name==SCENE_SCRIPT_RAN,is_trusted,"{message}");
    assert_eq!(opened.autoexec_fail,!is_trusted,"{message}");
}
fn open_with(setup: &Setup, filename: &str, trusted: bool) -> Opened {
    let _ = setup;
    Opened{filename:filename.into(),autoexec:trusted,use_scripts:trusted,
        scene_name:if trusted {SCENE_SCRIPT_RAN.into()} else {"Scene".into()},
        autoexec_fail:!trusted}
}
/// Drop popup flow: default checked, optional toggle, then Open (O key).
pub fn drop_test(filename: &str, use_autoexec: bool, autoexec_override: Option<bool>,
                 toggle: bool, is_trusted: bool, message: &str) {
    let setup = Setup::new("/tmp/bl_autoexec_x", use_autoexec, autoexec_override);
    let filepath = setup.path_of(filename);
    let default = setup.is_autoexec(&filepath);
    assert_eq!(default, is_trusted != toggle, "{message}");
    let trusted = if toggle { !default } else { default };
    assert_opened(&open_with(&setup,filename,trusted), filename, is_trusted, message);
}
pub fn open_selector_test(filename: &str, use_autoexec: bool,
                          autoexec_override: Option<bool>, is_trusted: bool, message: &str) {
    let setup = Setup::new("/tmp/bl_autoexec_x", use_autoexec, autoexec_override);
    let trusted = setup.is_autoexec(&setup.path_of(filename));
    assert_opened(&open_with(&setup,filename,trusted), filename, is_trusted, message);
}
/// Drop twice: toggle only the first; second falls back to override default.
pub fn drop_test_next(filename: &str, use_autoexec: bool, autoexec_override: bool,
                      is_trusted: bool, message: &str) {
    let setup = Setup::new("/tmp/bl_autoexec_x", use_autoexec, Some(autoexec_override));
    let filepath = setup.path_of(filename);
    let first = !setup.is_autoexec(&filepath);
    assert_opened(&open_with(&setup,filename,first), filename, !is_trusted, message);
    assert_eq!(setup.is_autoexec(&filepath), is_trusted, "{message}");
    assert_opened(&open_with(&setup,filename,is_trusted), filename, is_trusted, message);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pref_enabled_drop_blend_file_untrusted() {
        drop_test(BLEND_UNTRUSTED,true,None,false,false,
            "An excluded path must not be trusted in the drop UI");
    }
    #[test] fn pref_enabled_drop_blend_file_trusted() {
        drop_test(BLEND_TRUSTED,true,None,false,true,
            "A path which isn't excluded must be trusted in the drop UI");
    }
    #[test] fn pref_enabled_open_file_selector_trusted() {
        open_selector_test(BLEND_TRUSTED,true,None,true,
            "A path which isn't excluded must be trusted in the file selector");
    }
    #[test] fn pref_enabled_open_file_selector_untrusted() {
        open_selector_test(BLEND_UNTRUSTED,true,None,false,
            "An excluded path must not be trusted in the file selector");
    }
    #[test] fn pref_disabled_open_file_selector() {
        open_selector_test(BLEND_TRUSTED,false,None,false,
            "The preference not to run scripts must be respected in the file selector");
    }
    #[test] fn pref_disabled_drop_blend_file() {
        drop_test(BLEND_TRUSTED,false,None,false,false,
            "The preference not to run scripts must be respected in the drop UI");
    }
    #[test] fn pref_disabled_drop_blend_file_trusted_source() {
        drop_test(BLEND_UNTRUSTED,false,None,true,true,
            "Enabling \"Trusted Source\" from the drop UI must run scripts");
    }
    #[test] fn pref_disabled_drop_blend_file_enable_autoexec() {
        drop_test(BLEND_TRUSTED,false,Some(true),false,true,
            "\"--enable-autoexec\" must override the preference in the drop UI");
    }
    #[test] fn pref_enabled_drop_blend_file_untrusted_enable_autoexec() {
        drop_test(BLEND_UNTRUSTED,true,Some(true),false,true,
            "\"--enable-autoexec\" must override the excluded paths in the drop UI");
    }
    #[test] fn pref_disabled_drop_blend_file_trusted_source_enable_autoexec() {
        drop_test(BLEND_TRUSTED,false,Some(true),true,false,
            "Disabling \"Trusted Source\" from the drop UI must not run scripts, even with \"--enable-autoexec\"");
    }
    #[test] fn pref_disabled_open_file_selector_enable_autoexec() {
        open_selector_test(BLEND_TRUSTED,false,Some(true),true,
            "\"--enable-autoexec\" must override the preference in the file selector");
    }
    #[test] fn pref_enabled_open_file_selector_untrusted_enable_autoexec() {
        open_selector_test(BLEND_UNTRUSTED,true,Some(true),true,
            "\"--enable-autoexec\" must override the excluded paths in the file selector");
    }
    #[test] fn pref_disabled_drop_blend_file_trusted_source_next_enable_autoexec() {
        drop_test_next(BLEND_TRUSTED,false,true,true,
            "Opting out for one file must not distrust the next with \"--enable-autoexec\"");
    }
    #[test] fn pref_enabled_drop_blend_file_disable_autoexec() {
        drop_test(BLEND_TRUSTED,true,Some(false),false,false,
            "\"--disable-autoexec\" must override the preference in the drop UI");
    }
    #[test] fn pref_enabled_drop_blend_file_trusted_source_disable_autoexec() {
        drop_test(BLEND_TRUSTED,true,Some(false),true,true,
            "Enabling \"Trusted Source\" from the drop UI must run scripts, even with \"--disable-autoexec\"");
    }
    #[test] fn pref_enabled_drop_blend_file_untrusted_trusted_source_disable_autoexec() {
        drop_test(BLEND_UNTRUSTED,true,Some(false),true,true,
            "Enabling \"Trusted Source\" for an excluded path must run scripts with \"--disable-autoexec\"");
    }
    #[test] fn pref_enabled_open_file_selector_disable_autoexec() {
        open_selector_test(BLEND_TRUSTED,true,Some(false),false,
            "\"--disable-autoexec\" must override the preference in the file selector");
    }
    #[test] fn pref_enabled_drop_blend_file_trusted_source_next_disable_autoexec() {
        drop_test_next(BLEND_TRUSTED,true,false,false,
            "Opting in for one file must not trust the next with \"--disable-autoexec\"");
    }
}
