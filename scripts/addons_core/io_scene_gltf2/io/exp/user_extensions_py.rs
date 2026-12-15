//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Export user-extension hook dispatch.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/exp/user_extensions.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 31;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// A user extension: named hooks that may fail; critical extensions
/// abort the export on failure.
pub trait ExportExtension {
    fn module_name(&self) -> &str;
    fn is_critical(&self) -> bool { false }
    fn has_hook(&self, hook_name: &str) -> bool;
    /// Run the hook; Err carries the exception message.
    fn run_hook(&mut self, hook_name: &str) -> Result<(), String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HookOutcome {
    /// Hook ran (or extension lacks the hook).
    Ok,
    /// Non-critical failure, logged and swallowed.
    Logged(String),
    /// Critical failure: export aborted.
    Aborted(String),
}

/// Dispatch one hook to all extensions in order. The first argument's
/// extensions dict is initialised by the caller when present
/// (`ensure_extensions_dict`).
pub fn export_user_extensions(extensions: &mut [Box<dyn ExportExtension>],
                              hook_name: &str,
                              log: &mut Vec<String>) -> Result<(), String> {
    for extension in extensions.iter_mut() {
        if !extension.has_hook(hook_name) { continue; }
        if let Err(e) = extension.run_hook(hook_name) {
            if extension.is_critical() {
                log.push(format!(
                    "Critical extension hook {hook_name} fails on {}: {e}",
                    extension.module_name()));
                return Err("Export aborted due to critical extension failure".into());
            }
            log.push(format!("Extension hook {hook_name} fails on {}",
                             extension.module_name()));
            log.push(e);
        }
    }
    Ok(())
}

/// If the first hook argument carries an extensions dict slot, make
/// sure it exists before dispatch.
pub fn ensure_extensions_dict(slot: &mut Option<std::collections::BTreeMap<String, String>>) {
    if slot.is_none() { *slot = Some(Default::default()); }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Ext { critical: bool, fail: bool }
    impl ExportExtension for Ext {
        fn module_name(&self) -> &str { "my_ext" }
        fn is_critical(&self) -> bool { self.critical }
        fn has_hook(&self, _hook: &str) -> bool { true }
        fn run_hook(&mut self, _hook: &str) -> Result<(), String> {
            if self.fail { Err("boom".into()) } else { Ok(()) }
        }
    }
    #[test]
    fn non_critical_failure_is_logged() {
        let mut exts: Vec<Box<dyn ExportExtension>> =
            vec![Box::new(Ext { critical: false, fail: true })];
        let mut log = vec![];
        assert!(export_user_extensions(&mut exts, "hook", &mut log).is_ok());
        assert_eq!(log.len(), 2);
    }
    #[test]
    fn critical_failure_aborts() {
        let mut exts: Vec<Box<dyn ExportExtension>> =
            vec![Box::new(Ext { critical: true, fail: true })];
        let mut log = vec![];
        assert!(export_user_extensions(&mut exts, "hook", &mut log).is_err());
        assert!(log[0].starts_with("Critical extension hook"));
    }
}
