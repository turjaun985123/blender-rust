//! Internal declarations shared by the file-browser translation units:
//! operator registration names, layout predicates, runtime state, and
//! the catalog-filter interface. Declarations only upstream, so this
//! port is the declaration table plus the small pure predicates.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/file_intern.hh";
pub const ORIGINAL_LINES: u32 = 288;
pub const STATUS: &str = "written";

pub const FILE_LAYOUT_HOR: i32 = 1;
pub const FILE_LAYOUT_VER: i32 = 2;
pub const FILE_SORT_DEFAULT: i16 = 0;
pub const FILE_SORT_ALPHA: i16 = 1;
pub const FILE_SORT_EXTENSION: i16 = 2;
pub const FILE_SORT_TIME: i16 = 3;
pub const FILE_SORT_SIZE: i16 = 4;
pub const FILE_SORT_ASSET_CATALOG: i16 = 5;
pub const FILE_SHOW_ASSETS_ALL_CATALOGS: i16 = 0;
pub const FILE_SHOW_ASSETS_FROM_CATALOG: i16 = 1;
pub const FILE_SHOW_ASSETS_WITHOUT_CATALOG: i16 = 2;
pub const FILE_SEL_HIGHLIGHTED: i32 = 1 << 2;
pub const FILE_SEL_SELECTED: i32 = 1 << 3;
pub const FILE_SEL_EDITING: i32 = 1 << 4;

/// Attribute-column padding as a multiple of the UI unit width.
pub const ATTRIBUTE_COLUMN_PADDING_UNITS: f32 = 0.5;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FileLayout {
    pub flag: i32,
    pub width: i32,
    pub tile_w: i32,
    pub tile_h: i32,
    pub tile_border_x: i32,
    pub tile_border_y: i32,
    pub offset_top: i32,
    pub rows: i32,
    pub flow_columns: i32,
    pub dirty: bool,
}
/// Compact vertical list (scaled width below 500).
pub fn file_layout_compact(layout: &FileLayout, ui_scale: f32) -> bool {
    layout.flag & FILE_LAYOUT_VER != 0 && (layout.width as f32 / ui_scale) < 500.0
}
pub fn file_layout_hide_date(layout: &FileLayout, ui_scale: f32) -> bool {
    layout.flag & FILE_LAYOUT_VER != 0 && (layout.width as f32 / ui_scale) < 250.0
}
pub fn file_layout_hide_size(layout: &FileLayout, ui_scale: f32) -> bool {
    layout.flag & FILE_LAYOUT_VER != 0 && (layout.width as f32 / ui_scale) < 350.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FileAttributeColumnType {
    None = -1, Name = 0, DateTime = 1, Size = 2,
}
pub const ATTRIBUTE_COLUMN_MAX: usize = 3;

/// Every operator registration entry point declared here.
pub const FILE_OPERATOR_REGISTRATIONS: &[&str] = &[
    "FILE_OT_highlight", "FILE_OT_sort_column_ui_context", "FILE_OT_select",
    "FILE_OT_select_walk", "FILE_OT_select_all", "FILE_OT_select_box",
    "FILE_OT_select_bookmark", "FILE_OT_bookmark_add", "FILE_OT_bookmark_delete",
    "FILE_OT_bookmark_cleanup", "FILE_OT_bookmark_move", "FILE_OT_reset_recent",
    "FILE_OT_hidedot", "FILE_OT_execute", "FILE_OT_external_operation",
    "FILE_OT_mouse_execute", "FILE_OT_cancel", "FILE_OT_parent",
    "FILE_OT_directory_new", "FILE_OT_previous", "FILE_OT_next",
    "FILE_OT_refresh", "FILE_OT_filenum", "FILE_OT_delete", "FILE_OT_rename",
    "FILE_OT_smoothscroll", "FILE_OT_filepath_drop", "FILE_OT_start_filter",
    "FILE_OT_edit_directory_path", "FILE_OT_view_selected",
];
pub const FILE_EXTERNAL_OPERATIONS_MENU_REGISTER: &str =
    "file_external_operations_menu_register";

/// Functions declared for the other file-browser units, grouped by the
/// unit that defines them (name, defining file).
pub const FILE_INTERNAL_FUNCTIONS: &[(&str, &str)] = &[
    ("file_main_region_needs_refresh_before_draw", "space_file.cc"),
    ("file_context", "file_context.cc"),
    ("file_draw_list", "file_draw.cc"),
    ("file_banner_poll", "file_draw.cc"),
    ("file_draw_banner", "file_draw.cc"),
    ("file_draw_hint_if_invalid", "file_draw.cc"),
    ("file_draw_check_ex", "file_ops.cc"),
    ("file_draw_check", "file_ops.cc"),
    ("file_draw_check_cb", "file_ops.cc"),
    ("file_draw_check_exists", "file_ops.cc"),
    ("file_directory_enter_handle", "file_ops.cc"),
    ("file_filename_enter_handle", "file_ops.cc"),
    ("file_highlight_set", "file_ops.cc"),
    ("file_sfile_filepath_set", "file_ops.cc"),
    ("file_sfile_to_operator_ex", "file_ops.cc"),
    ("file_sfile_to_operator", "file_ops.cc"),
    ("file_operator_to_sfile", "file_ops.cc"),
    ("fileselect_refresh_params", "filesel.cc"),
    ("fileselect_file_set", "filesel.cc"),
    ("file_attribute_column_type_enabled", "filesel.cc"),
    ("file_attribute_column_header_is_inside", "filesel.cc"),
    ("file_attribute_column_type_find_isect", "filesel.cc"),
    ("file_string_width", "filesel.cc"),
    ("file_font_pointsize", "filesel.cc"),
    ("file_select_deselect_all", "filesel.cc"),
    ("file_select_match", "filesel.cc"),
    ("autocomplete_directory", "filesel.cc"),
    ("autocomplete_file", "filesel.cc"),
    ("file_params_smoothscroll_timer_clear", "filesel.cc"),
    ("file_params_renamefile_clear", "filesel.cc"),
    ("file_params_invoke_rename_postscroll", "filesel.cc"),
    ("file_params_rename_end", "filesel.cc"),
    ("file_params_renamefile_activate", "filesel.cc"),
    ("file_on_reload_callback_register", "filesel.cc"),
    ("folderlist_free", "folder_history.cc"),
    ("folderlist_popdir", "folder_history.cc"),
    ("folderlist_pushdir", "folder_history.cc"),
    ("folderlist_peeklastdir", "folder_history.cc"),
    ("folderlist_clear_next", "folder_history.cc"),
    ("folder_history_list_ensure_for_active_browse_mode", "folder_history.cc"),
    ("folder_history_list_free", "folder_history.cc"),
    ("folder_history_list_duplicate", "folder_history.cc"),
    ("file_tool_props_region_panels_register", "file_panels.cc"),
    ("file_execute_region_panels_register", "file_panels.cc"),
    ("file_tools_region_panels_register", "file_panels.cc"),
    ("file_tile_boundbox", "file_utils.cc"),
    ("file_path_to_ui_path", "file_utils.cc"),
    ("file_create_asset_catalog_tree_view_in_layout", "asset_catalog_tree_view.cc"),
    ("file_create_asset_catalog_filter_settings", "asset_catalog_tree_view.cc"),
    ("file_delete_asset_catalog_filter_settings", "asset_catalog_tree_view.cc"),
    ("file_set_asset_catalog_filter_settings", "asset_catalog_tree_view.cc"),
    ("file_ensure_updated_catalog_filter_data", "asset_catalog_tree_view.cc"),
    ("file_is_asset_visible_in_catalog_filter_settings", "asset_catalog_tree_view.cc"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BannersState { pub any_visible: bool }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report { pub report_type: i16, pub message: String }

/// Runtime-only space state (not saved in DNA).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpaceFileRuntime {
    /// Name of the one-shot reload callback, cleared after it runs.
    pub on_reload: Option<&'static str>,
    pub on_reload_custom_data: Option<u64>,
    pub is_blendfile_status_set: bool,
    pub is_blendfile_readable: bool,
    pub is_blendfile_readable_reports: Vec<Report>,
    pub banners_state: BannersState,
}
impl SpaceFileRuntime {
    /// Registering replaces any previous callback.
    pub fn register_on_reload(&mut self, callback: &'static str, data: Option<u64>) {
        self.on_reload = Some(callback);
        self.on_reload_custom_data = data;
    }
    /// Take the callback for invocation; it runs at most once.
    pub fn take_on_reload(&mut self) -> Option<(&'static str, Option<u64>)> {
        let cb = self.on_reload.take()?;
        Some((cb, self.on_reload_custom_data.take()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_predicates() {
        let l = FileLayout { flag: FILE_LAYOUT_VER, width: 400, ..Default::default() };
        assert!(file_layout_compact(&l, 1.0));
        assert!(!file_layout_hide_date(&l, 1.0));
        assert!(!file_layout_hide_size(&l, 1.0));
        let l = FileLayout { flag: FILE_LAYOUT_HOR, width: 100, ..Default::default() };
        assert!(!file_layout_compact(&l, 1.0));
        assert_eq!(FILE_OPERATOR_REGISTRATIONS.len(), 30);
    }
    #[test]
    fn reload_callback_is_one_shot_and_replaced() {
        let mut rt = SpaceFileRuntime::default();
        rt.register_on_reload("first", Some(1));
        rt.register_on_reload("second", Some(2));
        assert_eq!(rt.take_on_reload(), Some(("second", Some(2))));
        assert_eq!(rt.take_on_reload(), None);
    }
}
