// Rust conversion of upstream Blender file `source/blender/geometry/tests/GEO_rasterize_points_test.cc` (write-only batch GEO1).
// Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/tests/GEO_rasterize_points_test.cc";
pub const ORIGINAL_LINES: u32 = 222;
pub const STATUS: &str = "written-partial: OpenVDB point-data grid replaced by sparse-grid stand-in";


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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PointRasterizeType{Scalar=0,Vector=1}
/// Accumulates expected rasterized values per voxel.
#[derive(Clone,Debug)]
pub struct RasterizeGridSpec{pub transform_scale:f32,pub coordinates:Vec<Int3>,
 pub values_f:Vec<f32>,pub values_v:Vec<Vec3>}
impl RasterizeGridSpec{
 pub fn new(transform_scale:f32)->Self{Self{transform_scale,coordinates:Vec::new(),values_f:Vec::new(),values_v:Vec::new()}}
 pub fn add_expected(&mut self,x:i32,y:i32,z:i32,value_f:f32,value_v:Vec3){
  if let Some(i)=self.coordinates.iter().position(|c|*c==[x,y,z]){
   self.values_f[i]+=value_f;self.values_v[i]=self.values_v[i]+value_v;}
  else{self.coordinates.push([x,y,z]);self.values_f.push(value_f);self.values_v.push(value_v);}}
 pub fn add_expected_scalar(&mut self,x:i32,y:i32,z:i32,v:f32){self.add_expected(x,y,z,v,Vec3::splat(v));}
 pub fn activate_box(&mut self,lo:Int3,hi:Int3){
  for x in lo[0]..=hi[0]{for y in lo[1]..=hi[1]{for z in lo[2]..=hi[2]{
   self.add_expected(x,y,z,0.0,Vec3::ZERO);}}}}
 pub fn add_kernel_weights(&mut self,kind:KernelType,index_pos:Vec3,weight:f32){
  let support=kind.support_range();
  let lo=[(index_pos.x-support+1.0).floor() as i32,(index_pos.y-support+1.0).floor() as i32,(index_pos.z-support+1.0).floor() as i32];
  let hi=[(index_pos.x+support).floor() as i32,(index_pos.y+support).floor() as i32,(index_pos.z+support).floor() as i32];
  for x in lo[0]..=hi[0]{for y in lo[1]..=hi[1]{for z in lo[2]..=hi[2]{
   let f=kind.weight(x as f32-index_pos.x)*kind.weight(y as f32-index_pos.y)*kind.weight(z as f32-index_pos.z);
   self.add_expected(x,y,z,weight*f,Vec3::splat(weight)*f);}}}}}
/// Rasterize point values into a sparse grid with a separable kernel.
pub fn points_rasterize(positions:&[Vec3],values:&[f32],kind:KernelType,transform_scale:f32)
 ->SparseGrid<f32>{
 let mut grid=SparseGrid::new(transform_scale,0.0);
 for(pos,value)in positions.iter().zip(values){
  let index_pos=Vec3::new(pos.x/transform_scale,pos.y/transform_scale,pos.z/transform_scale);
  let support=kind.support_range();
  let lo=[(index_pos.x-support+1.0).floor() as i32,(index_pos.y-support+1.0).floor() as i32,(index_pos.z-support+1.0).floor() as i32];
  let hi=[(index_pos.x+support).floor() as i32,(index_pos.y+support).floor() as i32,(index_pos.z+support).floor() as i32];
  for x in lo[0]..=hi[0]{for y in lo[1]..=hi[1]{for z in lo[2]..=hi[2]{
   let f=kind.weight(x as f32-index_pos.x)*kind.weight(y as f32-index_pos.y)*kind.weight(z as f32-index_pos.z);
   *grid.voxels.entry([x,y,z]).or_insert(0.0)+=value*f;}}}}
 grid}
pub fn test_case(kind:KernelType,spec:&RasterizeGridSpec)->Result<(),String>{
 let positions=[Vec3::new(0.1,0.1,0.1),Vec3::new(3.0,0.0,0.0),Vec3::new(3.1,0.0,0.0)];
 let grid=points_rasterize(&positions,&[1.0,1.0,1.0],kind,spec.transform_scale);
 for(i,coord)in spec.coordinates.iter().enumerate(){
  if (grid.get(*coord)-spec.values_f[i]).abs()>1e-3{
   return Err(format!("value mismatch at {coord:?}: {} != {}",grid.get(*coord),spec.values_f[i]));}}
 Ok(())}
fn spec_for(kind:KernelType)->RasterizeGridSpec{
 let mut spec=RasterizeGridSpec::new(0.2);
 spec.add_kernel_weights(kind,Vec3::splat(0.5),1.0);
 match kind{KernelType::Linear|KernelType::Quadratic=>spec.activate_box([0,0,0],[2,2,2]),
  KernelType::Cubic=>spec.activate_box([-1,-1,-1],[3,3,3]),KernelType::NearestPoint=>{}}
 spec.add_kernel_weights(kind,Vec3::new(15.0,0.0,0.0),1.0);
 spec.add_kernel_weights(kind,Vec3::new(15.4999,0.0,0.0),1.0);
 match kind{KernelType::Linear|KernelType::Quadratic=>spec.activate_box([14,-1,-1],[16,1,1]),
  KernelType::Cubic=>spec.activate_box([13,-2,-2],[17,2,2]),KernelType::NearestPoint=>{}}
 spec}
#[cfg(test)]mod tests{use super::*;
#[test]fn nearest_point(){test_case(KernelType::NearestPoint,&spec_for(KernelType::NearestPoint)).unwrap();}
#[test]fn linear(){test_case(KernelType::Linear,&spec_for(KernelType::Linear)).unwrap();}
#[test]fn quadratic(){test_case(KernelType::Quadratic,&spec_for(KernelType::Quadratic)).unwrap();}
#[test]fn cubic(){test_case(KernelType::Cubic,&spec_for(KernelType::Cubic)).unwrap();}}
