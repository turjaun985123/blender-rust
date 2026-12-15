//! Editor-level catalog API declarations over catalog-tree stand-ins.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/ED_asset_catalog.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/ED_asset_catalog.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 79;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct CatalogId(pub String);
#[derive(Clone, Debug, PartialEq)]
pub struct Catalog { pub id: CatalogId, pub name: String, pub parent: Option<CatalogId> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetLibrary { pub catalogs: Vec<Catalog>, pub read_only: bool, pub root_path: String }
impl AssetLibrary {
    pub fn find(&self, id: &CatalogId) -> Option<&Catalog> { self.catalogs.iter().find(|c| &c.id == id) }
    pub fn path_of(&self, id: &CatalogId) -> Option<String> {
        let mut parts = Vec::new(); let mut cur = self.find(id)?;
        loop { parts.push(cur.name.clone());
               match &cur.parent { Some(p) => cur = self.find(p)?, None => break } }
        parts.reverse(); Some(parts.join("/"))
    }
    pub fn children(&self, parent: Option<&CatalogId>) -> Vec<&Catalog> {
        self.catalogs.iter().filter(|c| c.parent.as_ref() == parent).collect()
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum CatalogAction { SaveCatalogs { root_path: String }, SetSaveOnFileSave(bool),
    Add { name: String, parent_path: Option<String> }, Remove(CatalogId),
    Rename { id: CatalogId, new_name: String },
    Move { src: CatalogId, dst_parent: Option<CatalogId> } }
pub fn catalogs_read_only(library: &AssetLibrary) -> bool { library.read_only }
pub fn unique_catalog_name(library: &AssetLibrary, name: &str, parent: Option<&CatalogId>) -> String {
    let taken: Vec<&str> = library.children(parent).iter().map(|c| c.name.as_str()).collect();
    if !taken.contains(&name) { return name.to_string(); }
    let mut i = 1;
    loop { let cand = format!("{name}.{i:03}");
           if !taken.contains(&cand.as_str()) { return cand; } i += 1; }
}
pub fn catalog_add(library: &mut AssetLibrary, name: &str, parent: Option<CatalogId>,
                   next_id: CatalogId) -> Option<CatalogId> {
    if library.read_only { return None; }
    let unique = unique_catalog_name(library, name, parent.as_ref());
    library.catalogs.push(Catalog { id: next_id.clone(), name: unique, parent });
    Some(next_id)
}
pub fn catalog_remove(library: &mut AssetLibrary, id: &CatalogId) -> bool {
    if library.read_only { return false; }
    let before = library.catalogs.len();
    // Remove the catalog and its whole subtree.
    let mut doomed = vec![id.clone()];
    let mut i = 0;
    while i < doomed.len() {
        for c in &library.catalogs {
            if c.parent.as_ref() == Some(&doomed[i]) && !doomed.contains(&c.id) {
                doomed.push(c.id.clone());
            }
        }
        i += 1;
    }
    library.catalogs.retain(|c| !doomed.contains(&c.id));
    library.catalogs.len() != before
}
pub fn catalog_rename(library: &mut AssetLibrary, id: &CatalogId, new_name: &str) -> bool {
    if library.read_only { return false; }
    let parent = match library.find(id) { Some(c) => c.parent.clone(), None => return false };
    let unique = unique_catalog_name(library, new_name, parent.as_ref());
    if let Some(c) = library.catalogs.iter_mut().find(|c| &c.id == id) { c.name = unique; true }
    else { false }
}
pub fn catalog_move(library: &mut AssetLibrary, src: &CatalogId,
                    dst_parent: Option<CatalogId>) -> bool {
    if library.read_only || library.find(src).is_none() { return false; }
    if dst_parent.as_ref() == Some(src) { return false; }
    let name = library.find(src).unwrap().name.clone();
    let unique = unique_catalog_name(library, &name, dst_parent.as_ref());
    if let Some(c) = library.catalogs.iter_mut().find(|c| &c.id == src) {
        c.parent = dst_parent; c.name = unique; true
    } else { false }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CatalogSaveSettings { pub save_when_file_saved: bool }
impl CatalogSaveSettings {
    pub fn set(&mut self, v: bool) { self.save_when_file_saved = v; }
    pub fn get(&self) -> bool { self.save_when_file_saved }
}
pub fn catalogs_save_from_main_path(library: &AssetLibrary) -> CatalogAction {
    CatalogAction::SaveCatalogs { root_path: library.root_path.clone() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn add_unique_and_move() {
        let mut lib = AssetLibrary::default();
        let a = catalog_add(&mut lib, "Props", None, CatalogId("a".into())).unwrap();
        catalog_add(&mut lib, "Props", None, CatalogId("b".into()));
        assert_eq!(lib.catalogs[1].name, "Props.001");
        assert!(catalog_move(&mut lib, &CatalogId("b".into()), Some(a)));
        assert_eq!(lib.path_of(&CatalogId("b".into())).unwrap(), "Props/Props.001");
    }
    #[test] fn read_only_blocks() {
        let mut lib = AssetLibrary { read_only: true, ..Default::default() };
        assert!(catalog_add(&mut lib, "X", None, CatalogId("x".into())).is_none());
    }
}
