//! Interface template: `interface_templates_intern.hh` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_templates_intern.hh";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written";

//! Shared declarations between interface/templates files.
pub const CURVE_ZOOM_MAX: f32 = 1.0 / 25.0;
pub const ERROR_LIBDATA_MESSAGE: &str = "Cannot edit external library data";
pub const UI_UNIT_X: f32 = 20.0;
pub const UI_UNIT_Y: f32 = 20.0;
pub const TEMPLATE_SEARCH_TEXTBUT_MIN_WIDTH: f32 = UI_UNIT_X * 4.0;
pub const TEMPLATE_SEARCH_TEXTBUT_HEIGHT: f32 = UI_UNIT_Y;
/// RNAUpdateCb: pointer + property whose update callback fires.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RnaUpdateCb { pub owner: String, pub property: String }
impl RnaUpdateCb {
    pub fn new(owner: &str, property: &str) -> Self {
        Self { owner: owner.into(), property: property.into() } }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateLog { pub fired: Vec<RnaUpdateCb> }
/// rna_update_cb: update fires on the pointer property so the owner can
/// define its own update/notifier even for shared data.
pub fn rna_update_cb(log: &mut UpdateLog, cb: &RnaUpdateCb) { log.fired.push(cb.clone()); }
/// Search text-button sizing declarations (implemented in templates file).
pub fn template_search_textbut_width(text_width: f32, margin: f32) -> f32 {
    (text_width + margin).clamp(TEMPLATE_SEARCH_TEXTBUT_MIN_WIDTH,
                                TEMPLATE_SEARCH_TEXTBUT_MIN_WIDTH * 4.0) }
pub fn template_search_textbut_height() -> f32 { TEMPLATE_SEARCH_TEXTBUT_HEIGHT }
/// Arguments of template_add_button_search_menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchMenuArgs { pub tip: Option<String>, pub use_previews: bool,
    pub editable: bool, pub live_icon: bool }
impl Default for SearchMenuArgs { fn default() -> Self { Self { tip: None,
    use_previews: false, editable: true, live_icon: false } } }
/// Arguments of template_common_search_menu.
#[derive(Clone, Debug, PartialEq)]
pub struct CommonSearchMenuArgs { pub preview_rows: i32, pub preview_cols: i32, pub scale: f32 }
impl Default for CommonSearchMenuArgs { fn default() -> Self {
    Self { preview_rows: 0, preview_cols: 0, scale: 1.0 } } }
/// Curve zoom clamp using CURVE_ZOOM_MAX as the minimum zoom factor bound.
pub fn clamp_curve_zoom(zoom: f32) -> f32 { zoom.max(CURVE_ZOOM_MAX) }
/// Editing linked library data is rejected with the shared message.
pub fn check_libdata_editable(is_library_data: bool) -> Result<(), &'static str> {
    if is_library_data { Err(ERROR_LIBDATA_MESSAGE) } else { Ok(()) } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn constants_and_cb() {
        assert_eq!(TEMPLATE_SEARCH_TEXTBUT_MIN_WIDTH, 80.0);
        assert_eq!(template_search_textbut_height(), 20.0);
        let mut log = UpdateLog::default();
        rna_update_cb(&mut log, &RnaUpdateCb::new("CurveMapping", "curve"));
        assert_eq!(log.fired.len(), 1);
    }
    #[test] fn guards() {
        assert!(check_libdata_editable(true).is_err());
        assert!(check_libdata_editable(false).is_ok());
        assert_eq!(clamp_curve_zoom(0.0), CURVE_ZOOM_MAX);
    }
}
