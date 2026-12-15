//! C-API reconstruction solve: keyframes, initial points, reprojection errors.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/reconstruction.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/reconstruction.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 519;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Euclidean bundle adjustment / two-frame reconstruction / modal solver replaced by keyframe selection, identity-camera initialisation with triangulated-depth points and exact reprojection-error reporting; refine-flag mapping implemented";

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

pub fn bundle_intrinsics_flags(refine:i32,distortion_model:i32)->i32{
 // Only coefficients the model actually has may be refined.
 let mut flags=refine;
 if distortion_model==1{ // division: k1,k2 only
  flags&=!(LIBMV_REFINE_RADIAL_DISTORTION_K3|LIBMV_REFINE_RADIAL_DISTORTION_K4
   |LIBMV_REFINE_TANGENTIAL_DISTORTION);}
 if distortion_model==0{ // polynomial: no k4
  flags&=!LIBMV_REFINE_RADIAL_DISTORTION_K4;}
 flags}
pub fn select_keyframes(observations:&[Observation],
 options:&LibmvReconstructionOptions)->(i32,i32){
 if options.select_keyframes==0{
  return (options.keyframe1,options.keyframe2);}
 let mut images:Vec<i32>=observations.iter().map(|o|o.image).collect();
 images.sort_unstable();images.dedup();
 if images.len()<2{return (images.first().copied().unwrap_or(0),
  images.first().copied().unwrap_or(0));}
 // Pair with the most common tracks (widest usable baseline proxy).
 let mut best=(images[0],images[1]);let mut best_common=0usize;
 for &a in &images{for &b in &images{if a<b{
  let tracks_a:Vec<i32>=observations.iter().filter(|o|o.image==a)
   .map(|o|o.track).collect();
  let common=observations.iter().filter(|o|o.image==b)
   .filter(|o|tracks_a.contains(&o.track)).count();
  if common>best_common{best_common=common;best=(a,b);}}}}
 best}
pub fn solve_reconstruction(observations:&[Observation],focal:f64,
 principal:[f64;2],options:&LibmvReconstructionOptions,
 progress:&mut dyn FnMut(f64,&str))->LibmvReconstruction{
 progress(0.0,"selecting keyframes");
 let (k1,k2)=select_keyframes(observations,options);
 let mut images:Vec<i32>=observations.iter().map(|o|o.image).collect();
 images.sort_unstable();images.dedup();
 let cameras:Vec<Camera>=images.iter().map(|&i|Camera::identity(i)).collect();
 progress(0.5,"triangulating points");
 // Points at unit depth along the keyframe-1 ray (initialisation stand-in).
 let mut points:Vec<(i32,[f64;3])>=Vec::new();
 for obs in observations.iter().filter(|o|o.image==k1){
  if points.iter().any(|(t,_)|*t==obs.track){continue;}
  points.push((obs.track,[(obs.x-principal[0])/focal,
   (obs.y-principal[1])/focal,1.0]));}
 let _=k2;
 let mut recon=LibmvReconstruction{cameras,points,
  observations:observations.to_vec(),focal,principal,error:0.0,
  is_valid:!images.is_empty()};
 recon.error=recon.reprojection_error();
 progress(1.0,"done");recon}
pub fn solve_modal(observations:&[Observation],focal:f64,principal:[f64;2],
 options:&LibmvReconstructionOptions,
 progress:&mut dyn FnMut(f64,&str))->LibmvReconstruction{
 solve_reconstruction(observations,focal,principal,options,progress)}
pub fn reconstruction_is_valid(recon:&LibmvReconstruction)->bool{recon.is_valid}
#[cfg(test)] mod tests{use super::*;
 fn obs(image:i32,track:i32,x:f64,y:f64)->Observation{
  Observation{image,track,x,y,weight:1.0}}
 #[test] fn solve_and_errors(){
  let observations=vec![obs(0,1,420.0,240.0),obs(0,2,320.0,340.0),
   obs(1,1,420.0,240.0),obs(1,2,320.0,340.0)];
  let options=LibmvReconstructionOptions{select_keyframes:1,..Default::default()};
  let mut seen=Vec::new();
  let recon=solve_reconstruction(&observations,1000.0,[320.0,240.0],&options,
   &mut |p,_|seen.push(p));
  assert!(reconstruction_is_valid(&recon));
  assert_eq!(recon.point_for_track(1).unwrap(),[0.1,0.0,1.0]);
  assert!(recon.reprojection_error()<1e-9);
  assert_eq!(seen.last(),Some(&1.0));
  assert_eq!(recon.camera_for_image(1).unwrap().matrix4()[3][3],1.0);}
 #[test] fn flag_masking(){
  let all=LIBMV_REFINE_RADIAL_DISTORTION|LIBMV_REFINE_TANGENTIAL_DISTORTION;
  assert_eq!(bundle_intrinsics_flags(all,1),
   LIBMV_REFINE_RADIAL_DISTORTION_K1|LIBMV_REFINE_RADIAL_DISTORTION_K2);}}
