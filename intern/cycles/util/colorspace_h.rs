//! Rust port of upstream Blender file `intern/cycles/util/colorspace.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/colorspace.h";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written-partial: OCIO processor type is an opaque local stand-in; conversion bodies live in the colorspace.cpp port";

//! Colorspace manager declarations and the builtin colorspace names.
//! `ustring` upstream is an interned string; here plain &'static str / String.
pub const U_COLORSPACE_AUTO: &str = "";
pub const U_COLORSPACE_DATA: &str = "data";
pub const U_COLORSPACE_SCENE_LINEAR: &str = "scene_linear";
pub const U_COLORSPACE_SCENE_LINEAR_SRGB: &str = "scene_linear_srgb";
pub const U_COLORSPACE_SRGB: &str = "__builtin_srgb";
/// 3x4 transform stand-in (rows x, y, z), matching util/transform.h shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub x: [f32; 4], pub y: [f32; 4], pub z: [f32; 4] }
impl Transform {
    pub const IDENTITY: Self = Self { x: [1.0,0.0,0.0,0.0], y: [0.0,1.0,0.0,0.0], z: [0.0,0.0,1.0,0.0] };
    pub fn rows(&self) -> [[f32; 4]; 3] { [self.x, self.y, self.z] }
}
/// Opaque OCIO processor handle.
#[derive(Debug)]
pub struct ColorSpaceProcessor { pub colorspace: String }
pub trait Pixel: Copy {
    fn to_float(self) -> f32;
    fn from_float(v: f32) -> Self;
}
impl Pixel for u8 {
    fn to_float(self) -> f32 { self as f32 / 255.0 }
    fn from_float(v: f32) -> Self { (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8 }
}
impl Pixel for u16 {
    fn to_float(self) -> f32 { self as f32 / 65535.0 }
    fn from_float(v: f32) -> Self { (v.clamp(0.0, 1.0) * 65535.0 + 0.5) as u16 }
}
impl Pixel for f32 {
    fn to_float(self) -> f32 { self }
    fn from_float(v: f32) -> Self { v }
}
/// Signatures of the manager; bodies are in the colorspace.cpp port.
pub trait ColorSpaceManagerApi {
    fn detect_known_colorspace(colorspace: &str, file_colorspace: &str,
        file_format: &str, is_float: bool) -> String;
    fn colorspace_is_data(colorspace: &str) -> bool;
    fn colorspace_interop_id(colorspace: &str) -> Option<&'static str>;
    fn free_memory();
    fn init_fallback_config();
    fn get_xyz_to_scene_linear_rgb() -> Transform;
    fn get_xyz_to_rec709() -> Transform;
    fn get_xyz_to_rec2020() -> Transform;
    fn get_xyz_to_acescg() -> Transform;
    fn get_xyz_to_scene_linear_rgb_string() -> String;
    fn get_scene_linear_interop_id(srgb_encoded: bool) -> &'static str;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn builtin_names() {
        assert_eq!(U_COLORSPACE_DATA, "data");
        assert_eq!(Transform::IDENTITY.rows()[1], [0.0, 1.0, 0.0, 0.0]);
        assert_eq!(u8::from_float(0.5), 128);
    }
}
