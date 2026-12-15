//! C-API reconstruction options; refine-intrinsics bit flags (verified shifts).
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/reconstruction.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/reconstruction.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 88;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const LIBMV_REFINE_FOCAL_LENGTH:i32=1<<0;
pub const LIBMV_REFINE_PRINCIPAL_POINT:i32=1<<1;
pub const LIBMV_REFINE_RADIAL_DISTORTION_K1:i32=1<<2;
pub const LIBMV_REFINE_RADIAL_DISTORTION_K2:i32=1<<3;
pub const LIBMV_REFINE_RADIAL_DISTORTION_K3:i32=1<<4;
pub const LIBMV_REFINE_RADIAL_DISTORTION_K4:i32=1<<5;
pub const LIBMV_REFINE_RADIAL_DISTORTION:i32=
 LIBMV_REFINE_RADIAL_DISTORTION_K1|LIBMV_REFINE_RADIAL_DISTORTION_K2
 |LIBMV_REFINE_RADIAL_DISTORTION_K3|LIBMV_REFINE_RADIAL_DISTORTION_K4;
pub const LIBMV_REFINE_TANGENTIAL_DISTORTION_P1:i32=1<<6;
pub const LIBMV_REFINE_TANGENTIAL_DISTORTION_P2:i32=1<<7;
pub const LIBMV_REFINE_TANGENTIAL_DISTORTION:i32=
 LIBMV_REFINE_TANGENTIAL_DISTORTION_P1|LIBMV_REFINE_TANGENTIAL_DISTORTION_P2;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LibmvReconstructionOptions{pub select_keyframes:i32,
 pub keyframe1:i32,pub keyframe2:i32,pub refine_intrinsics:i32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Observation{pub image:i32,pub track:i32,pub x:f64,pub y:f64,pub weight:f64}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Camera{pub image:i32,pub rotation:[[f64;3];3],pub translation:[f64;3]}
impl Camera{
 pub fn identity(image:i32)->Self{Self{image,
  rotation:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],translation:[0.0;3]}}
 pub fn matrix4(&self)->[[f64;4];4]{
  let mut m=[[0.0;4];4];
  for i in 0..3{for j in 0..3{m[i][j]=self.rotation[i][j];}
   m[i][3]=self.translation[i];}
  m[3][3]=1.0;m}
 pub fn project(&self,point:[f64;3],focal:f64,principal:[f64;2])->Option<[f64;2]>{
  let mut cam=self.translation;
  for i in 0..3{for j in 0..3{cam[i]+=self.rotation[i][j]*point[j];}}
  if cam[2]<=0.0{None}else{Some([focal*cam[0]/cam[2]+principal[0],
   focal*cam[1]/cam[2]+principal[1]])}}
}
#[derive(Clone,Debug)]
pub struct LibmvReconstruction{
 pub cameras:Vec<Camera>,pub points:Vec<(i32,[f64;3])>,
 pub observations:Vec<Observation>,pub focal:f64,pub principal:[f64;2],
 pub error:f64,pub is_valid:bool}
impl LibmvReconstruction{
 pub fn point_for_track(&self,track:i32)->Option<[f64;3]>{
  self.points.iter().find(|(t,_)|*t==track).map(|(_,p)|*p)}
 pub fn camera_for_image(&self,image:i32)->Option<Camera>{
  self.cameras.iter().find(|c|c.image==image).copied()}
 fn observation_error(&self,obs:&Observation)->Option<f64>{
  let cam=self.camera_for_image(obs.image)?;
  let point=self.point_for_track(obs.track)?;
  let projected=cam.project(point,self.focal,self.principal)?;
  Some(((projected[0]-obs.x).powi(2)+(projected[1]-obs.y).powi(2)).sqrt())}
 pub fn reprojection_error_for_track(&self,track:i32)->f64{
  let errs:Vec<f64>=self.observations.iter().filter(|o|o.track==track)
   .filter_map(|o|self.observation_error(o)).collect();
  if errs.is_empty(){0.0}else{errs.iter().sum::<f64>()/errs.len() as f64}}
 pub fn reprojection_error_for_image(&self,image:i32)->f64{
  let errs:Vec<f64>=self.observations.iter().filter(|o|o.image==image)
   .filter_map(|o|self.observation_error(o)).collect();
  if errs.is_empty(){0.0}else{errs.iter().sum::<f64>()/errs.len() as f64}}
 pub fn reprojection_error(&self)->f64{
  let errs:Vec<f64>=self.observations.iter()
   .filter_map(|o|self.observation_error(o)).collect();
  if errs.is_empty(){self.error}
  else{(errs.iter().map(|e|e*e).sum::<f64>()/errs.len() as f64).sqrt()}}
 pub fn destroy(self){}
}

#[cfg(test)] mod tests{use super::*;
 #[test] fn refine_flags(){assert_eq!(LIBMV_REFINE_FOCAL_LENGTH,1);
  assert_eq!(LIBMV_REFINE_RADIAL_DISTORTION,0b111100);
  assert_eq!(LIBMV_REFINE_TANGENTIAL_DISTORTION,0b11000000);}}
