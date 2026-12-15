//! PredictDirection (auto/forward/backward) and prediction entry point.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/autotrack/predict_tracks.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/autotrack/predict_tracks.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MarkerSource{Manual=0,Detected=1,Tracked=2,Matched=3,Predicted=4}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MarkerStatus{Unknown=0,Inlier=1,Outlier=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MarkerModelType{Point=0,Plane=1,Line=2,Cube=3}
pub const CHANNEL_R:i32=1<<0; pub const CHANNEL_G:i32=1<<1; pub const CHANNEL_B:i32=1<<2;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Marker{pub clip:i32,pub frame:i32,pub track:i32,pub center:[f32;2],
 pub patch:[[f32;2];4],pub search_min:[f32;2],pub search_max:[f32;2],pub weight:f32,
 pub source:MarkerSource,pub status:MarkerStatus,pub reference_clip:i32,
 pub reference_frame:i32,pub model_type:MarkerModelType,pub model_id:i32,pub disabled_channels:i32}
impl Default for Marker{fn default()->Self{Self{clip:0,frame:0,track:0,center:[0.0;2],
 patch:[[0.0;2];4],search_min:[0.0;2],search_max:[0.0;2],weight:1.0,
 source:MarkerSource::Manual,status:MarkerStatus::Unknown,reference_clip:0,
 reference_frame:0,model_type:MarkerModelType::Point,model_id:0,disabled_channels:0}}}
impl Marker{
 pub fn offset(&mut self,d:[f32;2]){self.center=[self.center[0]+d[0],self.center[1]+d[1]];
  for p in &mut self.patch{*p=[p[0]+d[0],p[1]+d[1]];}
  self.search_min=[self.search_min[0]+d[0],self.search_min[1]+d[1]];
  self.search_max=[self.search_max[0]+d[0],self.search_max[1]+d[1]];}
 pub fn set_position(&mut self,c:[f32;2]){let d=[c[0]-self.center[0],c[1]-self.center[1]];self.offset(d);}
 pub fn patch_half_extents(&self)->[f32;2]{let mut m=[0.0f32;2];
  for p in self.patch{m[0]=m[0].max((p[0]-self.center[0]).abs());m[1]=m[1].max((p[1]-self.center[1]).abs());}m}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PredictDirection{Auto=0,Forward=1,Backward=2}

pub fn predict_marker_position(markers:&[Marker],direction:PredictDirection,
 target_frame:i32)->Option<Marker>{
 let mut sorted:Vec<Marker>=markers.to_vec();sorted.sort_by_key(|m|m.frame);
 let before:Vec<&Marker>=sorted.iter().filter(|m|m.frame<target_frame).collect();
 let after:Vec<&Marker>=sorted.iter().filter(|m|m.frame>target_frame).collect();
 let use_before=match direction{PredictDirection::Forward=>true,
  PredictDirection::Backward=>false,
  PredictDirection::Auto=>!before.is_empty()};
 let pool=if use_before{&before}else{&after};
 if pool.is_empty(){return None;}
 let last=*pool[if use_before{pool.len()-1}else{0}];
 let mut out=*last;out.frame=target_frame;out.source=MarkerSource::Predicted;
 if pool.len()>=2{
  let (a,b)=if use_before{(*pool[pool.len()-2],*pool[pool.len()-1])}
            else{(*pool[1],*pool[0])};
  let dt=(b.frame-a.frame) as f32;
  if dt!=0.0{let k=(target_frame-b.frame) as f32/dt;
   out.center=[b.center[0]+(b.center[0]-a.center[0])*k,
               b.center[1]+(b.center[1]-a.center[1])*k];}}
 Some(out)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn linear_forward(){let mut a=Marker::default();a.frame=0;a.center=[0.0,0.0];
  let mut b=Marker::default();b.frame=1;b.center=[2.0,4.0];
  let p=predict_marker_position(&[a,b],PredictDirection::Auto,3).unwrap();
  assert_eq!(p.center,[6.0,12.0]);assert_eq!(p.source,MarkerSource::Predicted);}}
