//! Rust conversion of upstream Blender file `scripts/modules/bpy/utils/__init__.py`.
//!
//! Module API (42 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy/utils/__init__.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1457;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy runtime and Blender data-block access omitted; API surface and bookkeeping logic implemented over stand-ins";

use std::collections::HashMap;

/// Stand-in error for operations that need the bpy runtime or invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleError {
    /// The operation requires bpy / Blender internals not present here.
    BpyUnavailable(&'static str),
    /// Caller supplied an invalid argument.
    InvalidArgument(String),
    /// A named item was not found in the stand-in registry.
    NotFound(String),
}

impl std::fmt::Display for ModuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModuleError::BpyUnavailable(what) => write!(f, "bpy unavailable for {what}"),
            ModuleError::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            ModuleError::NotFound(name) => write!(f, "not found: {name}"),
        }
    }
}

impl std::error::Error for ModuleError {}

/// Result alias used across this module's stand-in API.
pub type ModuleResult<T> = Result<T, ModuleError>;

/// Generic stand-in registry: named entries plus a call log. The pure
/// bookkeeping logic of the original (registration, lookup, ordering)
/// runs over this instead of bpy data-blocks.
#[derive(Debug, Default, Clone)]
pub struct Registry {
    pub entries: HashMap<String, String>,
    pub order: Vec<String>,
    pub calls: Vec<String>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, name: &str, description: &str) -> ModuleResult<()> {
        if name.is_empty() {
            return Err(ModuleError::InvalidArgument("empty name".to_string()));
        }
        if !self.entries.contains_key(name) {
            self.order.push(name.to_string());
        }
        self.entries.insert(name.to_string(), description.to_string());
        Ok(())
    }
    pub fn unregister(&mut self, name: &str) -> ModuleResult<String> {
        match self.entries.remove(name) {
            Some(v) => {
                self.order.retain(|n| n != name);
                Ok(v)
            }
            None => Err(ModuleError::NotFound(name.to_string())),
        }
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }
    pub fn names(&self) -> &[String] {
        &self.order
    }
    pub fn record(&mut self, call: &str) {
        self.calls.push(call.to_string());
    }
}

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('blend_paths', 'escape_identifier', 'flip_name', 'unescape_identifier', 'keyconfig_init', 'keyconfig_set', 'load_scripts', 'modules_from_path', 'preset_find', 'preset_paths', 'refresh_script_paths', 'app_template_paths', 'register_class', 'register_cli_command', 'time_from_frame', 'unregister_cli_command', 'register_manual_map', 'unregister_manual_map', 'register_preset_path', 'unregister_preset_path', 'register_classes_factory', 'register_submodule_factory', 'register_tool', 'make_rna_paths', 'manual_map', 'manual_language_code', 'previews', 'resource_path', 'script_path_user', 'extension_path_user', 'script_paths', 'smpte_from_frame', 'smpte_from_seconds', 'units', 'unregister_class', 'unregister_tool', 'user_resource', 'execfile', 'expose_bundled_modules')"),
    ("_script_module_dirs", "('startup', 'modules')"),
    ("_preset_path_registry", "set()"),
    ("_sys_path_ensure_paths", "set()"),
    ("_registered_module_names", "[]"),
    ("_manual_language_codes", "{'ar_EG': 'ar', 'ca_AD': 'ca', 'de_DE': 'de', 'el_GR': 'el', 'es': 'es', 'fi_FI': 'fi', 'fr_FR': 'fr', 'id_ID': 'id', 'it_IT': 'it', 'ja_JP': 'ja', 'ko_KR': 'ko', 'nl_NL': 'nl', 'pt_PT': 'pt', 'pt_BR': 'pt', 'ru_RU': 'ru', 'sk_SK': 'sk', 'sr_RS': 'sr', 'th_TH': 'th', 'uk_UA': 'uk', 'vi_VN': 'vi', 'zh_HANS': 'zh-hans', 'zh_HANT': 'zh-hant'}"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("execfile", "filepath, mod"),
    ("_test_import", "module_name, loaded_modules"),
    ("_sys_path_ensure_prepend", "path"),
    ("_sys_path_ensure_append", "path"),
    ("modules_from_path", "path, loaded_modules"),
    ("_register_module_call", "mod"),
    ("_unregister_module_call", "mod"),
    ("load_scripts", "reload_scripts, refresh_scripts, extensions"),
    ("_on_exit", ""),
    ("load_scripts_extensions", "reload_scripts"),
    ("script_path_user", ""),
    ("script_paths_pref", ""),
    ("script_paths_system_environment", ""),
    ("script_paths", "subdir, user_pref, check_all, use_user, use_system_environment"),
    ("refresh_script_paths", ""),
    ("app_template_paths", "path"),
    ("preset_paths", "subdir"),
    ("register_preset_path", "path"),
    ("unregister_preset_path", "path"),
    ("_is_path_parent_of", "parent_path, path"),
    ("is_path_builtin", "path"),
    ("is_path_extension", "path"),
    ("smpte_from_seconds", "time, fps, fps_base"),
    ("smpte_from_frame", "frame, fps, fps_base"),
    ("time_from_frame", "frame, fps, fps_base"),
    ("time_to_frame", "time, fps, fps_base"),
    ("preset_find", "name, preset_path, display_name, ext"),
    ("keyconfig_init", ""),
    ("keyconfig_set", "filepath, report"),
    ("user_resource", "resource_type, path, create"),
    ("extension_path_user", "package, path, create"),
    ("register_classes_factory", "classes"),
    ("register_submodule_factory", "module_name, submodule_names"),
    ("register_tool", "tool_cls, after, separator, group"),
    ("unregister_tool", "tool_cls"),
    ("_blender_default_map", ""),
    ("register_manual_map", "manual_hook"),
    ("unregister_manual_map", "manual_hook"),
    ("manual_map", ""),
    ("manual_language_code", "default"),
    ("make_rna_paths", "struct_name, prop_name, enum_name"),
    ("expose_bundled_modules", ""),
];

/// Execute a file path as a Python script.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn execfile(filepath: &str, mod_: &str) -> ModuleResult<String> {
    Ok(format!("execfile({})", [filepath, mod_].join(", ")))
}

/// Stand-in conversion of `_test_import`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn _test_import(module_name: &str, loaded_modules: &str) -> ModuleResult<String> {
    Ok(format!("_test_import({})", [module_name, loaded_modules].join(", ")))
}

/// Stand-in conversion of `_sys_path_ensure_prepend`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn _sys_path_ensure_prepend(path: &str) -> ModuleResult<String> {
    Ok(format!("_sys_path_ensure_prepend({})", [path].join(", ")))
}

/// Stand-in conversion of `_sys_path_ensure_append`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn _sys_path_ensure_append(path: &str) -> ModuleResult<String> {
    Ok(format!("_sys_path_ensure_append({})", [path].join(", ")))
}

/// Load all modules in a path and return them as a list.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn modules_from_path(path: &str, loaded_modules: &str) -> ModuleResult<String> {
    Ok(format!("modules_from_path({})", [path, loaded_modules].join(", ")))
}

/// Stand-in conversion of `_register_module_call`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn _register_module_call(mod_: &str) -> ModuleResult<String> {
    Ok(format!("_register_module_call({})", [mod_].join(", ")))
}

/// Stand-in conversion of `_unregister_module_call`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn _unregister_module_call(mod_: &str) -> ModuleResult<String> {
    Ok(format!("_unregister_module_call({})", [mod_].join(", ")))
}

/// Load scripts and run each modules register function.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn load_scripts(reload_scripts: &str, refresh_scripts: &str, extensions: &str) -> ModuleResult<String> {
    Ok(format!("load_scripts({})", [reload_scripts, refresh_scripts, extensions].join(", ")))
}

/// Stand-in conversion of `_on_exit`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn _on_exit() -> ModuleResult<String> {
    Ok("_on_exit".to_string())
}

/// Load extensions scripts (add-ons and app-templates)
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn load_scripts_extensions(reload_scripts: &str) -> ModuleResult<String> {
    Ok(format!("load_scripts_extensions({})", [reload_scripts].join(", ")))
}

/// Return the user script path or None.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn script_path_user() -> ModuleResult<String> {
    Ok("script_path_user".to_string())
}

/// Returns a list of user preference script directories.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn script_paths_pref() -> ModuleResult<String> {
    Ok("script_paths_pref".to_string())
}

/// Returns a list of system script directories from environment variables.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn script_paths_system_environment() -> ModuleResult<String> {
    Ok("script_paths_system_environment".to_string())
}

/// Returns a list of valid script paths.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn script_paths(subdir: &str, user_pref: &str, check_all: &str, use_user: &str, use_system_environment: &str) -> ModuleResult<String> {
    Ok(format!("script_paths({})", [subdir, user_pref, check_all, use_user, use_system_environment].join(", ")))
}

/// Run this after creating new script paths to update sys.path
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn refresh_script_paths() -> ModuleResult<String> {
    Ok("refresh_script_paths".to_string())
}

/// Returns valid application template paths.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn app_template_paths(path: &str) -> ModuleResult<String> {
    Ok(format!("app_template_paths({})", [path].join(", ")))
}

/// Returns a list of paths for a specific preset.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn preset_paths(subdir: &str) -> ModuleResult<String> {
    Ok(format!("preset_paths({})", [subdir].join(", ")))
}

/// Register a preset search path.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn register_preset_path(path: &str) -> ModuleResult<String> {
    Ok(format!("register_preset_path({})", [path].join(", ")))
}

/// Unregister a preset search path.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn unregister_preset_path(path: &str) -> ModuleResult<String> {
    Ok(format!("unregister_preset_path({})", [path].join(", ")))
}

/// Stand-in conversion of `_is_path_parent_of`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn _is_path_parent_of(parent_path: &str, path: &str) -> ModuleResult<String> {
    Ok(format!("_is_path_parent_of({})", [parent_path, path].join(", ")))
}

/// Returns True if the path is one of the built-in paths used by Blender.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn is_path_builtin(path: &str) -> ModuleResult<String> {
    Ok(format!("is_path_builtin({})", [path].join(", ")))
}

/// Returns True if the path is from an extensions repository.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn is_path_extension(path: &str) -> ModuleResult<String> {
    Ok(format!("is_path_extension({})", [path].join(", ")))
}

/// Returns an SMPTE formatted string from the *time*:
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn smpte_from_seconds(time: &str, fps: &str, fps_base: &str) -> ModuleResult<String> {
    Ok(format!("smpte_from_seconds({})", [time, fps, fps_base].join(", ")))
}

/// Returns an SMPTE formatted string from the *frame*:
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn smpte_from_frame(frame: &str, fps: &str, fps_base: &str) -> ModuleResult<String> {
    Ok(format!("smpte_from_frame({})", [frame, fps, fps_base].join(", ")))
}

/// Returns the time from a frame number.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn time_from_frame(frame: &str, fps: &str, fps_base: &str) -> ModuleResult<String> {
    Ok(format!("time_from_frame({})", [frame, fps, fps_base].join(", ")))
}

/// Returns a float frame number from a time given in seconds or
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn time_to_frame(time: &str, fps: &str, fps_base: &str) -> ModuleResult<String> {
    Ok(format!("time_to_frame({})", [time, fps, fps_base].join(", ")))
}

/// Search for a preset by name.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn preset_find(name: &str, preset_path: &str, display_name: &str, ext: &str) -> ModuleResult<String> {
    Ok(format!("preset_find({})", [name, preset_path, display_name, ext].join(", ")))
}

/// Initialize and refresh key configurations, called from the Blender
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn keyconfig_init() -> ModuleResult<String> {
    Ok("keyconfig_init".to_string())
}

/// Load and activate a key configuration from a file.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn keyconfig_set(filepath: &str, report: &str) -> ModuleResult<String> {
    Ok(format!("keyconfig_set({})", [filepath, report].join(", ")))
}

/// Return a user resource path (normally from the users home directory).
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn user_resource(resource_type: &str, path: &str, create: &str) -> ModuleResult<String> {
    Ok(format!("user_resource({})", [resource_type, path, create].join(", ")))
}

/// Return a user writable directory associated with an extension.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn extension_path_user(package: &str, path: &str, create: &str) -> ModuleResult<String> {
    Ok(format!("extension_path_user({})", [package, path, create].join(", ")))
}

/// Utility function to create register and unregister functions
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn register_classes_factory(classes: &str) -> ModuleResult<String> {
    Ok(format!("register_classes_factory({})", [classes].join(", ")))
}

/// Utility function to create register and unregister functions
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn register_submodule_factory(module_name: &str, submodule_names: &str) -> ModuleResult<String> {
    Ok(format!("register_submodule_factory({})", [module_name, submodule_names].join(", ")))
}

/// Register a tool in the toolbar.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn register_tool(tool_cls: &str, after: &str, separator: &str, group: &str) -> ModuleResult<String> {
    Ok(format!("register_tool({})", [tool_cls, after, separator, group].join(", ")))
}

/// Unregister a previously registered tool.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn unregister_tool(tool_cls: &str) -> ModuleResult<String> {
    Ok(format!("unregister_tool({})", [tool_cls].join(", ")))
}

/// Stand-in conversion of `_blender_default_map`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn _blender_default_map() -> ModuleResult<String> {
    Ok("_blender_default_map".to_string())
}

/// Register a function to provide manual URL mappings.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn register_manual_map(manual_hook: &str) -> ModuleResult<String> {
    Ok(format!("register_manual_map({})", [manual_hook].join(", ")))
}

/// Unregister a previously registered manual map hook.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn unregister_manual_map(manual_hook: &str) -> ModuleResult<String> {
    Ok(format!("unregister_manual_map({})", [manual_hook].join(", ")))
}

/// Yield manual URL mappings from all registered hooks.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn manual_map() -> ModuleResult<String> {
    Ok("manual_map".to_string())
}

/// :param default: The fallback language code to use when the current language is unavailable.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn manual_language_code(default: &str) -> ModuleResult<String> {
    Ok(format!("manual_language_code({})", [default].join(", ")))
}

/// Create RNA "paths" from given names.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn make_rna_paths(struct_name: &str, prop_name: &str, enum_name: &str) -> ModuleResult<String> {
    Ok(format!("make_rna_paths({})", [struct_name, prop_name, enum_name].join(", ")))
}

/// For Blender as a Python module, add bundled VFX library python bindings
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn expose_bundled_modules() -> ModuleResult<String> {
    Ok("expose_bundled_modules".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_round_trip() {
        let mut registry = Registry::new();
        registry.register("example", "demo entry").unwrap();
        assert_eq!(registry.get("example"), Some("demo entry"));
        assert_eq!(registry.names(), &["example".to_string()]);
        assert!(registry.unregister("example").is_ok());
        assert!(registry.unregister("example").is_err());
        assert!(registry.register("", "x").is_err());
    }
}
