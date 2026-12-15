//! Autotrack reconstruction: camera poses, points, intrinsics and models by id.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/autotrack/reconstruction.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/autotrack/reconstruction.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 90;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct CameraPose{pub clip:i32,pub frame:i32,pub intrinsics:i32,
 pub rotation:[[f64;3];3],pub translation:[f64;3]}
impl CameraPose{
 pub fn identity(clip:i32,frame:i32,intrinsics:i32)->Self{Self{clip,frame,intrinsics,
  rotation:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],translation:[0.0;3]}}
 pub fn camera_center(&self)->[f64;3]{let mut c=[0.0;3];
  for i in 0..3{c[i]=-(self.rotation[0][i]*self.translation[0]
    +self.rotation[1][i]*self.translation[1]+self.rotation[2][i]*self.translation[2]);}c}
 pub fn transform_point(&self,p:[f64;3])->[f64;3]{let mut o=self.translation;
  for i in 0..3{for j in 0..3{o[i]+=self.rotation[i][j]*p[j];}}o}
}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Point{pub track:i32,pub position:[f64;3]}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Intrinsics{pub focal:f64,pub principal:[f64;2],pub width:i32,pub height:i32}
#[derive(Default,Debug)]
pub struct Reconstruction{
 pub camera_poses:Vec<Vec<CameraPose>>,pub points:Vec<Point>,
 pub intrinsics:Vec<Intrinsics>,pub model_count:usize}
impl Reconstruction{
 pub fn add_camera_pose(&mut self,pose:CameraPose){
  let clip=pose.clip.max(0) as usize;
  if self.camera_poses.len()<=clip{self.camera_poses.resize_with(clip+1,Vec::new);}
  if let Some(s)=self.camera_poses[clip].iter_mut().find(|p|p.frame==pose.frame){*s=pose;}
  else{self.camera_poses[clip].push(pose);}}
 pub fn add_camera_intrinsics(&mut self,i:Intrinsics)->i32{
  self.intrinsics.push(i);self.intrinsics.len() as i32-1}
 pub fn add_point(&mut self,p:Point)->i32{
  if let Some(s)=self.points.iter_mut().find(|x|x.track==p.track){*s=p;}
  else{self.points.push(p);}p.track}
 pub fn add_model(&mut self)->i32{let id=self.model_count as i32;self.model_count+=1;id}
 pub fn camera_pose_for_frame(&self,clip:i32,frame:i32)->Option<&CameraPose>{
  self.camera_poses.get(clip as usize)?.iter().find(|p|p.frame==frame)}
 pub fn point_for_track(&self,track:i32)->Option<&Point>{
  self.points.iter().find(|p|p.track==track)}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn store_and_lookup(){let mut r=Reconstruction::default();
  let id=r.add_camera_intrinsics(Intrinsics{focal:1000.0,principal:[320.0,240.0],width:640,height:480});
  r.add_camera_pose(CameraPose::identity(0,3,id));
  r.add_point(Point{track:7,position:[0.0,0.0,5.0]});
  assert_eq!(r.camera_pose_for_frame(0,3).unwrap().intrinsics,0);
  assert_eq!(r.point_for_track(7).unwrap().position[2],5.0);
  assert_eq!(CameraPose::identity(0,0,0).camera_center(),[0.0;3]);}}
