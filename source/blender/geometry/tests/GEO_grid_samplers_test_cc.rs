// Rust conversion of upstream Blender file `source/blender/geometry/tests/GEO_grid_samplers_test.cc` (write-only batch GEO1).
// Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/tests/GEO_grid_samplers_test.cc";
pub const ORIGINAL_LINES: u32 = 250;
pub const STATUS: &str = "written-partial: OpenVDB accessor replaced by sparse-grid stand-in";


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

pub fn create_grid(transform_scale:f32,filled_voxel:Int3,value:f32)->SparseGrid<f32>{
 let mut g=SparseGrid::new(transform_scale,0.0);g.voxels.insert(filled_voxel,value);g}
pub fn test_case(kind:KernelType,coords:&[Vec3],expected:&[f32])->Result<(),String>{
 let grid=create_grid(0.2,[2,-3,0],1.0);
 for(i,(c,e))in coords.iter().zip(expected).enumerate(){
  let (result,_active)=sample_grid(&grid,*c,kind);
  if (result-e).abs()>1e-5{return Err(format!("case {i}: {result} != {e} at {c:?}"));}}
 Ok(())}
fn coords(xs:&[f32])->Vec<Vec3>{xs.iter().map(|x|Vec3::new(*x,-3.0,0.0)).collect()}
#[cfg(test)]mod tests{use super::*;
#[test]fn nearest_point(){test_case(KernelType::NearestPoint,&coords(&[1.0,1.5,2.0,2.5,3.0]),
 &[0.0,1.0,1.0,0.0,0.0]).unwrap();}
#[test]fn linear(){test_case(KernelType::Linear,&coords(&[1.0,1.5,2.0,2.5,3.0]),
 &[0.0,0.5,1.0,0.5,0.0]).unwrap();}
#[test]fn quadratic(){let(v0,v1,v2)=(6.0/8.0,4.0/8.0,1.0/8.0);
 test_case(KernelType::Quadratic,&coords(&[0.0,0.5,1.0,1.5,2.0,2.5,3.0,3.5,4.0]),
 &[0.0,0.0,v2*v0*v0,v1*v0*v0,v0*v0*v0,v1*v0*v0,v2*v0*v0,0.0,0.0]).unwrap();}
#[test]fn cubic(){let(v0,v1,v2,v3)=(32.0/48.0,23.0/48.0,8.0/48.0,1.0/48.0);
 test_case(KernelType::Cubic,&coords(&[0.0,0.5,1.0,1.5,2.0,2.5,3.0,3.5,4.0]),
 &[0.0,v3*v0*v0,v2*v0*v0,v1*v0*v0,v0*v0*v0,v1*v0*v0,v2*v0*v0,v3*v0*v0,0.0]).unwrap();}}
