//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/OCIO_display.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/OCIO_display.hh";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct ViewInfo {
    pub index: i32, pub name: String, pub description: String,
    pub hdr: bool, pub support_emulation: bool,
}
/// Abstract display interface.
pub trait Display {
    fn index(&self) -> i32;
    fn name(&self) -> &str;
    fn ui_name(&self) -> &str;
    fn description(&self) -> &str;
    fn num_views(&self) -> usize;
    fn view_by_index(&self, index: i32) -> Option<&ViewInfo>;
    fn is_hdr(&self) -> bool;
    fn default_view(&self) -> Option<&ViewInfo> { self.view_by_index(0) }
    fn view_by_name(&self, name: &str) -> Option<&ViewInfo> {
        (0..self.num_views() as i32).filter_map(|i| self.view_by_index(i))
            .find(|v| v.name == name)
    }
    fn untonemapped_view(&self) -> Option<&ViewInfo> {
        self.view_by_name("Un-tone-mapped").or_else(|| self.view_by_name("Standard"))
    }
}
#[derive(Clone, Debug, Default)]
pub struct DisplayInfo {
    pub index: i32, pub name: String, pub ui_name: String,
    pub description: String, pub views: Vec<ViewInfo>, pub hdr: bool,
}
impl DisplayInfo {
    pub fn new(index: i32, name: &str) -> Self {
        let ui = name.strip_suffix(" - Display").unwrap_or(name).to_string();
        Self { index, name: name.into(), ui_name: ui, ..Default::default() }
    }
}
impl Display for DisplayInfo {
    fn index(&self) -> i32 { self.index }
    fn name(&self) -> &str { &self.name }
    fn ui_name(&self) -> &str { if self.ui_name.is_empty() { &self.name } else { &self.ui_name } }
    fn description(&self) -> &str { &self.description }
    fn num_views(&self) -> usize { self.views.len() }
    fn view_by_index(&self, index: i32) -> Option<&ViewInfo> {
        if index < 0 { None } else { self.views.get(index as usize) } }
    fn is_hdr(&self) -> bool { self.hdr }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn ui_name_and_views() {
        let mut d = DisplayInfo::new(0, "sRGB - Display");
        d.views.push(ViewInfo { index: 0, name: "Standard".into(), ..Default::default() });
        assert_eq!(d.ui_name(), "sRGB");
        assert_eq!(d.untonemapped_view().unwrap().name, "Standard");
        assert!(d.view_by_index(-1).is_none());
    }
}
