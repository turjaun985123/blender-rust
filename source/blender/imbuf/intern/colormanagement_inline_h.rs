//! Inline color-space conversions. Matrices/luma are populated from the
//! OCIO config upstream; here carried explicitly in [`Colorspace`].
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/colormanagement_inline.h";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written-partial: OCIO-populated global matrices/luma carried in Colorspace struct instead of globals";
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
#[derive(Clone, Copy, Debug)]
pub struct Colorspace {
    pub luma_coefficients: [f32; 3],
    pub xyz_to_scene_linear: Mat3, pub scene_linear_to_xyz: Mat3,
    pub rec709_to_scene_linear: Mat3, pub scene_linear_to_rec709: Mat3,
    pub aces_to_scene_linear: Mat3, pub scene_linear_to_aces: Mat3,
    pub acescg_to_scene_linear: Mat3, pub scene_linear_to_acescg: Mat3,
    pub rec2020_to_scene_linear: Mat3, pub scene_linear_to_rec2020: Mat3,
    pub scene_linear_is_rec709: bool,
}
impl Default for Colorspace {
    fn default() -> Self { Self {
        luma_coefficients: [0.2126, 0.7152, 0.0722],
        xyz_to_scene_linear: [[3.2404542,-0.9692660,0.0556434],[-1.5371385,1.8760108,-0.2040259],[-0.4985314,0.0415560,1.0572252]],
        scene_linear_to_xyz: [[0.4124564,0.2126729,0.0193339],[0.3575761,0.7151522,0.1191920],[0.1804375,0.0721750,0.9503041]],
        rec709_to_scene_linear: IDENTITY, scene_linear_to_rec709: IDENTITY,
        aces_to_scene_linear: IDENTITY, scene_linear_to_aces: IDENTITY,
        acescg_to_scene_linear: IDENTITY, scene_linear_to_acescg: IDENTITY,
        rec2020_to_scene_linear: IDENTITY, scene_linear_to_rec2020: IDENTITY,
        scene_linear_is_rec709: true } }
}
/// Column-major multiply: r[i] = sum_j m[j][i]*v[j].
pub fn mul_v3_m3v3(m: &Mat3, v: [f32;3]) -> [f32;3] {
    [m[0][0]*v[0]+m[1][0]*v[1]+m[2][0]*v[2],
     m[0][1]*v[0]+m[1][1]*v[1]+m[2][1]*v[2],
     m[0][2]*v[0]+m[1][2]*v[1]+m[2][2]*v[2]] }
pub fn unit_float_to_uchar_clamp(v: f32) -> u8 {
    if v <= 0.0 {0} else if v >= 1.0 {255} else {(v*255.0+0.5) as u8} }
pub fn get_luminance_coefficients(cs:&Colorspace)->[f32;3]{cs.luma_coefficients}
pub fn get_luminance(cs:&Colorspace,rgb:[f32;3])->f32{
    cs.luma_coefficients[0]*rgb[0]+cs.luma_coefficients[1]*rgb[1]+cs.luma_coefficients[2]*rgb[2]}
pub fn get_luminance_byte(cs:&Colorspace,rgb:[u8;3])->u8{
    unit_float_to_uchar_clamp(get_luminance(cs,[rgb[0] as f32/255.0,rgb[1] as f32/255.0,rgb[2] as f32/255.0]))}
pub fn xyz_to_scene_linear(cs:&Colorspace,c:[f32;3])->[f32;3]{mul_v3_m3v3(&cs.xyz_to_scene_linear,c)}
pub fn scene_linear_to_xyz(cs:&Colorspace,c:[f32;3])->[f32;3]{mul_v3_m3v3(&cs.scene_linear_to_xyz,c)}
pub fn rec709_to_scene_linear(cs:&Colorspace,c:[f32;3])->[f32;3]{
    if cs.scene_linear_is_rec709{c}else{mul_v3_m3v3(&cs.rec709_to_scene_linear,c)}}
pub fn scene_linear_to_rec709(cs:&Colorspace,c:[f32;3])->[f32;3]{
    if cs.scene_linear_is_rec709{c}else{mul_v3_m3v3(&cs.scene_linear_to_rec709,c)}}
pub fn aces_to_scene_linear(cs:&Colorspace,c:[f32;3])->[f32;3]{mul_v3_m3v3(&cs.aces_to_scene_linear,c)}
pub fn scene_linear_to_aces(cs:&Colorspace,c:[f32;3])->[f32;3]{mul_v3_m3v3(&cs.scene_linear_to_aces,c)}
pub fn acescg_to_scene_linear(cs:&Colorspace,c:[f32;3])->[f32;3]{mul_v3_m3v3(&cs.acescg_to_scene_linear,c)}
pub fn scene_linear_to_acescg(cs:&Colorspace,c:[f32;3])->[f32;3]{mul_v3_m3v3(&cs.scene_linear_to_acescg,c)}
pub fn rec2020_to_scene_linear(cs:&Colorspace,c:[f32;3])->[f32;3]{mul_v3_m3v3(&cs.rec2020_to_scene_linear,c)}
pub fn scene_linear_to_rec2020(cs:&Colorspace,c:[f32;3])->[f32;3]{mul_v3_m3v3(&cs.scene_linear_to_rec2020,c)}
pub fn linearrgb_to_srgb(c:f32)->f32{ if c<0.0031308{c*12.92}else{1.055*c.powf(1.0/2.4)-0.055} }
pub fn srgb_to_linearrgb(c:f32)->f32{ if c<0.04045{c/12.92}else{((c+0.055)/1.055).powf(2.4)} }
pub fn scene_linear_to_srgb_v3(cs:&Colorspace,sl:[f32;3])->[f32;3]{
    let r=scene_linear_to_rec709(cs,sl);
    [linearrgb_to_srgb(r[0]),linearrgb_to_srgb(r[1]),linearrgb_to_srgb(r[2])]}
pub fn srgb_to_scene_linear_v3(cs:&Colorspace,s:[f32;3])->[f32;3]{
    rec709_to_scene_linear(cs,[srgb_to_linearrgb(s[0]),srgb_to_linearrgb(s[1]),srgb_to_linearrgb(s[2])])}
#[cfg(test)] mod tests { use super::*;
    #[test] fn roundtrips(){ let cs=Colorspace::default();
        assert!((get_luminance(&cs,[1.0,1.0,1.0])-1.0).abs()<1e-6);
        assert_eq!(get_luminance_byte(&cs,[255,255,255]),255);
        let c=[0.2,0.5,0.9];
        let b=srgb_to_scene_linear_v3(&cs,scene_linear_to_srgb_v3(&cs,c));
        for i in 0..3{assert!((b[i]-c[i]).abs()<1e-5);}
        let b2=xyz_to_scene_linear(&cs,scene_linear_to_xyz(&cs,c));
        for i in 0..3{assert!((b2[i]-c[i]).abs()<1e-4);} } }
