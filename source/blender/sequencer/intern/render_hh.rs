//! Rust conversion of upstream Blender file `source/blender/sequencer/intern/render.hh` (commit 7d892b4e).
//! Self-contained stand-in types; no upstream code copied.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/render.hh";
pub const ORIGINAL_LINES: u32 = 101;
pub const STATUS: &str = "written";

pub const SEQ_SELECT:u32=1<<0; pub const SEQ_LEFTSEL:u32=1<<1; pub const SEQ_RIGHTSEL:u32=1<<2;
pub const SEQ_DEINTERLACE:u32=1<<4; pub const SEQ_MUTE:u32=1<<5; pub const SEQ_REVERSE_FRAMES:u32=1<<7;
pub const SEQ_FLIPX:u32=1<<11; pub const SEQ_FLIPY:u32=1<<12; pub const SEQ_MAKE_FLOAT:u32=1<<13;
pub const SEQ_LOCK:u32=1<<14; pub const SEQ_USE_PROXY:u32=1<<15; pub const SEQ_AUTO_PLAYBACK_RATE:u32=1<<17;
pub const SEQ_SINGLE_FRAME_CONTENT:u32=1<<18; pub const SEQ_SHOW_RETIMING:u32=1<<19;
pub const SEQ_MULTIPLY_ALPHA:u32=1<<21; pub const SEQ_USE_VIEWS:u32=1<<29; pub const SEQ_SCENE_STRIPS:u32=1<<30;
pub const STRIP_ALLSEL:u32=SEQ_SELECT|SEQ_LEFTSEL|SEQ_RIGHTSEL;
pub const SEQ_CHANNEL_LOCK:u32=1<<0; pub const SEQ_CHANNEL_MUTE:u32=1<<1;
pub const MAX_CHANNELS:i32=128;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] #[repr(u32)]
pub enum StripType{Image=0,Meta=1,Scene=2,Movie=3,Sound=4,SoundHd=5,MovieClip=6,Mask=7,Cross=8,Add=9,
 Sub=10,AlphaOver=11,AlphaUnder=12,GamCross=13,Mul=14,OverDropRemoved=15,Compositor=16,Wipe=25,Glow=26,
 TransformLegacy=27,Color=28,Speed=29,Multicam=30,Adjustment=31,GaussianBlur=40,Text=41,ColorMix=42}
impl StripType{
 pub fn from_u32(v:u32)->Option<Self>{use StripType::*;Some(match v{0=>Image,1=>Meta,2=>Scene,3=>Movie,
  4=>Sound,5=>SoundHd,6=>MovieClip,7=>Mask,8=>Cross,9=>Add,10=>Sub,11=>AlphaOver,12=>AlphaUnder,
  13=>GamCross,14=>Mul,15=>OverDropRemoved,16=>Compositor,25=>Wipe,26=>Glow,27=>TransformLegacy,
  28=>Color,29=>Speed,30=>Multicam,31=>Adjustment,40=>GaussianBlur,41=>Text,42=>ColorMix,_=>return None})}
 pub fn is_effect(self)->bool{!matches!(self,StripType::Image|StripType::Meta|StripType::Scene|
  StripType::Movie|StripType::Sound|StripType::SoundHd|StripType::MovieClip|StripType::Mask)}
 pub fn has_path(self)->bool{matches!(self,StripType::Movie|StripType::Image|StripType::Sound|StripType::SoundHd)}
 pub fn generates_image(self)->bool{self!=StripType::Sound&&self!=StripType::SoundHd}
}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct RetimingKey{pub strip_frame_index:f64,pub flag:u32,
 pub retiming_factor:f32,pub original_strip_frame_index:f64,pub original_retiming_factor:f32}
impl RetimingKey{pub fn new(frame:f64,factor:f32)->Self{Self{strip_frame_index:frame,flag:0,
 retiming_factor:factor,original_strip_frame_index:frame,original_retiming_factor:factor}}}
#[derive(Clone,Debug,PartialEq)] pub struct Modifier{pub name:String,pub kind:i32,pub muted:bool,pub value:f32}
#[derive(Clone,Debug)]
pub struct Strip{pub id:usize,pub name:String,pub flag:u32,pub ty:StripType,pub len:i32,pub start:f32,
 pub startofs:f32,pub endofs:f32,pub channel:i32,pub startdisp:i32,pub enddisp:i32,pub sat:f32,pub mul:f32,
 pub volume:f32,pub pan:f32,pub strobe:f32,pub speed_factor:f32,pub media_playback_rate:f32,
 pub anim_startofs:i32,pub anim_endofs:i32,pub blend_mode:u32,pub blend_opacity:f32,pub alpha_mode:u8,
 pub input1:Option<usize>,pub input2:Option<usize>,pub children:Vec<Strip>,pub connections:Vec<usize>,
 pub retiming_keys:Vec<RetimingKey>,pub modifiers:Vec<Modifier>,pub filepath:String,pub dirpath:String,
 pub elems:Vec<String>,pub sound_offset:f32,pub sound_len:Option<i32>,pub scene_id:Option<usize>,
 pub scene_sfra:Option<i32>,pub view_layer:String,pub multicam_source:i32,pub streamindex:i32,
 pub color:[f32;4],pub text:String,pub effect_fader:f32,pub offset:[f32;2],pub scale:[f32;2],
 pub rotation:f32,pub crop:[i32;4],pub source_size:[i32;2],pub use_crop:bool,pub use_transform:bool,
 pub proxy_size:u16,pub session_uid:u64,pub flagged_for_removal:bool}
impl Strip{
 pub fn new(id:usize,name:&str,ty:StripType,start:f32,channel:i32,len:i32)->Self{Self{id,
  name:name.to_string(),flag:0,ty,len,start,startofs:0.0,endofs:0.0,channel:channel.clamp(1,MAX_CHANNELS),
  startdisp:start as i32,enddisp:start as i32+len,sat:1.0,mul:1.0,volume:1.0,pan:0.0,strobe:1.0,
  speed_factor:1.0,media_playback_rate:0.0,anim_startofs:0,anim_endofs:0,blend_mode:11,blend_opacity:100.0,
  alpha_mode:0,input1:None,input2:None,children:Vec::new(),connections:Vec::new(),retiming_keys:Vec::new(),
  modifiers:Vec::new(),filepath:String::new(),dirpath:String::new(),elems:Vec::new(),sound_offset:0.0,
  sound_len:None,scene_id:None,scene_sfra:None,view_layer:String::new(),multicam_source:0,streamindex:0,
  color:[0.0,0.0,0.0,1.0],text:String::new(),effect_fader:0.0,offset:[0.0,0.0],scale:[1.0,1.0],
  rotation:0.0,crop:[0;4],source_size:[0,0],use_crop:false,use_transform:false,proxy_size:0,
  session_uid:0,flagged_for_removal:false}}
 pub fn is_effect(&self)->bool{self.ty.is_effect()}
 pub fn effect_num_inputs(&self)->usize{if !self.is_effect(){0}
  else if matches!(self.ty,StripType::Color|StripType::Text){0}
  else if matches!(self.ty,StripType::Glow|StripType::GaussianBlur|StripType::Speed|StripType::Adjustment
   |StripType::Multicam|StripType::Compositor){1}else{2}}
 pub fn content_start(&self)->f32{self.start}
 pub fn source_duration(&self)->i32{if matches!(self.ty,StripType::Image)&&self.flag&SEQ_SINGLE_FRAME_CONTENT!=0{1}else{self.len}}
 pub fn content_duration(&self)->i32{let d=self.source_duration() as f32;
  let r=if self.speed_factor>0.0{d/self.speed_factor}else{d};r.round() as i32}
 pub fn content_end(&self)->f32{self.start+self.content_duration() as f32}
 pub fn left_handle(&self)->i32{if self.is_effect(){self.startdisp}else{(self.start+self.startofs).round() as i32}}
 pub fn right_handle(&self)->i32{if self.is_effect(){self.enddisp}
  else{(self.start+self.content_duration() as f32-self.endofs).round() as i32}}
 pub fn end_offset(&self)->f32{self.endofs}
 pub fn set_end_offset(&mut self,v:f32){self.endofs=v;}
 pub fn channel_set(&mut self,ch:i32){self.channel=ch.clamp(1,MAX_CHANNELS);}
 pub fn intersects_frame(&self,frame:i32)->bool{frame>=self.left_handle()&&frame<self.right_handle()}
 pub fn source_playback_rate_factor(&self,scene_fps:f32)->f32{
  if self.flag&SEQ_AUTO_PLAYBACK_RATE!=0&&self.media_playback_rate>0.0&&scene_fps>0.0{
   self.media_playback_rate/scene_fps}else{1.0}}
 pub fn selected(&self)->bool{self.flag&SEQ_SELECT!=0}
 pub fn muted(&self)->bool{self.flag&SEQ_MUTE!=0}
 pub fn locked(&self)->bool{self.flag&SEQ_LOCK!=0}
}
#[derive(Clone,Debug)] pub struct Scene{pub fps:f32,pub width:i32,pub height:i32,pub cfra:i32,
 pub sfra:i32,pub efra:i32,pub render_scale:i16,pub sequencer_space:String}
impl Default for Scene{fn default()->Self{Self{fps:24.0,width:1920,height:1080,cfra:1,sfra:1,efra:250,
 render_scale:100,sequencer_space:String::new()}}}
#[derive(Clone,Debug)] pub struct Channel{pub index:i32,pub name:String,pub flag:u32}
impl Channel{pub fn new(index:i32)->Self{Self{index,name:String::new(),flag:0}}
 pub fn is_locked(&self)->bool{self.flag&SEQ_CHANNEL_LOCK!=0}
 pub fn is_muted(&self)->bool{self.flag&SEQ_CHANNEL_MUTE!=0}}
pub fn find_strip<'a>(strips:&'a [Strip],id:usize)->Option<&'a Strip>{strips.iter().find(|s|s.id==id)}
pub fn find_strip_mut<'a>(strips:&'a mut [Strip],id:usize)->Option<&'a mut Strip>{strips.iter_mut().find(|s|s.id==id)}

//! Render-state, screen-quad and result types for sequencer rendering.
use std::collections::HashSet;
/// Recursion guard while rendering one frame: a scene/strip already in
/// progress must not be entered again.
#[derive(Clone,Debug,Default)]
pub struct SeqRenderState{pub scenes_in_progress:HashSet<usize>,
 pub strips_in_progress:HashSet<usize>,pub is_current_frame:bool}
impl SeqRenderState{
 pub fn new(is_current_frame:bool)->Self{Self{is_current_frame,..Default::default()}}
 /// Returns false when the scene is already being rendered (recursion).
 pub fn enter_scene(&mut self,id:usize)->bool{self.scenes_in_progress.insert(id)}
 pub fn leave_scene(&mut self,id:usize){self.scenes_in_progress.remove(&id);}
 pub fn enter_strip(&mut self,id:usize)->bool{self.strips_in_progress.insert(id)}
 pub fn leave_strip(&mut self,id:usize){self.strips_in_progress.remove(&id);}
 pub fn is_idle(&self)->bool{self.scenes_in_progress.is_empty()&&self.strips_in_progress.is_empty()}
}
/// Strip corners in screen pixel space; not axis-aligned under rotation.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct StripScreenQuad{pub v0:[f32;2],pub v1:[f32;2],pub v2:[f32;2],pub v3:[f32;2]}
impl StripScreenQuad{
 pub fn new(v0:[f32;2],v1:[f32;2],v2:[f32;2],v3:[f32;2])->Self{Self{v0,v1,v2,v3}}
 pub fn rect(x:f32,y:f32,w:f32,h:f32)->Self{Self::new([x,y],[x+w,y],[x+w,y+h],[x,y+h])}
 pub fn empty()->Self{Self::rect(0.0,0.0,0.0,0.0)}
 pub fn is_empty(&self)->bool{self.v0==self.v1&&self.v2==self.v3&&self.v0==self.v2}
 pub fn corners(&self)->[[f32;2];4]{[self.v0,self.v1,self.v2,self.v3]}
 pub fn bounds(&self)->([f32;2],[f32;2]){let mut lo=self.v0;let mut hi=self.v0;
  for c in self.corners(){lo=[lo[0].min(c[0]),lo[1].min(c[1])];hi=[hi[0].max(c[0]),hi[1].max(c[1])];}(lo,hi)}
 pub fn area(&self)->f32{let c=self.corners();let mut a=0.0;
  for i in 0..4{let p=c[i];let q=c[(i+1)%4];a+=p[0]*q[1]-q[0]*p[1];}(a*0.5).abs()}
 pub fn translated(&self,d:[f32;2])->Self{let m=|p:[f32;2]|[p[0]+d[0],p[1]+d[1]];
  Self::new(m(self.v0),m(self.v1),m(self.v2),m(self.v3))}
 pub fn covers(&self,w:f32,h:f32)->bool{let(lo,hi)=self.bounds();
  lo[0]<=0.0&&lo[1]<=0.0&&hi[0]>=w&&hi[1]>=h}
}
/// Minimal owned RGBA float image standing in for an image buffer.
#[derive(Clone,Debug,PartialEq)]
pub struct Image{pub width:i32,pub height:i32,pub channels:usize,pub pixels:Vec<f32>,
 pub colorspace:String,pub is_float:bool}
impl Image{
 pub fn new(width:i32,height:i32)->Self{let n=(width.max(0)*height.max(0)) as usize;
  Self{width,height,channels:4,pixels:vec![0.0;n*4],colorspace:String::new(),is_float:true}}
 pub fn solid(width:i32,height:i32,rgba:[f32;4])->Self{let mut im=Self::new(width,height);
  for px in im.pixels.chunks_exact_mut(4){px.copy_from_slice(&rgba);}im}
 pub fn pixel(&self,x:i32,y:i32)->Option<[f32;4]>{if x<0||y<0||x>=self.width||y>=self.height{return None;}
  let i=((y*self.width+x) as usize)*self.channels;
  Some([self.pixels[i],*self.pixels.get(i+1).unwrap_or(&0.0),
        *self.pixels.get(i+2).unwrap_or(&0.0),*self.pixels.get(i+3).unwrap_or(&1.0)])}
 pub fn is_opaque(&self)->bool{self.channels>=4&&
  self.pixels.chunks_exact(self.channels.max(1)).all(|p|p[3]>=0.999)}
}
/// Result of rendering a strip.
#[derive(Clone,Debug,Default)]
pub struct SeqResult{pub image:Option<Image>,pub translation:[f32;2],
 pub is_opaque_before_transform:bool}
impl SeqResult{
 pub fn invalid()->Self{Self::default()}
 pub fn from_image(image:Image)->Self{let op=image.is_opaque();
  Self{image:Some(image),translation:[0.0,0.0],is_opaque_before_transform:op}}
 pub fn is_valid(&self)->bool{self.image.is_some()}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn recursion_guard(){let mut s=SeqRenderState::new(true);
  assert!(s.enter_scene(3));assert!(!s.enter_scene(3));s.leave_scene(3);assert!(s.is_idle());}
 #[test] fn quad_math(){let q=StripScreenQuad::rect(0.0,0.0,10.0,4.0);
  assert!(!q.is_empty());assert_eq!(q.area(),40.0);assert!(q.covers(10.0,4.0));
  assert!(StripScreenQuad::empty().is_empty());}
 #[test] fn result_validity(){assert!(!SeqResult::invalid().is_valid());
  assert!(SeqResult::from_image(Image::solid(2,2,[0.0,0.0,0.0,1.0])).is_opaque_before_transform);}
}
