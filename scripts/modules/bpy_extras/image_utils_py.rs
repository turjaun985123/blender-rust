//! Rust conversion of upstream Blender file `scripts/modules/bpy_extras/image_utils.py`.
//!
//! Module API (1 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy_extras/image_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 196;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy image data-block loading omitted; path resolution, existence checks and placeholder logic implemented over stand-ins";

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
    ("__all__", "('load_image',)"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("load_image", "imagepath, dirname, place_holder, recursive, ncase_cmp, convert_callback, verbose, relpath, check_existing, force_reload"),
];

/// How `load_image` resolved a request (stand-in result).
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedImage {
    pub name: String,
    pub filepath: String,
    pub placeholder: bool,
    pub check_existing: bool,
}

/// Resolve an image path against a directory and decide whether a
/// placeholder is needed, mirroring `load_image`'s search order:
/// as given, then relative to `dirname`, then placeholder when allowed.
pub fn resolve_image_path(
    imagepath: &str,
    dirname: &str,
    place_holder: bool,
    existing: &[&str],
) -> ModuleResult<LoadedImage> {
    let name = imagepath.rsplit(['/', '\\']).next().unwrap_or(imagepath).to_string();
    if existing.contains(&imagepath) {
        return Ok(LoadedImage { name, filepath: imagepath.to_string(), placeholder: false, check_existing: true });
    }
    if !dirname.is_empty() {
        let joined = format!("{}/{}", dirname.trim_end_matches('/'), name);
        if existing.contains(&joined.as_str()) {
            return Ok(LoadedImage { name, filepath: joined, placeholder: false, check_existing: true });
        }
    }
    if place_holder {
        return Ok(LoadedImage { name, filepath: imagepath.to_string(), placeholder: true, check_existing: false });
    }
    Err(ModuleError::NotFound(imagepath.to_string()))
}

/// Image file extensions Blender recognises for loading.
pub const IMAGE_EXTENSIONS: &[&str] = &[
    ".png", ".jpg", ".jpeg", ".tga", ".bmp", ".tif", ".tiff", ".exr", ".hdr", ".webp",
];

pub fn is_image_path(path: &str) -> bool {
    let lower = path.to_lowercase();
    IMAGE_EXTENSIONS.iter().any(|ext| lower.ends_with(ext))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_then_placeholders() {
        let found = resolve_image_path("tex/a.png", "/proj", false, &["/proj/a.png"]).unwrap();
        assert_eq!(found.filepath, "/proj/a.png");
        assert!(!found.placeholder);
        let ph = resolve_image_path("tex/missing.png", "/proj", true, &[]).unwrap();
        assert!(ph.placeholder);
        assert!(resolve_image_path("tex/missing.png", "/proj", false, &[]).is_err());
        assert!(is_image_path("a.EXR"));
        assert!(!is_image_path("a.blend"));
    }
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
