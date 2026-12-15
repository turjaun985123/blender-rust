//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/OCIO_config.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/OCIO_config.hh";
pub const ORIGINAL_LINES: u32 = 271;
pub const STATUS: &str = "written-partial: processor/binder objects are name-level stand-ins";

#[derive(Clone, Debug, PartialEq)]
pub struct DisplayParameters {
    pub from_colorspace: String, pub view: String, pub display: String, pub look: String,
    pub scale: f32, pub exponent: f32, pub temperature: f32, pub tint: f32,
    pub use_white_balance: bool, pub use_hdr_buffer: bool, pub use_hdr_display: bool,
    pub is_image_output: bool, pub use_display_emulation: bool,
    pub use_scope_space: bool, pub inverse: bool,
}
impl Default for DisplayParameters {
    fn default() -> Self { Self {
        from_colorspace: String::new(), view: String::new(), display: String::new(),
        look: String::new(), scale: 1.0, exponent: 1.0, temperature: 6500.0, tint: 10.0,
        use_white_balance: false, use_hdr_buffer: false, use_hdr_display: false,
        is_image_output: false, use_display_emulation: false,
        use_scope_space: false, inverse: false } }
}
impl DisplayParameters {
    pub fn needs_linear_stage(&self) -> bool { self.scale != 1.0 || self.use_white_balance }
}
/// Abstract configuration interface.
pub trait Config {
    fn default_luma_coefs(&self) -> [f32; 3];
    fn xyz_to_scene_linear_matrix(&self) -> [[f32; 3]; 3];
    fn color_space_from_filepath(&self, filepath: &str) -> Option<&str>;
    fn num_active_color_spaces(&self) -> usize;
    fn num_all_color_spaces(&self) -> usize;
    fn is_role(&self, name: &str) -> bool;
    fn num_displays(&self) -> usize;
    fn num_looks(&self) -> usize;
}
/// Data-backed config: names, roles, displays, looks.
#[derive(Clone, Debug, Default)]
pub struct ConfigInfo {
    pub active_color_spaces: Vec<String>,
    pub inactive_color_spaces: Vec<String>,
    pub displays: Vec<String>,
    pub looks: Vec<String>,
    pub roles: Vec<(String, String)>,
    pub luma: [f32; 3],
    pub scene_linear_role: String,
}
impl ConfigInfo {
    pub fn new() -> Self { Self { luma: [0.2126, 0.7152, 0.0722], ..Default::default() } }
    pub fn color_space(&self, name: &str) -> Option<&str> {
        let resolved = self.roles.iter().find(|(r, _)| r == name)
            .map(|(_, v)| v.as_str()).unwrap_or(name);
        self.active_color_spaces.iter().chain(&self.inactive_color_spaces)
            .find(|n| n.as_str() == resolved).map(|n| n.as_str())
    }
    pub fn color_space_by_index(&self, index: i32) -> Option<&str> {
        if index < 0 { return None; }
        let i = index as usize;
        if i < self.active_color_spaces.len() { Some(&self.active_color_spaces[i]) }
        else { self.inactive_color_spaces.get(i - self.active_color_spaces.len())
            .map(|s| s.as_str()) }
    }
    pub fn sorted_color_space_by_index(&self, index: usize) -> Option<&str> {
        let mut names: Vec<&str> = self.active_color_spaces.iter().map(|s| s.as_str()).collect();
        names.sort_unstable();
        names.get(index).copied()
    }
    pub fn display_by_name(&self, name: &str) -> Option<&str> {
        self.displays.iter().find(|d| d.as_str() == name).map(|d| d.as_str())
    }
    pub fn default_display(&self) -> Option<&str> { self.displays.first().map(|d| d.as_str()) }
    pub fn look_by_name(&self, name: &str) -> Option<&str> {
        self.looks.iter().find(|l| l.as_str() == name).map(|l| l.as_str())
    }
    pub fn set_scene_linear_role(&mut self, name: &str) {
        self.scene_linear_role = name.into();
        if let Some(slot) = self.roles.iter_mut().find(|(r, _)| r == "scene_linear") {
            slot.1 = name.into();
        } else { self.roles.push(("scene_linear".into(), name.into())); }
    }
}
impl Config for ConfigInfo {
    fn default_luma_coefs(&self) -> [f32; 3] { self.luma }
    fn xyz_to_scene_linear_matrix(&self) -> [[f32; 3]; 3] {
        [[3.2409699, -0.9692436, 0.0556301],
         [-1.5373832, 1.8759675, -0.2039770],
         [-0.4986108, 0.0415551, 1.0569715]]
    }
    fn color_space_from_filepath(&self, _filepath: &str) -> Option<&str> { None }
    fn num_active_color_spaces(&self) -> usize { self.active_color_spaces.len() }
    fn num_all_color_spaces(&self) -> usize {
        self.active_color_spaces.len() + self.inactive_color_spaces.len() }
    fn is_role(&self, name: &str) -> bool { self.roles.iter().any(|(r, _)| r == name) }
    fn num_displays(&self) -> usize { self.displays.len() }
    fn num_looks(&self) -> usize { self.looks.len() }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lookup() {
        let mut c = ConfigInfo::new();
        c.active_color_spaces = vec!["sRGB".into(), "Linear Rec.709".into()];
        c.inactive_color_spaces = vec!["ACES2065-1".into()];
        c.set_scene_linear_role("Linear Rec.709");
        assert_eq!(c.color_space("scene_linear"), Some("Linear Rec.709"));
        assert_eq!(c.color_space_by_index(2), Some("ACES2065-1"));
        assert_eq!(c.color_space_by_index(3), None);
        assert!(DisplayParameters::default().needs_linear_stage() == false);
    }
}
