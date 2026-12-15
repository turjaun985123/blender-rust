// Rust conversion of upstream Blender file `source/blender/geometry/intern/volume_grid_resample.cc` (write-only batch GEO1).
// Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/volume_grid_resample.cc";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written-partial: OpenVDB tree/pruneLevelSet internals replaced by sparse-grid stand-in";


use std::collections::HashMap;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}pub fn splat(v:f32)->Self{Self::new(v,v,v)}}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Mul<f32> for Vec3{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
pub type Int3=[i32;3];
/// Sparse voxel grid stand-in for an OpenVDB grid: active voxels plus background.
#[derive(Clone,Debug)]
pub struct SparseGrid<T:Clone>{pub transform_scale:f32,pub background:T,pub voxels:HashMap<Int3,T>}
impl<T:Clone> SparseGrid<T>{
 pub fn new(transform_scale:f32,background:T)->Self{Self{transform_scale,background,voxels:HashMap::new()}}
 pub fn get(&self,c:Int3)->T{self.voxels.get(&c).cloned().unwrap_or_else(||self.background.clone())}
 pub fn is_active(&self,c:Int3)->bool{self.voxels.contains_key(&c)}}
pub mod kernel{
 pub fn nearest_weight(x:f32)->f32{if(-0.5..0.5).contains(&x){1.0}else{0.0}}
 pub fn linear_weight(x:f32)->f32{if x < -1.0||x>=1.0{0.0}else if x<0.0{x+1.0}else{1.0-x}}
 pub fn quadratic_weight(x:f32)->f32{
  if x < -1.5||x>=1.5{0.0}else if x < -0.5{(0.5*x+1.5)*x+1.125}
  else if x<0.5{-x*x+0.75}else{(0.5*x-1.5)*x+1.125}}
 pub fn cubic_weight(x:f32)->f32{
  if x < -2.0||x>=2.0{0.0}
  else if x < -1.0{((x/6.0+1.0)*x+2.0)*x+4.0/3.0}
  else if x<0.0{(-x*0.5-1.0)*x*x+2.0/3.0}
  else if x<1.0{(x*0.5-1.0)*x*x+2.0/3.0}
  else{((-x/6.0+1.0)*x-2.0)*x+4.0/3.0}}
 #[derive(Clone,Copy,Debug,PartialEq,Eq)]
 pub enum KernelType{NearestPoint=0,Linear=1,Quadratic=2,Cubic=3}
 impl KernelType{
  pub fn support_range(self)->f32{match self{Self::NearestPoint=>0.5,Self::Linear=>1.0,Self::Quadratic=>1.5,Self::Cubic=>2.0}}
  pub fn weight(self,x:f32)->f32{match self{Self::NearestPoint=>nearest_weight(x),
   Self::Linear=>linear_weight(x),Self::Quadratic=>quadratic_weight(x),Self::Cubic=>cubic_weight(x)}}}
}
use kernel::KernelType;
/// Sample a float grid at index-space coordinate with a separable kernel.
pub fn sample_grid(grid:&SparseGrid<f32>,coord:Vec3,kind:KernelType)->(f32,bool){
 let support=kind.support_range();
 let lo=[(coord.x-support+1.0).floor() as i32,(coord.y-support+1.0).floor() as i32,(coord.z-support+1.0).floor() as i32];
 let hi=[(coord.x+support).floor() as i32,(coord.y+support).floor() as i32,(coord.z+support).floor() as i32];
 let mut sum=0.0;let mut any_active=false;
 for x in lo[0]..=hi[0]{for y in lo[1]..=hi[1]{for z in lo[2]..=hi[2]{
  let w=kind.weight(coord.x-x as f32)*kind.weight(coord.y-y as f32)*kind.weight(coord.z-z as f32);
  if grid.is_active([x,y,z]){any_active=true;}
  sum+=w*grid.get([x,y,z]);}}}
 (sum,any_active)}

/// Affine grid transform stand-in (uniform scale + translation).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GridTransform{pub scale:f32,pub translation:Vec3}
/// Resample an SDF grid to a new transform when it differs; otherwise the
/// original grid is returned unchanged. Box sampling of the source grid.
pub fn resample_sdf_grid_if_necessary(grid:&SparseGrid<f32>,current:GridTransform,
 target:GridTransform,storage:&mut Option<SparseGrid<f32>>)->bool{
 if current==target{return false;}
 let ratio=current.scale/target.scale;
 let mut out=SparseGrid::new(target.scale,grid.background);
 // Determine index bounds of active source voxels mapped into target space.
 let mut lo=[i32::MAX;3];let mut hi=[i32::MIN;3];
 for c in grid.voxels.keys(){for a in 0..3{
  let mapped=(c[a] as f32*ratio).floor() as i32-1;
  lo[a]=lo[a].min(mapped);hi[a]=hi[a].max(mapped+2);}}
 if !grid.voxels.is_empty(){
  for x in lo[0]..=hi[0]{for y in lo[1]..=hi[1]{for z in lo[2]..=hi[2]{
   let src=Vec3::new(x as f32*ratio,y as f32*ratio,z as f32*ratio);
   let (value,_)=sample_grid(grid,src,KernelType::Linear);
   if value!=grid.background{out.voxels.insert([x,y,z],value);}}}}}
 // Level-set grids need a non-negative background before pruning.
 if out.background<0.0{out.background=0.0;}
 prune_level_set(&mut out);
 *storage=Some(out);true}
/// Drop voxels at or beyond the background value (level-set pruning stand-in).
pub fn prune_level_set(grid:&mut SparseGrid<f32>){
 let bg=grid.background;
 grid.voxels.retain(|_,v|*v<bg||bg==0.0&&*v!=0.0);}
#[cfg(test)]mod tests{use super::*;
#[test]fn same_transform_no_resample(){
 let g=SparseGrid::new(0.2,0.0);let t=GridTransform{scale:0.2,translation:Vec3::ZERO};
 let mut s=None;assert!(!resample_sdf_grid_if_necessary(&g,t,t,&mut s));assert!(s.is_none());}
#[test]fn different_transform_resamples(){
 let mut g=SparseGrid::new(0.2,1.0);g.voxels.insert([0,0,0],-1.0);
 let a=GridTransform{scale:0.2,translation:Vec3::ZERO};
 let b=GridTransform{scale:0.1,translation:Vec3::ZERO};
 let mut s=None;assert!(resample_sdf_grid_if_necessary(&g,a,b,&mut s));
 assert!(s.unwrap().voxels.values().any(|v|*v<0.0));}}
