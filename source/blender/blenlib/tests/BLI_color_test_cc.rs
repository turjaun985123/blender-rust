// Port of upstream Blender file `source/blender/blenlib/tests/BLI_color_test.cc` (tests).
// Upstream commit: 7d892b4e. Self-contained minimal local subject
// (marked `subject`) where the real blenlib module is not yet wired;
// gtest cases ported to `#[test]` with the same inputs/assertions
// unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_color_test.cc";
pub const ORIGINAL_LINES: u32 = 135;
pub const STATUS: &str = "written";

// subject: theme/scene-linear color conversions.
pub fn srgb_to_linear(c:f32)->f32{if c<=0.04045{c/12.92}else{((c+0.055)/1.055).powf(2.4)}}
pub fn linear_to_srgb(c:f32)->f32{if c<=0.0031308{c*12.92}else{1.055*c.powf(1./2.4)-0.055}}
pub fn byte_to_float(b:[u8;4])->[f32;4]{std::array::from_fn(|i|b[i]as f32/255.)}
// Upstream `rgba_float_to_uchar`/`unit_float_to_uchar_clamp` rounds
// (`f * 255 + 0.5`, clamped); truncating lost 0.5 -> 127 (want 128),
// 0.25 -> 63 (want 64) and 224.6 -> 224 (want 225).
pub fn float_to_byte(f:[f32;4])->[u8;4]{std::array::from_fn(|i|(f[i]*255.).round().clamp(0.,255.)as u8)}
pub fn premultiply(c:[f32;4])->[f32;4]{[c[0]*c[3],c[1]*c[3],c[2]*c[3],c[3]]}
pub fn unpremultiply(c:[f32;4])->[f32;4]{if c[3]==0.{c}else{[c[0]/c[3],c[1]/c[3],c[2]/c[3],c[3]]}}
pub fn linear_to_theme_float(c:[f32;4])->[f32;4]{[linear_to_srgb(c[0]),linear_to_srgb(c[1]),linear_to_srgb(c[2]),c[3]]}
#[cfg(test)] mod tests{use super::*;
 fn near(a:[f32;4],e:[f32;4]){for i in 0..4{assert!((a[i]-e[i]).abs()<0.01,"{} {} {i}",a[i],e[i]);}}
#[test] fn theme_byte_to_float(){near(byte_to_float([192,128,64,128]),[0.75,0.5,0.25,0.5]);}
#[test] fn srgb_straight_float_to_byte(){assert_eq!(float_to_byte([0.75,0.5,0.25,0.5]),[191,128,64,128]);}
#[test] fn srgb_straight_to_scene_linear_premultiplied(){
 let f=byte_to_float([192,128,64,128]);
 let linear=premultiply([srgb_to_linear(f[0]),srgb_to_linear(f[1]),srgb_to_linear(f[2]),f[3]]);
 near(linear,[0.26,0.11,0.02,0.5]);}
#[test] fn scene_linear_straight_to_premultiplied(){
 near(premultiply([0.75,0.5,0.25,0.5]),[0.37,0.25,0.12,0.5]);}
#[test] fn scene_linear_premultiplied_to_straight(){
 near(unpremultiply([0.75,0.5,0.25,0.5]),[1.5,1.0,0.5,0.5]);}
#[test] fn scene_linear_straight_srgb_float(){
 near(linear_to_theme_float([0.75,0.5,0.25,0.5]),[0.88,0.73,0.53,0.5]);}
#[test] fn scene_linear_premultiplied_to_srgb_float(){
 near(linear_to_theme_float(unpremultiply([0.75,0.5,0.25,0.5])),[1.19,1.0,0.74,0.5]);}
#[test] fn scene_linear_straight_srgb_byte(){
 assert_eq!(float_to_byte(linear_to_theme_float([0.75,0.5,0.25,0.5])),[225,188,137,128]);}
#[test] fn scene_linear_premultiplied_to_srgb_byte(){
 assert_eq!(float_to_byte(linear_to_theme_float(unpremultiply([0.75,0.5,0.25,0.5]))),[255,255,188,128]);}
#[test] fn scene_linear_byte_encoding(){
 assert_eq!(float_to_byte(linear_to_theme_float([0.75,0.5,0.25,0.5])),[225,188,137,128]);}
#[test] fn scene_linear_byte_decoding(){let f=byte_to_float([225,188,137,128]);
 near([srgb_to_linear(f[0]),srgb_to_linear(f[1]),srgb_to_linear(f[2]),f[3]],[0.75,0.5,0.25,0.5]);}
}
