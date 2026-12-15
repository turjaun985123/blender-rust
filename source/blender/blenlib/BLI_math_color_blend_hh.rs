//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_color_blend.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_color_blend.hh";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written-partial";

// Byte colors are straight-alpha, float colors premultiplied (upstream).
pub const EPS_SATURATION: f32 = 0.0005;
pub const EPS_ALPHA: f32 = 0.0005;
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32;3] {
  let c = |x: f32| x.clamp(0.0, 1.0);
  let nr = c((h*6.0-3.0).abs()-1.0); let ng = c(2.0-(h*6.0-2.0).abs()); let nb = c(2.0-(h*6.0-4.0).abs());
  [((nr-1.0)*s+1.0)*v, ((ng-1.0)*s+1.0)*v, ((nb-1.0)*s+1.0)*v] }
fn rgb_to_hsv(r: f32, g: f32, b: f32) -> [f32;3] {
  let (mut r, mut g, mut b) = (r, g, b); let mut k = 0.0f32;
  if g < b { std::mem::swap(&mut g, &mut b); k = -1.0; }
  let mut min_gb = b;
  if r < g { std::mem::swap(&mut r, &mut g); k = -2.0/6.0 - k; min_gb = g.min(b); }
  let chroma = r - min_gb;
  [(k + (g-b)/(6.0*chroma+1e-20)).abs(), chroma/(r+1e-20), r] }
fn lum(c: [f32;3]) -> f32 { 0.2126*c[0] + 0.7152*c[1] + 0.0722*c[2] }
fn channel(mode: &str, a: f32, b: f32) -> f32 { match mode {
  "add" => (a + b).min(1.0), "sub" => (a - b).max(0.0), "mul" => a * b,
  "lighten" => a.max(b), "darken" => a.min(b),
  "overlay" => if a > 0.5 { 1.0 - (1.0-2.0*(a-0.5))*(1.0-b) } else { 2.0*a*b },
  "hardlight" => if b > 0.5 { 1.0 - (1.0-2.0*(b-0.5))*(1.0-a) } else { 2.0*b*a },
  "burn" => if b <= 0.0 { 0.0 } else { (1.0 - (1.0-a)/b).max(0.0) },
  "linearburn" => (a + b - 1.0).max(0.0),
  "dodge" => if b >= 1.0 { 1.0 } else { (a/(1.0-b)).min(1.0) },
  "screen" => 1.0 - (1.0-a)*(1.0-b),
  "softlight" => if b < 0.5 { a - (1.0-2.0*b)*a*(1.0-a) }
                 else { a + (2.0*b-1.0)*((if a < 0.25 { ((16.0*a-12.0)*a+4.0)*a } else { a.sqrt() }) - a) },
  "pinlight" => if b < 0.5 { a.min(2.0*b) } else { a.max(2.0*(b-0.5)) },
  "linearlight" => (a + 2.0*b - 1.0).clamp(0.0, 1.0),
  "vividlight" => if b < 0.5 { channel("burn", a, 2.0*b) } else { channel("dodge", a, 2.0*(b-0.5)) },
  "difference" => (a - b).abs(),
  "exclusion" => a + b - 2.0*a*b,
  _ => b } }
fn blend_rgb(mode: &str, src1: [f32;4], src2: [f32;4]) -> [f32;3] {
  match mode {
    "color" | "hue" | "saturation" | "luminosity" => {
      let h1 = rgb_to_hsv(src1[0], src1[1], src1[2]);
      let h2 = rgb_to_hsv(src2[0], src2[1], src2[2]);
      if mode == "luminosity" {
        let base = [src1[0], src1[1], src1[2]];
        let d = lum([src2[0],src2[1],src2[2]]) - lum(base);
        return [base[0]+d, base[1]+d, base[2]+d];
      }
      let (h, s, v) = match mode {
        "color" => (h2[0], h2[1], h1[2]),
        "hue" => (h2[0], h1[1], h1[2]),
        _ => (h1[0], if h1[1] < EPS_SATURATION { h1[1] } else { h2[1] }, h1[2]) };
      hsv_to_rgb(h, s, v) }
    _ => [channel(mode, src1[0], src2[0]), channel(mode, src1[1], src2[1]),
          channel(mode, src1[2], src2[2])] } }
pub fn blend_color_float(mode: &str, src1: [f32;4], src2: [f32;4]) -> [f32;4] {
  if src2[3] == 0.0 { return src1; }
  let fac = src2[3]; let mfac = 1.0 - fac;
  match mode {
    "mix" => [mfac*src1[0]+src2[0], mfac*src1[1]+src2[1], mfac*src1[2]+src2[2],
              mfac*src1[3]+fac],
    "add" => [src1[0]+src2[0]*src1[3], src1[1]+src2[1]*src1[3], src1[2]+src2[2]*src1[3], src1[3]],
    "erase_alpha" => [src1[0], src1[1], src1[2], (src1[3] - fac*src2[3]).max(0.0)],
    "add_alpha" => [src1[0], src1[1], src1[2], (src1[3] + fac*src2[3]).min(1.0)],
    _ => { let rgb = blend_rgb(mode, src1, src2);
      [(rgb[0]*fac + src1[0]*mfac).min(1.0), (rgb[1]*fac + src1[1]*mfac).min(1.0),
       (rgb[2]*fac + src1[2]*mfac).min(1.0), src1[3]] } } }
pub fn blend_color_interpolate_float(src1: [f32;4], src2: [f32;4], t: f32) -> [f32;4] {
  [0,1,2,3].map(|i| src1[i]*(1.0-t) + src2[i]*t) }
fn divide_round_i(a: i32, b: i32) -> i32 { (2*a + b) / (2*b) }
pub fn blend_color_byte(mode: &str, src1: [u8;4], src2: [u8;4]) -> [u8;4] {
  if src2[3] == 0 { return src1; }
  if mode == "mix" {
    let t = src2[3] as i32; let mt = 255 - t;
    let tmp_a = mt * src1[3] as i32 + t * 255;
    let mut out = [0u8;4];
    for i in 0..3 { out[i] = divide_round_i(
      mt * src1[3] as i32 * src1[i] as i32 + t * 255 * src2[i] as i32, tmp_a) as u8; }
    out[3] = divide_round_i(tmp_a, 255) as u8; return out;
  }
  let f1 = src1.map(|v| v as f32/255.0); let f2 = src2.map(|v| v as f32/255.0);
  // Straight-alpha byte blending: blend unpremultiplied, keep src1 alpha
  // (erase/add alpha adjust it), weight by src2 alpha.
  let fac = f2[3]; let mfac = 1.0 - fac;
  let out = match mode {
    "erase_alpha" => [f1[0], f1[1], f1[2], (f1[3] - fac*f2[3]).max(0.0)],
    "add_alpha" => [f1[0], f1[1], f1[2], (f1[3] + fac*f2[3]).min(1.0)],
    "add" => [(f1[0]+f2[0]*fac).min(1.0), (f1[1]+f2[1]*fac).min(1.0), (f1[2]+f2[2]*fac).min(1.0), f1[3]],
    "sub" => [(f1[0]-f2[0]*fac).max(0.0), (f1[1]-f2[1]*fac).max(0.0), (f1[2]-f2[2]*fac).max(0.0), f1[3]],
    _ => { let rgb = blend_rgb(mode, f1, f2);
      [(rgb[0]*fac+f1[0]*mfac).min(1.0), (rgb[1]*fac+f1[1]*mfac).min(1.0),
       (rgb[2]*fac+f1[2]*mfac).min(1.0), f1[3]] } };
  out.map(|v| (v.clamp(0.0,1.0)*255.0 + 0.5) as u8) }
pub fn blend_color_interpolate_byte(src1: [u8;4], src2: [u8;4], ft: f32) -> [u8;4] {
  let t = (255.0 * ft) as i32; let mt = 255 - t;
  let tmp = mt * src1[3] as i32 + t * src2[3] as i32;
  if tmp <= 0 { return [src1[0], src1[1], src1[2], 0]; }
  let mut out = [0u8;4];
  for i in 0..3 { out[i] = divide_round_i(
    mt * src1[i] as i32 * src1[3] as i32 + t * src2[i] as i32 * src2[3] as i32, tmp) as u8; }
  out[3] = divide_round_i(tmp, 255) as u8; out }
pub fn blend_color_mix_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("mix", src1, src2) }
pub fn blend_color_mix_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("mix", src1, src2) }
pub fn blend_color_add_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("add", src1, src2) }
pub fn blend_color_add_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("add", src1, src2) }
pub fn blend_color_sub_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("sub", src1, src2) }
pub fn blend_color_sub_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("sub", src1, src2) }
pub fn blend_color_mul_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("mul", src1, src2) }
pub fn blend_color_mul_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("mul", src1, src2) }
pub fn blend_color_lighten_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("lighten", src1, src2) }
pub fn blend_color_lighten_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("lighten", src1, src2) }
pub fn blend_color_darken_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("darken", src1, src2) }
pub fn blend_color_darken_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("darken", src1, src2) }
pub fn blend_color_erase_alpha_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("erase_alpha", src1, src2) }
pub fn blend_color_erase_alpha_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("erase_alpha", src1, src2) }
pub fn blend_color_add_alpha_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("add_alpha", src1, src2) }
pub fn blend_color_add_alpha_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("add_alpha", src1, src2) }
pub fn blend_color_overlay_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("overlay", src1, src2) }
pub fn blend_color_overlay_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("overlay", src1, src2) }
pub fn blend_color_hardlight_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("hardlight", src1, src2) }
pub fn blend_color_hardlight_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("hardlight", src1, src2) }
pub fn blend_color_burn_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("burn", src1, src2) }
pub fn blend_color_burn_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("burn", src1, src2) }
pub fn blend_color_linearburn_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("linearburn", src1, src2) }
pub fn blend_color_linearburn_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("linearburn", src1, src2) }
pub fn blend_color_dodge_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("dodge", src1, src2) }
pub fn blend_color_dodge_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("dodge", src1, src2) }
pub fn blend_color_screen_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("screen", src1, src2) }
pub fn blend_color_screen_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("screen", src1, src2) }
pub fn blend_color_softlight_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("softlight", src1, src2) }
pub fn blend_color_softlight_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("softlight", src1, src2) }
pub fn blend_color_pinlight_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("pinlight", src1, src2) }
pub fn blend_color_pinlight_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("pinlight", src1, src2) }
pub fn blend_color_linearlight_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("linearlight", src1, src2) }
pub fn blend_color_linearlight_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("linearlight", src1, src2) }
pub fn blend_color_vividlight_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("vividlight", src1, src2) }
pub fn blend_color_vividlight_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("vividlight", src1, src2) }
pub fn blend_color_difference_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("difference", src1, src2) }
pub fn blend_color_difference_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("difference", src1, src2) }
pub fn blend_color_exclusion_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("exclusion", src1, src2) }
pub fn blend_color_exclusion_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("exclusion", src1, src2) }
pub fn blend_color_color_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("color", src1, src2) }
pub fn blend_color_color_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("color", src1, src2) }
pub fn blend_color_hue_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("hue", src1, src2) }
pub fn blend_color_hue_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("hue", src1, src2) }
pub fn blend_color_saturation_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("saturation", src1, src2) }
pub fn blend_color_saturation_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("saturation", src1, src2) }
pub fn blend_color_luminosity_float(src1: [f32;4], src2: [f32;4]) -> [f32;4] { blend_color_float("luminosity", src1, src2) }
pub fn blend_color_luminosity_byte(src1: [u8;4], src2: [u8;4]) -> [u8;4] { blend_color_byte("luminosity", src1, src2) }

#[cfg(test)] mod tests { use super::*;
 #[test] fn blend() { assert_eq!(blend_color_mix_byte([0,0,0,255],[255,255,255,255]),[255,255,255,255]);
   assert_eq!(blend_color_mul_float([1.0,0.5,0.0,1.0],[0.5,0.5,0.5,1.0]),[0.5,0.25,0.0,1.0]);
   assert_eq!(blend_color_interpolate_byte([0,0,0,255],[255,255,255,255],0.5)[3],255); } }

// Omission: exact integer rounding of upstream byte modes (float path used);
// mix/interpolate byte modes keep upstream integer formulas.
