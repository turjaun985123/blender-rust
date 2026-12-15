//! Internal file-list structures: persistent entries, the entry cache,
//! filter state, read-job callback slots, and flag/tag enums.
//! Declarations upstream; the port is the data model plus its small
//! pure helpers (selection-state is a map keyed by entry UID).

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_file/filelist/filelist_intern.hh";
pub const ORIGINAL_LINES: u32 = 352;
pub const STATUS: &str = "written";

pub const FILEDIR_NBR_ENTRIES_UNSET: i32 = -1;
pub const FILELIST_ENTRYCACHESIZE_DEFAULT: usize = 1024;
pub const FILE_MAXFILE: usize = 256;
pub const FILE_MAX_LIBEXTRA: usize = 1024 + 258;

pub type FileUid = u32;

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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetRepresentation {
    pub name: String,
    pub catalog_id: Option<String>,
    pub hidden: bool,
    pub online_only: bool,
    pub has_preview: bool,
}

/// Persistent, deliberately small entry kept between redraws.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileListInternEntry {
    pub uid: FileUid,
    pub typeflag: u32,
    pub blentype: i32,
    pub relpath: String,
    pub redirection_path: Option<String>,
    pub name: Option<String>,
    pub free_name: bool,
    /// Local ID name when showing main-data assets.
    pub local_id: Option<String>,
    pub local_preview: bool,
    /// Weak upstream; here an owned snapshot stand-in.
    pub asset: Option<AssetRepresentation>,
    pub blenderlib_has_no_preview: bool,
    pub attributes: u32,
    pub size: u64,
    pub time: i64,
}
impl FileListInternEntry {
    pub fn get_asset(&self) -> Option<&AssetRepresentation> { self.asset.as_ref() }
    pub fn is_main_file(&self) -> bool { self.local_id.is_some() }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileListIntern {
    pub entries: Vec<FileListInternEntry>,
    /// Indices into `entries`, in filtered order.
    pub filtered: Vec<usize>,
    pub curr_uid: FileUid,
}

pub const FLC_PREVIEWS_ACTIVE: i32 = 1 << 0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileDirEntry {
    pub uid: FileUid,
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
    pub asset: Option<AssetRepresentation>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileListEntryCache {
    pub size: usize,
    pub flags: i32,
    pub cached_entries: Vec<FileDirEntry>,
    pub block_entries: Vec<Option<FileUid>>,
    pub block_start_index: i32,
    pub block_end_index: i32,
    pub block_center_index: i32,
    pub block_cursor: i32,
    pub misc_cursor: usize,
    pub misc_entries_indices: Vec<i32>,
    pub misc_entries: HashMap<i32, FileUid>,
    pub uids: HashMap<FileUid, i32>,
    pub previews_active: bool,
    pub previews_todo_count: i32,
}
impl Default for FileListEntryCache {
    fn default() -> Self { Self::new() }
}
impl FileListEntryCache {
    pub fn new() -> Self {
        let size = FILELIST_ENTRYCACHESIZE_DEFAULT;
        Self {
            size, flags: 0, cached_entries: Vec::new(),
            block_entries: vec![None; size],
            block_start_index: 0, block_end_index: 0,
            block_center_index: 0, block_cursor: 0,
            misc_cursor: 0, misc_entries_indices: vec![-1; size],
            misc_entries: HashMap::new(), uids: HashMap::new(),
            previews_active: false, previews_todo_count: 0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileListEntryPreview {
    pub filepath: String,
    pub flags: u32,
    pub index: i32,
    pub icon_id: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileListEntryPreviewTaskData {
    pub preview: Option<FileListEntryPreview>,
}

pub const FLF_DO_FILTER: i16 = 1 << 0;
pub const FLF_HIDE_DOT: i16 = 1 << 1;
pub const FLF_HIDE_PARENT: i16 = 1 << 2;
pub const FLF_HIDE_LIB_DIR: i16 = 1 << 3;
pub const FLF_ASSETS_ONLY: i16 = 1 << 4;
pub const FLF_ASSETS_HIDE_ONLINE: i16 = 1 << 5;
pub const FLF_ASSETS_HIDE_OFFLINE: i16 = 1 << 6;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileListFilter {
    pub filter: u64,
    pub filter_id: u64,
    /// 64 chars of search text plus implicit wildcards at both ends.
    pub filter_search: String,
    pub flags: i16,
    pub has_asset_catalog_filter: bool,
}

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

pub const FILELIST_TAGS_USES_MAIN_DATA: i16 = 1 << 0;
pub const FILELIST_TAGS_APPLY_FUZZY_SEARCH: i16 = 1 << 1;
pub const FILELIST_TAGS_NO_THREADS: i16 = 1 << 2;
pub const FILELIST_TAGS_FROM_GLOBAL_ASSET_LIST: i16 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SpecialFileImages { Document = 0, Folder = 1, Parent = 2 }

/// Callback slots installed per list type (names of the functions).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileListCallbacks {
    pub check_dir_fn: Option<&'static str>,
    pub start_job_fn: Option<&'static str>,
    pub timer_step_fn: Option<&'static str>,
    pub read_job_fn: Option<&'static str>,
    pub filter_fn: Option<&'static str>,
    pub prepare_filter_fn: Option<&'static str>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileDirEntryArr {
    pub entries_num: i32,
    pub entries_filtered_num: i32,
    pub root: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileList {
    pub filelist: FileDirEntryArr,
    pub list_type: i16,
    pub asset_library_ref: Option<(i32, i32)>,
    pub has_asset_library: bool,
    pub flags: i16,
    pub sort: i16,
    pub filter_data: FileListFilter,
    pub indexer_name: &'static str,
    pub intern: FileListIntern,
    pub cache: FileListEntryCache,
    /// UID -> selection flag bits.
    pub selection_state: HashMap<FileUid, i32>,
    pub filter_glob: String,
    pub max_recursion: i16,
    pub recursion_level: i16,
    pub has_libfiledata: bool,
    pub callbacks: FileListCallbacks,
    pub tags: i16,
}
impl Default for FileList {
    fn default() -> Self {
        Self {
            filelist: FileDirEntryArr { entries_num: FILEDIR_NBR_ENTRIES_UNSET,
                entries_filtered_num: FILEDIR_NBR_ENTRIES_UNSET, root: String::new() },
            list_type: 0, asset_library_ref: None, has_asset_library: false,
            flags: 0, sort: 0, filter_data: FileListFilter::default(),
            indexer_name: "file_indexer_noop", intern: FileListIntern::default(),
            cache: FileListEntryCache::new(), selection_state: HashMap::new(),
            filter_glob: String::new(), max_recursion: 0, recursion_level: 0,
            has_libfiledata: false, callbacks: FileListCallbacks::default(), tags: 0,
        }
    }
}

/// Read-job installers declared here, by list flavour.
pub const FILELIST_READJOB_INSTALLERS: &[&str] = &[
    "filelist_set_readjob_directories",
    "filelist_set_readjob_library",
    "filelist_set_readjob_on_disk_asset_library",
    "filelist_set_readjob_remote_asset_library",
    "filelist_set_readjob_current_file_asset_library",
    "filelist_set_readjob_essentials_asset_library",
    "filelist_set_readjob_all_asset_library",
];
/// Filter entry points declared here.
pub const FILELIST_FILTER_FUNCTIONS: &[&str] = &[
    "prepare_filter_asset_library", "is_filtered_file", "is_filtered_asset",
    "is_filtered_lib", "is_filtered_main_assets", "is_filtered_asset_library",
    "filelist_checkdir_dir", "filelist_checkdir_lib",
    "filelist_entry_glob_tag", "filelist_reset_glob",
    "filelist_cache_clear", "filelist_uid_generate", "fileentry_uiname",
    "filelist_intern_entry_is_main_file",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_are_unset() {
        let fl = FileList::default();
        assert_eq!(fl.filelist.entries_num, -1);
        assert_eq!(fl.cache.size, 1024);
        assert_eq!(fl.cache.misc_entries_indices.len(), 1024);
        assert!(fl.cache.misc_entries_indices.iter().all(|&i| i == -1));
    }
    #[test]
    fn flag_values() {
        assert_eq!(FL_NEED_FILTERING, 32);
        assert_eq!(FLF_ASSETS_HIDE_OFFLINE, 64);
        assert_eq!(FILE_TYPE_BLENDERLIB, 0x8000_0000);
        assert_eq!(SpecialFileImages::Parent as i32, 2);
    }
}
