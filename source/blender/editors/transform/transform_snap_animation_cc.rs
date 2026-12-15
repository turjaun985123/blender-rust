//! Rust equivalent of upstream `source/blender/editors/transform/transform_snap_animation.cc` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_snap_animation.cc";
pub const ORIGINAL_LINES: u32 = 189;
pub const STATUS: &str = "written-partial: marker list and NLA remap are stand-in closures/values";

pub mod snap_mode{pub const TO_FRAME:u32=1<<0;pub const TO_SECOND:u32=1<<1;pub const TO_MARKERS:u32=1<<2;pub const TO_KEYS:u32=1<<3;pub const TO_STRIPS:u32=1<<4;}
pub const SCE_SNAP_ABS_TIME_STEP:u16=1<<5; pub const MOD_SNAP_INVERT:u32=2;
#[derive(Clone,Debug)] pub struct Scene{pub fps:f32,pub markers:Vec<f32>}
impl Default for Scene{fn default()->Self{Self{fps:24.0,markers:Vec::new()}}}
#[derive(Clone,Debug,Default)] pub struct TransSnap{pub flag:u16,pub mode:u32,pub snap_source:[f32;3],pub snap_target:[f32;3]}
#[derive(Clone,Debug,Default)] pub struct TransData{pub loc:[f32;3],pub iloc:[f32;3],pub nla_offset:f32,pub nla_scale:f32}
impl TransData{pub fn new(x:f32)->Self{Self{loc:[x,0.0,0.0],iloc:[x,0.0,0.0],nla_offset:0.0,nla_scale:1.0}}
 fn map(&self,v:f32)->f32{if self.nla_scale!=0.0{(v-self.nla_offset)/self.nla_scale}else{v}}
 fn unmap(&self,v:f32)->f32{v*self.nla_scale+self.nla_offset}}
#[derive(Clone,Debug,Default)] pub struct TransInfo{pub scene:Scene,pub tsnap:TransSnap,pub modifiers:u32,pub values_final:Vec<f32>}
pub fn nearest_marker_time(markers:&[f32],time:f32)->f32{
 markers.iter().copied().min_by(|a,b|(a-time).abs().partial_cmp(&(b-time).abs()).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(time)}
/// Snap a frame value: relative delta rounding, or absolute when the flag asks.
pub fn snap_frame_transform(t:&TransInfo,mode:u32,val_initial:f32,val_final:f32)->f32{
 let abs=t.tsnap.flag&SCE_SNAP_ABS_TIME_STEP!=0;let fps=t.scene.fps.max(1.0);
 if mode&snap_mode::TO_FRAME!=0{if abs{val_final.round()}else{val_initial+(val_final-val_initial+0.5).floor()}}
 else if mode&snap_mode::TO_SECOND!=0{if abs{(val_final/fps).round()*fps}
   else{val_initial+(((val_final-val_initial)/fps+0.5).floor()*fps)}}
 else if mode&snap_mode::TO_MARKERS!=0{nearest_marker_time(&t.scene.markers,val_final)}
 else{val_final}}
pub fn transform_snap_anim_flush_data_ex(t:&TransInfo,td:&TransData,val:f32,mode:u32)->f32{
 let mapped=td.map(val);let initial=td.map(td.iloc[0]);td.unmap(snap_frame_transform(t,mode,initial,mapped))}
pub fn transform_snap_anim_flush_data(t:&TransInfo,td:&TransData,mode:u32)->f32{
 transform_snap_anim_flush_data_ex(t,td,td.loc[0],mode)}
pub fn invert_snap(mode:&mut u32){
 if *mode&snap_mode::TO_FRAME!=0{*mode=(*mode&!snap_mode::TO_FRAME)|snap_mode::TO_SECOND;}
 else if *mode&snap_mode::TO_SECOND!=0{*mode=(*mode&!snap_mode::TO_SECOND)|snap_mode::TO_FRAME;}}
/// Apply candidate translation through the (stand-in) transform matrix step.
pub fn nla_transform_apply(t:&mut TransInfo,vec:&[f32],ival:[f32;2])->[f32;2]{
 let prev=t.values_final.clone();let n=vec.len().min(t.values_final.len());
 t.values_final[..n].copy_from_slice(&vec[..n]);
 let out=[ival[0]+vec.first().copied().unwrap_or(0.0),ival[1]+vec.get(1).copied().unwrap_or(0.0)];
 t.values_final=prev;out}
pub fn transform_snap_nla_calc(t:&mut TransInfo,data:&[TransData],vec:&[f32])->bool{
 let mut mode=t.tsnap.mode;if t.modifiers&MOD_SNAP_INVERT!=0{invert_snap(&mut mode);}
 let mut best_dist=f32::MAX;let mut best_source=[0.0;2];let mut best_target=[0.0;2];let mut found=false;
 for td in data{let source=[td.iloc[0],td.iloc[1]];let mut target=nla_transform_apply(t,vec,source);
  target[0]=transform_snap_anim_flush_data_ex(t,td,target[0],mode);
  let dist=(target[0]-source[0]).abs();
  if dist<best_dist||(dist==0.0&&!found){if dist!=0.0{best_dist=dist;}best_source=source;best_target=target;found=true;}}
 t.tsnap.snap_source=[best_source[0],best_source[1],0.0];
 t.tsnap.snap_target=[best_target[0],best_target[1],0.0];found}
#[cfg(test)] mod tests{use super::*;
 #[test] fn frame_relative(){let t=TransInfo::default();assert_eq!(snap_frame_transform(&t,snap_mode::TO_FRAME,10.0,12.6),13.0);}
 #[test] fn second_absolute(){let mut t=TransInfo::default();t.tsnap.flag=SCE_SNAP_ABS_TIME_STEP;
  assert_eq!(snap_frame_transform(&t,snap_mode::TO_SECOND,0.0,30.0),24.0);}
 #[test] fn invert_swaps(){let mut m=snap_mode::TO_FRAME;invert_snap(&mut m);assert_eq!(m,snap_mode::TO_SECOND);}
 #[test] fn marker_nearest(){assert_eq!(nearest_marker_time(&[1.0,10.0,20.0],12.0),10.0);}}
