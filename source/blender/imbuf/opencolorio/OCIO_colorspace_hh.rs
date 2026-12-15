//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/OCIO_colorspace.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/OCIO_colorspace.hh";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written";

/// Abstract color space interface (local trait equivalent).
pub trait ColorSpace {
    fn index(&self) -> i32;
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn family(&self) -> &str;
    fn is_scene_linear(&self) -> bool;
    fn is_srgb(&self) -> bool;
    fn is_data(&self) -> bool;
    fn is_display_referred(&self) -> bool;
    fn interop_id(&self) -> &str;
    fn is_primary_interop_id(&self) -> bool;
    fn alternate_interop_id(&self) -> &str;
    fn icc_profile_path(&self) -> String;
}
/// Plain-data color space implementing the interface.
#[derive(Clone, Debug, Default)]
pub struct ColorSpaceInfo {
    pub index: i32, pub name: String, pub description: String, pub family: String,
    pub scene_linear: bool, pub srgb: bool, pub data: bool, pub display_referred: bool,
    pub interop_id: String, pub primary_interop_id: bool,
    pub alternate_interop_id: String, pub icc_profile: String,
}
impl ColorSpaceInfo { pub fn new(name: &str) -> Self {
    Self { index: -1, name: name.into(), ..Default::default() } } }
impl ColorSpace for ColorSpaceInfo {
    fn index(&self) -> i32 { self.index }
    fn name(&self) -> &str { &self.name }
    fn description(&self) -> &str { &self.description }
    fn family(&self) -> &str { &self.family }
    fn is_scene_linear(&self) -> bool { self.scene_linear }
    fn is_srgb(&self) -> bool { self.srgb }
    fn is_data(&self) -> bool { self.data }
    fn is_display_referred(&self) -> bool { self.display_referred }
    fn interop_id(&self) -> &str { &self.interop_id }
    fn is_primary_interop_id(&self) -> bool { self.primary_interop_id }
    fn alternate_interop_id(&self) -> &str { &self.alternate_interop_id }
    fn icc_profile_path(&self) -> String { self.icc_profile.clone() }
}
/// Drop a `namespace:` prefix from an interop ID.
pub fn interop_id_drop_namespace(interop_id: &str) -> &str {
    match interop_id.find(':') {
        Some(pos) => &interop_id[pos + 1..],
        None => interop_id,
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn drop_namespace() {
        assert_eq!(interop_id_drop_namespace("blender:g24_rec2020_display"), "g24_rec2020_display");
        assert_eq!(interop_id_drop_namespace("data"), "data");
        let cs = ColorSpaceInfo::new("sRGB");
        assert_eq!(cs.index(), -1);
    }
}
