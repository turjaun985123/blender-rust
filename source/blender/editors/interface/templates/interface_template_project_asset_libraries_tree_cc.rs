//! Interface template: `interface_template_project_asset_libraries_tree.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_project_asset_libraries_tree.cc";
pub const ORIGINAL_LINES: u32 = 154;
pub const STATUS: &str = "written";

//! Project asset-libraries list template.
pub mod library_flags { pub const PROJECT_DEFINED: u32 = 1 << 0;
    pub const USE_REMOTE_URL: u32 = 1 << 1; pub const DISABLED: u32 = 1 << 2; }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetLibrary { pub name: String, pub flags: u32, pub remote_url: String,
    pub invalid_uuid: bool, pub built_in: bool }
impl AssetLibrary {
    pub fn project_local(name: &str) -> Self { Self { name: name.into(),
        flags: library_flags::PROJECT_DEFINED, remote_url: String::new(),
        invalid_uuid: false, built_in: false } }
    pub fn is_remote(&self) -> bool { self.flags & library_flags::USE_REMOTE_URL != 0 }
    pub fn is_disabled(&self) -> bool { self.flags & library_flags::DISABLED != 0 }
    pub fn icon(&self) -> &'static str {
        if self.built_in { "NONE" } else if self.is_remote() { "INTERNET" } else { "DISK_DRIVE" } }
    /// Error badge: enabled remote library without URL, or invalid UUID.
    pub fn has_error(&self) -> bool {
        (!self.built_in && !self.is_disabled() && self.is_remote() && self.remote_url.is_empty())
            || (!self.is_remote() && self.invalid_uuid) }
    pub fn row_enabled(&self) -> bool { !(!self.is_remote() && self.invalid_uuid) }
    pub fn enabled_icon(&self) -> &'static str {
        if self.is_disabled() { "CHECKBOX_DEHLT" } else { "CHECKBOX_HLT" } }
}
/// project_ui_asset_libraries: project-defined only; remote libraries are
/// hidden unless the experimental remote-libraries preference is on.
pub fn project_ui_asset_libraries(all: &[AssetLibrary], remote_experimental: bool) -> Vec<AssetLibrary> {
    all.iter().filter(|l| l.flags & library_flags::PROJECT_DEFINED != 0)
        .filter(|l| remote_experimental || !l.is_remote()).cloned().collect() }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryRow { pub label: String, pub icon: &'static str, pub suffix: Option<&'static str>,
    pub error: bool, pub enabled: bool, pub checkbox: Option<&'static str>, pub active: bool }
pub fn build_row(library: &AssetLibrary, index: usize, active_index: i32) -> LibraryRow {
    LibraryRow { label: library.name.clone(), icon: library.icon(),
        suffix: if library.built_in { Some("Built-In") } else { None },
        error: library.has_error(), enabled: library.row_enabled(),
        checkbox: if library.built_in { None } else { Some(library.enabled_icon()) },
        active: active_index >= 0 && index == active_index as usize } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibrariesTemplate { pub rows: Vec<LibraryRow>, pub add_menu: bool,
    pub remove_enabled: bool, pub remove_index: i32, pub show_settings: bool }
/// Whole template plan; without a project there is nothing to edit.
pub fn template_project_asset_libraries_tree(has_project: bool, libraries: &[AssetLibrary],
    active_index: i32, remote_experimental: bool) -> Option<LibrariesTemplate> {
    if !has_project { return None; }
    let libs = project_ui_asset_libraries(libraries, remote_experimental);
    let in_range = active_index >= 0 && (active_index as usize) < libs.len();
    Some(LibrariesTemplate {
        rows: libs.iter().enumerate().map(|(i, l)| build_row(l, i, active_index)).collect(),
        add_menu: remote_experimental,
        remove_enabled: in_range && !libs[active_index as usize].built_in,
        remove_index: active_index, show_settings: in_range })
}
/// on_activate sets the project's active library index.
pub fn on_activate(active_index: &mut i32, index_in_list: usize) { *active_index = index_in_list as i32; }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn filtering_and_errors() {
        let mut remote = AssetLibrary::project_local("Remote");
        remote.flags |= library_flags::USE_REMOTE_URL;
        let libs = vec![AssetLibrary::project_local("Local"), remote];
        assert_eq!(project_ui_asset_libraries(&libs, false).len(), 1);
        let shown = project_ui_asset_libraries(&libs, true);
        assert!(shown[1].has_error()); // enabled remote, empty URL
    }
    #[test] fn template_plan() {
        assert!(template_project_asset_libraries_tree(false, &[], 0, false).is_none());
        let libs = vec![AssetLibrary::project_local("A")];
        let t = template_project_asset_libraries_tree(true, &libs, 0, false).unwrap();
        assert!(t.remove_enabled && t.show_settings && !t.add_menu);
        let t = template_project_asset_libraries_tree(true, &libs, 5, true).unwrap();
        assert!(!t.remove_enabled && !t.show_settings && t.add_menu);
    }
}
