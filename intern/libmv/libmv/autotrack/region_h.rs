//! Region bounding box with offset and ceil-rounded form.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/autotrack/region.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/autotrack/region.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 67;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq)] pub struct Region{pub min:[f32;2],pub max:[f32;2]}
impl Region{
 pub fn new(min:[f32;2],max:[f32;2])->Self{Self{min,max}}
 pub fn offset(&mut self,d:[f32;2]){self.min=[self.min[0]+d[0],self.min[1]+d[1]];
  self.max=[self.max[0]+d[0],self.max[1]+d[1]];}
 pub fn rounded(&self)->Self{Self{min:[self.min[0].ceil(),self.min[1].ceil()],
  max:[self.max[0].ceil(),self.max[1].ceil()]}}
 pub fn width(&self)->f32{self.max[0]-self.min[0]}
 pub fn height(&self)->f32{self.max[1]-self.min[1]}
 pub fn area(&self)->f32{self.width().max(0.0)*self.height().max(0.0)}
 pub fn center(&self)->[f32;2]{[(self.min[0]+self.max[0])*0.5,(self.min[1]+self.max[1])*0.5]}
 pub fn contains(&self,p:[f32;2])->bool{p[0]>=self.min[0]&&p[0]<=self.max[0]&&p[1]>=self.min[1]&&p[1]<=self.max[1]}
 pub fn intersect(&self,o:&Self)->Option<Self>{let r=Self{
   min:[self.min[0].max(o.min[0]),self.min[1].max(o.min[1])],
   max:[self.max[0].min(o.max[0]),self.max[1].min(o.max[1])]};
  if r.width()>=0.0&&r.height()>=0.0{Some(r)}else{None}}
 pub fn expand(&self,m:f32)->Self{Self{min:[self.min[0]-m,self.min[1]-m],max:[self.max[0]+m,self.max[1]+m]}}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ops(){let r=Region::new([0.2,1.7],[10.1,20.9]);assert_eq!(r.rounded().min,[1.0,2.0]);
  assert!(r.contains([5.0,5.0]));assert!(!r.contains([50.0,5.0]));
  assert_eq!(r.intersect(&Region::new([5.0,5.0],[6.0,6.0])).unwrap().area(),1.0);}}
