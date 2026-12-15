//! Catalog add/remove/rename/move/save with undo-push, unsaved tagging and notifiers as actions.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_catalog.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_catalog.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 197;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, PartialEq)]
pub struct Catalog { pub id: String, pub path: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogService { pub catalogs: Vec<Catalog>, pub read_only: bool,
    pub has_unsaved_changes: bool, pub undo_depth: usize }
impl CatalogService {
    pub fn is_read_only(&self) -> bool { self.read_only }
    pub fn find_catalog(&self, id: &str) -> Option<&Catalog> {
        self.catalogs.iter().find(|c| c.id == id)
    }
    pub fn find_catalog_by_path(&self, path: &str) -> Option<&Catalog> {
        self.catalogs.iter().find(|c| c.path == path)
    }
    pub fn undo_push(&mut self) { self.undo_depth += 1; }
    pub fn tag_has_unsaved_changes(&mut self) { self.has_unsaved_changes = true; }
    pub fn create_catalog(&mut self, path: String, id: String) -> Option<String> {
        if self.find_catalog_by_path(&path).is_some() { return None; }
        self.catalogs.push(Catalog { id: id.clone(), path });
        Some(id)
    }
    pub fn prune_catalogs_by_id(&mut self, id: &str) {
        let root = self.find_catalog(id).map(|c| c.path.clone());
        if let Some(root) = root {
            self.catalogs.retain(|c| c.path != root && !c.path.starts_with(&format!("{root}/")));
        }
    }
    pub fn update_catalog_path(&mut self, id: &str, new_path: &str) {
        let old = match self.find_catalog(id) { Some(c) => c.path.clone(), None => return };
        for c in &mut self.catalogs {
            if c.path == old { c.path = new_path.into(); }
            else if let Some(rest) = c.path.strip_prefix(&format!("{old}/")) {
                c.path = format!("{new_path}/{rest}");
            }
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum CatalogAction { NotifyAssetParams, WriteToDisk(String) }
pub fn catalogs_read_only(s: &CatalogService) -> bool { s.is_read_only() }
pub fn cleanup_path(path: &str) -> String {
    path.split('/').map(|p| p.trim()).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("/")
}
pub fn parent_path(path: &str) -> String {
    match path.rfind('/') { Some(i) => path[..i].into(), None => String::new() }
}
pub fn path_name(path: &str) -> &str { path.rsplit('/').next().unwrap_or(path) }
pub fn join_path(parent: &str, name: &str) -> String {
    if parent.is_empty() { name.into() } else { format!("{parent}/{name}") }
}
pub fn catalog_name_ensure_unique(s: &CatalogService, name: &str, parent: &str) -> String {
    if s.find_catalog_by_path(&join_path(parent, name)).is_none() { return name.into(); }
    let mut i = 1;
    loop { let cand = format!("{name}.{i:03}");
           if s.find_catalog_by_path(&join_path(parent, &cand)).is_none() { return cand; } i += 1; }
}
pub fn catalog_add(s: &mut CatalogService, name: &str, parent: &str, new_id: String)
    -> (Option<String>, Vec<CatalogAction>) {
    if s.is_read_only() { return (None, Vec::new()); }
    let unique = catalog_name_ensure_unique(s, name, parent);
    let full = join_path(parent, &unique);
    s.undo_push();
    match s.create_catalog(full, new_id) {
        Some(id) => { s.tag_has_unsaved_changes(); (Some(id), vec![CatalogAction::NotifyAssetParams]) }
        None => (None, Vec::new()),
    }
}
pub fn catalog_remove(s: &mut CatalogService, id: &str) -> Vec<CatalogAction> {
    if s.is_read_only() { return Vec::new(); }
    s.undo_push(); s.tag_has_unsaved_changes(); s.prune_catalogs_by_id(id);
    vec![CatalogAction::NotifyAssetParams]
}
pub fn catalog_rename(s: &mut CatalogService, id: &str, new_name: &str) -> Vec<CatalogAction> {
    if s.is_read_only() { return Vec::new(); }
    let old = match s.find_catalog(id) { Some(c) => c.path.clone(), None => return Vec::new() };
    let new_path = cleanup_path(&join_path(&parent_path(&old), new_name));
    if new_path == old { return Vec::new(); }
    s.undo_push(); s.tag_has_unsaved_changes(); s.update_catalog_path(id, &new_path);
    vec![CatalogAction::NotifyAssetParams]
}
pub fn catalog_move(s: &mut CatalogService, src_id: &str, dst_parent_id: Option<&str>)
    -> Vec<CatalogAction> {
    if s.is_read_only() { return Vec::new(); }
    let src = match s.find_catalog(src_id) { Some(c) => c.path.clone(), None => return Vec::new() };
    let dst_path = match dst_parent_id {
        Some(id) => match s.find_catalog(id) { Some(c) => c.path.clone(), None => return Vec::new() },
        None => String::new(),
    };
    if dst_path == src || dst_path.starts_with(&format!("{src}/")) { return Vec::new(); }
    let unique = catalog_name_ensure_unique(s, path_name(&src), &dst_path);
    let new_path = cleanup_path(&join_path(&dst_path, &unique));
    if new_path == src { return Vec::new(); }
    s.undo_push(); s.tag_has_unsaved_changes(); s.update_catalog_path(src_id, &new_path);
    vec![CatalogAction::NotifyAssetParams]
}
pub fn catalogs_save(s: &mut CatalogService, filepath: &str) -> Vec<CatalogAction> {
    if s.is_read_only() || filepath.is_empty() { return Vec::new(); }
    s.undo_push();
    s.has_unsaved_changes = false;
    vec![CatalogAction::WriteToDisk(filepath.into())]
}
pub fn explode_weak_ref_file_path(relative_identifier: &str) -> Option<String> {
    // Weak refs encode `path/to/file.blend/Collection/Name`; the file part ends
    // at the `.blend` component.
    let idx = relative_identifier.find(".blend")?;
    Some(relative_identifier[..idx + 6].to_string())
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SaveOnFileSave(pub bool);
impl SaveOnFileSave { pub fn set(&mut self, v: bool) { self.0 = v; } pub fn get(&self) -> bool { self.0 } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn add_rename_move_remove() {
        let mut s = CatalogService::default();
        let (a, _) = catalog_add(&mut s, "Props", "", "a".into());
        catalog_add(&mut s, "Chairs", "Props", "b".into());
        assert!(a.is_some());
        catalog_rename(&mut s, "a", "Furniture");
        assert_eq!(s.find_catalog("b").unwrap().path, "Furniture/Chairs");
        catalog_move(&mut s, "b", None);
        assert_eq!(s.find_catalog("b").unwrap().path, "Chairs");
        catalog_remove(&mut s, "a");
        assert!(s.find_catalog("a").is_none());
        assert!(s.undo_depth >= 4 && s.has_unsaved_changes);
    }
    #[test] fn weak_ref_explode() {
        assert_eq!(explode_weak_ref_file_path("/lib/a.blend/Object/Cube").unwrap(), "/lib/a.blend");
    }
}
