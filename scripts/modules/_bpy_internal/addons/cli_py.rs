//! Implementation of Blender's `--addons a,b,c` command-line argument.
//! addon_utils/bpy are stand-ins (callbacks); the enable/refresh logic is ported.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/addons/cli.py";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written-partial: bpy/addon_utils runtime (check/enable/extensions_refresh are callbacks)";
pub const ALL: &[&str] = &["set_from_cli"];
/// Hooks standing in for `addon_utils`.
pub struct AddonHooks<'a> {
    /// check(m)[1]: whether the add-on is already enabled.
    pub check_enabled: &'a dyn Fn(&str) -> bool,
    pub check_extension: &'a dyn Fn(&str) -> bool,
    /// enable(m, persistent=True, refresh_handled=True); None = failure.
    pub enable: &'a dyn Fn(&str) -> bool,
    /// extensions_refresh(ensure_wheels=True, addon_modules_pending=...).
    pub extensions_refresh: &'a mut dyn FnMut(Option<&[String]>),
}
pub fn set_from_cli(addons_as_string: &str, hooks: &mut AddonHooks) {
    let addon_modules: Vec<String> = addons_as_string.split(',').map(str::to_string).collect();
    let extensions: Vec<String> = addon_modules.iter()
        .filter(|m| (hooks.check_extension)(m)).cloned().collect();
    let mut extension_failure = false;
    if !extensions.is_empty() {
        (hooks.extensions_refresh)(Some(&extensions));
    }
    for m in &addon_modules {
        if !(hooks.check_enabled)(m) {
            if !(hooks.enable)(m) && (hooks.check_extension)(m) {
                extension_failure = true;
            }
        }
    }
    // Re-calculate wheels if any extensions failed to be enabled.
    if extension_failure {
        (hooks.extensions_refresh)(None);
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn refresh_on_extension_failure() {
        let mut refreshes: Vec<Option<Vec<String>>> = Vec::new();
        {
            let mut rf = |pending: Option<&[String]>| refreshes.push(pending.map(|p| p.to_vec()));
            let mut hooks = AddonHooks {
                check_enabled: &|_| false,
                check_extension: &|m| m == "ext",
                enable: &|_| false,
                extensions_refresh: &mut rf,
            };
            set_from_cli("ext,plain", &mut hooks);
        }
        assert_eq!(refreshes.len(), 2);
        assert_eq!(refreshes[0], Some(vec!["ext".to_string()]));
        assert_eq!(refreshes[1], None);
    } }
