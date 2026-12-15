//! Interface template: `interface_template_project_splash.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_project_splash.cc";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written";

//! Project splash-image template.
pub const CREATE_OPERATOR: &str = "PROJECT_OT_splash_image_create";
pub const CLEAR_OPERATOR: &str = "PROJECT_OT_splash_image_clear";
pub const PREVIEW_MAX_WIDTH: u32 = 1000;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplashTemplate {
    /// No project: nothing drawn.
    NoProject,
    /// No splash path yet: single create button.
    CreateOnly { operator: &'static str, label: &'static str, icon: &'static str },
    /// Path set: disabled path field + create/clear icon buttons, then the
    /// image (keyed by path:mtime:size for reload) or an error label.
    WithPath { path: String, path_field_enabled: bool, create_operator: &'static str,
        clear_operator: &'static str, image_key: Option<String>, error_label: Option<&'static str> },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileStat { pub mtime: i64, pub size: i64 }
/// Reload key: `filepath:mtime:size`.
pub fn image_key(filepath: &str, stat: FileStat) -> String {
    format!("{filepath}:{}:{}", stat.mtime, stat.size) }
pub fn template_project_splash(has_project: bool, splash_path: &str,
                               resolved_filepath: &str, stat: Option<FileStat>,
                               image_loaded: bool) -> SplashTemplate {
    if !has_project { return SplashTemplate::NoProject; }
    if splash_path.is_empty() {
        return SplashTemplate::CreateOnly { operator: CREATE_OPERATOR,
            label: "Create from Image...", icon: "FILEBROWSER" }; }
    let key = match stat { Some(s) if !resolved_filepath.is_empty() =>
        Some(image_key(resolved_filepath, s)), _ => None };
    let loaded = key.is_some() && image_loaded;
    SplashTemplate::WithPath { path: splash_path.to_string(), path_field_enabled: false,
        create_operator: CREATE_OPERATOR, clear_operator: CLEAR_OPERATOR,
        image_key: if loaded { key } else { None },
        error_label: if loaded { None } else { Some("Failed to load splash image") } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn states() {
        assert_eq!(template_project_splash(false, "", "", None, false), SplashTemplate::NoProject);
        assert!(matches!(template_project_splash(true, "", "", None, false),
            SplashTemplate::CreateOnly { .. }));
        let ok = template_project_splash(true, "splash.png", "/p/splash.png",
            Some(FileStat { mtime: 10, size: 20 }), true);
        assert!(matches!(ok, SplashTemplate::WithPath { image_key: Some(_), error_label: None, .. }));
        let bad = template_project_splash(true, "splash.png", "/p/splash.png", None, false);
        assert!(matches!(bad, SplashTemplate::WithPath { error_label: Some(_), .. }));
    }
    #[test] fn key_format() { assert_eq!(image_key("/a.png", FileStat { mtime: 1, size: 2 }), "/a.png:1:2"); }
}
