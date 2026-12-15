//! Quad: four corners in D dimensions (2D float quad is the common case).
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/autotrack/quad.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/autotrack/quad.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 57;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq)] pub struct Quad<const D:usize>{pub coordinates:[[f32;D];4]}
pub type Quad2Df=Quad<2>;
impl<const D:usize> Quad<D>{
 pub fn center(&self)->[f32;D]{let mut c=[0.0f32;D];
  for p in &self.coordinates{for i in 0..D{c[i]+=p[i]*0.25;}}c}
 pub fn offset(&mut self,d:[f32;D]){for p in &mut self.coordinates{for i in 0..D{p[i]+=d[i];}}}
 pub fn scaled_about_center(&self,s:f32)->Self{let c=self.center();let mut out=*self;
  for p in &mut out.coordinates{for i in 0..D{p[i]=c[i]+(p[i]-c[i])*s;}}out}
}
impl Quad2Df{
 pub fn from_center_half_extents(c:[f32;2],h:[f32;2])->Self{Self{coordinates:[
  [c[0]-h[0],c[1]-h[1]],[c[0]+h[0],c[1]-h[1]],[c[0]+h[0],c[1]+h[1]],[c[0]-h[0],c[1]+h[1]]]}}
 pub fn area(&self)->f32{let p=&self.coordinates;let mut a=0.0;
  for i in 0..4{let j=(i+1)%4;a+=p[i][0]*p[j][1]-p[j][0]*p[i][1];}(a*0.5).abs()}
 pub fn edge_lengths(&self)->[f32;4]{let mut e=[0.0;4];
  for i in 0..4{let a=self.coordinates[i];let b=self.coordinates[(i+1)%4];
   e[i]=((b[0]-a[0]).powi(2)+(b[1]-a[1]).powi(2)).sqrt();}e}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn quad(){let q=Quad2Df::from_center_half_extents([10.0,10.0],[5.0,2.0]);
  assert_eq!(q.center(),[10.0,10.0]);assert!((q.area()-40.0).abs()<1e-5);
  assert_eq!(q.scaled_about_center(2.0).coordinates[2],[20.0,14.0]);}}
