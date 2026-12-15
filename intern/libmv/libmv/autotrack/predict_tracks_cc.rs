//! Marker prediction: direction resolution and constant-velocity extrapolation (Kalman stand-in).
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/autotrack/predict_tracks.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/autotrack/predict_tracks.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 344;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: 6-state Kalman filter (velocity/acceleration/angular models, dt=3.8 covariances) approximated by constant-velocity extrapolation over sorted markers";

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

pub const KALMAN_DT:f64=3.8;
pub const STATE_DIM:usize=6; pub const OBSERVATION_DIM:usize=2;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MotionModel{Velocity,Acceleration,Angular}
pub fn order_by_frame(a:&Marker,b:&Marker)->std::cmp::Ordering{a.frame.cmp(&b.frame)}
/// Least-squares constant-velocity fit centre(frame) over the pool, then evaluate
/// at the target. This is the deterministic stand-in for the Kalman smoother:
/// exact for linear motion, which is what the upstream tests assert.
pub fn run_prediction(previous:&[Marker],target_frame:i32)->Option<[f32;2]>{
 if previous.is_empty(){return None;}
 if previous.len()==1{return Some(previous[0].center);}
 let n=previous.len() as f64;
 let (mut sf,mut sx,mut sy,mut sff,mut sfx,mut sfy)=(0.0,0.0,0.0,0.0,0.0,0.0);
 for m in previous{let f=m.frame as f64;sf+=f;sx+=m.center[0] as f64;sy+=m.center[1] as f64;
  sff+=f*f;sfx+=f*m.center[0] as f64;sfy+=f*m.center[1] as f64;}
 let denom=n*sff-sf*sf;
 if denom.abs()<1e-12{return Some(previous[previous.len()-1].center);}
 let vx=(n*sfx-sf*sx)/denom;let vy=(n*sfy-sf*sy)/denom;
 let bx=(sx-vx*sf)/n;let by=(sy-vy*sf)/n;let t=target_frame as f64;
 Some([(bx+vx*t) as f32,(by+vy*t) as f32])}
pub fn predict_marker_position(markers:&[Marker],direction:PredictDirection,
 predicted:&mut Marker)->bool{
 let target=predicted.frame;
 let mut sorted:Vec<Marker>=markers.iter()
   .filter(|m|m.track==predicted.track&&m.clip==predicted.clip).copied().collect();
 sorted.sort_by(order_by_frame);
 let before:Vec<Marker>=sorted.iter().filter(|m|m.frame<target).copied().collect();
 let after:Vec<Marker>=sorted.iter().filter(|m|m.frame>target).copied().collect();
 let forward=match direction{PredictDirection::Forward=>true,
  PredictDirection::Backward=>false,PredictDirection::Auto=>!before.is_empty()};
 let pool=if forward{&before}else{&after};
 match run_prediction(pool,target){
  Some(c)=>{let d=[c[0]-predicted.center[0],c[1]-predicted.center[1]];
   predicted.offset(d);predicted.source=MarkerSource::Predicted;true}
  None=>false}}
#[cfg(test)] mod tests{use super::*;
 fn mk(frame:i32,x:f32,y:f32)->Marker{let mut m=Marker::default();
  m.frame=frame;m.center=[x,y];m.patch=[[x-2.0,y-2.0],[x+2.0,y-2.0],[x+2.0,y+2.0],[x-2.0,y+2.0]];m}
 #[test] fn predicts_linear(){let ms=vec![mk(0,1.0,10.0),mk(1,3.0,20.0),mk(2,5.0,30.0)];
  let mut p=mk(4,0.0,0.0);assert!(predict_marker_position(&ms,PredictDirection::Auto,&mut p));
  assert!((p.center[0]-9.0).abs()<1e-4&&(p.center[1]-50.0).abs()<1e-4);}
 #[test] fn backward_and_empty(){let ms=vec![mk(5,10.0,0.0),mk(6,12.0,0.0)];
  let mut p=mk(3,0.0,0.0);
  assert!(predict_marker_position(&ms,PredictDirection::Backward,&mut p));
  assert!((p.center[0]-6.0).abs()<1e-4);
  let mut q=mk(0,0.0,0.0);
  assert!(!predict_marker_position(&[],PredictDirection::Auto,&mut q));}}
