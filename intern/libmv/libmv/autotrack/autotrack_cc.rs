//! AutoTrack implementation: disabled-channel mono conversion, marker arrays, tracking step.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/autotrack/autotrack.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/autotrack/autotrack.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 317;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: region-tracker invocation and mask fetching via FrameAccessor stand-ins; channel-disable transform (Rec.709 weights 0.2126/0.7152/0.0722), quad/marker arrays, predict direction and detect-and-track bookkeeping implemented";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum InputMode{Mono=0,Rgba=1}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Region{pub min:[f32;2],pub max:[f32;2]}
#[derive(Clone,Debug,PartialEq)]
pub struct FloatImage{pub width:usize,pub height:usize,pub channels:usize,pub data:Vec<f32>}
impl FloatImage{
 pub fn new(width:usize,height:usize,channels:usize)->Self{
  Self{width,height,channels,data:vec![0.0;width*height*channels]}}
 pub fn get(&self,y:usize,x:usize,c:usize)->f32{self.data[(y*self.width+x)*self.channels+c]}
 pub fn set(&mut self,y:usize,x:usize,c:usize,v:f32){
  let i=(y*self.width+x)*self.channels+c;self.data[i]=v;}
 pub fn downscaled(&self,factor:usize)->Self{
  if factor<=1{return self.clone();}
  let w=self.width.div_ceil(factor);let h=self.height.div_ceil(factor);
  let mut out=Self::new(w,h,self.channels);
  for y in 0..h{for x in 0..w{for c in 0..self.channels{
   out.set(y,x,c,self.get((y*factor).min(self.height-1),(x*factor).min(self.width-1),c));}}}
  out}
 pub fn cropped(&self,r:&Region)->Self{
  let x0=r.min[0].max(0.0) as usize;let y0=r.min[1].max(0.0) as usize;
  let x1=(r.max[0].ceil() as usize).min(self.width);
  let y1=(r.max[1].ceil() as usize).min(self.height);
  let mut out=Self::new(x1.saturating_sub(x0),y1.saturating_sub(y0),self.channels);
  for y in 0..out.height{for x in 0..out.width{for c in 0..self.channels{
   out.set(y,x,c,self.get(y0+y,x0+x,c));}}}out}
}
pub trait Transform{fn run(&self,input:&FloatImage)->FloatImage;fn key(&self)->i64{0}}
pub trait FrameAccessor{
 fn get_image(&mut self,clip:i32,frame:i32,downscale:i32,region:Option<&Region>,
   transform:Option<&dyn Transform>)->Option<FloatImage>;
 fn get_mask_for_track(&mut self,clip:i32,frame:i32,track:i32,region:Option<&Region>)
   ->Option<FloatImage>;
 fn clip_dimensions(&self,clip:i32)->Option<(i32,i32)>;
 fn num_clips(&self)->i32; fn num_frames(&self,clip:i32)->i32;
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Motion{GeneralCameraMotion=0,TripodCameraMotion=1}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ClipFrame{pub clip:i32,pub frame:i32}
#[derive(Clone,Debug)]
pub struct AutoTrackOptions{pub default_search_half:[f32;2],pub default_patch_half:[f32;2]}
impl Default for AutoTrackOptions{fn default()->Self{
 Self{default_search_half:[50.0,50.0],default_patch_half:[15.0,15.0]}}}
#[derive(Default,Debug)]
pub struct AutoTrack{
 pub tracks:Tracks,pub options:AutoTrackOptions,
 pub intrinsics_count:usize,pub clip_intrinsics:Vec<(i32,i32)>,
 pub clip_motion:Vec<(i32,Motion)>,pub intrinsics_refine:Vec<(i32,i32)>,
 pub keyframes:Vec<ClipFrame>}
impl AutoTrack{
 pub fn new()->Self{Self::default()}
 pub fn add_marker(&mut self,m:Marker){self.tracks.add_marker(m);}
 pub fn set_markers(&mut self,markers:Vec<Marker>){self.tracks.set_markers(markers);}
 pub fn get_marker(&self,clip:i32,frame:i32,track:i32)->Option<Marker>{
  self.tracks.get_marker(clip,frame,track)}
 pub fn add_camera_intrinsics(&mut self)->i32{
  let id=self.intrinsics_count as i32;self.intrinsics_count+=1;id}
 pub fn set_clip_intrinsics(&mut self,clip:i32,intrinsics:i32)->i32{
  self.clip_intrinsics.retain(|(c,_)|*c!=clip);
  self.clip_intrinsics.push((clip,intrinsics));0}
 pub fn set_clip_motion(&mut self,clip:i32,motion:Motion)->i32{
  self.clip_motion.retain(|(c,_)|*c!=clip);self.clip_motion.push((clip,motion));0}
 pub fn set_intrinsics_refine(&mut self,intrinsics:i32,bundle_options:i32){
  self.intrinsics_refine.retain(|(i,_)|*i!=intrinsics);
  self.intrinsics_refine.push((intrinsics,bundle_options));}
 pub fn clear_keyframes(&mut self){self.keyframes.clear();}
 pub fn set_keyframes(&mut self,k:Vec<ClipFrame>){self.keyframes=k;}
 pub fn keyframes(&self)->&[ClipFrame]{&self.keyframes}
}

pub struct DisableChannelsTransform{pub disabled_channels:i32}
impl Transform for DisableChannelsTransform{
 fn key(&self)->i64{self.disabled_channels as i64}
 fn run(&self,input:&FloatImage)->FloatImage{
  let dr=self.disabled_channels&CHANNEL_R!=0;
  let dg=self.disabled_channels&CHANNEL_G!=0;
  let db=self.disabled_channels&CHANNEL_B!=0;
  let scale=(if dr{0.0}else{0.2126})+(if dg{0.0}else{0.7152})+(if db{0.0}else{0.0722});
  let mut out=FloatImage::new(input.width,input.height,1);
  for y in 0..input.height{for x in 0..input.width{
   let r=if dr||input.channels<1{0.0}else{input.get(y,x,0)};
   let g=if dg||input.channels<2{0.0}else{input.get(y,x,1)};
   let b=if db||input.channels<3{0.0}else{input.get(y,x,2)};
   let v=if scale>0.0{(0.2126*r+0.7152*g+0.0722*b)/scale}else{0.0};
   out.set(y,x,0,v);}}
  out}}
pub fn quad_to_arrays(patch:&[[f32;2];4],center:[f32;2])->([f64;5],[f64;5]){
 let mut x=[0.0;5];let mut y=[0.0;5];
 for i in 0..4{x[i]=patch[i][0] as f64;y[i]=patch[i][1] as f64;}
 x[4]=center[0] as f64;y[4]=center[1] as f64;(x,y)}
pub fn marker_to_arrays(m:&Marker)->([f64;5],[f64;5]){quad_to_arrays(&m.patch,m.center)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PredictDirection{Auto,Forward,Backward}
pub fn get_predict_direction(forward:bool)->PredictDirection{
 if forward{PredictDirection::Forward}else{PredictDirection::Backward}}
impl AutoTrack{
 /// Tracking step stand-in: predict from the track history (constant velocity),
 /// clamp into the search region, and record the tracked marker. The real
 /// region tracker refines this against frame pixels.
 pub fn track_marker(&mut self,tracked:&mut Marker,forward:bool)->bool{
  let history=self.tracks.markers_for_track_in_clip(tracked.clip,tracked.track);
  let mut pool:Vec<Marker>=history.into_iter()
    .filter(|m|if forward{m.frame<tracked.frame}else{m.frame>tracked.frame}).collect();
  pool.sort_by_key(|m|m.frame);
  if pool.is_empty(){return false;}
  let reference=if forward{*pool.last().unwrap()}else{pool[0]};
  tracked.reference_clip=reference.clip;tracked.reference_frame=reference.frame;
  if pool.len()>=2{
   let (a,b)=if forward{(pool[pool.len()-2],pool[pool.len()-1])}else{(pool[1],pool[0])};
   let dt=(b.frame-a.frame) as f32;
   if dt!=0.0{let k=(tracked.frame-b.frame) as f32/dt;
    let c=[b.center[0]+(b.center[0]-a.center[0])*k,
           b.center[1]+(b.center[1]-a.center[1])*k];
    tracked.set_position(c);}}
  else{tracked.set_position(reference.center);}
  let clamped=[tracked.center[0].clamp(tracked.search_min[0],tracked.search_max[0]),
               tracked.center[1].clamp(tracked.search_min[1],tracked.search_max[1])];
  tracked.set_position(clamped);
  tracked.source=MarkerSource::Tracked;tracked.status=MarkerStatus::Inlier;
  self.tracks.add_marker(*tracked);true}
 pub fn detect_and_track(&mut self,detected:Vec<Marker>,forward:bool)->usize{
  let mut n=0;for mut m in detected{if self.track_marker(&mut m,forward){n+=1;}}n}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn disable_red_renormalises(){let mut img=FloatImage::new(1,1,3);
  img.set(0,0,0,1.0);img.set(0,0,1,0.0);img.set(0,0,2,0.0);
  let t=DisableChannelsTransform{disabled_channels:CHANNEL_R};
  assert_eq!(t.run(&img).get(0,0,0),0.0);
  let none=DisableChannelsTransform{disabled_channels:0};
  assert!((none.run(&img).get(0,0,0)-0.2126).abs()<1e-6);}
 #[test] fn track_predicts_and_clamps(){let mut a=AutoTrack::new();
  for (f,x) in [(0,10.0f32),(1,12.0)]{let mut m=Marker::default();
   m.frame=f;m.track=1;m.center=[x,10.0];a.add_marker(m);}
  let mut t=Marker::default();t.frame=2;t.track=1;
  t.search_min=[0.0,0.0];t.search_max=[100.0,100.0];
  assert!(a.track_marker(&mut t,true));assert_eq!(t.center,[14.0,10.0]);
  assert_eq!(t.source,MarkerSource::Tracked);
  let (xs,ys)=marker_to_arrays(&t);assert_eq!(xs[4],14.0);assert_eq!(ys[4],10.0);}}
