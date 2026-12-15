//! Interface template: `interface_templates.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_templates.cc";
pub const ORIGINAL_LINES: u32 = 326;
pub const STATUS: &str = "written-partial: block/button construction and file-selector path button omitted; search-button sizing, header, path-builder, node-socket and common search-menu logic implemented over stand-ins";

//! Shared template helpers: search-button sizing, header, path builder,
//! node socket dot, file-select path, common search menu geometry.
pub const UI_UNIT_X: f32 = 20.0;
pub const UI_UNIT_Y: f32 = 20.0;
pub const SEARCH_TEXTBUT_MIN_WIDTH: f32 = UI_UNIT_X * 4.0;
pub const SEARCH_TEXTBUT_HEIGHT: f32 = UI_UNIT_Y;
/// template_search_textbut_width: estimated text width plus margin,
/// clamped to [min, 4*min].
pub fn search_textbut_width(text_width: f32, margin: f32) -> f32 {
    (text_width + margin).clamp(SEARCH_TEXTBUT_MIN_WIDTH, SEARCH_TEXTBUT_MIN_WIDTH * 4.0) }
pub fn search_textbut_height() -> f32 { SEARCH_TEXTBUT_HEIGHT }
#[derive(Clone, Debug, PartialEq)]
pub struct SearchMenuButton { pub width: f32, pub height: f32, pub icon: &'static str,
    pub editable: bool, pub use_previews: bool, pub live_icon: bool }
/// template_add_button_search_menu sizing: big (tool-header) variant is
/// 6x6 units; otherwise 1.6/1.7 units wide depending on selector style.
pub fn search_menu_button(use_big_size: bool, new_datablock_selector: bool,
                          editable: bool, use_previews: bool, live_icon: bool) -> SearchMenuButton {
    let factor = if new_datablock_selector { 1.7 } else { 1.6 };
    SearchMenuButton {
        width: UI_UNIT_X * if use_big_size { 6.0 } else { factor },
        height: UI_UNIT_Y * if use_big_size { 6.0 } else { 1.0 },
        icon: "DOWNARROW_HLT", editable, use_previews, live_icon } }
#[derive(Clone, Debug, PartialEq)]
pub struct CommonSearchMenu { pub searchbox_width: f32, pub searchbox_height: f32,
    pub search_button_height: f32, pub preview_rows: i32, pub preview_cols: i32, pub scale: f32 }
pub const SEARCHBOX_BOUNDS: f32 = 10.0;
pub fn common_search_menu(guessed_width: f32, box_height: f32, preview_rows: i32,
                          preview_cols: i32, scale: f32, ui_scale: f32) -> CommonSearchMenu {
    CommonSearchMenu { searchbox_width: guessed_width,
        searchbox_height: box_height - SEARCHBOX_BOUNDS,
        search_button_height: UI_UNIT_Y - ui_scale,
        preview_rows, preview_cols, scale } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeaderTemplate { pub show_editor_switch: bool, pub editor_type: String }
pub fn template_header(editor_type: &str) -> HeaderTemplate {
    HeaderTemplate { show_editor_switch: true, editor_type: editor_type.into() } }
/// Path builder: nested property path segments joined for RNA path display;
/// missing property is an error naming struct and property.
pub fn template_path_builder(struct_name: &str, prop_found: bool, segments: &[&str]) -> Result<String, String> {
    if !prop_found { return Err(format!("path property not found: {struct_name}")); }
    Ok(segments.join(".")) }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeSocketDot { pub color: [f32; 4], pub radius_units: f32 }
pub fn template_node_socket(color: [f32; 4]) -> NodeSocketDot {
    NodeSocketDot { color, radius_units: 0.35 } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileSelectPath { pub directory: String, pub filename: String, pub display: String }
pub fn template_file_select_path(directory: &str, filename: &str) -> FileSelectPath {
    let display = if filename.is_empty() { directory.to_string() }
        else { format!("{}/{}", directory.trim_end_matches('/'), filename) };
    FileSelectPath { directory: directory.into(), filename: filename.into(), display } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sizing() {
        assert_eq!(search_textbut_width(10.0, 5.0), SEARCH_TEXTBUT_MIN_WIDTH);
        assert_eq!(search_textbut_width(9999.0, 0.0), SEARCH_TEXTBUT_MIN_WIDTH * 4.0);
        assert_eq!(search_menu_button(true, false, true, false, false).width, UI_UNIT_X * 6.0);
        assert!((search_menu_button(false, true, true, false, false).width - UI_UNIT_X * 1.7).abs() < 0.01);
    }
    #[test] fn path_and_file() {
        assert_eq!(template_path_builder("Object", true, &["data", "materials"]).unwrap(), "data.materials");
        assert!(template_path_builder("Object", false, &[]).is_err());
        assert_eq!(template_file_select_path("/tmp/", "a.blend").display, "/tmp/a.blend");
    }
}
