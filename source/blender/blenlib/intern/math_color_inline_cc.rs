//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_color_inline.cc` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_color_inline.cc";
pub const ORIGINAL_LINES: u32 = 351;
pub const STATUS: &str = "written";

pub const BLI_YCC_ITU_BT601: i32 = 0; pub const BLI_YCC_ITU_BT709: i32 = 1;
pub const BLI_YCC_JFIF_0_255: i32 = 2;
pub const BLI_YUV_ITU_BT601: i32 = 0; pub const BLI_YUV_ITU_BT709: i32 = 1;
fn clamp01(v: f32) -> f32 { v.clamp(0.0, 1.0) }
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
  let nr = clamp01((h * 6.0 - 3.0).abs() - 1.0);
  let ng = clamp01(2.0 - (h * 6.0 - 2.0).abs());
  let nb = clamp01(2.0 - (h * 6.0 - 4.0).abs());
  [((nr - 1.0) * s + 1.0) * v, ((ng - 1.0) * s + 1.0) * v, ((nb - 1.0) * s + 1.0) * v] }
pub fn hsv_to_rgb_v(hsv: [f32; 3]) -> [f32; 3] { hsv_to_rgb(hsv[0], hsv[1], hsv[2]) }
pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> [f32; 3] {
  let nr = clamp01((h * 6.0 - 3.0).abs() - 1.0);
  let ng = clamp01(2.0 - (h * 6.0 - 2.0).abs());
  let nb = clamp01(2.0 - (h * 6.0 - 4.0).abs());
  let chroma = (1.0 - (2.0 * l - 1.0).abs()) * s;
  [(nr - 0.5) * chroma + l, (ng - 0.5) * chroma + l, (nb - 0.5) * chroma + l] }
pub fn hsl_to_rgb_v(hsl: [f32; 3]) -> [f32; 3] { hsl_to_rgb(hsl[0], hsl[1], hsl[2]) }
pub fn rgb_to_yuv(r: f32, g: f32, b: f32, colorspace: i32) -> [f32; 3] {
  if colorspace == BLI_YUV_ITU_BT601 {
    [0.299*r+0.587*g+0.114*b, -0.147*r-0.289*g+0.436*b, 0.615*r-0.515*g-0.100*b]
  } else { debug_assert_eq!(colorspace, BLI_YUV_ITU_BT709);
    [0.2126*r+0.7152*g+0.0722*b, -0.09991*r-0.33609*g+0.436*b, 0.615*r-0.55861*g-0.05639*b] } }
pub fn yuv_to_rgb(y: f32, u: f32, v: f32, colorspace: i32) -> [f32; 3] {
  if colorspace == BLI_YUV_ITU_BT601 {
    [y+1.140*v, y-0.394*u-0.581*v, y+2.032*u]
  } else { debug_assert_eq!(colorspace, BLI_YUV_ITU_BT709);
    [y+1.28033*v, y-0.21482*u-0.38059*v, y+2.12798*u] } }
pub fn rgb_to_ycc(r: f32, g: f32, b: f32, colorspace: i32) -> [f32; 3] {
  let (sr, sg, sb) = (255.0*r, 255.0*g, 255.0*b);
  match colorspace {
    BLI_YCC_ITU_BT601 => [0.257*sr+0.504*sg+0.098*sb+16.0,
      -0.148*sr-0.291*sg+0.439*sb+128.0, 0.439*sr-0.368*sg-0.071*sb+128.0],
    BLI_YCC_ITU_BT709 => [0.183*sr+0.614*sg+0.062*sb+16.0,
      -0.101*sr-0.338*sg+0.439*sb+128.0, 0.439*sr-0.399*sg-0.040*sb+128.0],
    BLI_YCC_JFIF_0_255 => [0.299*sr+0.587*sg+0.114*sb,
      -0.16874*sr-0.33126*sg+0.5*sb+128.0, 0.5*sr-0.41869*sg-0.08131*sb+128.0],
    _ => { debug_assert!(false, "invalid colorspace"); [128.0, 128.0, 128.0] } } }
pub fn ycc_to_rgb(y: f32, cb: f32, cr: f32, colorspace: i32) -> [f32; 3] {
  let rgb = match colorspace {
    BLI_YCC_ITU_BT601 => [1.164*(y-16.0)+1.596*(cr-128.0),
      1.164*(y-16.0)-0.813*(cr-128.0)-0.392*(cb-128.0), 1.164*(y-16.0)+2.017*(cb-128.0)],
    BLI_YCC_ITU_BT709 => [1.164*(y-16.0)+1.793*(cr-128.0),
      1.164*(y-16.0)-0.534*(cr-128.0)-0.213*(cb-128.0), 1.164*(y-16.0)+2.115*(cb-128.0)],
    BLI_YCC_JFIF_0_255 => [y+1.402*cr-179.456,
      y-0.34414*cb-0.71414*cr+135.45984, y+1.772*cb-226.816],
    _ => unreachable!("invalid colorspace") };
  [rgb[0]/255.0, rgb[1]/255.0, rgb[2]/255.0] }
pub fn hex_to_rgba(hexcol: &str) -> Option<([f32; 3], Option<f32>)> {
  let s = hexcol.strip_prefix('#').unwrap_or(hexcol);
  let digit = |c: u8| (c as char).to_digit(16);
  let bytes = s.as_bytes();
  let take = |start: usize, len: usize| -> Option<u32> {
    let mut v = 0u32; for i in 0..len { v = v * 16 + digit(*bytes.get(start+i)?)?; } Some(v) };
  let dup = |v: u32| (v << 4) | v;
  let (r, g, b, a) = match s.len() {
    8 => (take(0,2)?, take(2,2)?, take(4,2)?, Some(take(6,2)?)),
    7 => (take(0,2)?, take(2,2)?, take(4,2)?, Some(take(6,1)? << 4)),
    6 => (take(0,2)?, take(2,2)?, take(4,2)?, None),
    5 => (dup(take(0,1)?), dup(take(1,1)?), dup(take(2,1)?), Some(take(3,2)?)),
    4 => (dup(take(0,1)?), dup(take(1,1)?), dup(take(2,1)?), Some(dup(take(3,1)?))),
    3 => (dup(take(0,1)?), dup(take(1,1)?), dup(take(2,1)?), None),
    2 => { let r = take(0,2)?; (r, r, r, None) }
    1 => { let r = dup(take(0,1)?); (r, r, r, None) }
    _ => return None };
  let sc = 1.0 / 255.0;
  Some(([clamp01(r as f32*sc), clamp01(g as f32*sc), clamp01(b as f32*sc)],
        a.map(|a| clamp01(a as f32*sc)))) }
pub fn hex_to_rgb(hexcol: &str) -> Option<[f32; 3]> { hex_to_rgba(hexcol).map(|(rgb, _)| rgb) }
pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> [f32; 3] {
  let (mut r, mut g, mut b) = (r, g, b); let mut k = 0.0f32;
  if g < b { std::mem::swap(&mut g, &mut b); k = -1.0; }
  let mut min_gb = b;
  if r < g { std::mem::swap(&mut r, &mut g); k = -2.0/6.0 - k; min_gb = g.min(b); }
  let chroma = r - min_gb;
  [(k + (g - b) / (6.0 * chroma + 1e-20)).abs(), chroma / (r + 1e-20), r] }
pub fn rgb_to_hsv_v(rgb: [f32; 3]) -> [f32; 3] { rgb_to_hsv(rgb[0], rgb[1], rgb[2]) }
pub fn rgb_to_hsl(r: f32, g: f32, b: f32) -> [f32; 3] {
  let cmax = r.max(g).max(b); let cmin = r.min(g).min(b);
  let l = ((cmax + cmin) / 2.0).min(1.0);
  if cmax == cmin { return [0.0, 0.0, l]; }
  let d = cmax - cmin;
  let s = if l > 0.5 { d / (2.0 - cmax - cmin) } else { d / (cmax + cmin) };
  let h = if cmax == r { (g - b) / d + if g < b { 6.0 } else { 0.0 } }
    else if cmax == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
  [h / 6.0, s, l] }
pub fn rgb_to_hsl_v(rgb: [f32; 3]) -> [f32; 3] { rgb_to_hsl(rgb[0], rgb[1], rgb[2]) }
fn compat_hue(h: f32, orig_h: f32) -> f32 { let t = 1e-5f32;
  if h.abs() <= t && (orig_h - 1.0).abs() <= t { 1.0 }
  else if (h - 1.0).abs() <= t && orig_h.abs() <= t { 0.0 } else { h } }
pub fn rgb_to_hsl_compat(rgb: [f32; 3], orig: [f32; 3]) -> [f32; 3] {
  let mut out = rgb_to_hsl_v(rgb); let t = 1e-5f32;
  if out[2] <= t || out[1] <= t { out[0] = orig[0]; out[1] = orig[1]; }
  out[0] = compat_hue(out[0], orig[0]); out }
pub fn rgb_to_hsv_compat(rgb: [f32; 3], orig: [f32; 3]) -> [f32; 3] {
  let mut out = rgb_to_hsv_v(rgb); let t = 1e-5f32;
  if out[2] <= t { out[0] = orig[0]; out[1] = orig[1]; }
  else if out[1] <= t { out[0] = orig[0]; }
  out[0] = compat_hue(out[0], orig[0]); out }
pub fn hsv_clamp_v(hsv: &mut [f32; 3], v_max: f32) {
  if hsv[0] < 0.0 || hsv[0] > 1.0 { hsv[0] -= hsv[0].floor(); }
  hsv[1] = clamp01(hsv[1]); hsv[2] = hsv[2].clamp(0.0, v_max); }
pub fn rgb_to_cpack(r: f32, g: f32, b: f32) -> u32 {
  let f = |v: f32| ((255.0 * v.max(0.0)).floor() as u32).min(255);
  f(r) + f(g) * 256 + f(b) * 65536 }
pub fn hsv_to_cpack(h: f32, s: f32, v: f32) -> u32 { let rgb = hsv_to_rgb(h, s, v);
  (rgb[0]*255.0) as u32 + (rgb[1]*255.0) as u32 * 256 + (rgb[2]*255.0) as u32 * 65536 }
pub fn cpack_to_rgb(col: u32) -> [f32; 3] { let sc = 1.0/255.0;
  [(col & 0xff) as f32*sc, ((col>>8)&0xff) as f32*sc, ((col>>16)&0xff) as f32*sc] }
pub fn srgb_to_linearrgb(c: f32) -> f32 {
  if c < 0.04045 { if c < 0.0 { 0.0 } else { c / 12.92 } }
  else { ((c + 0.055) / 1.055).powf(2.4) } }
pub fn linearrgb_to_srgb(c: f32) -> f32 {
  if c < 0.0031308 { if c < 0.0 { 0.0 } else { c * 12.92 } }
  else { 1.055 * c.powf(1.0/2.4) - 0.055 } }
pub fn srgb_to_linearrgb_v3_v3(srgb: [f32;3]) -> [f32;3] {
  [srgb_to_linearrgb(srgb[0]), srgb_to_linearrgb(srgb[1]), srgb_to_linearrgb(srgb[2])] }
pub fn linearrgb_to_srgb_v3_v3(linear: [f32;3]) -> [f32;3] {
  [linearrgb_to_srgb(linear[0]), linearrgb_to_srgb(linear[1]), linearrgb_to_srgb(linear[2])] }
pub fn srgb_to_linearrgb_v4(srgb: [f32;4]) -> [f32;4] {
  let v = srgb_to_linearrgb_v3_v3([srgb[0],srgb[1],srgb[2]]); [v[0],v[1],v[2],srgb[3]] }
pub fn linearrgb_to_srgb_v4(linear: [f32;4]) -> [f32;4] {
  let v = linearrgb_to_srgb_v3_v3([linear[0],linear[1],linear[2]]); [v[0],v[1],v[2],linear[3]] }
fn predivide(c: [f32;4], f: fn([f32;3])->[f32;3]) -> [f32;4] {
  let (alpha, inv) = if c[3] == 1.0 || c[3] == 0.0 { (1.0, 1.0) } else { (c[3], 1.0/c[3]) };
  let v = f([c[0]*inv, c[1]*inv, c[2]*inv]);
  [v[0]*alpha, v[1]*alpha, v[2]*alpha, c[3]] }
pub fn srgb_to_linearrgb_predivide_v4(srgb: [f32;4]) -> [f32;4] { predivide(srgb, srgb_to_linearrgb_v3_v3) }
pub fn linearrgb_to_srgb_predivide_v4(linear: [f32;4]) -> [f32;4] { predivide(linear, linearrgb_to_srgb_v3_v3) }
pub fn bli_color_from_srgb_table() -> [f32; 256] {
  let mut t = [0.0f32; 256];
  for (b, v) in t.iter_mut().enumerate() { *v = srgb_to_linearrgb(b as f32 / 255.0); } t }
pub fn bli_init_srgb_conversion() -> [f32; 256] { bli_color_from_srgb_table() }
pub fn srgb_to_linearrgb_uchar4(srgb: [u8;4]) -> [f32;4] {
  [srgb_to_linearrgb(srgb[0] as f32/255.0), srgb_to_linearrgb(srgb[1] as f32/255.0),
   srgb_to_linearrgb(srgb[2] as f32/255.0), srgb[3] as f32/255.0] }
pub fn srgb_to_linearrgb_uchar4_predivide(srgb: [u8;4]) -> [f32;4] {
  if srgb[3] == 255 || srgb[3] == 0 { return srgb_to_linearrgb_uchar4(srgb); }
  srgb_to_linearrgb_predivide_v4([srgb[0] as f32/255.0, srgb[1] as f32/255.0,
    srgb[2] as f32/255.0, srgb[3] as f32/255.0]) }
pub fn unit_float_to_uchar_clamp(val: f32) -> u8 {
  if val <= 0.0 { 0 } else if val > 1.0 - 0.5/255.0 { 255 } else { (255.0*val + 0.5) as u8 } }
pub fn linearrgb_to_srgb_uchar3(linear: [f32;3]) -> [u8;3] {
  let v = linearrgb_to_srgb_v3_v3(linear);
  [unit_float_to_uchar_clamp(v[0]), unit_float_to_uchar_clamp(v[1]), unit_float_to_uchar_clamp(v[2])] }
pub fn linearrgb_to_srgb_uchar4(linear: [f32;4]) -> [u8;4] {
  let v = linearrgb_to_srgb_v4(linear);
  [unit_float_to_uchar_clamp(v[0]), unit_float_to_uchar_clamp(v[1]),
   unit_float_to_uchar_clamp(v[2]), unit_float_to_uchar_clamp(v[3])] }
pub fn linearrgb_to_srgb_uchar4_n(linear: &[[f32;4]], matrix: Option<[[f32;3];3]>) -> Vec<[u8;4]> {
  linear.iter().map(|c| { let mut rgb = [c[0], c[1], c[2]];
    if let Some(m) = matrix { rgb = [0,1,2].map(|row| m[0][row]*c[0] + m[1][row]*c[1] + m[2][row]*c[2]); }
    linearrgb_to_srgb_uchar4([rgb[0], rgb[1], rgb[2], c[3]]) }).collect() }
pub fn premul_to_straight_v4_v4(premul: [f32;4]) -> [f32;4] {
  if premul[3] == 0.0 || premul[3] == 1.0 { premul }
  else { let inv = 1.0/premul[3]; [premul[0]*inv, premul[1]*inv, premul[2]*inv, premul[3]] } }
pub fn premul_to_straight_v4(color: &mut [f32;4]) { *color = premul_to_straight_v4_v4(*color); }
pub fn straight_to_premul_v4_v4(straight: [f32;4]) -> [f32;4] {
  [straight[0]*straight[3], straight[1]*straight[3], straight[2]*straight[3], straight[3]] }
pub fn straight_to_premul_v4(color: &mut [f32;4]) { *color = straight_to_premul_v4_v4(*color); }
pub fn straight_uchar_to_premul_float(color: [u8;4]) -> [f32;4] {
  let alpha = color[3] as f32/255.0; let fac = alpha/255.0;
  [color[0] as f32*fac, color[1] as f32*fac, color[2] as f32*fac, alpha] }
pub fn premul_float_to_straight_uchar(color: [f32;4]) -> [u8;4] {
  let v = premul_to_straight_v4_v4(color);
  [unit_float_to_uchar_clamp(v[0]), unit_float_to_uchar_clamp(v[1]),
   unit_float_to_uchar_clamp(v[2]), unit_float_to_uchar_clamp(v[3])] }
pub fn rgb_float_set_hue_float_offset(rgb: &mut [f32;3], hue_offset: f32) {
  let mut hsv = rgb_to_hsv_v(*rgb); hsv[0] += hue_offset; hsv_clamp_v(&mut hsv, 1.0);
  *rgb = hsv_to_rgb_v(hsv); }
pub fn rgb_byte_set_hue_float_offset(rgb: &mut [u8;3], hue_offset: f32) {
  let mut f = [rgb[0] as f32/255.0, rgb[1] as f32/255.0, rgb[2] as f32/255.0];
  rgb_float_set_hue_float_offset(&mut f, hue_offset);
  *rgb = [unit_float_to_uchar_clamp(f[0]), unit_float_to_uchar_clamp(f[1]), unit_float_to_uchar_clamp(f[2])]; }
pub fn rgb_uchar_to_float(col: [u8;3]) -> [f32;3] {
  [col[0] as f32/255.0, col[1] as f32/255.0, col[2] as f32/255.0] }
pub fn rgba_uchar_to_float(col: [u8;4]) -> [f32;4] {
  [col[0] as f32/255.0, col[1] as f32/255.0, col[2] as f32/255.0, col[3] as f32/255.0] }
pub fn rgb_float_to_uchar(col: [f32;3]) -> [u8;3] {
  [unit_float_to_uchar_clamp(col[0]), unit_float_to_uchar_clamp(col[1]), unit_float_to_uchar_clamp(col[2])] }
pub fn rgba_float_to_uchar(col: [f32;4]) -> [u8;4] {
  [unit_float_to_uchar_clamp(col[0]), unit_float_to_uchar_clamp(col[1]),
   unit_float_to_uchar_clamp(col[2]), unit_float_to_uchar_clamp(col[3])] }
pub fn srgb_to_grayscale(rgb: [f32;3]) -> f32 { 0.2126*rgb[0] + 0.7152*rgb[1] + 0.0722*rgb[2] }
pub fn srgb_to_grayscale_byte(rgb: [u8;3]) -> u8 {
  ((54*rgb[0] as u32 + 182*rgb[1] as u32 + 19*rgb[2] as u32) / 255) as u8 }
pub fn compare_rgb_uchar(a: [u8;3], b: [u8;3], limit: i32) -> bool {
  (0..3).all(|i| (a[i] as i32 - b[i] as i32).abs() < limit) }
fn hash_iqint3_f(x: u32, y: u32) -> f32 {
  let qx = 1103515245u32.wrapping_mul((x >> 1) ^ y);
  let qy = 1103515245u32.wrapping_mul((y >> 1) ^ x);
  let n = 1103515245u32.wrapping_mul(qx ^ (qy >> 3));
  n as f32 / u32::MAX as f32 }
pub fn dither_random_value(x: i32, y: i32) -> f32 {
  let v = hash_iqint3_f(x as u32, y as u32) * 2.0 - 1.0;
  let sign = if v < 0.0 { -1.0 } else { 1.0 };
  sign * (1.0 - (1.0 - v.abs()).sqrt()) }
pub fn float_to_byte_dither_v3(f: [f32;3], dither: f32, x: i32, y: i32) -> [u8;3] {
  let d = dither_random_value(x, y) * 0.0033 * dither;
  [unit_float_to_uchar_clamp(d+f[0]), unit_float_to_uchar_clamp(d+f[1]), unit_float_to_uchar_clamp(d+f[2])] }
pub fn rgba_uchar_args_set(r: u8, g: u8, b: u8, a: u8) -> [u8;4] { [r, g, b, a] }
pub fn rgba_float_args_set(r: f32, g: f32, b: f32, a: f32) -> [f32;4] { [r, g, b, a] }
pub fn rgba_uchar_args_test_set(col: &mut [u8;4], r: u8, g: u8, b: u8, a: u8) {
  if col[3] == 0 { *col = [r, g, b, a]; } }
pub fn cpack_cpy_3ub(pack: u32) -> [u8;3] {
  [(pack & 0xff) as u8, ((pack>>8)&0xff) as u8, ((pack>>16)&0xff) as u8] }
#[cfg(test)] mod tests { use super::*;
 #[test] fn color() { assert_eq!(hsv_to_rgb(0.0,1.0,1.0),[1.0,0.0,0.0]);
   assert_eq!(rgb_to_hsv(1.0,0.0,0.0),[0.0,1.0,1.0]);
   assert_eq!(hex_to_rgb("#f00"),Some([1.0,0.0,0.0]));
   assert!((srgb_to_linearrgb(1.0)-1.0).abs()<1e-6);
   assert_eq!(cpack_cpy_3ub(rgb_to_cpack(1.0,0.0,0.0)),[255,0,0]); } }
