//! Global asset-list storage: async fetch, clear, dirty tagging, ID remap, listen/size.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_list.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_list.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 644;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: parallel file-list job, notifier bus and blend save handler recorded as actions over storage stand-ins";
use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssetLibraryReference { pub ty: i32, pub custom_library_index: i32 }
impl AssetLibraryReference {
    pub fn all() -> Self { Self { ty: 2, custom_library_index: -1 } }
    pub fn local() -> Self { Self { ty: 1, custom_library_index: -1 } }
    pub fn is_local(&self) -> bool { self.ty == 1 }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileSelectType { #[default] Asset, AssetLocal, AssetRemote }
pub fn asset_library_reference_to_fileselect_type(r: &AssetLibraryReference)
    -> Option<FileSelectType> {
    match r.ty { 1 => Some(FileSelectType::AssetLocal), 2 | 3 | 4 | 100 =>
        Some(FileSelectType::Asset), _ => None }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileListWrapper { pub filesel_type: FileSelectType, pub job_running: bool,
    pub assets: Vec<String> }
impl FileListWrapper {
    pub fn new(ty: FileSelectType) -> Self { Self { filesel_type: ty, ..Default::default() } }
    pub fn free(&mut self) { self.assets.clear(); self.job_running = false; }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoadState { #[default] Unfetched, Loading, Loaded, NeedsReload }
#[derive(Clone, Debug, PartialEq)]
pub struct AssetList { pub library_ref: AssetLibraryReference, pub file_list: FileListWrapper,
    pub state: LoadState, pub main_data_dirty: bool, pub setup_done: bool }
impl AssetList {
    pub fn new(library_ref: AssetLibraryReference) -> Self {
        Self { library_ref, file_list: FileListWrapper::default(),
               state: LoadState::Unfetched, main_data_dirty: false, setup_done: false }
    }
    pub fn setup(&mut self) {
        if let Some(ty) = asset_library_reference_to_fileselect_type(&self.library_ref) {
            self.file_list = FileListWrapper::new(ty);
        }
        self.setup_done = true;
    }
    pub fn ensure_updated(&mut self) -> Vec<ListAction> {
        if self.state == LoadState::NeedsReload || self.main_data_dirty {
            self.main_data_dirty = false;
            return self.fetch(false);
        }
        Vec::new()
    }
    pub fn fetch(&mut self, blocking: bool) -> Vec<ListAction> {
        if !self.setup_done { self.setup(); }
        if self.state == LoadState::Loading && !blocking { return Vec::new(); }
        self.file_list.job_running = !blocking;
        self.state = if blocking { LoadState::Loaded } else { LoadState::Loading };
        let mut v = vec![ListAction::StartFileListJob { library: self.library_ref, blocking }];
        if !blocking { v.push(ListAction::NotifyAssetListReading); }
        v
    }
    pub fn ensure_blocking(&mut self) -> Vec<ListAction> {
        if self.state == LoadState::Loaded { return Vec::new(); }
        self.fetch(true)
    }
    pub fn finish_job(&mut self, assets: Vec<String>) {
        self.file_list.assets = assets;
        self.file_list.job_running = false;
        self.state = LoadState::Loaded;
    }
    pub fn clear(&mut self) {
        self.file_list.free();
        self.state = LoadState::NeedsReload;
    }
    pub fn clear_current_file_assets(&mut self) {
        if self.library_ref.is_local() { self.clear(); }
    }
    pub fn listen(notifier: Notifier) -> bool {
        matches!(notifier, Notifier::AssetListReading | Notifier::AssetList)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notifier { AssetListReading, AssetList, SpaceAssetParams, MainData, Other }
#[derive(Clone, Debug, PartialEq)]
pub enum ListAction { StartFileListJob { library: AssetLibraryReference, blocking: bool },
    NotifyAssetListReading, ClearList(AssetLibraryReference), RedrawRegion,
    SavePostHandler }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlobalStorage { pub libraries: BTreeMap<AssetLibraryReference, AssetList>,
    pub browser_libraries: Vec<AssetLibraryReference>, pub save_handler_registered: bool }
impl GlobalStorage {
    pub fn lookup_list(&self, r: &AssetLibraryReference) -> Option<&AssetList> {
        self.libraries.get(r)
    }
    fn ensure_list(&mut self, r: AssetLibraryReference) -> &mut AssetList {
        if !self.save_handler_registered { self.save_handler_registered = true; }
        self.libraries.entry(r).or_insert_with(|| AssetList::new(r))
    }
    pub fn storage_fetch(&mut self, r: AssetLibraryReference) -> Vec<ListAction> {
        if asset_library_reference_to_fileselect_type(&r).is_none() { return Vec::new(); }
        self.ensure_list(r).fetch(false)
    }
    pub fn storage_fetch_blocking(&mut self, r: AssetLibraryReference) -> Vec<ListAction> {
        if asset_library_reference_to_fileselect_type(&r).is_none() { return Vec::new(); }
        self.ensure_list(r).ensure_blocking()
    }
    pub fn library_get_once_available(&self, r: &AssetLibraryReference) -> Option<&AssetList> {
        self.lookup_list(r).filter(|l| l.state == LoadState::Loaded)
    }
    pub fn is_loaded(&self, r: &AssetLibraryReference) -> bool {
        self.library_get_once_available(r).is_some()
    }
    pub fn clear(&mut self, r: &AssetLibraryReference) -> Vec<ListAction> {
        let mut v = Vec::new();
        for target in [*r, AssetLibraryReference::all()] {
            if let Some(list) = self.libraries.get_mut(&target) {
                list.clear();
                v.push(ListAction::ClearList(target));
            }
        }
        v
    }
    pub fn clear_all_library(&mut self) -> Vec<ListAction> {
        self.clear(&AssetLibraryReference::all())
    }
    pub fn on_remote_assets_downloaded(&mut self, r: AssetLibraryReference) -> Vec<ListAction> {
        self.clear(&r)
    }
    pub fn has_list_storage_for_library(&self, r: &AssetLibraryReference) -> bool {
        self.libraries.contains_key(r)
    }
    pub fn has_asset_browser_storage_for_library(&self, r: &AssetLibraryReference) -> bool {
        self.browser_libraries.contains(r)
    }
    pub fn storage_tag_main_data_dirty(&mut self) {
        for list in self.libraries.values_mut() {
            if list.library_ref.is_local() { list.main_data_dirty = true; }
        }
    }
    pub fn storage_id_remap(&mut self, old: &str, new: Option<&str>) {
        for list in self.libraries.values_mut() {
            match new {
                Some(new) => for a in &mut list.file_list.assets {
                    if a == old { *a = new.into(); }
                },
                None => list.file_list.assets.retain(|a| a != old),
            }
        }
    }
    pub fn iterate(&self, r: &AssetLibraryReference, mut f: impl FnMut(&str) -> bool) {
        if let Some(list) = self.lookup_list(r) {
            for a in &list.file_list.assets { if !f(a) { break; } }
        }
    }
    pub fn size(&self, r: &AssetLibraryReference) -> i32 {
        self.lookup_list(r).map(|l| l.file_list.assets.len() as i32).unwrap_or(-1)
    }
    pub fn storage_exit(&mut self) {
        for list in self.libraries.values_mut() { list.file_list.free(); }
        self.libraries.clear();
        self.browser_libraries.clear();
    }
    /// Save-post handler: current-file assets may have changed on save.
    pub fn on_save_post(&mut self) -> Vec<ListAction> {
        self.storage_tag_main_data_dirty();
        vec![ListAction::SavePostHandler]
    }
}
pub fn listen(notifier: Notifier) -> bool { AssetList::listen(notifier) }
pub fn asset_reading_region_listen_fn(notifier: Notifier) -> Vec<ListAction> {
    if listen(notifier) { vec![ListAction::RedrawRegion] } else { Vec::new() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fetch_lifecycle() {
        let mut s = GlobalStorage::default();
        let r = AssetLibraryReference::local();
        let actions = s.storage_fetch(r);
        assert_eq!(actions.len(), 2);
        assert!(!s.is_loaded(&r));
        s.libraries.get_mut(&r).unwrap().finish_job(vec!["Cube".into()]);
        assert!(s.is_loaded(&r));
        assert_eq!(s.size(&r), 1);
        s.clear(&r);
        assert!(!s.is_loaded(&r));
    }
    #[test] fn dirty_and_remap() {
        let mut s = GlobalStorage::default();
        let r = AssetLibraryReference::local();
        s.storage_fetch_blocking(r);
        s.libraries.get_mut(&r).unwrap().finish_job(vec!["A".into(), "B".into()]);
        s.storage_id_remap("A", None);
        assert_eq!(s.size(&r), 1);
        s.on_save_post();
        assert!(s.lookup_list(&r).unwrap().main_data_dirty);
    }
}
