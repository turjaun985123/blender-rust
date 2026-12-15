//! C-API tracksN implementation: marker conversion and container operations.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/tracksN.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/tracksN.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 113;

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

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LibmvMarker{pub clip:i32,pub frame:i32,pub track:i32,pub center:[f32;2],
 pub patch:[[f32;2];4],pub search_region_min:[f32;2],pub search_region_max:[f32;2],
 pub weight:f32,pub source:i32,pub status:i32,pub reference_clip:i32,
 pub reference_frame:i32,pub model_type:i32,pub model_id:i32,pub disabled_channels:i32}
pub fn source_from_i32(v:i32)->MarkerSource{match v{1=>MarkerSource::Detected,
 2=>MarkerSource::Tracked,3=>MarkerSource::Matched,4=>MarkerSource::Predicted,
 _=>MarkerSource::Manual}}
pub fn status_from_i32(v:i32)->MarkerStatus{match v{1=>MarkerStatus::Inlier,
 2=>MarkerStatus::Outlier,_=>MarkerStatus::Unknown}}
pub fn model_type_from_i32(v:i32)->MarkerModelType{match v{1=>MarkerModelType::Plane,
 2=>MarkerModelType::Line,3=>MarkerModelType::Cube,_=>MarkerModelType::Point}}
pub fn api_marker_to_marker(a:&LibmvMarker)->Marker{Marker{clip:a.clip,frame:a.frame,
 track:a.track,center:a.center,patch:a.patch,search_min:a.search_region_min,
 search_max:a.search_region_max,weight:a.weight,source:source_from_i32(a.source),
 status:status_from_i32(a.status),reference_clip:a.reference_clip,
 reference_frame:a.reference_frame,model_type:model_type_from_i32(a.model_type),
 model_id:a.model_id,disabled_channels:a.disabled_channels}}
pub fn marker_to_api_marker(m:&Marker)->LibmvMarker{LibmvMarker{clip:m.clip,frame:m.frame,
 track:m.track,center:m.center,patch:m.patch,search_region_min:m.search_min,
 search_region_max:m.search_max,weight:m.weight,source:m.source as i32,
 status:m.status as i32,reference_clip:m.reference_clip,
 reference_frame:m.reference_frame,model_type:m.model_type as i32,
 model_id:m.model_id,disabled_channels:m.disabled_channels}}

#[derive(Default,Debug)] pub struct LibmvTracksN{pub markers:Vec<Marker>}
impl LibmvTracksN{
 pub fn new()->Self{Self::default()}
 pub fn add_marker(&mut self,m:&LibmvMarker){
  let marker=api_marker_to_marker(m);
  if let Some(s)=self.markers.iter_mut().find(|x|
    x.clip==marker.clip&&x.frame==marker.frame&&x.track==marker.track){*s=marker;}
  else{self.markers.push(marker);}}
 pub fn get_marker(&self,clip:i32,frame:i32,track:i32)->Option<LibmvMarker>{
  self.markers.iter().find(|m|m.clip==clip&&m.frame==frame&&m.track==track)
   .map(marker_to_api_marker)}
 pub fn remove_marker(&mut self,clip:i32,frame:i32,track:i32){
  self.markers.retain(|m|!(m.clip==clip&&m.frame==frame&&m.track==track));}
 pub fn remove_markers_for_track(&mut self,track:i32){
  self.markers.retain(|m|m.track!=track);}
 pub fn max_clip(&self)->i32{self.markers.iter().map(|m|m.clip).max().unwrap_or(-1)}
 pub fn max_frame(&self,clip:i32)->i32{
  self.markers.iter().filter(|m|m.clip==clip).map(|m|m.frame).max().unwrap_or(-1)}
 pub fn max_track(&self)->i32{self.markers.iter().map(|m|m.track).max().unwrap_or(-1)}
 pub fn num_markers(&self)->usize{self.markers.len()}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn container(){let mut t=LibmvTracksN::new();
  t.add_marker(&LibmvMarker{clip:1,frame:5,track:2,center:[3.0,4.0],..Default::default()});
  t.add_marker(&LibmvMarker{clip:1,frame:9,track:2,..Default::default()});
  assert_eq!(t.num_markers(),2);assert_eq!(t.max_frame(1),9);
  assert_eq!(t.get_marker(1,5,2).unwrap().center,[3.0,4.0]);
  t.remove_marker(1,5,2);assert_eq!(t.num_markers(),1);
  t.remove_markers_for_track(2);assert_eq!(t.num_markers(),0);}}
