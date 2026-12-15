//! Asset-library list tree grouping (extension repos, project libraries) and rename rules.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/ED_asset_library_ui.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/ED_asset_library_ui.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 117;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: tree-view widget construction and layout drawing recorded as row/layout actions, not executed";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetLibraryType { Local, All, Essentials, OnlineEssentials, Custom }
#[derive(Clone, Debug, PartialEq)]
pub struct UserLibrary { pub name: String, pub project_defined: bool, pub extension_repo: Option<String> }
#[derive(Clone, Debug, PartialEq)]
pub struct AnyAssetLibraryDefinition { pub ty: AssetLibraryType,
    pub user_library: Option<UserLibrary>, pub extension_repo: Option<String> }
impl AnyAssetLibraryDefinition {
    pub fn is_extension_repo(&self) -> bool {
        self.user_library.is_none() && self.extension_repo.is_some()
    }
    pub fn is_project_library(&self) -> bool {
        self.user_library.as_ref().map(|u| u.project_defined).unwrap_or(false)
    }
    pub fn supports_renaming(&self) -> bool { self.user_library.is_some() }
    pub fn rename(&mut self, new_name: &str) -> bool {
        if new_name.trim().is_empty() { return false; }
        match &mut self.user_library { Some(u) => { u.name = new_name.into(); true } None => false }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum LibraryListRow {
    ExtensionRepo { repo: String, index: usize, activatable: bool },
    ProjectHeading,
    Library { name: String, index: usize, parent: Option<String> },
}
#[derive(Clone, Debug, PartialEq)]
pub struct AssetLibraryList { pub rows: Vec<LibraryListRow>, pub is_flat: bool }
/// Group extension-repo libraries under their repo row and project libraries
/// under a project heading, mirroring the templated tree build.
pub fn build_library_list(libraries: &[AnyAssetLibraryDefinition]) -> AssetLibraryList {
    let mut rows = Vec::new();
    let mut repo_parent: Option<String> = None;
    let mut project_group = false;
    for (i, lib) in libraries.iter().enumerate() {
        if lib.is_extension_repo() {
            repo_parent = lib.extension_repo.clone();
            rows.push(LibraryListRow::ExtensionRepo {
                repo: repo_parent.clone().unwrap_or_default(), index: i, activatable: false });
            continue;
        }
        let mut parent = None;
        if let (Some(repo), Some(lib_repo)) = (&repo_parent,
            lib.user_library.as_ref().and_then(|u| u.extension_repo.as_ref())) {
            if repo == lib_repo { parent = Some(repo.clone()); }
        }
        if lib.is_project_library() {
            if !project_group { rows.push(LibraryListRow::ProjectHeading); project_group = true; }
            parent = Some("project".into());
        }
        rows.push(LibraryListRow::Library {
            name: lib.user_library.as_ref().map(|u| u.name.clone()).unwrap_or_default(),
            index: i, parent });
    }
    let is_flat = repo_parent.is_none() && !project_group;
    AssetLibraryList { rows, is_flat }
}
pub const DEFAULT_ROWS: i32 = 5;
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutAction { TreeView { description: String, default_rows: i32 },
    ActiveLibrarySettings { name: String } }
pub fn draw_library_list(description: &str) -> LayoutAction {
    LayoutAction::TreeView { description: description.into(), default_rows: DEFAULT_ROWS }
}
pub fn draw_active_library_settings(library: &AnyAssetLibraryDefinition) -> Option<LayoutAction> {
    library.user_library.as_ref().map(|u| LayoutAction::ActiveLibrarySettings { name: u.name.clone() })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn lib(name: &str, repo: Option<&str>, project: bool) -> AnyAssetLibraryDefinition {
        AnyAssetLibraryDefinition { ty: AssetLibraryType::Custom,
            user_library: Some(UserLibrary { name: name.into(), project_defined: project,
                extension_repo: repo.map(|s| s.to_string()) }),
            extension_repo: repo.map(|s| s.to_string()) }
    }
    #[test] fn grouping() {
        let libs = vec![
            AnyAssetLibraryDefinition { ty: AssetLibraryType::Custom, user_library: None,
                extension_repo: Some("repo1".into()) },
            lib("A", Some("repo1"), false), lib("P", None, true)];
        let list = build_library_list(&libs);
        assert!(!list.is_flat);
        assert!(matches!(list.rows[0], LibraryListRow::ExtensionRepo { activatable: false, .. }));
        assert!(list.rows.iter().any(|r| matches!(r, LibraryListRow::ProjectHeading)));
    }
    #[test] fn rename_rules() {
        let mut l = lib("A", None, false);
        assert!(l.supports_renaming() && l.rename("B") && !l.rename("  "));
    }
}
