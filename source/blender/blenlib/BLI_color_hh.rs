//! Rust port of upstream Blender file `source/blender/blenlib/BLI_color.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_color.hh";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written-partial";

// Color space conversions between theme (sRGB) and scene-linear colors.
// The colorspace-matrix variants take the matrix explicitly (upstream reads
// globals from BLI_colorspace, which is outside this file).
pub fn unit_float_to_uchar_clamp(val: f32) -> u8 {
  if val <= 0.0 { 0 } else if val > 1.0 - 0.5/255.0 { 255 } else { (255.0*val + 0.5) as u8 } }
pub fn srgb_to_linearrgb(c: f32) -> f32 {
  if c < 0.04045 { if c < 0.0 { 0.0 } else { c / 12.92 } } else { ((c+0.055)/1.055).powf(2.4) } }
pub fn linearrgb_to_srgb(c: f32) -> f32 {
  if c < 0.0031308 { if c < 0.0 { 0.0 } else { c * 12.92 } } else { 1.055*c.powf(1.0/2.4) - 0.055 } }
pub fn to_byte(theme4f: [f32;4]) -> [u8;4] { theme4f.map(unit_float_to_uchar_clamp) }
pub fn to_byte_b(theme4b: [u8;4]) -> [u8;4] { theme4b }
pub fn to_float(theme4b: [u8;4]) -> [f32;4] { theme4b.map(|v| v as f32/255.0) }
pub fn to_float_f(theme4f: [f32;4]) -> [f32;4] { theme4f }
/// Encode scene-linear to byte-encoded; `to_rec709` applied when scene-linear
/// is not Rec.709 (pass `None` when it is).
pub fn encode(color: [f32;4], to_rec709: Option<[[f32;3];3]>) -> [u8;4] {
  let mut rgb = [color[0], color[1], color[2]];
  if let Some(m) = to_rec709 {
    rgb = [0,1,2].map(|row| m[0][row]*color[0] + m[1][row]*color[1] + m[2][row]*color[2]); }
  [unit_float_to_uchar_clamp(linearrgb_to_srgb(rgb[0])),
   unit_float_to_uchar_clamp(linearrgb_to_srgb(rgb[1])),
   unit_float_to_uchar_clamp(linearrgb_to_srgb(rgb[2])),
   unit_float_to_uchar_clamp(color[3])] }
pub fn decode(color: [u8;4], from_rec709: Option<[[f32;3];3]>) -> [f32;4] {
  let mut rgb = [srgb_to_linearrgb(color[0] as f32/255.0),
                 srgb_to_linearrgb(color[1] as f32/255.0),
                 srgb_to_linearrgb(color[2] as f32/255.0)];
  if let Some(m) = from_rec709 { let c = rgb;
    rgb = [0,1,2].map(|row| m[0][row]*c[0] + m[1][row]*c[1] + m[2][row]*c[2]); }
  [rgb[0], rgb[1], rgb[2], color[3] as f32/255.0] }
pub fn premultiply_alpha(color: [f32;4]) -> [f32;4] {
  [color[0]*color[3], color[1]*color[3], color[2]*color[3], color[3]] }
pub fn unpremultiply_alpha(color: [f32;4]) -> [f32;4] {
  if color[3] == 0.0 || color[3] == 1.0 { color }
  else { let inv = 1.0/color[3]; [color[0]*inv, color[1]*inv, color[2]*inv, color[3]] } }
pub fn to_scene_linear(theme4f: [f32;4]) -> [f32;4] {
  [srgb_to_linearrgb(theme4f[0]), srgb_to_linearrgb(theme4f[1]),
   srgb_to_linearrgb(theme4f[2]), theme4f[3]] }
pub fn to_scene_linear_b(theme4b: [u8;4]) -> [f32;4] { decode(theme4b, None) }
pub fn to_theme4f(scene_linear: [f32;4]) -> [f32;4] {
  [linearrgb_to_srgb(scene_linear[0]), linearrgb_to_srgb(scene_linear[1]),
   linearrgb_to_srgb(scene_linear[2]), scene_linear[3]] }
pub fn to_theme4b(scene_linear: [f32;4]) -> [u8;4] { encode(scene_linear, None) }
pub fn format_alpha(straight: bool) -> &'static str { if straight { "Straight" } else { "Premultiplied" } }
pub fn format_space(space: u8) -> &'static str {
  match space { 0 => "Theme", 1 => "SceneLinear", _ => "SceneLinearByteEncoded" } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn conv() { assert_eq!(to_byte([1.0,0.0,0.5,1.0]),[255,0,128,255]);
   assert_eq!(premultiply_alpha([1.0,0.5,0.0,0.5]),[0.5,0.25,0.0,0.5]);
   assert_eq!(to_theme4b([1.0,1.0,1.0,1.0]),[255,255,255,255]); } }
