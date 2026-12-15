//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Install-path redirection modelled; bpy user-scripts lookup
//! is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/feature_sets/__init__.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 16;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy.utils.script_path_user omitted (install-path join and package __path__ modelled)";

/// Directory name appended to the user scripts path.
pub const INSTALL_DIR_NAME: &str = "rigify";

/// `_install_path`: user scripts directory joined with `rigify`, so
/// feature-set modules load from there instead of the installation.
pub fn install_path(script_path_user: &str) -> String {
    format!("{}/{}", script_path_user.trim_end_matches('/'), INSTALL_DIR_NAME)
}

/// Package `__path__` upstream: exactly the install path.
pub fn package_path(script_path_user: &str) -> Vec<String> {
    vec![install_path(script_path_user)]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn install_path_joins() {
        assert_eq!(install_path("/home/u/.config/blender/scripts"),
            "/home/u/.config/blender/scripts/rigify");
        assert_eq!(package_path("/x/"), vec!["/x/rigify".to_string()]);
    }
}
