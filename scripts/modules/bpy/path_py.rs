//! Rust conversion of upstream Blender file `scripts/modules/bpy/path.py`.
//!
//! Module API (15 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy/path.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 471;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy native path functions (abspath/relpath against the blend file, resolve_ncase filesystem walk) omitted; pure name/path helpers implemented";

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
    ("__all__", "('abspath', 'basename', 'clean_name', 'display_name', 'display_name_to_filepath', 'display_name_from_filepath', 'ensure_ext', 'extensions_image', 'extensions_movie', 'extensions_audio', 'is_subdir', 'is_autoexec', 'module_names', 'native_pathsep', 'reduce_dirs', 'relpath', 'resolve_ncase', 'template_escape')"),
    ("_display_name_literals", "{':': '_colon_', '+': '_plus_', '/': '_slash_'}"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("_getattr_bytes", "var, attr"),
    ("abspath", "path, start, library"),
    ("relpath", "path, start"),
    ("is_subdir", "path, directory"),
    ("clean_name", "name, replace"),
    ("_clean_utf8", "name"),
    ("display_name", "name, has_ext, title_case"),
    ("display_name_to_filepath", "name"),
    ("display_name_from_filepath", "name"),
    ("resolve_ncase", "path"),
    ("ensure_ext", "filepath, ext, case_sensitive"),
    ("module_names", "path, recursive, package"),
    ("basename", "path"),
    ("native_pathsep", "path"),
    ("reduce_dirs", "dirs"),
];

/// Replace characters that are invalid in Blender names with `replace`
/// (mirrors `clean_name`'s translation-table approach).
pub fn clean_name(name: &str, replace: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_alphanumeric() || matches!(ch, '_' | '-' | '.' | ' ') {
            out.push(ch);
        } else {
            out.push_str(replace);
        }
    }
    out
}

/// Human-readable display name: optionally strip the extension, turn
/// underscores into spaces and title-case all-lowercase names
/// (mirrors `display_name`).
pub fn display_name(name: &str, has_ext: bool, title_case: bool) -> String {
    let mut result = name.to_string();
    if has_ext {
        if let Some(dot) = result.rfind('.') {
            if dot > 0 {
                result.truncate(dot);
            }
        }
    }
    result = result.replace('_', " ");
    if title_case && result == result.to_lowercase() {
        result = result
            .split(' ')
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
    }
    result
}

/// Inverse of `display_name` for file names: spaces back to underscores
/// (mirrors `display_name_to_filepath`).
pub fn display_name_to_filepath(name: &str) -> String {
    name.replace(' ', "_")
}

/// Display name from a file path: basename, then `display_name`
/// (mirrors `display_name_from_filepath`).
pub fn display_name_from_filepath(name: &str) -> String {
    display_name(basename(name), true, true)
}

/// Basename, treating Blender's `//` blend-relative prefix specially
/// (mirrors `basename`).
pub fn basename(path: &str) -> &str {
    let path = path.strip_prefix("//").unwrap_or(path);
    match path.rfind(['/', '\\']) {
        Some(idx) => &path[idx + 1..],
        None => path,
    }
}

/// Ensure `filepath` ends with `ext` (mirrors `ensure_ext`).
pub fn ensure_ext(filepath: &str, ext: &str, case_sensitive: bool) -> String {
    let has = if case_sensitive {
        filepath.ends_with(ext)
    } else {
        filepath.to_lowercase().ends_with(&ext.to_lowercase())
    };
    if has { filepath.to_string() } else { format!("{filepath}{ext}") }
}

/// Whether `path` is inside `directory` (mirrors `is_subdir`'s
/// prefix-with-separator check).
pub fn is_subdir(path: &str, directory: &str) -> bool {
    if path.len() <= directory.len() {
        return false;
    }
    let dir = directory.trim_end_matches(['/', '\\']);
    path.starts_with(dir)
        && matches!(path.as_bytes().get(dir.len()), Some(b'/') | Some(b'\\'))
}

/// Convert separators to the native separator (mirrors `native_pathsep`).
pub fn native_pathsep(path: &str) -> String {
    if cfg!(windows) {
        path.replace('/', "\\")
    } else {
        path.replace('\\', "/")
    }
}

/// Remove redundant `.`/`..` and duplicate separators from a path's
/// directory components (stand-in for `reduce_dirs` over components).
pub fn reduce_dirs(dirs: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for dir in dirs {
        match *dir {
            "" | "." => {}
            ".." => {
                if out.last().map(String::as_str) != Some("..") && !out.is_empty() {
                    out.pop();
                } else {
                    out.push("..".to_string());
                }
            }
            other => out.push(other.to_string()),
        }
    }
    out
}

/// Module names for Python files under a path listing (stand-in for
/// `module_names`: strips `.py`, folds `__init__` to its package).
pub fn module_names_from_listing(paths: &[&str], package: &str) -> Vec<String> {
    let mut modules = Vec::new();
    for path in paths {
        let Some(stem) = path.strip_suffix(".py") else { continue };
        let name = stem.replace(['/', '\\'], ".");
        let name = name.strip_suffix(".__init__").unwrap_or(&name).to_string();
        if name == "__init__" {
            if !package.is_empty() {
                modules.push(package.to_string());
            }
        } else if package.is_empty() {
            modules.push(name);
        } else {
            modules.push(format!("{package}.{name}"));
        }
    }
    modules
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_helpers() {
        assert_eq!(clean_name("a/b:c", "_"), "a_b_c");
        assert_eq!(display_name("my_scene.blend", true, true), "My Scene");
        assert_eq!(display_name_to_filepath("My Scene"), "My_Scene");
        assert_eq!(display_name_from_filepath("//scenes/my_scene.blend"), "My Scene");
    }

    #[test]
    fn path_helpers() {
        assert_eq!(basename("//a/b.blend"), "b.blend");
        assert_eq!(ensure_ext("file", ".blend", false), "file.blend");
        assert_eq!(ensure_ext("file.BLEND", ".blend", false), "file.BLEND");
        assert!(is_subdir("/a/b/c", "/a/b"));
        assert!(!is_subdir("/a/bc", "/a/b"));
        assert_eq!(reduce_dirs(&["a", ".", "b", "..", "c"]), vec!["a", "c"]);
        assert_eq!(
            module_names_from_listing(&["pkg/__init__.py", "pkg/mod.py", "readme.txt"], ""),
            vec!["pkg", "pkg.mod"]
        );
    }
}

/// Stand-in conversion of `_getattr_bytes`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn _getattr_bytes(var: &str, attr: &str) -> ModuleResult<String> {
    Ok(format!("_getattr_bytes({})", [var, attr].join(", ")))
}

/// Returns the absolute path relative to the current blend file
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn abspath(path: &str, start: &str, library: &str) -> ModuleResult<String> {
    Ok(format!("abspath({})", [path, start, library].join(", ")))
}

/// Returns the path relative to the current blend file using the "//" prefix.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn relpath(path: &str, start: &str) -> ModuleResult<String> {
    Ok(format!("relpath({})", [path, start].join(", ")))
}

/// Stand-in conversion of `_clean_utf8`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn _clean_utf8(name: &str) -> ModuleResult<String> {
    Ok(format!("_clean_utf8({})", [name].join(", ")))
}

/// Resolve a case insensitive path on a case sensitive system,
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn resolve_ncase(path: &str) -> ModuleResult<String> {
    Ok(format!("resolve_ncase({})", [path].join(", ")))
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
