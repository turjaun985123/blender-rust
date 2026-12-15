//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_config.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_config.hh";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written-partial: OCIO config handle replaced by plain data";

#[derive(Clone, Debug, Default)]
pub struct LibOcioConfig {
    pub active_color_spaces: Vec<String>,
    pub inactive_color_spaces: Vec<String>,
    pub retained_color_spaces: Vec<String>,
    pub looks: Vec<String>,
    pub displays: Vec<String>,
    pub sorted_index: Vec<usize>,
    pub roles: Vec<(String, String)>,
    pub luma: [f32; 3],
}
impl LibOcioConfig {
    pub fn new() -> Self { Self { luma: [0.2126, 0.7152, 0.0722], ..Default::default() } }
    pub fn initialize_sorted_index(&mut self) {
        self.sorted_index = (0..self.active_color_spaces.len()).collect();
        let names = &self.active_color_spaces;
        self.sorted_index.sort_by(|&a, &b| names[a].cmp(&names[b]));
    }
    pub fn num_active(&self) -> usize { self.active_color_spaces.len() }
    pub fn num_all(&self) -> usize {
        self.active_color_spaces.len() + self.inactive_color_spaces.len() }
    pub fn by_index(&self, index: i32) -> Option<&str> {
        if index < 0 { return None; }
        let i = index as usize;
        if i < self.active_color_spaces.len() {
            Some(&self.active_color_spaces[i])
        } else {
            self.inactive_color_spaces.get(i - self.active_color_spaces.len())
                .map(|s| s.as_str())
        }
    }
    pub fn sorted_by_index(&self, index: usize) -> Option<&str> {
        self.sorted_index.get(index)
            .and_then(|&i| self.active_color_spaces.get(i)).map(|s| s.as_str())
    }
    pub fn has_role(&self, name: &str) -> bool {
        self.roles.iter().any(|(r, _)| r == name) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn sorted() {
        let mut c = LibOcioConfig::new();
        c.active_color_spaces = vec!["sRGB".into(), "ACEScg".into()];
        c.inactive_color_spaces = vec!["XYZ".into()];
        c.initialize_sorted_index();
        assert_eq!(c.sorted_by_index(0), Some("ACEScg"));
        assert_eq!(c.by_index(2), Some("XYZ"));
        assert_eq!(c.num_all(), 3);
    }
}
