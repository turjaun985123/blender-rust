//! Rust equivalent of Blender `filelist.hh`: public file-list interface —
//! entry/selection types and the operations the file/asset browsers use.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/filelist.hh";
pub const ORIGINAL_LINES: u32 = 260;
pub const STATUS: &str = "written-partial: declarations only in original; preview/icon caches and asset-system handles are stand-ins";

/// How a selection change is applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileSelType {
    Select,
    Deselect,
    Toggle,
}

/// Which entries a selection query considers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileCheckType {
    /// All entries, filtered or not.
    All,
    /// Only entries passing the current filter.
    Filtered,
}

// Selection flags (DNA eDirEntry_SelectFlag).
pub const FILE_SEL_HIGHLIGHTED: u32 = 1 << 2;
pub const FILE_SEL_SELECTED: u32 = 1 << 3;
pub const FILE_SEL_EDITING: u32 = 1 << 4;

/// Sort modes (DNA eFileSortType).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum FileSortType {
    Default = 0,
    Alpha = 1,
    Extension = 2,
    Time = 3,
    Size = 4,
    AssetCatalog = 5,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileDirEntry {
    pub name: String,
    pub relpath: String,
    pub typeflag: u32,
    pub blentype: i32,
    pub selectflag: u32,
    pub uid: u64,
    pub preview_pending: bool,
}

pub const FILE_UID_UNSET: u64 = 0;

pub fn filelist_uid_is_set(uid: u64) -> bool {
    uid != FILE_UID_UNSET
}

pub fn filelist_uid_unset(uid: &mut u64) {
    *uid = FILE_UID_UNSET;
}

#[derive(Clone, Debug, Default)]
pub struct FileSelection {
    pub selected: Vec<usize>,
    pub active: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct FileList {
    pub entries: Vec<FileDirEntry>,
    pub dir: String,
    pub sort: FileSortType,
    pub invert_sort: bool,
    pub recursion_level: i32,
    pub filter_glob: String,
    pub needs_filtering: bool,
    pub needs_reading: bool,
    pub force_reset: bool,
    pub use_previews: bool,
    pub previews_running: bool,
    pub is_asset_list: bool,
    pub show_online_assets: bool,
    pub preview_window_size: usize,
}

impl FileList {
    pub fn new(is_asset_list: bool) -> Self {
        Self {
            entries: Vec::new(),
            dir: String::new(),
            sort: FileSortType::Alpha,
            invert_sort: false,
            recursion_level: 0,
            filter_glob: String::new(),
            needs_filtering: false,
            needs_reading: true,
            force_reset: false,
            use_previews: false,
            previews_running: false,
            is_asset_list,
            show_online_assets: false,
            preview_window_size: 0,
        }
    }

    pub fn set_dir(&mut self, dir: &str) {
        if self.dir != dir {
            self.dir = dir.to_string();
            self.needs_reading = true;
        }
    }
    pub fn needs_reading(&self) -> bool {
        self.needs_reading || self.force_reset
    }
    pub fn tag_force_reset(&mut self) {
        self.force_reset = true;
        self.needs_reading = true;
    }
    pub fn clear(&mut self) {
        self.entries.clear();
        self.needs_filtering = true;
    }
    pub fn files_num_entries(&self) -> usize {
        self.entries.len()
    }
    pub fn is_ready(&self) -> bool {
        !self.needs_reading && !self.previews_running
    }
    pub fn pending(&self) -> bool {
        self.needs_reading || self.previews_running
    }
    pub fn set_sorting(&mut self, sort: FileSortType, invert: bool) {
        self.sort = sort;
        self.invert_sort = invert;
    }
    pub fn set_recursion(&mut self, level: i32) {
        self.recursion_level = level;
        self.needs_reading = true;
    }
    pub fn set_glob(&mut self, glob: &str) {
        self.filter_glob = glob.to_string();
        self.needs_filtering = true;
    }
    pub fn tag_needs_filtering(&mut self) {
        self.needs_filtering = true;
    }
    pub fn set_asset_include_online(&mut self, show: bool) {
        self.show_online_assets = show;
        self.needs_filtering = true;
    }
    pub fn cache_previews_set(&mut self, use_previews: bool) {
        self.use_previews = use_previews;
        self.previews_running = use_previews
            && self.entries.iter().any(|e| e.preview_pending);
    }
    pub fn cache_previews_done(&self) -> bool {
        !self.previews_running
    }
    /// Sliding preview-cache window: true when `index` is inside it.
    pub fn file_cache_block(&self, index: usize, center: usize) -> bool {
        if self.preview_window_size == 0 {
            return true;
        }
        index.abs_diff(center) <= self.preview_window_size / 2
    }

    pub fn entry_select_index_set(&mut self, index: usize, select: FileSelType) {
        if let Some(e) = self.entries.get_mut(index) {
            match select {
                FileSelType::Select => e.selectflag |= FILE_SEL_SELECTED,
                FileSelType::Deselect => e.selectflag &= !FILE_SEL_SELECTED,
                FileSelType::Toggle => e.selectflag ^= FILE_SEL_SELECTED,
            }
        }
    }
    pub fn entries_select_index_range_set(
        &mut self,
        start: usize,
        end: usize,
        select: FileSelType,
    ) {
        let (lo, hi) = (start.min(end), start.max(end));
        for i in lo..=hi.min(self.entries.len().saturating_sub(1)) {
            self.entry_select_index_set(i, select);
        }
    }
    pub fn entry_is_selected(&self, index: usize) -> bool {
        self.entries
            .get(index)
            .is_some_and(|e| e.selectflag & FILE_SEL_SELECTED != 0)
    }
    pub fn selection(&self) -> FileSelection {
        FileSelection {
            selected: (0..self.entries.len())
                .filter(|&i| self.entry_is_selected(i))
                .collect(),
            active: (0..self.entries.len())
                .find(|&i| self.entries[i].selectflag & FILE_SEL_HIGHLIGHTED != 0),
        }
    }
    pub fn file_find_path(&self, filename: &str) -> Option<usize> {
        self.entries.iter().position(|e| e.relpath == filename || e.name == filename)
    }
    pub fn file_get_full_path(&self, entry: &FileDirEntry) -> String {
        format!("{}/{}", self.dir.trim_end_matches('/'), entry.relpath)
    }
    pub fn file_is_preview_pending(&self, entry: &FileDirEntry) -> bool {
        self.use_previews && entry.preview_pending
    }
}

/// Is `path` a directory entry of this list (or ends with a slash)?
pub fn filelist_is_dir(filelist: &FileList, path: &str) -> bool {
    if path.ends_with('/') {
        return true;
    }
    filelist
        .entries
        .iter()
        .any(|e| e.relpath == path && e.typeflag & (1 << 30) != 0)
}

/// Split a library path into (blend file, group) when it points inside one.
pub fn filelist_islibrary(dir: &str) -> Option<(String, Option<String>)> {
    let pos = dir.to_lowercase().find(".blend")?;
    let end = pos + 6;
    if end == dir.len() {
        Some((dir.to_string(), None))
    } else if dir.as_bytes().get(end) == Some(&b'/') {
        Some((dir[..end].to_string(), Some(dir[end + 1..].to_string())))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn list() -> FileList {
        let mut fl = FileList::new(false);
        fl.set_dir("/tmp");
        fl.entries = vec![
            FileDirEntry { name: "a.txt".into(), relpath: "a.txt".into(), ..Default::default() },
            FileDirEntry { name: "b.txt".into(), relpath: "b.txt".into(), ..Default::default() },
            FileDirEntry {
                name: "sub".into(),
                relpath: "sub".into(),
                typeflag: 1 << 30,
                ..Default::default()
            },
        ];
        fl
    }
    #[test]
    fn selection_ops() {
        let mut fl = list();
        fl.entries_select_index_range_set(0, 1, FileSelType::Select);
        assert!(fl.entry_is_selected(0) && fl.entry_is_selected(1));
        fl.entry_select_index_set(0, FileSelType::Toggle);
        assert!(!fl.entry_is_selected(0));
        assert_eq!(fl.selection().selected, [1]);
    }
    #[test]
    fn paths_and_library_split() {
        let fl = list();
        assert_eq!(fl.file_get_full_path(&fl.entries[0]), "/tmp/a.txt");
        assert!(filelist_is_dir(&fl, "sub"));
        assert_eq!(
            filelist_islibrary("/x/lib.blend/Object"),
            Some(("/x/lib.blend".into(), Some("Object".into())))
        );
        assert_eq!(filelist_islibrary("/x/plain.txt"), None);
    }
    #[test]
    fn uid_and_readiness() {
        let mut uid = 42;
        assert!(filelist_uid_is_set(uid));
        filelist_uid_unset(&mut uid);
        assert!(!filelist_uid_is_set(uid));
        let mut fl = list();
        assert!(fl.pending());
        fl.needs_reading = false;
        assert!(fl.is_ready());
    }
}
