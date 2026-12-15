//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_colorspace.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_colorspace.hh";
pub const ORIGINAL_LINES: u32 = 100;
pub const STATUS: &str = "written-partial: OCIO colorspace handle replaced by plain data";

#[derive(Clone, Debug, Default)]
pub struct LibOcioColorSpace {
    pub index: i32,
    pub name: String, pub description: String, pub family: String,
    pub interop_id: String, pub primary_interop_id: bool,
    pub alternate_interop_id: String,
    pub aliases: Vec<String>,
    pub is_data: bool, pub display_referred: bool,
    pub icc_profile_name: String,
    pub scene_linear_config_id: u64, pub config_id: u64,
    pub to_scene_linear_noop: Option<bool>,
}
impl LibOcioColorSpace {
    pub fn new(index: i32, name: &str) -> Self {
        Self { index, name: name.into(), ..Default::default() } }
    pub fn is_scene_linear(&self) -> bool { self.to_scene_linear_noop == Some(true) }
    pub fn is_srgb(&self) -> bool {
        self.primary_interop_id
            && (self.interop_id == "srgb_rec709_scene"
                || self.interop_id == "srgb_rec709_display")
    }
    pub fn clear_caches(&mut self) { self.to_scene_linear_noop = None; }
    pub fn switch_scene_linear_config(&mut self, config_id: u64) {
        if self.scene_linear_config_id == config_id { return; }
        self.scene_linear_config_id = config_id;
        self.clear_caches();
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn srgb_detection() {
        let mut cs = LibOcioColorSpace::new(0, "sRGB");
        cs.interop_id = "srgb_rec709_display".into();
        assert!(!cs.is_srgb());
        cs.primary_interop_id = true;
        assert!(cs.is_srgb());
    }
}
