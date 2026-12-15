//! Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_color.cc` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_color.cc";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written";

use std::fmt;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EAlpha { Straight, Premultiplied }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ESpace { Theme, SceneLinear, SceneLinearByteEncoded }
impl fmt::Display for EAlpha { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
  f.write_str(match self { EAlpha::Straight => "Straight", EAlpha::Premultiplied => "Premultiplied" }) } }
impl fmt::Display for ESpace { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
  f.write_str(match self { ESpace::Theme => "Theme", ESpace::SceneLinear => "SceneLinear",
    ESpace::SceneLinearByteEncoded => "SceneLinearByteEncoded" }) } }
/// `SpaceAlpha(r, g, b, a)` formatting, as upstream stream output.
pub fn format_color_rgba<T: fmt::Display>(space: ESpace, alpha: EAlpha, c: [T; 4]) -> String {
  format!("{}{}({}, {}, {}, {})", space, alpha, c[0], c[1], c[2], c[3]) }
#[cfg(test)] mod tests { use super::*;
 #[test] fn fmt_color() {
   assert_eq!(format_color_rgba(ESpace::Theme, EAlpha::Straight, [1.0,0.5,0.0,1.0]),
              "ThemeStraight(1, 0.5, 0, 1)"); } }
