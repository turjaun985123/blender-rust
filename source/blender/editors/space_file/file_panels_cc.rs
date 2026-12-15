//! Panel registration and draw plans for the file browser regions:
//! operator properties, the execute/cancel button strip, and the asset
//! catalog panel. Drawing is expressed as layout data.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/file_panels.cc";
pub const ORIGINAL_LINES: u32 = 285;
pub const STATUS: &str = "written";

pub const PANEL_TYPE_NO_HEADER: u32 = 1 << 1;
pub const FILE_CHECK_EXISTING: i32 = 1 << 13;
pub const ASSET_LIBRARY_LOCAL: i32 = 1;
pub const FILE_MAXFILE: i32 = 256;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpaceFile {
    pub has_operator: bool,
    pub operator_idname: String,
    pub operator_name: String,
    pub has_files: bool,
    pub is_asset_browser: bool,
    pub params_flag: i32,
    pub params_title: String,
    pub asset_library_type: i32,
    pub asset_library_loaded: bool,
    pub bundle_install_poll: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PanelType {
    pub idname: &'static str,
    pub label: &'static str,
    pub translation_context: &'static str,
    pub flag: u32,
    pub poll: &'static str,
    pub draw_header: Option<&'static str>,
    pub draw: &'static str,
}
const fn panel(idname: &'static str, label: &'static str, poll: &'static str,
               header: Option<&'static str>, draw: &'static str) -> PanelType {
    PanelType { idname, label, translation_context: "default_bpyrna",
                flag: PANEL_TYPE_NO_HEADER, poll, draw_header: header, draw }
}

pub fn file_panel_operator_poll(sfile: Option<&SpaceFile>) -> bool {
    sfile.map_or(false, |s| s.has_operator)
}
pub fn file_panel_asset_browsing_poll(sfile: Option<&SpaceFile>) -> bool {
    sfile.map_or(false, |s| s.has_files && s.is_asset_browser)
}
pub fn file_panel_operator_header(sfile: &SpaceFile) -> String {
    sfile.operator_name.clone()
}

/// Properties temporarily hidden while drawing operator properties;
/// only ones not already hidden are restored afterwards.
pub const OPERATOR_HIDDEN_PROPS: &[&str] =
    &["filepath", "files", "directory", "filename"];

#[derive(Clone, Debug, PartialEq)]
pub struct OperatorPanelPlan {
    pub block_check_callback: &'static str,
    pub hidden_overrides: Vec<&'static str>,
    pub persistent_states_key: String,
    pub show_empty: bool,
    pub label_align_none: bool,
}
pub fn file_panel_operator(sfile: &SpaceFile, already_hidden: &[&str]) -> OperatorPanelPlan {
    OperatorPanelPlan {
        block_check_callback: "file_draw_check_cb",
        hidden_overrides: OPERATOR_HIDDEN_PROPS.iter().copied()
            .filter(|p| !already_hidden.contains(p)).collect(),
        persistent_states_key: sfile.operator_idname.clone(),
        show_empty: true,
        label_align_none: true,
    }
}

pub fn file_tool_props_region_panels_register() -> Vec<PanelType> {
    vec![panel("FILE_PT_operator", "Operator", "file_panel_operator_poll",
               Some("file_panel_operator_header"), "file_panel_operator")]
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExecutionRow {
    FilenameField {
        width_units: f32, max_length: i32, tooltip: &'static str,
        red_alert: bool, autocomplete: &'static str, enter_handler: &'static str,
        filenum_buttons: Vec<i32>,
    },
    Buttons(Vec<ExecutionButton>),
}
#[derive(Clone, Debug, PartialEq)]
pub struct ExecutionButton {
    pub idname: &'static str, pub label: String,
    pub scale_x: f32, pub fixed_size: bool,
    pub active_default: bool, pub red_alert: bool,
}
fn cancel_button() -> ExecutionButton {
    ExecutionButton { idname: "FILE_OT_cancel", label: "Cancel".into(),
        scale_x: 0.8, fixed_size: true, active_default: false, red_alert: false }
}
fn execute_button(title: &str, overwrite: bool) -> ExecutionButton {
    ExecutionButton { idname: "FILE_OT_execute",
        label: if overwrite { "Overwrite".into() } else { title.into() },
        scale_x: 0.8, fixed_size: true, active_default: true, red_alert: overwrite }
}

/// Filename field plus Cancel/Execute, ordered per platform convention
/// (execute first on Windows). Row scale_y is 1.3 upstream.
pub fn file_panel_execution_buttons_draw(
    sfile: &SpaceFile,
    overwrite_alert: bool,
    windows_layout: bool,
) -> Vec<ExecutionRow> {
    let filenum = if sfile.params_flag & FILE_CHECK_EXISTING != 0 {
        vec![-1, 1]
    } else { vec![] };
    let buttons = if windows_layout {
        vec![execute_button(&sfile.params_title, overwrite_alert), cancel_button()]
    } else {
        vec![cancel_button(), execute_button(&sfile.params_title, overwrite_alert)]
    };
    vec![
        ExecutionRow::FilenameField {
            width_units: 5.0, max_length: FILE_MAXFILE,
            tooltip: if overwrite_alert { "File name, overwrite existing" }
                     else { "File name" },
            red_alert: overwrite_alert,
            autocomplete: "autocomplete_file",
            enter_handler: "file_filename_enter_handle",
            filenum_buttons: filenum,
        },
        ExecutionRow::Buttons(buttons),
    ]
}
pub fn file_execute_region_panels_register() -> Vec<PanelType> {
    vec![panel("FILE_PT_execution_buttons", "Execute Buttons",
               "file_panel_operator_poll", None,
               "file_panel_execution_buttons_draw")]
}

#[derive(Clone, Debug, PartialEq)]
pub enum CatalogPanelRow {
    LibraryReferenceProp,
    BundleInstallMenu { idname: &'static str, prop: &'static str,
                        label: &'static str, icon: &'static str },
    RefreshButton { idname: &'static str, icon: &'static str,
                    use_shift_for_remote_listing: bool },
    Separator,
    CatalogTreeView,
}
pub fn file_panel_asset_catalog_buttons_draw(sfile: &SpaceFile) -> Vec<CatalogPanelRow> {
    let mut rows = vec![CatalogPanelRow::LibraryReferenceProp];
    if sfile.asset_library_type == ASSET_LIBRARY_LOCAL {
        if sfile.bundle_install_poll {
            rows.push(CatalogPanelRow::Separator);
            rows.push(CatalogPanelRow::BundleInstallMenu {
                idname: "asset.bundle_install", prop: "asset_library_reference",
                label: "Copy Bundle to Asset Library...", icon: "ICON_IMPORT" });
        }
    } else {
        rows.push(CatalogPanelRow::RefreshButton {
            idname: "ASSET_OT_library_refresh", icon: "ICON_FILE_REFRESH",
            use_shift_for_remote_listing: true });
    }
    rows.push(CatalogPanelRow::Separator);
    rows.push(CatalogPanelRow::CatalogTreeView);
    rows
}
pub fn file_tools_region_panels_register() -> Vec<PanelType> {
    vec![panel("FILE_PT_asset_catalog_buttons", "Asset Catalogs",
               "file_panel_asset_browsing_poll", None,
               "file_panel_asset_catalog_buttons_draw")]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn polls_and_registration() {
        assert!(!file_panel_operator_poll(None));
        let s = SpaceFile { has_operator: true, has_files: true,
            is_asset_browser: true, ..Default::default() };
        assert!(file_panel_operator_poll(Some(&s)));
        assert!(file_panel_asset_browsing_poll(Some(&s)));
        assert_eq!(file_tool_props_region_panels_register()[0].idname, "FILE_PT_operator");
        assert_eq!(file_execute_region_panels_register()[0].idname,
                   "FILE_PT_execution_buttons");
        assert_eq!(file_tools_region_panels_register()[0].idname,
                   "FILE_PT_asset_catalog_buttons");
    }
    #[test]
    fn execution_buttons_order_and_overwrite() {
        let s = SpaceFile { params_flag: FILE_CHECK_EXISTING,
            params_title: "Save".into(), ..Default::default() };
        let rows = file_panel_execution_buttons_draw(&s, true, false);
        match &rows[1] {
            ExecutionRow::Buttons(b) => {
                assert_eq!(b[0].idname, "FILE_OT_cancel");
                assert_eq!(b[1].label, "Overwrite");
                assert!(b[1].red_alert);
            }
            _ => panic!("buttons expected"),
        }
        let rows = file_panel_execution_buttons_draw(&s, false, true);
        match &rows[1] {
            ExecutionRow::Buttons(b) => assert_eq!(b[0].label, "Save"),
            _ => panic!("buttons expected"),
        }
    }
    #[test]
    fn catalog_panel_variants() {
        let local = SpaceFile { asset_library_type: ASSET_LIBRARY_LOCAL,
            bundle_install_poll: true, ..Default::default() };
        assert!(file_panel_asset_catalog_buttons_draw(&local).iter()
            .any(|r| matches!(r, CatalogPanelRow::BundleInstallMenu { .. })));
        let remote = SpaceFile { asset_library_type: 100, ..Default::default() };
        assert!(file_panel_asset_catalog_buttons_draw(&remote).iter()
            .any(|r| matches!(r, CatalogPanelRow::RefreshButton { .. })));
    }
}
