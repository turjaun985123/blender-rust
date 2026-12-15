//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Native bridge library location.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/com/library.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy.utils.resource_path lookup omitted (platform naming and base-directory selection modelled over plain data)";

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform { Windows, MacOs, Unix }
impl Platform {
    pub fn current() -> Self {
        if cfg!(target_os = "windows") { Self::Windows }
        else if cfg!(target_os = "macos") { Self::MacOs }
        else { Self::Unix }
    }
    pub fn library_filename(self, lib_name: &str) -> String {
        match self {
            Self::Windows => format!("{lib_name}.dll"),
            Self::MacOs => format!("lib{lib_name}.dylib"),
            Self::Unix => format!("lib{lib_name}.so"),
        }
    }
}

/// Resource roots as reported by bpy.utils.resource_path.
#[derive(Debug, Clone, Default)]
pub struct ResourcePaths {
    pub system_libs: Option<PathBuf>,
    pub local: Option<PathBuf>,
    /// Whether `<dirname(local)>/blender.shared` exists (Windows).
    pub blender_shared_exists: bool,
}

/// Library path beside the add-on (system install) or in Blender's
/// shared library directory (bundled install); None when neither
/// resource root is available.
pub fn dll_path(lib_name: &str, platform: Platform,
                resources: &ResourcePaths) -> Option<PathBuf> {
    let filename = platform.library_filename(lib_name);
    if let Some(system_libs) = &resources.system_libs {
        // System installs place the library beside the add-on.
        return Some(system_libs.join("scripts").join("addons_core")
            .join("io_scene_gltf2").join(filename));
    }
    if let Some(local) = &resources.local {
        // Bundled beside the shared libraries it depends on; directory
        // names match scripts/site/sitecustomize.py.
        let mut base = local.parent().map(|p| p.to_path_buf())
            .unwrap_or_else(|| local.clone());
        if platform != Platform::Windows {
            base = base.join("lib");
        } else if resources.blender_shared_exists {
            // Absent when built as a Python module, which keeps its
            // libraries in the root directory.
            base = base.join("blender.shared");
        }
        return Some(base.join(filename));
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DllStatus {
    Available(PathBuf),
    LocationUnknown(String),
    NotFound(PathBuf),
}
impl DllStatus {
    pub fn exists(&self) -> bool { matches!(self, Self::Available(_)) }
    pub fn message(&self, lib_display_name: &str) -> String {
        match self {
            Self::Available(p) => format!(
                "INFO {lib_display_name} is available, use library at {}", p.display()),
            Self::LocationUnknown(_) => format!(
                "ERROR {lib_display_name} is not available because its location could not be determined"),
            Self::NotFound(p) => format!(
                "ERROR {lib_display_name} is not available because library could not be found at {}",
                p.display()),
        }
    }
}

pub fn dll_exists(lib_name: &str, lib_display_name: &str, platform: Platform,
                  resources: &ResourcePaths) -> DllStatus {
    match dll_path(lib_name, platform, resources) {
        None => DllStatus::LocationUnknown(lib_display_name.to_string()),
        Some(path) => {
            if path.exists() && path.is_file() {
                DllStatus::Available(path)
            } else {
                DllStatus::NotFound(absolute(&path))
            }
        }
    }
}

fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() { path.to_path_buf() }
    else {
        std::env::current_dir().unwrap_or_default().join(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn platform_names() {
        assert_eq!(Platform::Windows.library_filename("bf_intern_draco_bridge"),
                   "bf_intern_draco_bridge.dll");
        assert_eq!(Platform::MacOs.library_filename("x"), "libx.dylib");
        assert_eq!(Platform::Unix.library_filename("x"), "libx.so");
    }
    #[test]
    fn system_libs_layout() {
        let res = ResourcePaths {
            system_libs: Some(PathBuf::from("/opt/blender")),
            ..Default::default()
        };
        assert_eq!(dll_path("bf_intern_ktx_bridge", Platform::Unix, &res),
                   Some(PathBuf::from(
                       "/opt/blender/scripts/addons_core/io_scene_gltf2/libbf_intern_ktx_bridge.so")));
    }
    #[test]
    fn bundled_layouts() {
        let res = ResourcePaths {
            local: Some(PathBuf::from("/opt/blender/5.0")),
            blender_shared_exists: true, ..Default::default()
        };
        assert_eq!(dll_path("x", Platform::Unix, &res),
                   Some(PathBuf::from("/opt/blender/lib/libx.so")));
        assert_eq!(dll_path("x", Platform::Windows, &res),
                   Some(PathBuf::from("/opt/blender/blender.shared/x.dll")));
        assert_eq!(dll_path("x", Platform::Unix, &ResourcePaths::default()), None);
    }
}
