//! Rust equivalent of Blender `filesel.cc`: file/asset browser parameters,
//! layout geometry (list/thumbnail tiles, attribute columns), selection
//! helpers, autocomplete matching and rename state.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/filesel.cc";
pub const ORIGINAL_LINES: u32 = 1542;
pub const STATUS: &str = "written-partial: RNA/userdef persistence, font metrics, timers and region drawing omitted; params/layout/selection logic over stand-ins";

/// Browse mode (DNA eFileBrowse_Mode).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum FileBrowseMode {
    Files = 0,
    Assets = 1,
}

/// Display type (DNA eFileDisplayType).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum FileDisplayType {
    Default = 0,
    Vertical = 1,
    Horizontal = 2,
    Image = 3,
}

/// Sort type (DNA eFileSortType).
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

// FileSelectParams flags (DNA subset).
pub const FILE_HIDE_DOT: u32 = 1 << 3;
pub const FILE_SORT_INVERT: u32 = 1 << 11;
pub const FILE_HIDE_TOOL_PROPS: u32 = 1 << 12;
/// Flags remembered between file-browser invocations.
pub const PARAMS_FLAGS_REMEMBERED: u32 = FILE_HIDE_DOT;

// Details columns (DNA eFileDetailsFlag subset).
pub const FILE_DETAILS_SIZE: u32 = 1 << 0;
pub const FILE_DETAILS_DATE: u32 = 1 << 1;

#[derive(Clone, Debug, PartialEq)]
pub struct FileSelectParams {
    pub dir: String,
    pub file: String,
    pub display: FileDisplayType,
    pub sort: FileSortType,
    pub flag: u32,
    pub details_flags: u32,
    pub filter: u32,
    pub filter_glob: String,
    pub list_column_size: i32,
    pub thumbnail_size: i32,
    pub recursion_level: i32,
    pub renamefile: Option<String>,
    pub rename_cursor: usize,
}

impl Default for FileSelectParams {
    fn default() -> Self {
        Self {
            dir: String::new(),
            file: String::new(),
            display: FileDisplayType::Vertical,
            sort: FileSortType::Alpha,
            flag: FILE_HIDE_DOT,
            details_flags: FILE_DETAILS_SIZE | FILE_DETAILS_DATE,
            filter: 0,
            filter_glob: String::new(),
            list_column_size: 220,
            thumbnail_size: 128,
            recursion_level: 0,
            renamefile: None,
            rename_cursor: 0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileAssetSelectParams {
    pub base: FileSelectParams,
    pub catalog_id: Option<[u8; 16]>,
    pub import_method: i32,
    pub show_online_assets: bool,
}

#[derive(Clone, Debug)]
pub struct SpaceFile {
    pub browse_mode: FileBrowseMode,
    pub params: Option<FileSelectParams>,
    pub asset_params: Option<FileAssetSelectParams>,
    /// True when the asset library is the current file / a local library.
    pub local_asset_library: bool,
}

impl SpaceFile {
    pub fn new(browse_mode: FileBrowseMode) -> Self {
        Self { browse_mode, params: None, asset_params: None, local_asset_library: false }
    }
    pub fn is_file_browser(&self) -> bool {
        self.browse_mode == FileBrowseMode::Files
    }
    pub fn is_asset_browser(&self) -> bool {
        self.browse_mode == FileBrowseMode::Assets
    }
    pub fn is_local_asset_library(&self) -> bool {
        self.is_asset_browser() && self.local_asset_library
    }
    /// Ensure params for the active mode exist (asset params default to a
    /// wider list column) and return the active base params.
    pub fn ensure_active_params(&mut self) -> &mut FileSelectParams {
        match self.browse_mode {
            FileBrowseMode::Files => self.params.get_or_insert_with(FileSelectParams::default),
            FileBrowseMode::Assets => {
                &mut self
                    .asset_params
                    .get_or_insert_with(|| FileAssetSelectParams {
                        base: FileSelectParams { list_column_size: 500, ..Default::default() },
                        ..Default::default()
                    })
                    .base
            }
        }
    }
    pub fn get_file_params(&self) -> Option<&FileSelectParams> {
        self.params.as_ref()
    }
    pub fn get_asset_params(&self) -> Option<&FileAssetSelectParams> {
        self.asset_params.as_ref()
    }
    /// Refresh after a directory/library change: rename state is dropped.
    pub fn refresh_params(&mut self) {
        let params = self.ensure_active_params();
        params.renamefile = None;
        params.rename_cursor = 0;
    }
    pub fn activate_asset_catalog(&mut self, catalog_id: [u8; 16]) {
        if self.browse_mode == FileBrowseMode::Assets {
            self.ensure_active_params();
            if let Some(ap) = &mut self.asset_params {
                ap.catalog_id = Some(catalog_id);
            }
        }
    }
    pub fn asset_import_method_get(&self) -> i32 {
        self.asset_params.as_ref().map_or(0, |ap| ap.import_method)
    }
}

/// Remembered user defaults applied to fresh params; only remembered flags
/// and default display/sort carry over.
#[derive(Clone, Copy, Debug)]
pub struct UserDefFileDefaults {
    pub display: FileDisplayType,
    pub sort: FileSortType,
    pub flag: u32,
}

pub fn set_params_from_userdef(params: &mut FileSelectParams, defaults: UserDefFileDefaults) {
    if params.display == FileDisplayType::Default {
        params.display = defaults.display;
    }
    if params.sort == FileSortType::Default {
        params.sort = defaults.sort;
    }
    params.flag = (params.flag & !PARAMS_FLAGS_REMEMBERED)
        | (defaults.flag & PARAMS_FLAGS_REMEMBERED);
}

pub fn params_to_userdef(params: &FileSelectParams) -> UserDefFileDefaults {
    UserDefFileDefaults {
        display: params.display,
        sort: params.sort,
        flag: params.flag & PARAMS_FLAGS_REMEMBERED,
    }
}

// ---- Layout geometry ----

pub const FILE_LAYOUT_VER: u32 = 1 << 0;
pub const FILE_LAYOUT_HOR: u32 = 1 << 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeColumn {
    Name,
    Size,
    Date,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileLayout {
    pub flag: u32,
    pub width: i32,
    pub height: i32,
    pub tile_w: i32,
    pub tile_h: i32,
    pub tile_border_x: i32,
    pub tile_border_y: i32,
    pub rows: i32,
    pub flow_columns: i32,
    pub offset_top: i32,
    pub list_padding_top: i32,
    pub attribute_column_header_h: i32,
}

impl Default for FileLayout {
    fn default() -> Self {
        Self {
            flag: FILE_LAYOUT_VER,
            width: 800,
            height: 600,
            tile_w: 200,
            tile_h: 20,
            tile_border_x: 4,
            tile_border_y: 2,
            rows: 1,
            flow_columns: 1,
            offset_top: 0,
            list_padding_top: 0,
            attribute_column_header_h: 20,
        }
    }
}

impl FileLayout {
    pub fn is_horizontal(&self) -> bool {
        self.flag & FILE_LAYOUT_HOR != 0
    }
    fn item_w(&self) -> i32 {
        (self.tile_w + 2 * self.tile_border_x).max(1)
    }
    fn item_h(&self) -> i32 {
        (self.tile_h + 2 * self.tile_border_y).max(1)
    }
    /// Recompute rows/columns for a region size.
    pub fn init(&mut self, region_w: i32, region_h: i32) {
        self.width = region_w;
        self.height = region_h;
        self.rows = ((region_h - self.offset_top) / self.item_h()).max(1);
        self.flow_columns = (region_w / self.item_w()).max(1);
    }
    pub fn numfiles(&self, region_w: i32, region_h: i32) -> i32 {
        if self.is_horizontal() {
            let cols = (region_w / self.item_w()).max(1);
            cols * self.rows.max(1)
        } else {
            let rows = (region_h / self.item_h()).max(1);
            rows * self.flow_columns.max(1)
        }
    }
    /// Tile index at view coordinates, or None outside the grid.
    pub fn offset(&self, x: i32, y: i32) -> Option<i32> {
        if x < 0 || y < 0 {
            return None;
        }
        let col = x / self.item_w();
        let row = y / self.item_h();
        if self.is_horizontal() {
            if row >= self.rows.max(1) {
                return None;
            }
            Some(col * self.rows.max(1) + row)
        } else {
            if col >= self.flow_columns.max(1) {
                return None;
            }
            Some(row * self.flow_columns.max(1) + col)
        }
    }
    /// Top-left position of a tile.
    pub fn tilepos(&self, tile: i32) -> (i32, i32) {
        if self.is_horizontal() {
            let rows = self.rows.max(1);
            (
                self.tile_border_x + (tile / rows) * self.item_w(),
                self.offset_top
                    + self.list_padding_top
                    + self.tile_border_y
                    + (tile % rows) * self.item_h(),
            )
        } else {
            let cols = self.flow_columns.max(1);
            (
                self.tile_border_x + (tile % cols) * self.item_w(),
                self.offset_top
                    + self.list_padding_top
                    + self.tile_border_y
                    + (tile / cols) * self.item_h(),
            )
        }
    }
    pub fn is_inside_pt(&self, x: i32, y: i32, num_files: i32) -> bool {
        self.offset(x, y).is_some_and(|i| i < num_files)
    }
    // Compact-layout column hiding thresholds (UI units, scale = 1).
    pub fn hide_date(&self) -> bool {
        !self.is_horizontal() && self.width < 250
    }
    pub fn hide_size(&self) -> bool {
        !self.is_horizontal() && self.width < 350
    }
    pub fn is_compact(&self) -> bool {
        !self.is_horizontal() && self.width < 500
    }
}

pub fn attribute_column_type_enabled(
    params: &FileSelectParams,
    column: AttributeColumn,
    layout: &FileLayout,
) -> bool {
    match column {
        AttributeColumn::Name => true,
        AttributeColumn::Date => {
            params.details_flags & FILE_DETAILS_DATE != 0 && !layout.hide_date()
        }
        AttributeColumn::Size => {
            params.details_flags & FILE_DETAILS_SIZE != 0 && !layout.hide_size()
        }
    }
}

// ---- Selection / matching ----

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntryState {
    pub name: String,
    pub selected: bool,
    pub highlighted: bool,
}

pub fn deselect_all(entries: &mut [EntryState]) {
    for e in entries {
        e.selected = false;
    }
}

pub fn file_set(entries: &mut [EntryState], index: usize) {
    for (i, e) in entries.iter_mut().enumerate() {
        e.highlighted = i == index;
    }
}

/// First entry whose name starts with `pattern` (case-insensitive);
/// returns its index and full name for autocomplete.
pub fn file_select_match(entries: &[EntryState], pattern: &str) -> Option<(usize, String)> {
    let pat = pattern.to_lowercase();
    entries
        .iter()
        .position(|e| e.name.to_lowercase().starts_with(&pat))
        .map(|i| (i, entries[i].name.clone()))
}

/// Common prefix of all names matching `pattern`, for tab-completion.
pub fn autocomplete(entries: &[EntryState], pattern: &str) -> Option<String> {
    let pat = pattern.to_lowercase();
    let mut matches = entries
        .iter()
        .filter(|e| e.name.to_lowercase().starts_with(&pat))
        .map(|e| e.name.as_str());
    let first = matches.next()?.to_string();
    let mut prefix = first.clone();
    for name in matches {
        let common = prefix
            .chars()
            .zip(name.chars())
            .take_while(|(a, b)| a.eq_ignore_ascii_case(b))
            .count();
        prefix.truncate(prefix.char_indices().nth(common).map_or(prefix.len(), |(i, _)| i));
    }
    Some(prefix)
}

// ---- Rename state ----

pub fn renamefile_activate(params: &mut FileSelectParams, current_name: &str) {
    params.renamefile = Some(current_name.to_string());
    // Cursor before the extension, matching rename-in-place behaviour.
    params.rename_cursor = current_name.rfind('.').unwrap_or(current_name.len());
}

pub fn renamefile_clear(params: &mut FileSelectParams) {
    params.renamefile = None;
    params.rename_cursor = 0;
}

/// Index of the renamed file after a refresh, by its new name.
pub fn find_renamed(entries: &[EntryState], new_name: &str) -> Option<usize> {
    entries.iter().position(|e| e.name == new_name)
}

/// Ensure a default file path with the given extension for save dialogs.
pub fn ensure_default_filepath(params: &mut FileSelectParams, extension: &str) {
    if params.file.is_empty() {
        params.file = format!("untitled.{extension}");
    } else if !params.file.to_lowercase().ends_with(&format!(".{}", extension.to_lowercase())) {
        params.file = format!("{}.{}", params.file, extension);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn params_per_mode() {
        let mut s = SpaceFile::new(FileBrowseMode::Assets);
        assert!(s.is_asset_browser());
        assert_eq!(s.ensure_active_params().list_column_size, 500);
        s.activate_asset_catalog([7; 16]);
        assert_eq!(s.get_asset_params().unwrap().catalog_id, Some([7; 16]));
        let mut f = SpaceFile::new(FileBrowseMode::Files);
        assert_eq!(f.ensure_active_params().list_column_size, 220);
    }
    #[test]
    fn userdef_roundtrip_remembered_flags_only() {
        let mut p = FileSelectParams {
            display: FileDisplayType::Default,
            sort: FileSortType::Default,
            flag: FILE_SORT_INVERT,
            ..Default::default()
        };
        set_params_from_userdef(
            &mut p,
            UserDefFileDefaults {
                display: FileDisplayType::Image,
                sort: FileSortType::Time,
                flag: FILE_HIDE_DOT,
            },
        );
        assert_eq!(p.display, FileDisplayType::Image);
        assert_eq!(p.sort, FileSortType::Time);
        assert!(p.flag & FILE_HIDE_DOT != 0 && p.flag & FILE_SORT_INVERT != 0);
        assert_eq!(params_to_userdef(&p).flag, FILE_HIDE_DOT);
    }
    #[test]
    fn layout_geometry() {
        let mut layout = FileLayout::default();
        layout.init(832, 480);
        assert_eq!(layout.flow_columns, 4);
        assert_eq!(layout.offset(0, 0), Some(0));
        assert_eq!(layout.offset(208, 24), Some(5));
        assert_eq!(layout.tilepos(5), (212, 28));
        assert!(layout.is_inside_pt(10, 10, 3));
        assert!(!layout.is_inside_pt(10, 1000, 3));
    }
    #[test]
    fn compact_columns_hide() {
        let params = FileSelectParams::default();
        let narrow = FileLayout { width: 200, ..Default::default() };
        assert!(!attribute_column_type_enabled(&params, AttributeColumn::Date, &narrow));
        assert!(!attribute_column_type_enabled(&params, AttributeColumn::Size, &narrow));
        let wide = FileLayout { width: 800, ..Default::default() };
        assert!(attribute_column_type_enabled(&params, AttributeColumn::Date, &wide));
    }
    #[test]
    fn match_autocomplete_rename() {
        let entries = vec![
            EntryState { name: "render01.png".into(), ..Default::default() },
            EntryState { name: "render02.png".into(), ..Default::default() },
            EntryState { name: "scene.blend".into(), ..Default::default() },
        ];
        assert_eq!(file_select_match(&entries, "REN").unwrap().0, 0);
        assert_eq!(autocomplete(&entries, "render").as_deref(), Some("render0"));
        let mut p = FileSelectParams::default();
        renamefile_activate(&mut p, "scene.blend");
        assert_eq!(p.rename_cursor, 5);
        ensure_default_filepath(&mut p, "blend");
        assert_eq!(p.file, "untitled.blend");
    }
}
