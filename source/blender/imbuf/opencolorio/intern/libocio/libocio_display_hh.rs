//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_display.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_display.hh";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written-partial: OCIO display replaced by plain data";

#[derive(Clone, Debug, Default)]
pub struct LibOcioViewData {
    pub index: i32, pub name: String, pub description: String,
    pub hdr: bool, pub data: bool, pub support_emulation: bool,
    pub gamut: String, pub transfer_function: String,
    pub display_colorspace: Option<String>,
}
#[derive(Clone, Debug, Default)]
pub struct LibOcioDisplay {
    pub index: i32, pub name: String, pub ui_name: String,
    pub description: String, pub views: Vec<LibOcioViewData>, pub hdr: bool,
    pub untonemapped_index: Option<usize>,
}
impl LibOcioDisplay {
    pub fn ui_name(&self) -> &str {
        if self.ui_name.is_empty() { &self.name } else { &self.ui_name } }
    pub fn default_view(&self) -> Option<&LibOcioViewData> { self.views.first() }
    pub fn untonemapped_view(&self) -> Option<&LibOcioViewData> {
        self.untonemapped_index.and_then(|i| self.views.get(i)) }
    pub fn view_by_name(&self, name: &str) -> Option<&LibOcioViewData> {
        self.views.iter().find(|v| v.name == name) }
    pub fn num_views(&self) -> usize { self.views.len() }
    pub fn view_by_index(&self, index: i32) -> Option<&LibOcioViewData> {
        if index < 0 { None } else { self.views.get(index as usize) } }
    pub fn is_hdr(&self) -> bool { self.hdr }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn views() {
        let mut d = LibOcioDisplay::default();
        d.name = "sRGB".into();
        d.views.push(LibOcioViewData { name: "Standard".into(), ..Default::default() });
        assert_eq!(d.default_view().unwrap().name, "Standard");
        assert!(d.view_by_index(-1).is_none());
    }
}
