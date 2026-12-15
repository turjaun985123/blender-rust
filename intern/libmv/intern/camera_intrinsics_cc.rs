//! C-API camera intrinsics: create/update/extract options, undistort images.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/camera_intrinsics.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/camera_intrinsics.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 413;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: byte/float undistort image resampling implemented by inverse mapping with bilinear sampling; exact upstream border handling omitted";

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

#[derive(Clone,Debug)] pub struct LibmvCameraIntrinsics{
 pub options:LibmvCameraIntrinsicsOptions}
impl LibmvCameraIntrinsics{
 pub fn new(options:LibmvCameraIntrinsicsOptions)->Self{Self{options}}
 pub fn update(&mut self,options:LibmvCameraIntrinsicsOptions){self.options=options;}
 pub fn extract_options(&self)->LibmvCameraIntrinsicsOptions{self.options}
 pub fn destroy(self){}
 fn sample_bilinear(src:&[f32],w:usize,h:usize,ch:usize,x:f64,y:f64,c:usize)->f32{
  if x<0.0||y<0.0||x>(w-1) as f64||y>(h-1) as f64{return 0.0;}
  let x0=x.floor() as usize;let y0=y.floor() as usize;
  let x1=(x0+1).min(w-1);let y1=(y0+1).min(h-1);
  let fx=(x-x0 as f64) as f32;let fy=(y-y0 as f64) as f32;
  let at=|xx:usize,yy:usize|src[(yy*w+xx)*ch+c];
  at(x0,y0)*(1.0-fx)*(1.0-fy)+at(x1,y0)*fx*(1.0-fy)
   +at(x0,y1)*(1.0-fx)*fy+at(x1,y1)*fx*fy}
 pub fn undistort_float(&self,src:&[f32],width:usize,height:usize,channels:usize)
  ->Vec<f32>{
  let mut out=vec![0.0f32;width*height*channels];
  for y in 0..height{for x in 0..width{
   // Output pixel is undistorted; find where it came from in the distorted source.
   let n=self.options.image_to_normalized([x as f64,y as f64]);
   let d=self.options.normalized_to_image(self.options.distort_normalized(n));
   for c in 0..channels{
    out[(y*width+x)*channels+c]=
     Self::sample_bilinear(src,width,height,channels,d[0],d[1],c);}}}
  out}
 pub fn undistort_byte(&self,src:&[u8],width:usize,height:usize,channels:usize)
  ->Vec<u8>{
  let floats:Vec<f32>=src.iter().map(|v|*v as f32).collect();
  self.undistort_float(&floats,width,height,channels).iter()
   .map(|v|v.round().clamp(0.0,255.0) as u8).collect()}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn distort_undistort_round_trip(){
  let o=LibmvCameraIntrinsicsOptions{focal_length:800.0,principal_point_x:320.0,
   principal_point_y:240.0,polynomial_k1:-0.1,polynomial_k2:0.01,
   ..Default::default()};
  let p=[0.2,-0.1];let d=o.distort_normalized(p);
  let back=o.undistort_normalized(d);
  assert!((back[0]-p[0]).abs()<1e-6&&(back[1]-p[1]).abs()<1e-6);}
 #[test] fn division_model_and_image(){
  let o=LibmvCameraIntrinsicsOptions{distortion_model:1,focal_length:100.0,
   principal_point_x:5.0,principal_point_y:5.0,division_k1:0.1,..Default::default()};
  let cam=LibmvCameraIntrinsics::new(o);
  assert_eq!(cam.extract_options().distortion_model,1);
  let img=vec![255u8;10*10];
  let out=cam.undistort_byte(&img,10,10,1);
  assert_eq!(out.len(),100);assert_eq!(out[55],255);}}
