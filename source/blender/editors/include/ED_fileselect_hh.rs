//! File selector: params, layout grid, menu categories and selection handling.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_fileselect.hh";
pub const ORIGINAL_LINES: u32 = 279;
pub const STATUS: &str = "written-partial: layout/selection logic over stand-ins; filesystem listing and UI drawing recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileAttributeColumnType {
    COLUMN_NONE = -1,
    COLUMN_NAME = 0,
    COLUMN_DATETIME,
    COLUMN_SIZE,
    ATTRIBUTE_COLUMN_MAX,
}
impl FileAttributeColumnType {
    pub const ALL: &[FileAttributeColumnType] = &[
        FileAttributeColumnType::COLUMN_NONE,
        FileAttributeColumnType::COLUMN_NAME,
        FileAttributeColumnType::COLUMN_DATETIME,
        FileAttributeColumnType::COLUMN_SIZE,
        FileAttributeColumnType::ATTRIBUTE_COLUMN_MAX,
    ];
    pub fn name(self) -> &'static str { match self {
        FileAttributeColumnType::COLUMN_NONE => "COLUMN_NONE",
        FileAttributeColumnType::COLUMN_NAME => "COLUMN_NAME",
        FileAttributeColumnType::COLUMN_DATETIME => "COLUMN_DATETIME",
        FileAttributeColumnType::COLUMN_SIZE => "COLUMN_SIZE",
        FileAttributeColumnType::ATTRIBUTE_COLUMN_MAX => "ATTRIBUTE_COLUMN_MAX",
    } }
    pub fn from_name(name: &str) -> Option<FileAttributeColumnType> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FSMenuCategory {
    FS_CATEGORY_SYSTEM,
    FS_CATEGORY_SYSTEM_BOOKMARKS,
    FS_CATEGORY_BOOKMARKS,
    FS_CATEGORY_RECENT,
    FS_CATEGORY_OTHER,
}
impl FSMenuCategory {
    pub const ALL: &[FSMenuCategory] = &[
        FSMenuCategory::FS_CATEGORY_SYSTEM,
        FSMenuCategory::FS_CATEGORY_SYSTEM_BOOKMARKS,
        FSMenuCategory::FS_CATEGORY_BOOKMARKS,
        FSMenuCategory::FS_CATEGORY_RECENT,
        FSMenuCategory::FS_CATEGORY_OTHER,
    ];
    pub fn name(self) -> &'static str { match self {
        FSMenuCategory::FS_CATEGORY_SYSTEM => "FS_CATEGORY_SYSTEM",
        FSMenuCategory::FS_CATEGORY_SYSTEM_BOOKMARKS => "FS_CATEGORY_SYSTEM_BOOKMARKS",
        FSMenuCategory::FS_CATEGORY_BOOKMARKS => "FS_CATEGORY_BOOKMARKS",
        FSMenuCategory::FS_CATEGORY_RECENT => "FS_CATEGORY_RECENT",
        FSMenuCategory::FS_CATEGORY_OTHER => "FS_CATEGORY_OTHER",
    } }
    pub fn from_name(name: &str) -> Option<FSMenuCategory> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FSMenuInsert {
    FS_INSERT_SORTED = 1 << 0,
    FS_INSERT_SAVE = 1 << 1,
    FS_INSERT_FIRST = 1 << 2,
    FS_INSERT_LAST = 1 << 3,
}
impl FSMenuInsert {
    pub const ALL: &[FSMenuInsert] = &[
        FSMenuInsert::FS_INSERT_SORTED,
        FSMenuInsert::FS_INSERT_SAVE,
        FSMenuInsert::FS_INSERT_FIRST,
        FSMenuInsert::FS_INSERT_LAST,
    ];
    pub fn name(self) -> &'static str { match self {
        FSMenuInsert::FS_INSERT_SORTED => "FS_INSERT_SORTED",
        FSMenuInsert::FS_INSERT_SAVE => "FS_INSERT_SAVE",
        FSMenuInsert::FS_INSERT_FIRST => "FS_INSERT_FIRST",
        FSMenuInsert::FS_INSERT_LAST => "FS_INSERT_LAST",
    } }
    pub fn from_name(name: &str) -> Option<FSMenuInsert> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

/// Preprocessor constants declared by the header (name, value text).
pub const DEFINES: &[(&str, &str)] = &[
    ("FILE_LAYOUT_HOR", "1"),
    ("FILE_LAYOUT_VER", "2"),
];
pub fn define_value(name: &str) -> Option<&'static str> {
    DEFINES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}
pub const FILE_LAYOUT_HOR: i64 = 1;
pub const FILE_LAYOUT_VER: i64 = 2;

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ARegion"),
    ("struct", "FileAssetSelectParams"),
    ("struct", "FileDirEntry"),
    ("struct", "FileSelectParams"),
    ("struct", "FSMenu"),
    ("struct", "FSMenuEntry"),
    ("struct", "ID"),
    ("struct", "ScrArea"),
    ("struct", "SpaceFile"),
    ("struct", "bContext"),
    ("struct", "bScreen"),
    ("struct", "Block"),
    ("struct", "wmOperator"),
    ("struct", "wmWindow"),
    ("struct", "wmWindowManager"),
    ("struct", "View2D"),
    ("struct", "rcti"),
    ("class", "AssetLibrary"),
    ("struct", "FileAttributeColumn"),
    ("struct", "FileLayout"),
    ("struct", "FileSelection"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_fileselect_ensure_active_params", signature: "FileSelectParams * ED_fileselect_ensure_active_params(SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_get_active_params", signature: "FileSelectParams * ED_fileselect_get_active_params(const SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_get_file_params", signature: "FileSelectParams * ED_fileselect_get_file_params(const SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_get_asset_params", signature: "FileAssetSelectParams * ED_fileselect_get_asset_params(const SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_is_local_asset_library", signature: "bool ED_fileselect_is_local_asset_library(const SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_set_params_from_userdef", signature: "void ED_fileselect_set_params_from_userdef(SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_params_to_userdef", signature: "void ED_fileselect_params_to_userdef(SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_init_layout", signature: "void ED_fileselect_init_layout(SpaceFile *sfile, ARegion *region)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_get_layout", signature: "FileLayout * ED_fileselect_get_layout(SpaceFile *sfile, ARegion *region)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_layout_numfiles", signature: "int ED_fileselect_layout_numfiles(FileLayout *layout, ARegion *region)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_layout_offset", signature: "int ED_fileselect_layout_offset(FileLayout *layout, int x, int y)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_layout_offset_rect", signature: "FileSelection ED_fileselect_layout_offset_rect(FileLayout *layout, const rcti *rect)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_layout_maskrect", signature: "void ED_fileselect_layout_maskrect(const FileLayout *layout, const View2D *v2d, rcti *r_rect)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_layout_is_inside_pt", signature: "bool ED_fileselect_layout_is_inside_pt(const FileLayout *layout, const View2D *v2d, int x, int y)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_layout_isect_rect", signature: "bool ED_fileselect_layout_isect_rect(const FileLayout *layout, const View2D *v2d, const rcti *rect, rcti *r_dst)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_layout_tilepos", signature: "void ED_fileselect_layout_tilepos(const FileLayout *layout, int tile, int *x, int *y)", category: "selection" },
    FunctionSpec { name: "ED_operatormacros_file", signature: "void ED_operatormacros_file()", category: "operator-registration" },
    FunctionSpec { name: "ED_fileselect_clear", signature: "void ED_fileselect_clear(wmWindowManager *wm, SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_clear_main_assets", signature: "void ED_fileselect_clear_main_assets(wmWindowManager *wm, SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_exit", signature: "void ED_fileselect_exit(wmWindowManager *wm, SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_is_file_browser", signature: "bool ED_fileselect_is_file_browser(const SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_is_asset_browser", signature: "bool ED_fileselect_is_asset_browser(const SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_active_asset_library_get", signature: "asset_system::AssetLibrary * ED_fileselect_active_asset_library_get(const SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_active_asset_get", signature: "ID * ED_fileselect_active_asset_get(const SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_activate_asset_catalog", signature: "void ED_fileselect_activate_asset_catalog(const SpaceFile *sfile, bUUID catalog_id)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_asset_import_method_get", signature: "int ED_fileselect_asset_import_method_get(const SpaceFile *sfile, const FileDirEntry *file)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_activate_by_id", signature: "void ED_fileselect_activate_by_id(SpaceFile *sfile, ID *asset_id, bool deferred)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_deselect_all", signature: "void ED_fileselect_deselect_all(SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_activate_by_relpath", signature: "void ED_fileselect_activate_by_relpath(SpaceFile *sfile, const char *relative_path)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_window_params_get", signature: "void ED_fileselect_window_params_get(const wmWindow *win, int r_win_size[2], bool *r_is_maximized)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_handler_area_find", signature: "ScrArea * ED_fileselect_handler_area_find(const wmWindow *win, const wmOperator *file_operator)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_handler_area_find_any_with_op", signature: "ScrArea * ED_fileselect_handler_area_find_any_with_op(const wmWindow *win)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_ensure_default_filepath", signature: "void ED_fileselect_ensure_default_filepath(bContext *C, wmOperator *op, const char *extension)", category: "selection" },
    FunctionSpec { name: "ED_fileselect_selected_files_full_paths", signature: "Vector<std::string> ED_fileselect_selected_files_full_paths(const SpaceFile *sfile)", category: "selection" },
    FunctionSpec { name: "ED_path_extension_type", signature: "int ED_path_extension_type(const char *path)", category: "editor" },
    FunctionSpec { name: "ED_file_extension_icon", signature: "int ED_file_extension_icon(const char *path)", category: "editor" },
    FunctionSpec { name: "ED_file_icon", signature: "int ED_file_icon(const FileDirEntry *file)", category: "editor" },
    FunctionSpec { name: "ED_file_read_bookmarks", signature: "void ED_file_read_bookmarks()", category: "editor" },
    FunctionSpec { name: "ED_file_change_dir_ex", signature: "void ED_file_change_dir_ex(bContext *C, ScrArea *area)", category: "editor" },
    FunctionSpec { name: "ED_file_change_dir", signature: "void ED_file_change_dir(bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_file_path_button", signature: "void ED_file_path_button(bScreen *screen, SpaceFile *sfile, FileSelectParams *params, ui::Block *block)", category: "editor" },
    FunctionSpec { name: "ED_fsmenu_get", signature: "FSMenu * ED_fsmenu_get()", category: "editor" },
    FunctionSpec { name: "ED_fsmenu_get_category", signature: "FSMenuEntry * ED_fsmenu_get_category(FSMenu *fsmenu, FSMenuCategory category)", category: "editor" },
    FunctionSpec { name: "ED_fsmenu_set_category", signature: "void ED_fsmenu_set_category(FSMenu *fsmenu, FSMenuCategory category, FSMenuEntry *fsm_head)", category: "editor" },
    FunctionSpec { name: "ED_fsmenu_get_nentries", signature: "int ED_fsmenu_get_nentries(FSMenu *fsmenu, FSMenuCategory category)", category: "editor" },
    FunctionSpec { name: "ED_fsmenu_get_entry", signature: "FSMenuEntry * ED_fsmenu_get_entry(FSMenu *fsmenu, FSMenuCategory category, int idx)", category: "editor" },
    FunctionSpec { name: "ED_fsmenu_entry_get_path", signature: "char * ED_fsmenu_entry_get_path(FSMenuEntry *fsentry)", category: "editor" },
    FunctionSpec { name: "ED_fsmenu_entry_set_path", signature: "void ED_fsmenu_entry_set_path(FSMenuEntry *fsentry, const char *path)", category: "editor" },
    FunctionSpec { name: "ED_fsmenu_entry_get_name", signature: "char * ED_fsmenu_entry_get_name(FSMenuEntry *fsentry)", category: "editor" },
    FunctionSpec { name: "ED_fsmenu_entry_set_name", signature: "void ED_fsmenu_entry_set_name(FSMenuEntry *fsentry, const char *name)", category: "editor" },
    FunctionSpec { name: "ED_fsmenu_entry_get_icon", signature: "int ED_fsmenu_entry_get_icon(FSMenuEntry *fsentry)", category: "editor" },
    FunctionSpec { name: "ED_fsmenu_entry_set_icon", signature: "void ED_fsmenu_entry_set_icon(FSMenuEntry *fsentry, int icon)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug)]
pub struct FileDirEntry { pub name: String, pub is_dir: bool, pub size: u64,
    pub mtime: i64, pub selected: bool }
#[derive(Clone, Debug)]
pub struct FileSelectParams { pub directory: String, pub filter_glob: String,
    pub show_hidden: bool, pub sort_by: FileAttributeColumnType, pub reverse_sort: bool,
    pub display_type: i32 }
impl FileSelectParams {
    pub fn accepts(&self, entry: &FileDirEntry) -> bool {
        if !self.show_hidden && entry.name.starts_with('.') { return false; }
        if entry.is_dir || self.filter_glob.is_empty() { return true; }
        self.filter_glob.split(';').any(|pat| {
            let pat = pat.trim().trim_start_matches('*');
            pat.is_empty() || entry.name.to_lowercase().ends_with(&pat.to_lowercase())
        })
    }
    pub fn sort_entries(&self, entries: &mut [FileDirEntry]) {
        entries.sort_by(|a, b| {
            let ord = match self.sort_by {
                FileAttributeColumnType::COLUMN_DATETIME => a.mtime.cmp(&b.mtime),
                FileAttributeColumnType::COLUMN_SIZE => a.size.cmp(&b.size),
                _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            };
            let ord = b.is_dir.cmp(&a.is_dir).then(ord);
            if self.reverse_sort { ord.reverse() } else { ord }
        });
    }
}
#[derive(Clone, Copy, Debug)]
pub struct FileLayout { pub tile_w: i32, pub tile_h: i32, pub columns: i32, pub rows: i32,
    pub offset: i32 }
impl FileLayout {
    pub fn num_files(&self) -> i32 { self.columns * self.rows }
    pub fn tile_pos(&self, index: i32) -> Option<(i32, i32)> {
        if index < self.offset || index >= self.offset + self.num_files() { return None; }
        let rel = index - self.offset;
        Some(((rel % self.columns.max(1)) * self.tile_w,
              (rel / self.columns.max(1)) * self.tile_h))
    }
    pub fn index_at(&self, x: i32, y: i32) -> Option<i32> {
        if x < 0 || y < 0 { return None; }
        let col = x / self.tile_w.max(1); let row = y / self.tile_h.max(1);
        if col >= self.columns || row >= self.rows { return None; }
        Some(self.offset + row * self.columns + col)
    }
    pub fn clamp_offset(&mut self, total: i32) {
        self.offset = self.offset.clamp(0, (total - self.num_files()).max(0));
    }
}
#[derive(Clone, Debug)]
pub struct FsMenuEntry { pub category: FSMenuCategory, pub path: String, pub name: String }
pub fn insert_menu_entry(menu: &mut Vec<FsMenuEntry>, entry: FsMenuEntry, how: FSMenuInsert) {
    if menu.iter().any(|e| e.path == entry.path && e.category == entry.category) { return; }
    match how {
        FSMenuInsert::FS_INSERT_FIRST => menu.insert(0, entry),
        FSMenuInsert::FS_INSERT_LAST | FSMenuInsert::FS_INSERT_SAVE => menu.push(entry),
        FSMenuInsert::FS_INSERT_SORTED => {
            let pos = menu.iter().position(|e| e.name > entry.name).unwrap_or(menu.len());
            menu.insert(pos, entry);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_fileselect_ensure_active_params").is_some());
        assert!(find_function("__missing__").is_none());
        assert_eq!(FileAttributeColumnType::ALL.len(), 5);
        for v in FileAttributeColumnType::ALL { assert_eq!(FileAttributeColumnType::from_name(v.name()), Some(*v)); }
        assert_eq!(FSMenuCategory::ALL.len(), 5);
        for v in FSMenuCategory::ALL { assert_eq!(FSMenuCategory::from_name(v.name()), Some(*v)); }
        let _ = registration_actions();
    }
}
