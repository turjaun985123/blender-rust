//! Rust port of upstream Blender file `source/blender/blenlib/BLI_color_types.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_color_types.hh";
pub const ORIGINAL_LINES: u32 = 235;
pub const STATUS: &str = "written";

use std::fmt;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EAlpha { Straight, Premultiplied }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ESpace { Theme, SceneLinear, SceneLinearByteEncoded }
impl fmt::Display for EAlpha { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
  f.write_str(match self { EAlpha::Straight => "Straight", EAlpha::Premultiplied => "Premultiplied" }) } }
impl fmt::Display for ESpace { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
  f.write_str(match self { ESpace::Theme => "Theme", ESpace::SceneLinear => "SceneLinear",
    ESpace::SceneLinearByteEncoded => "SceneLinearByteEncoded" }) } }
/// Phantom-typed RGBA color; `Space`/`Alpha` are marker types below.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorRgba<T, Space, Alpha> { pub r: T, pub g: T, pub b: T, pub a: T,
  pub _space: std::marker::PhantomData<Space>, pub _alpha: std::marker::PhantomData<Alpha> }
pub struct ThemeSpace; pub struct SceneLinearSpace; pub struct SceneLinearByteEncodedSpace;
pub struct StraightAlpha; pub struct PremultipliedAlpha;
impl<T: Copy, S, A> ColorRgba<T, S, A> {
  pub const fn new(r: T, g: T, b: T, a: T) -> Self {
    Self { r, g, b, a, _space: std::marker::PhantomData, _alpha: std::marker::PhantomData } }
  pub const fn from_array(rgba: [T; 4]) -> Self { Self::new(rgba[0], rgba[1], rgba[2], rgba[3]) }
  pub fn to_array(self) -> [T; 4] { [self.r, self.g, self.b, self.a] }
  pub fn component(&self, i: usize) -> &T {
    match i { 0 => &self.r, 1 => &self.g, 2 => &self.b, _ => &self.a } }
}
impl<T: Copy + std::hash::Hash, S, A> ColorRgba<T, S, A> {
  pub fn hash(&self) -> u64 { use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    self.r.hash(&mut h); self.g.hash(&mut h); self.b.hash(&mut h); self.a.hash(&mut h); h.finish() }
}
impl<T: fmt::Display, S, A> fmt::Display for ColorRgba<T, S, A> {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write!(f, "({}, {}, {}, {})", self.r, self.g, self.b, self.a) } }
pub type ColorSceneLinear4f<A> = ColorRgba<f32, SceneLinearSpace, A>;
pub type ColorSceneLinearByteEncoded4b<A> = ColorRgba<u8, SceneLinearByteEncodedSpace, A>;
pub type ColorTheme4<T> = ColorRgba<T, ThemeSpace, StraightAlpha>;
pub type ColorTheme4b = ColorTheme4<u8>;
pub type ColorTheme4f = ColorTheme4<f32>;
pub type ColorGeometry4f = ColorSceneLinear4f<PremultipliedAlpha>;
pub type ColorGeometry4b = ColorSceneLinearByteEncoded4b<PremultipliedAlpha>;
pub type ColorPaint4f = ColorSceneLinear4f<StraightAlpha>;
pub type ColorPaint4b = ColorSceneLinearByteEncoded4b<StraightAlpha>;
pub const SOA_COMPONENT_NUM: usize = 4;
pub fn fetch_soa_component<T: Copy, S, A, const I: usize>(c: &ColorRgba<T, S, A>) -> T {
  *c.component(I) }
#[cfg(test)] mod tests { use super::*;
 #[test] fn types() { let c = ColorTheme4f::new(1.0, 0.5, 0.0, 1.0);
   assert_eq!(c.to_array(), [1.0,0.5,0.0,1.0]); assert_eq!(EAlpha::Straight.to_string(), "Straight"); } }
