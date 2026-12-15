//! Asset-list storage API: fetch/clear/listen/size semantics over stand-ins.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/ED_asset_list.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/ED_asset_list.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 124;

/// Conversion status of this file.
pub const STATUS: &str = "written";
use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssetLibraryReference { pub ty: i32, pub custom_library_index: i32 }
impl AssetLibraryReference {
    pub fn all() -> Self { Self { ty: 2, custom_library_index: -1 } }
    pub fn local() -> Self { Self { ty: 1, custom_library_index: -1 } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoadState { #[default] NotLoaded, Loading, Loaded, Dirty }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoredList { pub assets: Vec<String>, pub state: LoadState, pub main_data_dirty: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetListStorage { pub lists: BTreeMap<AssetLibraryReference, StoredList>,
    pub browser_libraries: Vec<AssetLibraryReference> }
#[derive(Clone, Debug, PartialEq)]
pub enum ListAction { Fetch { library: AssetLibraryReference, blocking: bool },
    Clear { library: AssetLibraryReference }, NotifyReading, Redraw }
impl AssetListStorage {
    pub fn library_get_once_available(&self, r: &AssetLibraryReference) -> Option<&StoredList> {
        self.lists.get(r).filter(|l| l.state == LoadState::Loaded)
    }
    pub fn is_loaded(&self, r: &AssetLibraryReference) -> bool {
        self.library_get_once_available(r).is_some()
    }
    pub fn storage_fetch(&mut self, r: AssetLibraryReference, blocking: bool) -> Vec<ListAction> {
        let entry = self.lists.entry(r).or_default();
        if entry.state == LoadState::Loaded && !entry.main_data_dirty { return Vec::new(); }
        entry.state = if blocking { LoadState::Loaded } else { LoadState::Loading };
        entry.main_data_dirty = false;
        let mut v = vec![ListAction::Fetch { library: r, blocking }];
        if !blocking { v.push(ListAction::NotifyReading); }
        v
    }
    pub fn finish_loading(&mut self, r: &AssetLibraryReference, assets: Vec<String>) {
        if let Some(l) = self.lists.get_mut(r) { l.assets = assets; l.state = LoadState::Loaded; }
    }
    pub fn clear(&mut self, r: &AssetLibraryReference) -> Vec<ListAction> {
        let mut v = Vec::new();
        for target in [*r, AssetLibraryReference::all()] {
            if let Some(l) = self.lists.get_mut(&target) {
                l.assets.clear(); l.state = LoadState::Dirty;
                v.push(ListAction::Clear { library: target });
            }
        }
        v
    }
    pub fn clear_all_library(&mut self) -> Vec<ListAction> { self.clear(&AssetLibraryReference::all()) }
    pub fn has_list_storage_for_library(&self, r: &AssetLibraryReference) -> bool {
        self.lists.contains_key(r)
    }
    pub fn has_asset_browser_storage_for_library(&self, r: &AssetLibraryReference) -> bool {
        self.browser_libraries.contains(r)
    }
    pub fn storage_tag_main_data_dirty(&mut self) {
        if let Some(l) = self.lists.get_mut(&AssetLibraryReference::local()) {
            l.main_data_dirty = true;
        }
    }
    pub fn storage_id_remap(&mut self, old: &str, new: Option<&str>) {
        for list in self.lists.values_mut() {
            list.assets.retain(|a| a != old || new.is_some());
            for a in &mut list.assets { if a == old { *a = new.unwrap_or_default().into(); } }
        }
    }
    pub fn size(&self, r: &AssetLibraryReference) -> i32 {
        self.lists.get(r).map(|l| l.assets.len() as i32).unwrap_or(-1)
    }
    pub fn iterate(&self, r: &AssetLibraryReference, mut f: impl FnMut(&str) -> bool) {
        if let Some(l) = self.lists.get(r) {
            for a in &l.assets { if !f(a) { break; } }
        }
    }
    pub fn storage_exit(&mut self) { self.lists.clear(); self.browser_libraries.clear(); }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notifier { AssetListReading, AssetList, MainData, Other }
pub fn listen(notifier: Notifier) -> bool {
    matches!(notifier, Notifier::AssetListReading | Notifier::AssetList)
}
pub fn asset_reading_region_listen_fn(notifier: Notifier) -> Vec<ListAction> {
    if listen(notifier) { vec![ListAction::Redraw] } else { Vec::new() }
}
pub fn on_remote_assets_downloaded(storage: &mut AssetListStorage,
                                   library: AssetLibraryReference) -> Vec<ListAction> {
    storage.clear(&library)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fetch_clear_size() {
        let mut s = AssetListStorage::default();
        let r = AssetLibraryReference::local();
        assert_eq!(s.size(&r), -1);
        s.storage_fetch(r, true);
        s.finish_loading(&r, vec!["A".into()]);
        assert!(s.is_loaded(&r));
        assert_eq!(s.size(&r), 1);
        s.clear(&r);
        assert!(!s.is_loaded(&r));
    }
    #[test] fn id_remap_delete() {
        let mut s = AssetListStorage::default();
        let r = AssetLibraryReference::local();
        s.storage_fetch(r, true); s.finish_loading(&r, vec!["A".into(), "B".into()]);
        s.storage_id_remap("A", None);
        assert_eq!(s.size(&r), 1);
    }
}
