//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Import user-extension hook dispatch and mutating argument wrapper.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/imp/user_extensions.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 34;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Wrapper to pass a value by reference into hooks.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MutatingArgument<T> { pub value: T }
impl<T> MutatingArgument<T> {
    pub fn new(value: T) -> Self { Self { value } }
}

pub trait ImportExtension {
    fn module_name(&self) -> &str;
    fn is_critical(&self) -> bool { false }
    fn has_hook(&self, hook_name: &str) -> bool;
    fn run_hook(&mut self, hook_name: &str) -> Result<(), String>;
}

/// Dispatch one hook to all import extensions in order; critical
/// failures abort the import, others are logged and swallowed.
pub fn import_user_extensions(extensions: &mut [Box<dyn ImportExtension>],
                              hook_name: &str,
                              log: &mut Vec<String>) -> Result<(), String> {
    for extension in extensions.iter_mut() {
        if !extension.has_hook(hook_name) { continue; }
        if let Err(e) = extension.run_hook(hook_name) {
            if extension.is_critical() {
                log.push(format!(
                    "Critical extension hook {hook_name} fails on {}: {e}",
                    extension.module_name()));
                return Err("Import aborted due to critical extension failure".into());
            }
            // Original logs (hook_name, "fails on", extension) then the
            // exception text.
            log.push(format!("{hook_name} fails on {}", extension.module_name()));
            log.push(e);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Ext { critical: bool }
    impl ImportExtension for Ext {
        fn module_name(&self) -> &str { "imp_ext" }
        fn is_critical(&self) -> bool { self.critical }
        fn has_hook(&self, _hook: &str) -> bool { true }
        fn run_hook(&mut self, _hook: &str) -> Result<(), String> {
            Err("bad".into())
        }
    }
    #[test]
    fn mutating_argument() {
        let mut arg = MutatingArgument::new(None::<i32>);
        arg.value = Some(3);
        assert_eq!(arg.value, Some(3));
    }
    #[test]
    fn critical_aborts() {
        let mut exts: Vec<Box<dyn ImportExtension>> =
            vec![Box::new(Ext { critical: true })];
        let mut log = vec![];
        assert!(import_user_extensions(&mut exts, "h", &mut log).is_err());
    }
}
