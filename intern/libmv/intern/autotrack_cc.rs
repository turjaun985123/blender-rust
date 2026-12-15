//! C-API AutoTrack implementation: track marker via history prediction stand-in.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/autotrack.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/autotrack.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 87;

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

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LibmvAutoTrackOptions{pub default_search_half:[f32;2],
 pub default_patch_half:[f32;2]}
impl Default for LibmvAutoTrackOptions{fn default()->Self{
 Self{default_search_half:[50.0,50.0],default_patch_half:[15.0,15.0]}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LibmvTrackRegionOptions{pub forward:bool,pub minimum_correlation:f64}
impl Default for LibmvTrackRegionOptions{fn default()->Self{
 Self{forward:true,minimum_correlation:0.0}}}
#[derive(Default,Debug)]
pub struct LibmvAutoTrack{pub markers:Vec<Marker>,pub options:LibmvAutoTrackOptions}
impl LibmvAutoTrack{
 pub fn new()->Self{Self::default()}
 pub fn set_options(&mut self,o:LibmvAutoTrackOptions){self.options=o;}
 pub fn add_marker(&mut self,m:&LibmvMarker){
  let marker=api_marker_to_marker(m);
  if let Some(s)=self.markers.iter_mut().find(|x|
    x.clip==marker.clip&&x.frame==marker.frame&&x.track==marker.track){*s=marker;}
  else{self.markers.push(marker);}}
 pub fn set_markers(&mut self,markers:&[LibmvMarker]){
  self.markers=markers.iter().map(api_marker_to_marker).collect();}
 pub fn get_marker(&self,clip:i32,frame:i32,track:i32)->Option<LibmvMarker>{
  self.markers.iter().find(|m|m.clip==clip&&m.frame==frame&&m.track==track)
   .map(marker_to_api_marker)}
 pub fn destroy(self){}
}

impl LibmvAutoTrack{
 pub fn track_marker(&mut self,marker:&mut LibmvMarker,
   options:&LibmvTrackRegionOptions)->bool{
  let mut history:Vec<Marker>=self.markers.iter()
   .filter(|m|m.clip==marker.clip&&m.track==marker.track
     &&if options.forward{m.frame<marker.frame}else{m.frame>marker.frame})
   .copied().collect();
  history.sort_by_key(|m|m.frame);
  if history.is_empty(){return false;}
  let reference=if options.forward{*history.last().unwrap()}else{history[0]};
  let mut tracked=api_marker_to_marker(marker);
  tracked.reference_clip=reference.clip;tracked.reference_frame=reference.frame;
  if history.len()>=2{
   let (a,b)=if options.forward{(history[history.len()-2],history[history.len()-1])}
             else{(history[1],history[0])};
   let dt=(b.frame-a.frame) as f32;
   if dt!=0.0{let k=(marker.frame-b.frame) as f32/dt;
    tracked.set_position([b.center[0]+(b.center[0]-a.center[0])*k,
                          b.center[1]+(b.center[1]-a.center[1])*k]);}}
  else{tracked.set_position(reference.center);}
  tracked.source=MarkerSource::Tracked;
  *marker=marker_to_api_marker(&tracked);
  self.add_marker(marker);true}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn tracks_forward(){let mut a=LibmvAutoTrack::new();
  a.add_marker(&LibmvMarker{frame:0,track:1,center:[0.0,0.0],..Default::default()});
  a.add_marker(&LibmvMarker{frame:1,track:1,center:[2.0,3.0],..Default::default()});
  let mut m=LibmvMarker{frame:2,track:1,..Default::default()};
  assert!(a.track_marker(&mut m,&LibmvTrackRegionOptions::default()));
  assert_eq!(m.center,[4.0,6.0]);assert_eq!(m.source,2);}}
