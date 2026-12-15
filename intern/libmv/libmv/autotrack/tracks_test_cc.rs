//! Tracks tests: add/get/remove/max behaviour.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/autotrack/tracks_test.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/autotrack/tracks_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;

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

#[derive(Clone,Default,Debug)]
pub struct Tracks{pub markers:Vec<Marker>}
impl Tracks{
 pub fn new()->Self{Self::default()}
 pub fn from_markers(markers:Vec<Marker>)->Self{Self{markers}}
 pub fn get_marker(&self,clip:i32,frame:i32,track:i32)->Option<Marker>{
  self.markers.iter().find(|m|m.clip==clip&&m.frame==frame&&m.track==track).copied()}
 pub fn markers_for_track(&self,track:i32)->Vec<Marker>{
  self.markers.iter().filter(|m|m.track==track).copied().collect()}
 pub fn markers_for_track_in_clip(&self,clip:i32,track:i32)->Vec<Marker>{
  self.markers.iter().filter(|m|m.clip==clip&&m.track==track).copied().collect()}
 pub fn markers_in_frame(&self,clip:i32,frame:i32)->Vec<Marker>{
  self.markers.iter().filter(|m|m.clip==clip&&m.frame==frame).copied().collect()}
 pub fn markers_for_tracks_in_both_images(&self,clip1:i32,frame1:i32,clip2:i32,frame2:i32)
  ->(Vec<Marker>,Vec<Marker>){
  let a=self.markers_in_frame(clip1,frame1);let b=self.markers_in_frame(clip2,frame2);
  let mut common:Vec<i32>=a.iter().map(|m|m.track)
    .filter(|t|b.iter().any(|m|m.track==*t)).collect();
  common.sort_unstable();common.dedup();
  (a.into_iter().filter(|m|common.binary_search(&m.track).is_ok()).collect(),
   b.into_iter().filter(|m|common.binary_search(&m.track).is_ok()).collect())}
 pub fn add_marker(&mut self,m:Marker){
  if let Some(slot)=self.markers.iter_mut()
    .find(|x|x.clip==m.clip&&x.frame==m.frame&&x.track==m.track){*slot=m;}
  else{self.markers.push(m);}}
 pub fn set_markers(&mut self,markers:Vec<Marker>)->Vec<Marker>{
  std::mem::replace(&mut self.markers,markers)}
 pub fn remove_marker(&mut self,clip:i32,frame:i32,track:i32)->bool{
  let before=self.markers.len();
  self.markers.retain(|m|!(m.clip==clip&&m.frame==frame&&m.track==track));
  self.markers.len()!=before}
 pub fn remove_markers_for_track(&mut self,track:i32){
  self.markers.retain(|m|m.track!=track);}
 pub fn max_clip(&self)->i32{self.markers.iter().map(|m|m.clip).max().unwrap_or(-1)}
 pub fn max_frame(&self,clip:i32)->i32{
  self.markers.iter().filter(|m|m.clip==clip).map(|m|m.frame).max().unwrap_or(-1)}
 pub fn max_track(&self)->i32{self.markers.iter().map(|m|m.track).max().unwrap_or(-1)}
 pub fn num_markers(&self)->usize{self.markers.len()}
}

#[cfg(test)] mod tests{use super::*;
 fn mk(clip:i32,frame:i32,track:i32)->Marker{
  let mut m=Marker::default();m.clip=clip;m.frame=frame;m.track=track;m}
 #[test] fn empty_maxima(){let t=Tracks::new();
  assert_eq!(t.max_clip(),-1);assert_eq!(t.max_track(),-1);assert_eq!(t.max_frame(0),-1);}
 #[test] fn lifecycle(){let mut t=Tracks::from_markers(vec![mk(0,0,1),mk(1,5,2),mk(1,9,2)]);
  assert_eq!(t.max_clip(),1);assert_eq!(t.max_frame(1),9);
  assert_eq!(t.markers_for_track_in_clip(1,2).len(),2);
  assert_eq!(t.markers_in_frame(1,5).len(),1);
  let old=t.set_markers(vec![mk(0,0,7)]);assert_eq!(old.len(),3);
  assert_eq!(t.num_markers(),1);}}
