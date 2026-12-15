//! Conversion of upstream Blender file `source/blender/python/intern/bpy_interface.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_interface.cc";
pub const ORIGINAL_LINES: u32 = 1271;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); interpreter startup/config, RNA context/module plumbing, addon loading";

pub const LOG_INTERFACE: &str = "bpy.interface";
pub const LOG_RNA: &str = "bpy.rna";
pub const PROXY_MODULE_NAME: &str = "bpy";
pub const EXIT_SINGLETON_ID: &str = "_bpy_detect_exit_singleton";
pub const DEALLOC_TYPE_NAME: &str = "dealloc_obj";
/// Built-in modules table (feature-gated entries marked in comments
/// upstream: manta/aud/_cycles/_bpy_hydra).
pub const INTERNAL_MODULES: &[&str] = &[
    "mathutils", "_bpy_path", "blf", "bl_math", "imbuf", "bmesh",
    "manta", "aud", "_cycles", "gpu", "idprop", "_bpy_hydra",
];
pub const KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break",
    "class", "continue", "def", "del", "elif", "else", "except", "finally", "for",
    "from", "global", "if", "import", "in", "is", "lambda", "nonlocal", "not",
    "or", "pass", "raise", "return", "try", "while", "with", "yield",
];
pub fn string_is_keyword(s: &str) -> bool { KEYWORDS.contains(&s) }
/// Identifier character classes: ASCII via text rules, else Unicode
/// alphanumeric (nodigit variant: alphabetic).
pub fn check_identifier_unicode(ch: char) -> bool {
    (ch as u32) < 255 && (ch.is_ascii_alphanumeric() || ch == '_') || ch.is_alphanumeric()
}
pub fn check_identifier_nodigit_unicode(ch: char) -> bool {
    (ch as u32) < 255 && (ch.is_ascii_alphabetic() || ch == '_') || ch.is_alphabetic()
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PythonEnv { pub use_system_env: bool, pub use_user_env: bool }
impl PythonEnv {
    /// Enabling the system env also enables the user env.
    pub fn use_system(&mut self) { self.use_system_env = true; self.use_user_env = true; }
    pub fn use_user(&mut self) { self.use_user_env = true; }
    /// Isolation is disabled only for (no system env, user env).
    pub fn isolated_override(&self) -> Option<bool> {
        if !self.use_system_env && self.use_user_env { Some(false) } else { None }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContextState {
    pub call_level: i32,
    pub has_context: bool,
    pub context_id: u64,
}
impl ContextState {
    /// `bpy_context_set_ex`: nested calls only bump the level; the first
    /// sets/updates the context. Null context asserts unless allowed.
    pub fn set(&mut self, context_id: Option<u64>, allow_null: bool) -> Result<bool, String> {
        self.call_level += 1;
        if self.call_level > 1 { return Ok(false); }
        match context_id {
            Some(id) => { self.has_context = true; self.context_id = id; Ok(true) }
            None if allow_null => Ok(true),
            None => Err("bpy: Trying to set invalid nullptr context".to_string()),
        }
    }
    /// `bpy_context_clear`: outermost clear invalidates the context.
    pub fn clear(&mut self) -> Result<bool, String> {
        self.call_level -= 1;
        if self.call_level < 0 {
            return Err("ERROR: Python context internal state bug. this should not happen!"
                .to_string());
        }
        if self.call_level == 0 { self.has_context = false; return Ok(true); }
        Ok(false)
    }
}
/// Start/end/reset step order (stand-in records of the real sequence).
pub const START_STEPS: &[&str] = &[
    "config", "extend_inittab", "initialize", "rna_init", "init_modules",
    "atexit_register", "register_disable_all_addons",
];
pub const END_STEPS: &[&str] = &[
    "driver_exit", "context_end", "rna_props_clear_all", "rna_bpy_exit", "rna_exit",
    "intern_string_exit", "app_translations_end", "atexit_unregister", "finalize",
];
pub const RESET_STEPS: &[&str] = &["driver_reset", "app_handlers_reset", "modules_load_user"];
/// Version compatibility for the bpy-as-module build: major+minor must match.
pub fn compatible_version(compile_hex: u32, runtime_hex: u32) -> Result<(), String> {
    let (cmaj, cmin) = (compile_hex >> 24, (compile_hex & 0x00ff_0000) >> 16);
    let (rmaj, rmin) = (runtime_hex >> 24, (runtime_hex & 0x00ff_0000) >> 16);
    if cmaj != rmaj || cmin != rmin {
        return Err(format!(
            "The version of \"bpy\" was compiled with: {}.{}, runtime: {}.{}",
            cmaj, cmin, rmaj, rmin));
    }
    Ok(())
}
/// Clearing context-dict members: keys removed, errors cleared.
pub fn clear_dict_members<'a>(
    dict: &mut std::collections::HashMap<String, String>, members: &[&'a str],
) -> usize {
    let mut removed = 0;
    for member in members {
        if dict.remove(*member).is_some() { removed += 1; }
    }
    removed
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn env_and_context() {
        let mut env = PythonEnv::default();
        env.use_user();
        assert_eq!(env.isolated_override(), None);
        env.use_system();
        assert!(env.use_user_env);
        let mut ctx = ContextState::default();
        assert!(ctx.set(None, false).is_err());
        ctx.call_level = 0;
        assert!(ctx.set(Some(1), false).unwrap());
        assert!(!ctx.set(Some(2), false).unwrap());
        assert!(!ctx.clear().unwrap());
        assert!(ctx.clear().unwrap());
        assert!(string_is_keyword("lambda"));
        assert!(!string_is_keyword("match"));
        assert!(compatible_version(0x030d_0000, 0x030d_0100).is_ok());
        assert!(compatible_version(0x030d_0000, 0x030c_0000).is_err());
    }
}
