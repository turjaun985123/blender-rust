//! The file list itself: library/indexer/filter configuration, entry
//! cache (block + misc FIFO), preview queue bookkeeping, icon choice,
//! extension typing, selection state, and lifecycle (clear/free).
//! Thread-pool and thumbnail rendering are modelled as queue state;
//! icons are names rather than numeric IDs.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_file/filelist/filelist.cc";
pub const ORIGINAL_LINES: u32 = 2120;
pub const STATUS: &str =
    "written-partial: preview thumbnail generation/thread pool and SVG special images are queue/name stand-ins";

pub const FILEDIR_NBR_ENTRIES_UNSET: i32 = -1;
pub const FILELIST_ENTRYCACHESIZE_DEFAULT: usize = 1024;
pub const FILE_UID_UNSET: u32 = 0;

pub const FILE_TYPE_BLENDER: u32 = 1 << 2;
pub const FILE_TYPE_BLENDER_BACKUP: u32 = 1 << 3;
pub const FILE_TYPE_IMAGE: u32 = 1 << 4;
pub const FILE_TYPE_MOVIE: u32 = 1 << 5;
pub const FILE_TYPE_PYSCRIPT: u32 = 1 << 6;
pub const FILE_TYPE_FTFONT: u32 = 1 << 7;
pub const FILE_TYPE_SOUND: u32 = 1 << 8;
pub const FILE_TYPE_TEXT: u32 = 1 << 9;
pub const FILE_TYPE_ARCHIVE: u32 = 1 << 10;
pub const FILE_TYPE_FOLDER: u32 = 1 << 11;
pub const FILE_TYPE_BTX: u32 = 1 << 12;
pub const FILE_TYPE_OPERATOR: u32 = 1 << 14;
pub const FILE_TYPE_BUNDLE: u32 = 1 << 15;
pub const FILE_TYPE_ALEMBIC: u32 = 1 << 16;
pub const FILE_TYPE_OBJECT_IO: u32 = 1 << 17;
pub const FILE_TYPE_USD: u32 = 1 << 18;
pub const FILE_TYPE_VOLUME: u32 = 1 << 19;
pub const FILE_TYPE_ASSET: u32 = 1 << 28;
pub const FILE_TYPE_ASSET_ONLINE: u32 = 1 << 29;
pub const FILE_TYPE_DIR: u32 = 1 << 30;
pub const FILE_TYPE_BLENDERLIB: u32 = 1 << 31;

pub const FILE_ENTRY_INVALID_PREVIEW: i32 = 1 << 0;
pub const FILE_ENTRY_NAME_FREE: i32 = 1 << 1;
pub const FILE_ENTRY_PREVIEW_LOADING: i32 = 1 << 2;
pub const FILE_ENTRY_BLENDERLIB_NO_PREVIEW: i32 = 1 << 3;

pub const FILE_ATTR_OFFLINE: u32 = 1 << 9;
pub const FILE_ATTR_TEMPORARY: u32 = 1 << 7;
pub const FILE_ATTR_SYSTEM: u32 = 1 << 2;
pub const FILE_ATTR_ANY_LINK: u32 =
    (1 << 10) | (1 << 11) | (1 << 12) | (1 << 13) | (1 << 14) | (1 << 15);

pub const FL_FORCE_RESET: i16 = 1 << 0;
pub const FL_FORCE_RESET_MAIN_FILES: i16 = 1 << 1;
pub const FL_IS_READY: i16 = 1 << 2;
pub const FL_IS_PENDING: i16 = 1 << 3;
pub const FL_NEED_SORTING: i16 = 1 << 4;
pub const FL_NEED_FILTERING: i16 = 1 << 5;
pub const FL_SORT_INVERT: i16 = 1 << 6;
pub const FL_RELOAD_ASSET_LIBRARY: i16 = 1 << 7;
pub const FL_ASSETS_INCLUDE_ONLINE: i16 = 1 << 8;
pub const FL_NEED_RESET_GLOB: i16 = 1 << 9;
pub const FLC_PREVIEWS_ACTIVE: i32 = 1 << 0;
pub const FILELIST_TAGS_USES_MAIN_DATA: i16 = 1 << 0;
pub const FILELIST_TAGS_FROM_GLOBAL_ASSET_LIST: i16 = 1 << 3;

pub const FILE_LOADLIB: i16 = 1;
pub const FILE_MAIN_ASSET: i16 = 3;
pub const FILE_ASSET_LIBRARY: i16 = 4;
pub const FILE_ASSET_LIBRARY_ALL: i16 = 5;
pub const FILE_ASSET_LIBRARY_REMOTE: i16 = 6;
pub const FILE_ASSET_LIBRARY_ESSENTIALS: i16 = 7;
pub const ASSET_LIBRARY_CUSTOM: i32 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FileSelType { Remove = 0, Add = 1, Toggle = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FileCheckType { Dirs = 1, Files = 2, All = 3 }
pub const FILE_SEL_HIGHLIGHTED: i32 = 1 << 2;
pub const FILE_SEL_SELECTED: i32 = 1 << 3;
pub const FILE_SEL_EDITING: i32 = 1 << 4;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Asset {
    pub name: String,
    pub full_path: String,
    pub full_library_path: String,
    pub online_only: bool,
    pub remote_no_match: bool,
    pub preview_rendering: bool,
    pub preview_icon_id: i32,
    pub marked_downloaded: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InternEntry {
    pub uid: u32,
    pub typeflag: u32,
    pub blentype: i32,
    pub relpath: String,
    pub redirection_path: Option<String>,
    pub name: Option<String>,
    pub free_name: bool,
    pub local_id: Option<String>,
    pub local_preview_finished: Option<bool>,
    pub asset: Option<Asset>,
    pub blenderlib_has_no_preview: bool,
    pub attributes: u32,
    pub size: u64,
    pub time: i64,
    pub font_display_name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DirEntry {
    pub uid: u32,
    pub name: String,
    pub relpath: String,
    pub redirection_path: Option<String>,
    pub typeflag: u32,
    pub blentype: i32,
    pub attributes: u32,
    pub preview_icon_id: i32,
    pub flags: i32,
    pub size: u64,
    pub time: i64,
    pub local_id: Option<String>,
    pub asset: Option<Asset>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreviewTask {
    pub filepath: String,
    pub flags: u32,
    pub index: i32,
    pub icon_id: i32,
    pub source: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EntryCache {
    pub size: usize,
    pub flags: i32,
    pub cached: HashMap<u32, DirEntry>,
    pub block: Vec<Option<u32>>,
    pub block_start: i32,
    pub block_end: i32,
    pub block_center: i32,
    pub block_cursor: usize,
    pub misc_cursor: usize,
    pub misc_indices: Vec<i32>,
    pub misc: HashMap<i32, u32>,
    pub uids: HashMap<u32, i32>,
    pub previews_pool_running: bool,
    pub previews_done: Vec<PreviewTask>,
    pub previews_todo: i32,
    pub previews_cancelled: bool,
}
impl Default for EntryCache {
    fn default() -> Self { Self::new(FILELIST_ENTRYCACHESIZE_DEFAULT) }
}
impl EntryCache {
    pub fn new(size: usize) -> Self {
        Self {
            size, flags: 0, cached: HashMap::new(),
            block: vec![None; size], block_start: 0, block_end: 0,
            block_center: 0, block_cursor: 0, misc_cursor: 0,
            misc_indices: vec![-1; size], misc: HashMap::new(),
            uids: HashMap::new(), previews_pool_running: false,
            previews_done: Vec::new(), previews_todo: 0,
            previews_cancelled: false,
        }
    }
    pub fn clear(&mut self, new_size: usize) {
        self.previews_clear();
        self.block_cursor = 0;
        self.block_start = 0;
        self.block_center = 0;
        self.block_end = 0;
        if new_size != self.size {
            self.block = vec![None; new_size];
            self.misc_indices = vec![-1; new_size];
        }
        self.misc.clear();
        self.misc_indices.iter_mut().for_each(|i| *i = -1);
        self.uids.clear();
        self.size = new_size;
        self.cached.clear();
    }
    fn previews_ensure_running(&mut self) {
        if !self.previews_pool_running {
            self.previews_pool_running = true;
            self.previews_todo = 0;
        }
    }
    pub fn previews_clear(&mut self) {
        if self.previews_pool_running {
            self.previews_cancelled = true;
            for e in self.cached.values_mut() {
                e.flags &= !FILE_ENTRY_PREVIEW_LOADING;
            }
            self.previews_done.clear();
            self.previews_todo = 0;
            self.previews_cancelled = false;
        }
    }
    pub fn previews_free(&mut self) {
        if self.previews_pool_running {
            self.previews_clear();
            self.previews_pool_running = false;
            self.previews_todo = 0;
        }
        self.flags &= !FLC_PREVIEWS_ACTIVE;
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Callbacks {
    pub check_dir_fn: Option<&'static str>,
    pub start_job_fn: Option<&'static str>,
    pub timer_step_fn: Option<&'static str>,
    pub read_job_fn: Option<&'static str>,
    pub filter_fn: Option<&'static str>,
    pub prepare_filter_fn: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileList {
    pub entries: Vec<InternEntry>,
    pub filtered: Vec<usize>,
    pub entries_num: i32,
    pub entries_filtered_num: i32,
    pub root: String,
    pub list_type: i16,
    pub asset_library_ref: Option<(i32, i32)>,
    pub has_asset_library: bool,
    pub contains_remote_libraries: bool,
    pub asset_library_remote_urls: Vec<String>,
    pub flags: i16,
    pub sort: i16,
    pub filter_flags: i16,
    pub has_catalog_filter: bool,
    pub catalog_filter_visibility: i16,
    pub catalog_filter_id: String,
    pub indexer_name: &'static str,
    pub curr_uid: u32,
    pub cache: EntryCache,
    pub selection_state: HashMap<u32, i32>,
    pub filter_glob: String,
    pub max_recursion: i16,
    pub has_libfiledata: bool,
    pub callbacks: Callbacks,
    pub tags: i16,
    pub check_dir_valid: bool,
    pub root_is_library: bool,
}
impl Default for FileList {
    fn default() -> Self {
        Self {
            entries: Vec::new(), filtered: Vec::new(),
            entries_num: FILEDIR_NBR_ENTRIES_UNSET,
            entries_filtered_num: FILEDIR_NBR_ENTRIES_UNSET,
            root: String::new(), list_type: 0, asset_library_ref: None,
            has_asset_library: false, contains_remote_libraries: false,
            asset_library_remote_urls: Vec::new(), flags: 0, sort: 0,
            filter_flags: 0, has_catalog_filter: false,
            catalog_filter_visibility: 0, catalog_filter_id: String::new(),
            indexer_name: "file_indexer_noop", curr_uid: 0,
            cache: EntryCache::default(), selection_state: HashMap::new(),
            filter_glob: String::new(), max_recursion: 0,
            has_libfiledata: false, callbacks: Callbacks::default(),
            tags: 0, check_dir_valid: true, root_is_library: false,
        }
    }
}

/// After a remote file finishes downloading, clear the online flag on
/// matching entries (and the no-match status of the re-downloaded one).
pub fn filelist_remote_asset_library_refresh_online_assets_status(
    list: &mut FileList,
    remote_url: &str,
    downloaded_abspath: &str,
) {
    if !list.has_asset_library || remote_url.is_empty() {
        return;
    }
    if !list.asset_library_remote_urls.iter().any(|u| u == remote_url) {
        return;
    }
    for entry in list.entries.iter_mut() {
        let Some(asset) = &mut entry.asset else { continue };
        if entry.typeflag & FILE_TYPE_ASSET_ONLINE != 0 {
            if asset.full_library_path.is_empty() {
                continue;
            }
            entry.typeflag &= !FILE_TYPE_ASSET_ONLINE;
            asset.marked_downloaded = true;
            let uid = entry.uid;
            if let Some(cached) = list.cache.cached.get_mut(&uid) {
                cached.typeflag &= !FILE_TYPE_ASSET_ONLINE;
            }
        } else if asset.remote_no_match
            && asset.full_library_path == downloaded_abspath
        {
            asset.marked_downloaded = true;
            asset.remote_no_match = false;
        }
    }
}

pub fn filelist_setindexer(list: &mut FileList, indexer_name: &'static str) {
    list.indexer_name = indexer_name;
}

pub fn filelist_set_asset_include_online(list: &mut FileList, show_online: bool) {
    if list.asset_library_ref.is_none() || !list.contains_remote_libraries {
        if show_online {
            list.flags |= FL_ASSETS_INCLUDE_ONLINE;
        } else {
            list.flags &= !FL_ASSETS_INCLUDE_ONLINE;
        }
        return;
    }
    if show_online && list.flags & FL_ASSETS_INCLUDE_ONLINE == 0 {
        list.flags |= FL_FORCE_RESET | FL_ASSETS_INCLUDE_ONLINE;
    } else if !show_online && list.flags & FL_ASSETS_INCLUDE_ONLINE != 0 {
        list.flags |= FL_NEED_FILTERING;
        list.flags &= !FL_ASSETS_INCLUDE_ONLINE;
    }
}

/// Returns whether filtering must rerun.
pub fn filelist_set_asset_catalog_filter_options(
    list: &mut FileList,
    visibility: i16,
    catalog_id: &str,
) -> bool {
    let created = !list.has_catalog_filter;
    list.has_catalog_filter = true;
    let mut needs_update = false;
    if created || list.catalog_filter_visibility != visibility {
        // A fresh settings object starts at "all catalogs" upstream;
        // creation alone does not force an update there, but a
        // visibility change does.
        needs_update = list.catalog_filter_visibility != visibility;
        list.catalog_filter_visibility = visibility;
    }
    if visibility == 1 && list.catalog_filter_id != catalog_id {
        list.catalog_filter_id = catalog_id.to_string();
        needs_update = true;
    }
    if needs_update {
        list.flags |= FL_NEED_FILTERING;
    }
    needs_update
}

pub fn filelist_compare_asset_libraries(
    a: (i32, i32),
    b: (i32, i32),
    custom_index_valid: bool,
) -> bool {
    if a.0 != b.0 {
        return false;
    }
    if a.0 == ASSET_LIBRARY_CUSTOM {
        return custom_index_valid && a.1 == b.1;
    }
    true
}

/// Set/clear the asset library; returns whether it changed.
pub fn filelist_setlibrary(
    list: &mut FileList,
    new_ref: Option<(i32, i32)>,
    custom_index_valid: bool,
) -> bool {
    match new_ref {
        None => {
            if list.asset_library_ref.take().is_some() {
                list.flags |= FL_FORCE_RESET;
            }
            false
        }
        Some(r) => {
            let changed = match list.asset_library_ref {
                None => true,
                Some(old) => !filelist_compare_asset_libraries(
                    old, r, custom_index_valid),
            };
            if changed {
                list.asset_library_ref = Some(r);
                list.flags |= FL_FORCE_RESET;
            }
            changed
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SpecialFileImages { Document = 0, Folder = 1, Parent = 2 }
pub fn special_file_image(file: &DirEntry) -> (SpecialFileImages, &'static str) {
    if file.typeflag & FILE_TYPE_DIR != 0 {
        if file.relpath == ".." {
            (SpecialFileImages::Parent, "ICON_FILE_PARENT_LARGE")
        } else {
            (SpecialFileImages::Folder, "ICON_FILE_FOLDER_LARGE")
        }
    } else {
        (SpecialFileImages::Document, "ICON_FILE_LARGE")
    }
}
/// The three cached special images, freed together.
pub fn filelist_free_icons(images: &mut [bool; 3]) {
    *images = [false; 3];
}

pub fn join_path(root: &str, rel: &str) -> String {
    if root.is_empty() {
        rel.to_string()
    } else if root.ends_with('/') {
        format!("{root}{rel}")
    } else {
        format!("{root}/{rel}")
    }
}
pub fn filelist_file_get_full_path(list: &FileList, file: &DirEntry) -> String {
    if let Some(asset) = &file.asset {
        return asset.full_path.clone();
    }
    join_path(&list.root, &file.relpath)
}

pub fn filelist_file_is_preview_pending(list: &FileList, file: &DirEntry) -> bool {
    if !filelist_is_ready(list) {
        return true;
    }
    if let Some(asset) = &file.asset {
        if asset.preview_rendering {
            return true;
        }
    }
    file.flags & FILE_ENTRY_PREVIEW_LOADING != 0
}

pub fn filelist_file_get_preview_image(file: &DirEntry) -> Option<i32> {
    (file.preview_icon_id != 0).then_some(file.preview_icon_id)
}

/// Icon for an entry. `fsmenu_icon` is the icon of a matching system /
/// bookmark entry for folders, when one exists.
pub fn filelist_geticon_file_type_ex(
    file: &DirEntry,
    is_main: bool,
    ignore_libdir: bool,
    fsmenu_icon: Option<&'static str>,
    idcode_icon: Option<&'static str>,
) -> &'static str {
    let t = file.typeflag;
    if t & FILE_TYPE_DIR != 0
        && !(ignore_libdir && t & (FILE_TYPE_BLENDERLIB | FILE_TYPE_BLENDER) != 0)
    {
        if file.relpath == ".." {
            return if is_main { "ICON_FILE_PARENT" } else { "ICON_NONE" };
        }
        if t & FILE_TYPE_BUNDLE != 0 {
            return "ICON_UGLYPACKAGE";
        }
        if t & FILE_TYPE_BLENDER != 0 {
            return "ICON_FILE_BLEND";
        }
        if is_main {
            return if file.attributes & FILE_ATTR_ANY_LINK != 0 {
                "ICON_FOLDER_REDIRECT"
            } else {
                "ICON_FILE_FOLDER"
            };
        }
        if let Some(icon) = fsmenu_icon {
            return if icon == "ICON_FILE_FOLDER" { "ICON_NONE" } else { icon };
        }
        if file.attributes & FILE_ATTR_OFFLINE != 0 {
            return "ICON_STATUS_ERROR";
        }
        if file.attributes & FILE_ATTR_TEMPORARY != 0 {
            return "ICON_FILE_CACHE";
        }
        if file.attributes & FILE_ATTR_SYSTEM != 0 {
            return "ICON_SYSTEM";
        }
    }
    if t & FILE_TYPE_BLENDER != 0 {
        return if is_main || file.preview_icon_id != 0 {
            "ICON_FILE_BLEND"
        } else {
            "ICON_BLENDER"
        };
    }
    if t & FILE_TYPE_BLENDER_BACKUP != 0 { return "ICON_FILE_BACKUP"; }
    if t & FILE_TYPE_IMAGE != 0 { return "ICON_FILE_IMAGE"; }
    if t & FILE_TYPE_MOVIE != 0 { return "ICON_FILE_MOVIE"; }
    if t & FILE_TYPE_PYSCRIPT != 0 { return "ICON_FILE_SCRIPT"; }
    if t & FILE_TYPE_SOUND != 0 { return "ICON_FILE_SOUND"; }
    if t & FILE_TYPE_FTFONT != 0 { return "ICON_FILE_FONT"; }
    if t & FILE_TYPE_BTX != 0 { return "ICON_FILE_BLANK"; }
    if t & FILE_TYPE_ALEMBIC != 0 { return "ICON_FILE_3D"; }
    if t & FILE_TYPE_USD != 0 { return "ICON_FILE_3D"; }
    if t & FILE_TYPE_VOLUME != 0 { return "ICON_FILE_VOLUME"; }
    if t & FILE_TYPE_OBJECT_IO != 0 { return "ICON_FILE_3D"; }
    if t & FILE_TYPE_TEXT != 0 { return "ICON_FILE_TEXT"; }
    if t & FILE_TYPE_ARCHIVE != 0 { return "ICON_FILE_ARCHIVE"; }
    if t & FILE_TYPE_BLENDERLIB != 0 {
        if let Some(icon) = idcode_icon {
            if icon != "ICON_NONE" {
                return icon;
            }
        }
    }
    if is_main { "ICON_FILE_BLANK" } else { "ICON_NONE" }
}

pub fn ed_file_icon(file: &DirEntry, idcode_icon: Option<&'static str>) -> String {
    if file.preview_icon_id != 0 {
        format!("preview:{}", file.preview_icon_id)
    } else {
        filelist_geticon_file_type_ex(file, false, false, None, idcode_icon)
            .to_string()
    }
}

pub fn filelist_intern_entry_is_main_file(entry: &InternEntry) -> bool {
    entry.local_id.is_some()
}

fn entry_clear(entry: &mut DirEntry) {
    if entry.preview_icon_id != 0 && entry.typeflag & FILE_TYPE_ASSET_ONLINE == 0 {
        entry.preview_icon_id = 0;
    }
    entry.name.clear();
    entry.relpath.clear();
    entry.redirection_path = None;
}

fn intern_free(list: &mut FileList) {
    list.entries.clear();
    list.filtered.clear();
}
fn intern_free_main_files(list: &mut FileList) -> i32 {
    let before = list.entries.len();
    list.entries.retain(|e| !filelist_intern_entry_is_main_file(e));
    let removed = (before - list.entries.len()) as i32;
    if removed > 0 {
        list.filtered.clear();
    }
    removed
}

pub fn preview_source(flags: u32) -> &'static str {
    if flags & FILE_TYPE_IMAGE != 0 {
        "THB_SOURCE_IMAGE"
    } else if flags
        & (FILE_TYPE_BLENDER | FILE_TYPE_BLENDER_BACKUP | FILE_TYPE_BLENDERLIB)
        != 0
    {
        "THB_SOURCE_BLEND"
    } else if flags & FILE_TYPE_MOVIE != 0 {
        "THB_SOURCE_MOVIE"
    } else if flags & FILE_TYPE_FTFONT != 0 {
        "THB_SOURCE_FONT"
    } else if flags & FILE_TYPE_OBJECT_IO != 0 {
        "THB_SOURCE_OBJECT_IO"
    } else {
        "THB_SOURCE_IMAGE"
    }
}

pub fn filelist_file_preview_load_poll(entry: &DirEntry) -> bool {
    if entry.flags & (FILE_ENTRY_INVALID_PREVIEW | FILE_ENTRY_PREVIEW_LOADING) != 0 {
        return false;
    }
    if entry.typeflag
        & (FILE_TYPE_IMAGE | FILE_TYPE_MOVIE | FILE_TYPE_FTFONT
            | FILE_TYPE_OBJECT_IO | FILE_TYPE_BLENDER
            | FILE_TYPE_BLENDER_BACKUP | FILE_TYPE_BLENDERLIB)
        == 0
    {
        return false;
    }
    if entry.typeflag & FILE_TYPE_BLENDERLIB != 0
        && entry.flags & FILE_ENTRY_BLENDERLIB_NO_PREVIEW != 0
    {
        return false;
    }
    if entry.typeflag & (FILE_TYPE_BLENDERLIB | FILE_TYPE_DIR)
        == (FILE_TYPE_BLENDERLIB | FILE_TYPE_DIR)
    {
        return false;
    }
    true
}

/// Request the online preview for an entry; sets its icon or marks the
/// preview invalid.
pub fn filelist_online_asset_preview_request(entry: &mut DirEntry) {
    if entry.preview_icon_id != 0 || !filelist_file_preview_load_poll(entry) {
        return;
    }
    if let Some(asset) = &entry.asset {
        if asset.online_only {
            if asset.preview_icon_id != 0 {
                entry.preview_icon_id = asset.preview_icon_id;
            } else {
                entry.flags |= FILE_ENTRY_INVALID_PREVIEW;
            }
        }
    }
}

/// Queue a preview load; true when a new request was pushed.
pub fn filelist_cache_previews_push(list: &mut FileList, index: i32) -> bool {
    let Some(uid) = list.cache.uids.iter()
        .find_map(|(u, i)| (*i == index).then_some(*u))
        .or_else(|| list.filtered.get(index as usize)
            .map(|&i| list.entries[i].uid))
    else { return false };
    let Some(entry) = list.cache.cached.get(&uid).cloned() else {
        return false;
    };
    if entry.preview_icon_id != 0
        || entry.typeflag & FILE_TYPE_ASSET_ONLINE != 0
        || !filelist_file_preview_load_poll(&entry)
    {
        return false;
    }
    let intern = &list.entries[list.filtered[index as usize]];
    if let Some(finished) = intern.local_preview_finished {
        if !finished {
            return false;
        }
    }
    list.cache.previews_ensure_running();
    if let Some(e) = list.cache.cached.get_mut(&uid) {
        e.flags |= FILE_ENTRY_PREVIEW_LOADING;
    }
    let filepath = if intern.local_preview_finished.is_some() {
        String::new()
    } else if let Some(redir) = &entry.redirection_path {
        redir.clone()
    } else {
        filelist_file_get_full_path(list, &entry)
    };
    list.cache.previews_done.push(PreviewTask {
        filepath, flags: entry.typeflag, index, icon_id: 0,
        source: preview_source(entry.typeflag),
    });
    list.cache.previews_todo += 1;
    true
}

pub fn filelist_cache_clear(cache: &mut EntryCache, new_size: usize) {
    cache.clear(new_size);
}

pub fn filelist_new(list_type: i16, is_from_global_asset_list: bool) -> FileList {
    let mut list = FileList::default();
    filelist_settype(&mut list, list_type);
    if is_from_global_asset_list {
        list.tags |= FILELIST_TAGS_FROM_GLOBAL_ASSET_LIST;
    }
    list
}

pub fn filelist_settype(list: &mut FileList, list_type: i16) {
    if list.list_type == list_type {
        return;
    }
    list.list_type = list_type;
    list.tags = 0;
    list.indexer_name = "file_indexer_noop";
    list.callbacks = Callbacks::default();
    match list_type {
        FILE_LOADLIB => {
            list.callbacks.read_job_fn = Some("filelist_readjob_library");
            list.callbacks.filter_fn = Some("is_filtered_lib");
        }
        FILE_ASSET_LIBRARY => {
            list.callbacks.read_job_fn =
                Some("filelist_readjob_on_disk_asset_library");
            list.callbacks.filter_fn = Some("is_filtered_asset_library");
            list.callbacks.prepare_filter_fn =
                Some("prepare_filter_asset_library");
        }
        FILE_MAIN_ASSET => {
            list.callbacks.read_job_fn = Some("filelist_readjob_main_assets");
            list.callbacks.filter_fn = Some("is_filtered_main_assets");
            list.callbacks.prepare_filter_fn =
                Some("prepare_filter_asset_library");
            list.tags |= FILELIST_TAGS_USES_MAIN_DATA;
        }
        FILE_ASSET_LIBRARY_REMOTE => {
            list.callbacks.read_job_fn =
                Some("filelist_readjob_remote_asset_library");
            list.callbacks.filter_fn = Some("is_filtered_asset_library");
            list.callbacks.prepare_filter_fn =
                Some("prepare_filter_asset_library");
        }
        FILE_ASSET_LIBRARY_ESSENTIALS => {
            list.callbacks.read_job_fn =
                Some("filelist_readjob_essentials_asset_library");
            list.callbacks.filter_fn = Some("is_filtered_asset_library");
            list.callbacks.prepare_filter_fn =
                Some("prepare_filter_asset_library");
        }
        FILE_ASSET_LIBRARY_ALL => {
            list.callbacks.read_job_fn =
                Some("filelist_readjob_all_asset_library");
            list.callbacks.filter_fn = Some("is_filtered_asset_library");
            list.callbacks.prepare_filter_fn =
                Some("prepare_filter_asset_library");
            list.tags |= FILELIST_TAGS_USES_MAIN_DATA;
        }
        _ => {
            list.callbacks.read_job_fn = Some("filelist_readjob_directories");
            list.callbacks.filter_fn = Some("is_filtered_file");
        }
    }
    list.flags |= FL_FORCE_RESET;
}

fn clear_asset_library(list: &mut FileList) {
    list.has_asset_library = false;
    list.has_catalog_filter = false;
}

pub fn filelist_clear_ex(
    list: &mut FileList,
    do_asset_library: bool,
    do_cache: bool,
    do_selection: bool,
) {
    list.flags |= FL_NEED_FILTERING;
    if do_cache {
        let size = list.cache.size;
        list.cache.clear(size);
    }
    intern_free(list);
    list.entries_num = FILEDIR_NBR_ENTRIES_UNSET;
    list.entries_filtered_num = FILEDIR_NBR_ENTRIES_UNSET;
    if do_selection {
        list.selection_state.clear();
    }
    if do_asset_library {
        clear_asset_library(list);
    }
}

fn clear_main_files(
    list: &mut FileList,
    do_asset_library: bool,
    do_cache: bool,
    do_selection: bool,
) {
    if list.tags & FILELIST_TAGS_USES_MAIN_DATA == 0
        || list.entries_num == FILEDIR_NBR_ENTRIES_UNSET
    {
        return;
    }
    let removed = intern_free_main_files(list);
    if removed == 0 {
        return;
    }
    list.flags |= FL_NEED_FILTERING;
    if do_cache {
        let size = list.cache.size;
        list.cache.clear(size);
    }
    list.entries_num -= removed;
    list.entries_filtered_num = FILEDIR_NBR_ENTRIES_UNSET;
    if do_selection {
        list.selection_state.clear();
    }
    if do_asset_library {
        clear_asset_library(list);
    }
}

pub fn filelist_clear(list: &mut FileList) {
    filelist_clear_ex(list, true, true, true);
}
pub fn filelist_clear_from_reset_tag(list: &mut FileList) {
    if list.flags & FL_FORCE_RESET != 0 {
        filelist_clear(list);
    } else if list.flags & FL_FORCE_RESET_MAIN_FILES != 0 {
        clear_main_files(list, false, true, false);
    }
}
/// Consume the list (freeing cache/selection with it).
pub fn filelist_free(mut list: FileList) {
    filelist_clear_ex(&mut list, true, false, false);
    list.flags &= !(FL_NEED_SORTING | FL_NEED_FILTERING);
}
pub fn filelist_asset_library(list: &FileList) -> bool { list.has_asset_library }
pub fn filelist_freelib(list: &mut FileList) { list.has_libfiledata = false; }
pub fn filelist_lib(list: &FileList) -> bool { list.has_libfiledata }
pub fn filelist_files_num_entries(list: &FileList) -> i32 { list.entries_num }

pub fn fileentry_uiname(root: &str, entry: &InternEntry) -> String {
    if let Some(asset) = &entry.asset {
        return asset.name.clone();
    }
    if entry.typeflag & FILE_TYPE_FTFONT != 0
        && entry.typeflag & FILE_TYPE_BLENDERLIB == 0
    {
        if let Some(name) = &entry.font_display_name {
            return name.clone();
        }
    }
    if entry.typeflag & FILE_TYPE_BLENDERLIB != 0 {
        // Library path: group/name after the .blend component.
        let full = join_path(root, &entry.relpath);
        if let Some(pos) = full.to_lowercase().find(".blend/") {
            let rest = &full[pos + 7..];
            let mut parts = rest.splitn(2, '/');
            let group = parts.next().unwrap_or("");
            if let Some(name) = parts.next() {
                if !name.is_empty() {
                    return name.to_string();
                }
            }
            if !group.is_empty() {
                return group.to_string();
            }
        }
    }
    if entry.typeflag & FILE_TYPE_DIR != 0 {
        entry.relpath.clone()
    } else {
        entry.relpath.rsplit('/').next().unwrap_or(&entry.relpath).to_string()
    }
}

pub fn filelist_dir(list: &FileList) -> &str { &list.root }
pub fn filelist_is_dir(list: &FileList, _path: &str) -> bool {
    list.check_dir_valid
}
/// Returns whether the root changed (and a reset was tagged).
pub fn filelist_setdir(list: &mut FileList, dirpath: &str) -> bool {
    let normalized = if dirpath.ends_with('/') || dirpath.is_empty() {
        dirpath.to_string()
    } else {
        format!("{dirpath}/")
    };
    if list.root != normalized {
        list.root = normalized;
        list.flags |= FL_FORCE_RESET;
        true
    } else {
        false
    }
}
pub fn filelist_setrecursion(list: &mut FileList, recursion_level: i16) {
    if list.max_recursion != recursion_level {
        list.max_recursion = recursion_level;
        list.flags |= FL_FORCE_RESET;
    }
}

fn extension_glob_match(path: &str, glob: &str) -> bool {
    // Semicolon-separated extension globs like "*.png;*.jpg".
    let lower = path.to_lowercase();
    glob.split(';').any(|pat| {
        let pat = pat.trim().to_lowercase();
        pat.strip_prefix('*').map_or(false, |ext| lower.ends_with(ext))
    })
}
pub fn filelist_entry_glob_tag(entry: &mut InternEntry, filter_glob: &str) {
    entry.typeflag &= !FILE_TYPE_OPERATOR;
    if entry.typeflag & (FILE_TYPE_DIR | FILE_TYPE_BLENDERLIB) != 0
        || filter_glob.is_empty()
    {
        return;
    }
    let path = entry.redirection_path.as_deref().unwrap_or(&entry.relpath);
    if extension_glob_match(path, filter_glob) {
        entry.typeflag |= FILE_TYPE_OPERATOR;
    }
}
pub fn filelist_reset_glob(list: &mut FileList) {
    let glob = list.filter_glob.clone();
    for entry in list.entries.iter_mut() {
        filelist_entry_glob_tag(entry, &glob);
    }
    list.flags &= !FL_NEED_RESET_GLOB;
}
pub fn filelist_setglob(list: &mut FileList, filter_glob: &str) {
    if list.filter_glob != filter_glob {
        list.filter_glob = filter_glob.to_string();
        list.flags |= FL_NEED_RESET_GLOB | FL_NEED_FILTERING;
    }
}

pub fn filelist_needs_force_reset(list: &FileList) -> bool {
    list.flags & (FL_FORCE_RESET | FL_FORCE_RESET_MAIN_FILES) != 0
}
pub fn filelist_tag_force_reset(list: &mut FileList) {
    list.flags |= FL_FORCE_RESET;
}
pub fn filelist_tag_force_reset_mainfiles(list: &mut FileList) {
    if list.tags & FILELIST_TAGS_USES_MAIN_DATA != 0 {
        list.flags |= FL_FORCE_RESET_MAIN_FILES;
    }
}
pub fn filelist_tag_reload_asset_library(list: &mut FileList) {
    list.flags |= FL_RELOAD_ASSET_LIBRARY;
}
pub fn filelist_is_ready(list: &FileList) -> bool {
    list.flags & FL_IS_READY != 0
}
pub fn filelist_pending(list: &FileList) -> bool {
    list.flags & FL_IS_PENDING != 0
}
pub fn filelist_needs_reset_on_main_changes(list: &FileList) -> bool {
    list.tags & FILELIST_TAGS_USES_MAIN_DATA != 0
}
pub fn filelist_needs_reading(list: &FileList) -> bool {
    list.entries_num == FILEDIR_NBR_ENTRIES_UNSET
        || filelist_needs_force_reset(list)
}
/// Sort/filter are separate units; here the filtered count is simply
/// reported once the list no longer needs reading.
pub fn filelist_files_ensure(list: &FileList) -> i32 {
    list.entries_filtered_num
}

fn create_entry(list: &FileList, index: usize) -> DirEntry {
    let entry = &list.entries[list.filtered[index]];
    let mut ret = DirEntry {
        uid: entry.uid,
        name: entry.name.clone()
            .unwrap_or_else(|| fileentry_uiname(&list.root, entry)),
        relpath: entry.relpath.clone(),
        redirection_path: entry.redirection_path.clone(),
        typeflag: entry.typeflag,
        blentype: entry.blentype,
        attributes: entry.attributes,
        size: entry.size,
        time: entry.time,
        local_id: entry.local_id.clone(),
        asset: entry.asset.clone(),
        ..Default::default()
    };
    if entry.free_name {
        ret.flags |= FILE_ENTRY_NAME_FREE;
    }
    if entry.local_preview_finished == Some(true) {
        ret.preview_icon_id = 1;
    }
    if entry.blenderlib_has_no_preview {
        ret.flags |= FILE_ENTRY_BLENDERLIB_NO_PREVIEW;
    }
    ret
}

fn cache_lookup(cache: &EntryCache, index: i32) -> Option<u32> {
    if index >= cache.block_start && index < cache.block_end {
        let idx = ((index - cache.block_start) as usize + cache.block_cursor)
            % cache.size;
        return cache.block[idx];
    }
    cache.misc.get(&index).copied()
}

/// Cached entry by filtered index, creating it in the misc cache when
/// `use_request` allows.
pub fn filelist_file_ex(
    list: &mut FileList,
    index: i32,
    use_request: bool,
) -> Option<DirEntry> {
    if index < 0 || index >= list.entries_filtered_num {
        return None;
    }
    if let Some(uid) = cache_lookup(&list.cache, index) {
        return list.cache.cached.get(&uid).cloned();
    }
    if !use_request {
        return None;
    }
    let entry = create_entry(list, index as usize);
    let uid = entry.uid;
    let old_index = list.cache.misc_indices[list.cache.misc_cursor];
    if let Some(old_uid) = list.cache.misc.remove(&old_index) {
        list.cache.uids.remove(&old_uid);
        if let Some(mut old) = list.cache.cached.remove(&old_uid) {
            entry_clear(&mut old);
        }
    }
    list.cache.cached.insert(uid, entry.clone());
    list.cache.misc.insert(index, uid);
    list.cache.uids.insert(uid, index);
    let cursor = list.cache.misc_cursor;
    list.cache.misc_indices[cursor] = index;
    list.cache.misc_cursor = (cursor + 1) % list.cache.size;
    Some(entry)
}
pub fn filelist_file(list: &mut FileList, index: i32) -> Option<DirEntry> {
    filelist_file_ex(list, index, true)
}

pub fn filelist_file_find_path(list: &FileList, filename: &str) -> i32 {
    if list.entries_filtered_num == FILEDIR_NBR_ENTRIES_UNSET {
        return -1;
    }
    for (i, &idx) in list.filtered.iter().enumerate() {
        if list.entries[idx].relpath == filename {
            return i as i32;
        }
    }
    -1
}
pub fn filelist_file_find_id(list: &FileList, id: &str) -> i32 {
    if list.entries_filtered_num == FILEDIR_NBR_ENTRIES_UNSET {
        return -1;
    }
    for (i, &idx) in list.filtered.iter().enumerate() {
        if list.entries[idx].local_id.as_deref() == Some(id) {
            return i as i32;
        }
    }
    -1
}
pub fn filelist_entry_get_id(list: &FileList, index: usize) -> Option<&str> {
    list.entries[list.filtered[index]].local_id.as_deref()
}
pub fn filelist_entry_get_asset_representation(
    list: &FileList,
    index: usize,
) -> Option<&Asset> {
    list.entries[list.filtered[index]].asset.as_ref()
}
pub fn filelist_file_get_id(file: &DirEntry) -> Option<&str> {
    file.local_id.as_deref()
}
pub fn filelist_entry_get_relpath(list: &FileList, index: usize) -> &str {
    &list.entries[list.filtered[index]].relpath
}

pub fn filelist_uid_generate(list: &mut FileList) -> u32 {
    list.curr_uid += 1;
    list.curr_uid
}
pub fn filelist_uid_is_set(uid: u32) -> bool { uid != FILE_UID_UNSET }
pub fn filelist_uid_unset(uid: &mut u32) { *uid = FILE_UID_UNSET; }

/// Cache size: power of two in [256, 8192], about twice the window.
pub fn sliding_window_cache_size(window_size: usize) -> usize {
    let mut size = 256usize;
    let window = window_size * 2;
    while size < window && size < 8192 {
        size *= 2;
    }
    size
}
pub fn filelist_file_cache_slidingwindow_set(list: &mut FileList, window: usize) {
    let size = sliding_window_cache_size(window);
    if size != list.cache.size {
        list.cache.clear(size);
    }
}

/// Ensure the block cache covers a window around `index`, queueing
/// previews outward from the centre when previews are active.
pub fn filelist_file_cache_block(list: &mut FileList, index: i32) -> bool {
    let cache_size = list.cache.size as i32;
    let entries_num = list.entries_filtered_num;
    if index < 0 || index >= entries_num {
        return false;
    }
    let mut start = (index - cache_size / 2).max(0);
    let mut end = (index + cache_size / 2).min(entries_num);
    if end - start < cache_size {
        if start == 0 {
            end = entries_num.min(start + cache_size);
        } else if end == entries_num {
            start = (end - cache_size).max(0);
        }
    }
    let full_refresh = list.flags & FL_IS_READY == 0;
    if full_refresh || start != list.cache.block_start
        || end != list.cache.block_end
    {
        if list.cache.flags & FLC_PREVIEWS_ACTIVE != 0 {
            filelist_cache_previews_update(list);
            list.cache.previews_clear();
        }
        // Rebuild the block (the upstream ring-buffer partial updates
        // are observationally equivalent to this rebuild).
        for slot in list.cache.block.iter_mut() {
            if let Some(uid) = slot.take() {
                list.cache.uids.remove(&uid);
                list.cache.cached.remove(&uid);
            }
        }
        list.cache.block_cursor = 0;
        for (offset, idx) in (start..end).enumerate() {
            let uid = if let Some(uid) = list.cache.misc.remove(&idx) {
                uid
            } else {
                let entry = create_entry(list, idx as usize);
                let uid = entry.uid;
                list.cache.cached.insert(uid, entry);
                list.cache.uids.insert(uid, idx);
                uid
            };
            list.cache.block[offset] = Some(uid);
        }
        list.cache.block_start = start;
        list.cache.block_end = end;
    } else if list.cache.block_center != index
        && list.cache.flags & FLC_PREVIEWS_ACTIVE != 0
    {
        filelist_cache_previews_update(list);
        list.cache.previews_clear();
    }
    if list.cache.flags & FLC_PREVIEWS_ACTIVE != 0 {
        let offs_max = (end - index).max(index - start);
        for i in 0..=offs_max {
            for offs in [i, -i] {
                let idx = index + offs;
                if start <= idx && idx < end {
                    filelist_cache_previews_push(list, idx);
                }
                if i == 0 {
                    break;
                }
            }
        }
    }
    list.cache.block_center = index;
    true
}

pub fn filelist_cache_previews_set(list: &mut FileList, use_previews: bool) {
    let active = list.cache.flags & FLC_PREVIEWS_ACTIVE != 0;
    if use_previews == active {
        return;
    }
    if use_previews && list.flags & FL_IS_READY != 0 {
        list.cache.flags |= FLC_PREVIEWS_ACTIVE;
    } else {
        list.cache.previews_free();
    }
}

/// Drain finished previews into their entries; true when any changed.
pub fn filelist_cache_previews_update(list: &mut FileList) -> bool {
    if !list.cache.previews_pool_running {
        return false;
    }
    let done = std::mem::take(&mut list.cache.previews_done);
    let mut changed = false;
    for preview in done {
        if let Some(entry) = filelist_file_ex(list, preview.index, false) {
            let uid = entry.uid;
            if let Some(cached) = list.cache.cached.get_mut(&uid) {
                if preview.icon_id != 0 {
                    cached.preview_icon_id = preview.icon_id;
                } else {
                    cached.flags |= FILE_ENTRY_INVALID_PREVIEW;
                }
                cached.flags &= !FILE_ENTRY_PREVIEW_LOADING;
            }
            changed = true;
        }
        list.cache.previews_todo -= 1;
    }
    changed
}
pub fn filelist_cache_previews_running(list: &FileList) -> bool {
    list.cache.previews_pool_running
}
pub fn filelist_cache_previews_done(list: &FileList) -> bool {
    if list.cache.flags & FLC_PREVIEWS_ACTIVE == 0 {
        return false;
    }
    !list.cache.previews_pool_running || list.cache.previews_todo == 0
}

pub fn file_is_blend_backup(path: &str) -> bool {
    let a = path.len();
    let mut b = 7usize;
    if a == 0 || b >= a {
        return false;
    }
    if a > b + 1 {
        b += 1;
    }
    path[a - b..].to_lowercase().contains(".blend")
}

fn has_extension(path: &str, exts: &[&str]) -> bool {
    let lower = path.to_lowercase();
    exts.iter().any(|e| lower.ends_with(e))
}
pub const IMB_EXT_IMAGE: &[&str] = &[
    ".png", ".tga", ".bmp", ".jpg", ".jpeg", ".sgi", ".rgb", ".rgba",
    ".tif", ".tiff", ".tx", ".avif", ".jp2", ".j2c", ".hdr", ".dds",
    ".dpx", ".cin", ".exr", ".psd", ".pdd", ".psb", ".webp",
];
pub const IMB_EXT_MOVIE: &[&str] = &[
    ".avi", ".flc", ".mov", ".movie", ".mp4", ".m4v", ".m2v", ".m2t",
    ".m2ts", ".mts", ".ts", ".mv", ".avs", ".wmv", ".ogv", ".ogg",
    ".r3d", ".dv", ".mpeg", ".mpg", ".mpg2", ".vob", ".mkv", ".flv",
    ".divx", ".xvid", ".mxf", ".webm", ".gif",
];
pub const IMB_EXT_AUDIO: &[&str] = &[
    ".wav", ".ogg", ".oga", ".mp3", ".mp2", ".ac3", ".aac", ".flac",
    ".wma", ".eac3", ".aif", ".aiff", ".m4a", ".mka", ".opus",
];

/// Single (never OR-ed) file type for a path, by extension. `ogg_is_movie`
/// stands in for probing the container.
pub fn ed_path_extension_type(path: &str, ogg_is_movie: bool) -> u32 {
    if has_extension(path, &[".blend"]) {
        return FILE_TYPE_BLENDER;
    }
    if file_is_blend_backup(path) {
        return FILE_TYPE_BLENDER_BACKUP;
    }
    if cfg!(target_os = "macos")
        && has_extension(path, &[".app", ".download"])
    {
        return FILE_TYPE_BUNDLE;
    }
    if has_extension(path, &[".py"]) {
        return FILE_TYPE_PYSCRIPT;
    }
    if has_extension(path, &[".txt", ".glsl", ".osl", ".data", ".pov",
                             ".ini", ".mcr", ".inc", ".fountain", ".toml"]) {
        return FILE_TYPE_TEXT;
    }
    if has_extension(path, &[".ttf", ".pfb", ".otf", ".woff", ".woff2"]) {
        return FILE_TYPE_FTFONT;
    }
    if has_extension(path, &[".btx"]) {
        return FILE_TYPE_BTX;
    }
    if has_extension(path, &[".abc"]) {
        return FILE_TYPE_ALEMBIC;
    }
    if has_extension(path, &[".usd", ".usda", ".usdc", ".usdz"]) {
        return FILE_TYPE_USD;
    }
    if has_extension(path, &[".vdb"]) {
        return FILE_TYPE_VOLUME;
    }
    if has_extension(path, &[".zip"]) {
        return FILE_TYPE_ARCHIVE;
    }
    if has_extension(path, &[".obj", ".mtl", ".3ds", ".fbx", ".glb",
                             ".gltf", ".svg", ".pdf", ".ply", ".stl"]) {
        return FILE_TYPE_OBJECT_IO;
    }
    if has_extension(path, IMB_EXT_IMAGE) {
        return FILE_TYPE_IMAGE;
    }
    if has_extension(path, &[".ogg"]) {
        return if ogg_is_movie { FILE_TYPE_MOVIE } else { FILE_TYPE_SOUND };
    }
    if has_extension(path, IMB_EXT_MOVIE) {
        return FILE_TYPE_MOVIE;
    }
    if has_extension(path, IMB_EXT_AUDIO) {
        return FILE_TYPE_SOUND;
    }
    0
}

pub fn ed_file_extension_icon(path: &str) -> &'static str {
    match ed_path_extension_type(path, false) {
        FILE_TYPE_BLENDER => "ICON_FILE_BLEND",
        FILE_TYPE_BLENDER_BACKUP => "ICON_FILE_BACKUP",
        FILE_TYPE_IMAGE => "ICON_FILE_IMAGE",
        FILE_TYPE_MOVIE => "ICON_FILE_MOVIE",
        FILE_TYPE_PYSCRIPT => "ICON_FILE_SCRIPT",
        FILE_TYPE_SOUND => "ICON_FILE_SOUND",
        FILE_TYPE_FTFONT => "ICON_FILE_FONT",
        FILE_TYPE_BTX => "ICON_FILE_BLANK",
        FILE_TYPE_ALEMBIC | FILE_TYPE_OBJECT_IO => "ICON_FILE_3D",
        FILE_TYPE_TEXT => "ICON_FILE_TEXT",
        FILE_TYPE_ARCHIVE => "ICON_FILE_ARCHIVE",
        FILE_TYPE_VOLUME => "ICON_FILE_VOLUME",
        _ => "ICON_FILE_BLANK",
    }
}

fn check_passes(check: FileCheckType, typeflag: u32) -> bool {
    match check {
        FileCheckType::All => true,
        FileCheckType::Dirs => typeflag & FILE_TYPE_DIR != 0,
        FileCheckType::Files => typeflag & FILE_TYPE_DIR == 0,
    }
}

/// Apply a selection change to one entry; returns its new flag bits.
pub fn filelist_entry_select_set(
    list: &mut FileList,
    uid: u32,
    typeflag: u32,
    select: FileSelType,
    flag: i32,
    check: FileCheckType,
) -> i32 {
    let mut entry_flag = list.selection_state.get(&uid).copied().unwrap_or(0);
    let org = entry_flag;
    if check_passes(check, typeflag) {
        match select {
            FileSelType::Remove => entry_flag &= !flag,
            FileSelType::Add => entry_flag |= flag,
            FileSelType::Toggle => entry_flag ^= flag,
        }
    }
    if entry_flag != org {
        if entry_flag != 0 {
            list.selection_state.insert(uid, entry_flag);
        } else {
            list.selection_state.remove(&uid);
        }
    }
    entry_flag
}

pub fn filelist_entry_select_index_set(
    list: &mut FileList,
    index: i32,
    select: FileSelType,
    flag: i32,
    check: FileCheckType,
) {
    if let Some(entry) = filelist_file(list, index) {
        filelist_entry_select_set(list, entry.uid, entry.typeflag,
                                  select, flag, check);
    }
}

pub fn filelist_entries_select_index_range_set(
    list: &mut FileList,
    first: i32,
    last: i32,
    select: FileSelType,
    flag: i32,
    check: FileCheckType,
) {
    if first >= 0 && first < list.entries_filtered_num
        && last >= 0 && last < list.entries_filtered_num
    {
        for i in first..=last {
            filelist_entry_select_index_set(list, i, select, flag, check);
        }
    }
}

pub fn filelist_entry_select_get(
    list: &FileList,
    uid: u32,
    typeflag: u32,
    check: FileCheckType,
) -> i32 {
    if check_passes(check, typeflag) {
        list.selection_state.get(&uid).copied().unwrap_or(0)
    } else {
        0
    }
}
pub fn filelist_entry_select_index_get(
    list: &mut FileList,
    index: i32,
    check: FileCheckType,
) -> i32 {
    match filelist_file(list, index) {
        Some(entry) => filelist_entry_select_get(
            list, entry.uid, entry.typeflag, check),
        None => 0,
    }
}
pub fn filelist_entry_is_selected(list: &FileList, index: usize) -> bool {
    let uid = list.entries[list.filtered[index]].uid;
    list.selection_state.get(&uid).copied().unwrap_or(0) != 0
}
pub fn filelist_entry_parent_select_set(
    list: &mut FileList,
    select: FileSelType,
    flag: i32,
    check: FileCheckType,
) {
    const FLF_HIDE_PARENT: i16 = 1 << 2;
    if list.filter_flags & FLF_HIDE_PARENT == 0 {
        filelist_entry_select_index_set(list, 0, select, flag, check);
    }
}

pub fn filelist_islibrary(list: &FileList) -> bool {
    list.has_asset_library || list.root_is_library
}

#[cfg(test)]
mod tests {
    use super::*;
    fn list_with(n: usize) -> FileList {
        let mut list = FileList::default();
        for i in 0..n {
            list.entries.push(InternEntry {
                uid: i as u32 + 1, relpath: format!("f{i}.png"),
                name: Some(format!("f{i}.png")), typeflag: FILE_TYPE_IMAGE,
                ..Default::default()
            });
            list.filtered.push(i);
        }
        list.entries_num = n as i32;
        list.entries_filtered_num = n as i32;
        list.curr_uid = n as u32;
        list
    }
    #[test]
    fn extension_types() {
        assert_eq!(ed_path_extension_type("a.blend", false), FILE_TYPE_BLENDER);
        assert_eq!(ed_path_extension_type("a.blend1", false),
                   FILE_TYPE_BLENDER_BACKUP);
        assert_eq!(ed_path_extension_type("a.PNG", false), FILE_TYPE_IMAGE);
        assert_eq!(ed_path_extension_type("a.ogg", true), FILE_TYPE_MOVIE);
        assert_eq!(ed_path_extension_type("a.ogg", false), FILE_TYPE_SOUND);
        assert_eq!(ed_path_extension_type("a.unknown", false), 0);
        assert_eq!(ed_file_extension_icon("a.usd"), "ICON_FILE_BLANK");
    }
    #[test]
    fn selection_state() {
        let mut list = list_with(3);
        filelist_entries_select_index_range_set(
            &mut list, 0, 1, FileSelType::Add, FILE_SEL_SELECTED,
            FileCheckType::All);
        assert!(filelist_entry_is_selected(&list, 0));
        assert!(!filelist_entry_is_selected(&list, 2));
        filelist_entry_select_index_set(
            &mut list, 0, FileSelType::Remove, FILE_SEL_SELECTED,
            FileCheckType::All);
        assert!(!filelist_entry_is_selected(&list, 0));
        // Dirs-only check ignores files.
        filelist_entry_select_index_set(
            &mut list, 1, FileSelType::Add, FILE_SEL_HIGHLIGHTED,
            FileCheckType::Dirs);
        assert_eq!(filelist_entry_select_index_get(
            &mut list, 1, FileCheckType::All), FILE_SEL_SELECTED);
    }
    #[test]
    fn cache_block_and_misc() {
        let mut list = list_with(10);
        list.flags |= FL_IS_READY;
        assert!(filelist_file_cache_block(&mut list, 5));
        assert_eq!((list.cache.block_start, list.cache.block_end), (0, 10));
        assert_eq!(filelist_file(&mut list, 3).unwrap().name, "f3.png");
        assert_eq!(filelist_file_find_path(&list, "f7.png"), 7);
        assert_eq!(sliding_window_cache_size(100), 256);
        assert_eq!(sliding_window_cache_size(1000), 2048);
        assert_eq!(sliding_window_cache_size(100000), 8192);
    }
    #[test]
    fn settype_and_library() {
        let mut list = filelist_new(FILE_MAIN_ASSET, false);
        assert!(list.tags & FILELIST_TAGS_USES_MAIN_DATA != 0);
        assert!(filelist_setlibrary(&mut list, Some((100, 2)), true));
        assert!(!filelist_setlibrary(&mut list, Some((100, 2)), true));
        assert!(filelist_setlibrary(&mut list, Some((100, 3)), true));
        filelist_set_asset_include_online(&mut list, true);
        assert!(list.flags & FL_ASSETS_INCLUDE_ONLINE != 0);
    }
    #[test]
    fn glob_tagging() {
        let mut e = InternEntry { relpath: "x.png".into(),
                                  ..Default::default() };
        filelist_entry_glob_tag(&mut e, "*.png;*.jpg");
        assert!(e.typeflag & FILE_TYPE_OPERATOR != 0);
        filelist_entry_glob_tag(&mut e, "*.txt");
        assert_eq!(e.typeflag & FILE_TYPE_OPERATOR, 0);
    }
}
