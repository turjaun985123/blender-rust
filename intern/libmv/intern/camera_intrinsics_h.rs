//! C-API camera intrinsics options; distortion models polynomial=0 division=1 nuke=2 brown=3.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/camera_intrinsics.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/camera_intrinsics.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 123;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const LIBMV_DISTORTION_MODEL_POLYNOMIAL:i32=0;
pub const LIBMV_DISTORTION_MODEL_DIVISION:i32=1;
pub const LIBMV_DISTORTION_MODEL_NUKE:i32=2;
pub const LIBMV_DISTORTION_MODEL_BROWN:i32=3;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LibmvCameraIntrinsicsOptions{
 pub distortion_model:i32,pub image_width:i32,pub image_height:i32,
 pub focal_length:f64,pub principal_point_x:f64,pub principal_point_y:f64,
 pub polynomial_k1:f64,pub polynomial_k2:f64,pub polynomial_k3:f64,
 pub polynomial_p1:f64,pub polynomial_p2:f64,
 pub division_k1:f64,pub division_k2:f64,
 pub nuke_k1:f64,pub nuke_k2:f64,pub nuke_p1:f64,pub nuke_p2:f64,
 pub brown_k1:f64,pub brown_k2:f64,pub brown_k3:f64,pub brown_k4:f64,
 pub brown_p1:f64,pub brown_p2:f64}
impl Default for LibmvCameraIntrinsicsOptions{fn default()->Self{Self{
 distortion_model:0,image_width:0,image_height:0,focal_length:1.0,
 principal_point_x:0.0,principal_point_y:0.0,
 polynomial_k1:0.0,polynomial_k2:0.0,polynomial_k3:0.0,
 polynomial_p1:0.0,polynomial_p2:0.0,division_k1:0.0,division_k2:0.0,
 nuke_k1:0.0,nuke_k2:0.0,nuke_p1:0.0,nuke_p2:0.0,
 brown_k1:0.0,brown_k2:0.0,brown_k3:0.0,brown_k4:0.0,
 brown_p1:0.0,brown_p2:0.0}}}
impl LibmvCameraIntrinsicsOptions{
 pub fn radial_coefficients(&self)->[f64;4]{match self.distortion_model{
  1=>[self.division_k1,self.division_k2,0.0,0.0],
  2=>[self.nuke_k1,self.nuke_k2,0.0,0.0],
  3=>[self.brown_k1,self.brown_k2,self.brown_k3,self.brown_k4],
  _=>[self.polynomial_k1,self.polynomial_k2,self.polynomial_k3,0.0]}}
 pub fn tangential_coefficients(&self)->[f64;2]{match self.distortion_model{
  2=>[self.nuke_p1,self.nuke_p2],3=>[self.brown_p1,self.brown_p2],
  _=>[self.polynomial_p1,self.polynomial_p2]}}
 /// Normalised image point -> distorted normalised point.
 pub fn distort_normalized(&self,p:[f64;2])->[f64;2]{
  let r2=p[0]*p[0]+p[1]*p[1];
  if self.distortion_model==LIBMV_DISTORTION_MODEL_DIVISION{
   let denom=1.0+self.division_k1*r2+self.division_k2*r2*r2;
   if denom==0.0{return p;}return [p[0]/denom,p[1]/denom];}
  let k=self.radial_coefficients();
  let radial=1.0+k[0]*r2+k[1]*r2*r2+k[2]*r2*r2*r2+k[3]*r2*r2*r2*r2;
  let [p1,p2]=self.tangential_coefficients();
  [p[0]*radial+2.0*p1*p[0]*p[1]+p2*(r2+2.0*p[0]*p[0]),
   p[1]*radial+p1*(r2+2.0*p[1]*p[1])+2.0*p2*p[0]*p[1]]}
 pub fn image_to_normalized(&self,px:[f64;2])->[f64;2]{
  [(px[0]-self.principal_point_x)/self.focal_length,
   (px[1]-self.principal_point_y)/self.focal_length]}
 pub fn normalized_to_image(&self,p:[f64;2])->[f64;2]{
  [p[0]*self.focal_length+self.principal_point_x,
   p[1]*self.focal_length+self.principal_point_y]}
 pub fn distort_image_point(&self,px:[f64;2])->[f64;2]{
  self.normalized_to_image(self.distort_normalized(self.image_to_normalized(px)))}
 /// Fixed-point inversion of distort_normalized.
 pub fn undistort_normalized(&self,p:[f64;2])->[f64;2]{
  let mut guess=p;
  for _ in 0..20{let d=self.distort_normalized(guess);
   guess=[guess[0]+(p[0]-d[0]),guess[1]+(p[1]-d[1])];}
  guess}
}

#[cfg(test)] mod tests{use super::*;
 #[test] fn identity_when_no_distortion(){
  let o=LibmvCameraIntrinsicsOptions{focal_length:1000.0,
   principal_point_x:320.0,principal_point_y:240.0,..Default::default()};
  assert_eq!(o.distort_image_point([420.0,340.0]),[420.0,340.0]);
  assert_eq!(LIBMV_DISTORTION_MODEL_BROWN,3);}}
