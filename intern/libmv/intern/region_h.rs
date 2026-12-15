//! C-API region: float min/max pair.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/region.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/region.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 21;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct LibmvRegion{pub min:[f32;2],pub max:[f32;2]}
impl LibmvRegion{
 pub fn width(&self)->f32{self.max[0]-self.min[0]}
 pub fn height(&self)->f32{self.max[1]-self.min[1]}
 pub fn is_empty(&self)->bool{self.width()<=0.0||self.height()<=0.0}
 pub fn clamped_to(&self,w:f32,h:f32)->Self{Self{
  min:[self.min[0].clamp(0.0,w),self.min[1].clamp(0.0,h)],
  max:[self.max[0].clamp(0.0,w),self.max[1].clamp(0.0,h)]}}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn clamp(){let r=LibmvRegion{min:[-5.0,2.0],max:[200.0,50.0]}.clamped_to(100.0,40.0);
  assert_eq!(r.min,[0.0,2.0]);assert_eq!(r.max,[100.0,40.0]);assert!(!r.is_empty());}}
