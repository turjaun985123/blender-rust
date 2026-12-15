// Rust conversion of upstream Blender file `source/blender/geometry/tests/GEO_test_utils.hh` (write-only batch GEO1).
// Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/tests/GEO_test_utils.hh";
pub const ORIGINAL_LINES: u32 = 194;
pub const STATUS: &str = "written-partial: OpenVDB grid iteration replaced by sparse-grid stand-in";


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
#[repr(i8)]
pub enum VolumeGridType{Unknown=0,Boolean=1,Float=2,Double=3,Int=4,Int64=5,Mask=6,
 VectorFloat=7,VectorDouble=8,VectorInt=9,Points=10}
pub fn expect_near_span_v3(expected:&[Vec3],actual:&[Vec3],tolerance:f32)->Result<(),String>{
 if expected.len()!=actual.len(){return Err(format!("size {} != {}",expected.len(),actual.len()));}
 for(i,(e,a))in expected.iter().zip(actual).enumerate(){
  if(e.x-a.x).abs()>tolerance||(e.y-a.y).abs()>tolerance||(e.z-a.z).abs()>tolerance{
   return Err(format!("element {i}: {e:?} != {a:?}"));}}
 Ok(())}
/// Expected properties of a grid under test.
#[derive(Clone,Debug)]
pub struct GridSpec{
 pub grid_type:VolumeGridType,pub transform_scale:f32,
 pub coordinates:Vec<Int3>,pub background:f32,pub values:Vec<f32>,
 pub active:Vec<bool>,pub point_indices:Vec<Vec<i32>>}
impl GridSpec{
 pub fn new(grid_type:VolumeGridType,transform_scale:f32)->Self{Self{grid_type,transform_scale,
  coordinates:Vec::new(),background:0.0,values:Vec::new(),active:Vec::new(),point_indices:Vec::new()}}}
/// Verify a float grid against a spec; unspecified voxels must be inactive
/// background. Returns the first mismatch instead of asserting.
pub fn expect_grid_spec(spec:&GridSpec,actual:&SparseGrid<f32>,tolerance:f32)->Result<(),String>{
 if spec.grid_type!=VolumeGridType::Float{return Err("spec type is not float grid".into());}
 if (spec.transform_scale-actual.transform_scale).abs()>tolerance{
  return Err("transform mismatch".into());}
 if (spec.background-actual.background).abs()>tolerance{return Err("background mismatch".into());}
 if !spec.values.is_empty()&&spec.values.len()!=spec.coordinates.len(){
  return Err("values/coordinates size mismatch".into());}
 if !spec.active.is_empty()&&spec.active.len()!=spec.coordinates.len(){
  return Err("active/coordinates size mismatch".into());}
 for (i,coord) in spec.coordinates.iter().enumerate(){
  let expect_active=if spec.active.is_empty(){true}else{spec.active[i]};
  if actual.is_active(*coord)!=expect_active{
   return Err(format!("active mismatch at {coord:?}"));}
  if !spec.values.is_empty()&&(actual.get(*coord)-spec.values[i]).abs()>tolerance{
   return Err(format!("value mismatch at {coord:?}"));}}
 for coord in actual.voxels.keys(){
  if !spec.coordinates.contains(coord){
   return Err(format!("unexpected active voxel at {coord:?}"));}}
 Ok(())}
#[cfg(test)]mod tests{use super::*;
#[test]fn spec_match_and_mismatch(){
 let mut g=SparseGrid::new(0.2,0.0);g.voxels.insert([1,2,3],4.0);
 let mut spec=GridSpec::new(VolumeGridType::Float,0.2);
 spec.coordinates=vec![[1,2,3]];spec.values=vec![4.0];
 assert!(expect_grid_spec(&spec,&g,1e-5).is_ok());
 spec.values=vec![5.0];assert!(expect_grid_spec(&spec,&g,1e-5).is_err());}
#[test]fn near_span(){assert!(expect_near_span_v3(&[Vec3::splat(1.0) ],&[Vec3::splat(1.000001)],1e-5).is_ok());}}
