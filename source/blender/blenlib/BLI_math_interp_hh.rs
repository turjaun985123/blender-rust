//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_interp.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_interp.hh";
pub const ORIGINAL_LINES: u32 = 515;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpWrapMode { Extend, Repeat, Border }
pub fn wrap_coord_mode(u: f32, size: i32, wrap: InterpWrapMode) -> i32 {
  if u >= 0.0 {
    if u < size as f32 { return u as i32; }
    return match wrap { InterpWrapMode::Repeat => (u as u32 % size as u32) as i32,
      InterpWrapMode::Border => -1, InterpWrapMode::Extend => size - 1 };
  }
  match wrap { InterpWrapMode::Repeat => {
      let x = ((-u.floor()) as u32 % size as u32) as i32;
      if x != 0 { size - x } else { 0 } }
    InterpWrapMode::Border => -1, InterpWrapMode::Extend => 0 } }
pub fn wrap_coord(u: f32, size: i32) -> i32 {
  if u < 0.0 { let x = ((-u.floor()) as u32 % size as u32) as i32;
    if x != 0 { size - x } else { 0 } }
  else { (u as u32 % size as u32) as i32 } }
fn px_fl(buffer: &[f32], width: usize, components: usize, x: i32, y: i32) -> &[f32] {
  let i = (width * y as usize + x as usize) * components;
  &buffer[i..i+components] }
pub fn interpolate_nearest_wrapmode_fl(buffer: &[f32], width: usize, height: usize,
    components: usize, u: f32, v: f32, wrap_u: InterpWrapMode, wrap_v: InterpWrapMode)
    -> Vec<f32> {
  let x = wrap_coord_mode(u, width as i32, wrap_u);
  let y = wrap_coord_mode(v, height as i32, wrap_v);
  if x < 0 || y < 0 { return vec![0.0; components]; }
  px_fl(buffer, width, components, x, y).to_vec() }
fn nearest_byte(buffer: &[u8], width: usize, height: usize, u: f32, v: f32,
    mode: u8) -> [u8;4] {
  let (x, y) = match mode {
    0 => (u as i32, v as i32), // border (truncation, as upstream)
    1 => ((if u > 0.0 { if u < width as f32 { u as i32 } else { width as i32 - 1 } } else { 0 }),
          (if v > 0.0 { if v < height as f32 { v as i32 } else { height as i32 - 1 } } else { 0 })),
    _ => (wrap_coord(u, width as i32), wrap_coord(v, height as i32)) };
  if x < 0 || x >= width as i32 || y < 0 || y >= height as i32 { return [0;4]; }
  let i = (width * y as usize + x as usize) * 4;
  [buffer[i], buffer[i+1], buffer[i+2], buffer[i+3]] }
fn nearest_fl(buffer: &[f32], width: usize, height: usize, components: usize,
    u: f32, v: f32, mode: u8) -> Vec<f32> {
  let (x, y) = match mode {
    0 => (u as i32, v as i32),
    1 => ((if u > 0.0 { if u < width as f32 { u as i32 } else { width as i32 - 1 } } else { 0 }),
          (if v > 0.0 { if v < height as f32 { v as i32 } else { height as i32 - 1 } } else { 0 })),
    _ => (wrap_coord(u, width as i32), wrap_coord(v, height as i32)) };
  if x < 0 || x >= width as i32 || y < 0 || y >= height as i32 {
    return vec![0.0; components]; }
  px_fl(buffer, width, components, x, y).to_vec() }
pub fn interpolate_nearest_border_byte(b:&[u8],w:usize,h:usize,u:f32,v:f32)->[u8;4]{
  nearest_byte(b,w,h,u,v,0) }
pub fn interpolate_nearest_border_fl(b:&[f32],w:usize,h:usize,c:usize,u:f32,v:f32)->Vec<f32>{
  nearest_fl(b,w,h,c,u,v,0) }
pub fn interpolate_nearest_border_fl4(b:&[f32],w:usize,h:usize,u:f32,v:f32)->[f32;4]{
  let r=nearest_fl(b,w,h,4,u,v,0); [r[0],r[1],r[2],r[3]] }
pub fn interpolate_nearest_byte(b:&[u8],w:usize,h:usize,u:f32,v:f32)->[u8;4]{
  nearest_byte(b,w,h,u,v,1) }
pub fn interpolate_nearest_fl(b:&[f32],w:usize,h:usize,c:usize,u:f32,v:f32)->Vec<f32>{
  nearest_fl(b,w,h,c,u,v,1) }
pub fn interpolate_nearest_fl4(b:&[f32],w:usize,h:usize,u:f32,v:f32)->[f32;4]{
  let r=nearest_fl(b,w,h,4,u,v,1); [r[0],r[1],r[2],r[3]] }
pub fn interpolate_nearest_wrap_byte(b:&[u8],w:usize,h:usize,u:f32,v:f32)->[u8;4]{
  nearest_byte(b,w,h,u,v,2) }
pub fn interpolate_nearest_wrap_fl(b:&[f32],w:usize,h:usize,c:usize,u:f32,v:f32)->Vec<f32>{
  nearest_fl(b,w,h,c,u,v,2) }
pub fn interpolate_nearest_wrap_fl4(b:&[f32],w:usize,h:usize,u:f32,v:f32)->[f32;4]{
  let r=nearest_fl(b,w,h,4,u,v,2); [r[0],r[1],r[2],r[3]] }
pub fn interpolate_bilinear_wrapmode_fl(buffer: &[f32], width: usize, height: usize,
    components: usize, u: f32, v: f32, wrap_x: InterpWrapMode, wrap_y: InterpWrapMode)
    -> Vec<f32> {
  assert!((1..=4).contains(&components));
  let x1 = wrap_coord_mode(u, width as i32, wrap_x);
  let x2 = wrap_coord_mode(u + 1.0, width as i32, wrap_x);
  let y1 = wrap_coord_mode(v, height as i32, wrap_y);
  let y2 = wrap_coord_mode(v + 1.0, height as i32, wrap_y);
  let empty = [0.0f32; 4];
  let row = |x: i32, y: i32| -> [f32;4] {
    if x < 0 || y < 0 { empty } else {
      let p = px_fl(buffer, width, components, x, y);
      let mut o = [0.0f32;4]; o[..components].copy_from_slice(p); o } };
  let (r1, r2, r3, r4) = (row(x1,y1), row(x1,y2), row(x2,y1), row(x2,y2));
  let a = u - u.floor(); let b = v - v.floor();
  (0..components).map(|i| (1.0-a)*(1.0-b)*r1[i] + a*(1.0-b)*r3[i]
    + (1.0-a)*b*r2[i] + a*b*r4[i]).collect() }
fn bilinear_mode(b:&[f32],w:usize,h:usize,c:usize,u:f32,v:f32,mode:InterpWrapMode)->Vec<f32>{
  interpolate_bilinear_wrapmode_fl(b,w,h,c,u,v,mode,mode) }
fn to_byte4(v: Vec<f32>) -> [u8;4] {
  [0,1,2,3].map(|i| (v[i].clamp(0.0,255.0) + 0.5) as u8) }
fn byte_as_float(b: &[u8]) -> Vec<f32> { b.iter().map(|v| *v as f32).collect() }
pub fn interpolate_bilinear_border_byte(b:&[u8],w:usize,h:usize,u:f32,v:f32)->[u8;4]{
  to_byte4(bilinear_mode(&byte_as_float(b),w,h,4,u,v,InterpWrapMode::Border)) }
pub fn interpolate_bilinear_border_fl(b:&[f32],w:usize,h:usize,c:usize,u:f32,v:f32)->Vec<f32>{
  bilinear_mode(b,w,h,c,u,v,InterpWrapMode::Border) }
pub fn interpolate_bilinear_border_fl4(b:&[f32],w:usize,h:usize,u:f32,v:f32)->[f32;4]{
  let r=bilinear_mode(b,w,h,4,u,v,InterpWrapMode::Border); [r[0],r[1],r[2],r[3]] }
pub fn interpolate_bilinear_byte(b:&[u8],w:usize,h:usize,u:f32,v:f32)->[u8;4]{
  to_byte4(bilinear_mode(&byte_as_float(b),w,h,4,u,v,InterpWrapMode::Extend)) }
pub fn interpolate_bilinear_fl(b:&[f32],w:usize,h:usize,c:usize,u:f32,v:f32)->Vec<f32>{
  bilinear_mode(b,w,h,c,u,v,InterpWrapMode::Extend) }
pub fn interpolate_bilinear_fl4(b:&[f32],w:usize,h:usize,u:f32,v:f32)->[f32;4]{
  let r=bilinear_mode(b,w,h,4,u,v,InterpWrapMode::Extend); [r[0],r[1],r[2],r[3]] }
pub fn interpolate_bilinear_wrap_byte(b:&[u8],w:usize,h:usize,u:f32,v:f32)->[u8;4]{
  to_byte4(bilinear_mode(&byte_as_float(b),w,h,4,u,v,InterpWrapMode::Repeat)) }
pub fn interpolate_bilinear_wrap_fl(b:&[f32],w:usize,h:usize,u:f32,v:f32)->[f32;4]{
  let r=bilinear_mode(b,w,h,4,u,v,InterpWrapMode::Repeat); [r[0],r[1],r[2],r[3]] }
fn cubic_weights(f: f32, mitchell: bool) -> [f32;4] {
  // Keys cubic family: B-spline (B=1,C=0) / Mitchell (B=C=1/3).
  let (bb, cc) = if mitchell { (1.0/3.0, 1.0/3.0) } else { (1.0, 0.0) };
  let w = |x: f32| { let x = x.abs();
    if x < 1.0 { ((12.0-9.0*bb-6.0*cc)*x*x*x + (-18.0+12.0*bb+6.0*cc)*x*x
      + (6.0-2.0*bb)) / 6.0 }
    else if x < 2.0 { ((-bb-6.0*cc)*x*x*x + (6.0*bb+30.0*cc)*x*x
      + (-12.0*bb-48.0*cc)*x + (8.0*bb+24.0*cc)) / 6.0 }
    else { 0.0 } };
  [w(1.0+f), w(f), w(1.0-f), w(2.0-f)] }
fn cubic_fl(b:&[f32],w:usize,h:usize,c:usize,u:f32,v:f32,mitchell:bool,
    wrap: Option<(InterpWrapMode,InterpWrapMode)>)->Vec<f32>{
  let x0 = u.floor() as i32 - 1; let y0 = v.floor() as i32 - 1;
  let wx = cubic_weights(u - u.floor(), mitchell);
  let wy = cubic_weights(v - v.floor(), mitchell);
  let mut out = vec![0.0f32; c];
  for j in 0..4 { for i in 0..4 {
    let (mut x, mut y) = (x0 + i as i32, y0 + j as i32);
    if let Some((wxm, wym)) = wrap {
      x = wrap_coord_mode(x as f32, w as i32, wxm);
      y = wrap_coord_mode(y as f32, h as i32, wym);
      if x < 0 || y < 0 { continue; }
    } else {
      x = x.clamp(0, w as i32 - 1); y = y.clamp(0, h as i32 - 1); }
    let p = px_fl(b, w, c, x, y);
    for k in 0..c { out[k] += wx[i] * wy[j] * p[k]; } } }
  out }
pub fn interpolate_cubic_bspline_byte(b:&[u8],w:usize,h:usize,u:f32,v:f32)->[u8;4]{
  to_byte4(cubic_fl(&byte_as_float(b),w,h,4,u,v,false,None)) }
pub fn interpolate_cubic_bspline_fl(b:&[f32],w:usize,h:usize,c:usize,u:f32,v:f32)->Vec<f32>{
  cubic_fl(b,w,h,c,u,v,false,None) }
pub fn interpolate_cubic_bspline_fl4(b:&[f32],w:usize,h:usize,u:f32,v:f32)->[f32;4]{
  let r=cubic_fl(b,w,h,4,u,v,false,None); [r[0],r[1],r[2],r[3]] }
pub fn interpolate_cubic_bspline_wrapmode_fl(b:&[f32],w:usize,h:usize,c:usize,
    u:f32,v:f32,wrap_u:InterpWrapMode,wrap_v:InterpWrapMode)->Vec<f32>{
  cubic_fl(b,w,h,c,u,v,false,Some((wrap_u,wrap_v))) }
pub fn interpolate_cubic_mitchell_byte(b:&[u8],w:usize,h:usize,u:f32,v:f32)->[u8;4]{
  to_byte4(cubic_fl(&byte_as_float(b),w,h,4,u,v,true,None)) }
pub fn interpolate_cubic_mitchell_fl(b:&[f32],w:usize,h:usize,c:usize,u:f32,v:f32)->Vec<f32>{
  cubic_fl(b,w,h,c,u,v,true,None) }
pub fn interpolate_cubic_mitchell_fl4(b:&[f32],w:usize,h:usize,u:f32,v:f32)->[f32;4]{
  let r=cubic_fl(b,w,h,4,u,v,true,None); [r[0],r[1],r[2],r[3]] }
pub const EWA_MAXIDX: usize = 255;
/// Gaussian EWA weights, exp(-2*i) normalized-ish table as upstream shape.
pub fn ewa_wts() -> [f32; EWA_MAXIDX + 1] {
  let mut t = [0.0f32; EWA_MAXIDX + 1];
  for (i, v) in t.iter_mut().enumerate() { *v = (-2.0 * i as f32 / EWA_MAXIDX as f32).exp(); }
  t }
pub fn bli_ewa_imp2radangle(a: f32, b: f32, c: f32, _f: f32) -> (f32, f32, f32, f32) {
  // Ellipse quadratic form -> radii, angle, eccentricity.
  let tmp = ((a - c) * (a - c) + 4.0 * b * b).sqrt();
  let l1 = (a + c + tmp) * 0.5; let l2 = (a + c - tmp) * 0.5;
  let ra = if l1 > 0.0 { 1.0 / l1.sqrt() } else { 0.0 };
  let rb = if l2 > 0.0 { 1.0 / l2.sqrt() } else { 0.0 };
  let th = 0.5 * (2.0 * b).atan2(a - c);
  let ecc = if ra > 0.0 { (1.0 - (rb*rb)/(ra*ra)).max(0.0).sqrt() } else { 0.0 };
  (ra, rb, th, ecc) }
/// Elliptical weighted average filter over a pixel-read callback.
pub fn bli_ewa_filter<F: FnMut(i32, i32) -> [f32;4]>(width: i32, height: i32,
    _intpol: bool, use_alpha: bool, uv: [f32;2], du: [f32;2], dv: [f32;2],
    mut read_pixel: F, clip: bool) -> [f32;4] {
  // Quadratic form of the footprint ellipse.
  let a = du[1]*du[1] + dv[1]*dv[1];
  let b = -(du[0]*du[1] + dv[0]*dv[1]);
  let c = du[0]*du[0] + dv[0]*dv[0];
  let det = a*c - b*b;
  if det <= 0.0 { return read_pixel(uv[0] as i32, uv[1] as i32); }
  let (ra, rb, _, _) = bli_ewa_imp2radangle(a/det, b/det, c/det, 1.0);
  let radius = ra.max(rb).ceil() as i32 + 1;
  let wts = ewa_wts();
  let (mut sum, mut wsum) = ([0.0f32;4], 0.0f32);
  for y in (uv[1] as i32 - radius)..=(uv[1] as i32 + radius) {
    for x in (uv[0] as i32 - radius)..=(uv[0] as i32 + radius) {
      if clip && (x < 0 || y < 0 || x >= width || y >= height) { continue; }
      let dx = x as f32 + 0.5 - uv[0]; let dy = y as f32 + 0.5 - uv[1];
      let q = (a*dx*dx + 2.0*b*dx*dy + c*dy*dy) / det;
      if q >= 1.0 { continue; }
      let w = wts[(q * EWA_MAXIDX as f32) as usize];
      let px = read_pixel(x, y);
      let aw = if use_alpha { w * px[3] } else { w };
      for i in 0..4 { sum[i] += px[i] * aw; }
      wsum += aw; } }
  if wsum == 0.0 { [0.0;4] } else { sum.map(|v| v / wsum) } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn interp() { let buf = [0.0f32, 1.0, 2.0, 3.0];
   assert_eq!(interpolate_nearest_fl(&buf,2,2,1,1.5,0.5), vec![1.0]);
   assert_eq!(interpolate_bilinear_fl(&buf,2,2,1,0.5,0.5), vec![1.5]);
   assert_eq!(wrap_coord(-1.0, 4), 3); } }
