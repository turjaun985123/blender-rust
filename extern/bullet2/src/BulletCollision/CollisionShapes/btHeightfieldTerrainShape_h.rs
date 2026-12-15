//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btHeightfieldTerrainShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btHeightfieldTerrainShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 229;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btHeightfieldTerrainShape declaration incl. data-type and subdivision flags.

pub type Vec3=[f32;3];
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalized(a:Vec3)->Vec3{let l=length(a);if l>1e-12{scale(a,1.0/l)}else{[0.0;3]}}
pub fn mul_comp(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn aabb_of(points:&[Vec3])->(Vec3,Vec3){let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];for p in points{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}if points.is_empty(){([0.0;3],[0.0;3])}else{(lo,hi)}}
pub fn support_of(points:&[Vec3],dir:Vec3)->Vec3{let mut best=[0.0;3];let mut bd=f32::NEG_INFINITY;for p in points{let d=dot(*p,dir);if d>bd{bd=d;best=*p;}}best}

#[derive(Clone,Copy,Debug,PartialEq)] pub enum PhyScalarType{Float,Double,Integer,Short,UChar}
#[derive(Clone,Debug)] pub struct Range{pub min:f32,pub max:f32}
#[derive(Clone,Debug)] pub struct BtHeightfieldTerrainShape{
 pub height_stick_width:usize,pub height_stick_length:usize,pub heights:Vec<f32>,
 pub min_height:f32,pub max_height:f32,pub width:f32,pub length:f32,pub height_scale:f32,
 pub height_data_type:PhyScalarType,pub flip_quad_edges:bool,pub use_diamond_subdivision:bool,
 pub use_zigzag_subdivision:bool,pub flip_triangle_winding:bool,pub up_axis:usize,
 pub local_scaling:Vec3,pub vbounds_grid:Vec<Range>,pub vbounds_chunk_size:usize}
impl BtHeightfieldTerrainShape{
 pub fn new(w:usize,l:usize,heights:Vec<f32>,height_scale:f32,min_h:f32,max_h:f32,up_axis:usize,flip:bool)->Self{
  Self{height_stick_width:w,height_stick_length:l,heights,min_height:min_h,max_height:max_h,
   width:(w.saturating_sub(1)) as f32,length:(l.saturating_sub(1)) as f32,height_scale,
   height_data_type:PhyScalarType::Float,flip_quad_edges:flip,use_diamond_subdivision:false,
   use_zigzag_subdivision:false,flip_triangle_winding:false,up_axis:up_axis.min(2),
   local_scaling:[1.0;3],vbounds_grid:Vec::new(),vbounds_chunk_size:16}}
 pub fn build_vbounds(&mut self){
  self.vbounds_grid.clear();
  let chunk=self.vbounds_chunk_size.max(1);
  let mut z=0;while z<self.height_stick_length{let mut x=0;while x<self.height_stick_width{
   let mut r=Range{min:f32::INFINITY,max:f32::NEG_INFINITY};
   for zz in z..(z+chunk).min(self.height_stick_length){for xx in x..(x+chunk).min(self.height_stick_width){
    let h=self.heights[zz*self.height_stick_width+xx]*self.height_scale;r.min=r.min.min(h);r.max=r.max.max(h);}}
   self.vbounds_grid.push(r);x+=chunk;}z+=chunk;}}
 pub fn height(&self,x:usize,z:usize)->f32{self.heights.get(z*self.height_stick_width+x).copied().unwrap_or(0.0)*self.height_scale}
 pub fn local_aabb(&self)->(Vec3,Vec3){
  let hx=self.width*0.5*self.local_scaling[0];let hz=self.length*0.5*self.local_scaling[2];
  let lo_h=self.min_height*self.height_scale;let hi_h=self.max_height*self.height_scale;
  match self.up_axis{0=>([lo_h,-hx,-hz],[hi_h,hx,hz]),2=>([-hx,-hz,lo_h],[hx,hz,hi_h]),_=>([-hx,lo_h,-hz],[hx,hi_h,hz])}}
 pub fn set_use_diamond_subdivision(&mut self,v:bool){self.use_diamond_subdivision=v;}
 pub fn set_use_zigzag_subdivision(&mut self,v:bool){self.use_zigzag_subdivision=v;}
 pub fn set_flip_triangle_winding(&mut self,v:bool){self.flip_triangle_winding=v;}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn name(&self)->&'static str{"HEIGHTFIELD"}
 pub fn calculate_local_inertia(&self,_m:f32)->Vec3{[0.0;3]}
}
#[cfg(test)] mod tests{use super::*;#[test] fn vbounds(){let mut s=BtHeightfieldTerrainShape::new(2,2,vec![0.0,1.0,2.0,3.0],1.0,0.0,3.0,1,false);s.build_vbounds();assert_eq!(s.vbounds_grid[0].max,3.0);}}
