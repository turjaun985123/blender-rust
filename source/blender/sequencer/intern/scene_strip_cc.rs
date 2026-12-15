//! Rust conversion of upstream Blender file `source/blender/sequencer/intern/scene_strip.cc` (commit 7d892b4e).
//! Self-contained stand-in types; no upstream code copied.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/scene_strip.cc";
pub const ORIGINAL_LINES: u32 = 99;
pub const STATUS: &str = "written-partial: depsgraph/scene evaluation and annotation handling omitted; strip query and range math implemented";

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

//! Scene-strip time synchronisation: pick the topmost visible scene strip at
//! the current frame and derive the playback range from it.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ScenePlaybackRange{pub start_frame:i32,pub end_frame:i32}
pub fn render_is_muted(channels:&[Channel],strip:&Strip)->bool{
 strip.muted()||channels.iter().any(|c|c.index==strip.channel&&c.is_muted())}
/// Strips visible at `frame`, recursing into meta strips.
pub fn query_strips_recursive_at_frame<'a>(strips:&'a [Strip],frame:i32)->Vec<&'a Strip>{
 let mut out=Vec::new();
 for s in strips{if s.intersects_frame(frame){
  if s.ty==StripType::Meta{out.extend(query_strips_recursive_at_frame(&s.children,frame));}
  out.push(s);}}out}
/// Frame index inside strip content for a timeline frame (no retiming here).
pub fn give_frame_index(strip:&Strip,timeline_frame:f32)->f32{
 let sta=strip.content_start();let end=if strip.is_effect(){strip.right_handle() as f32}
  else{strip.content_end()-1.0};
 if end<sta{return -1.0;}
 let idx=if strip.flag&SEQ_REVERSE_FRAMES!=0{end-timeline_frame}else{timeline_frame-sta};
 idx.max(0.0).min((strip.source_duration()-1).max(0) as f32)}
/// Topmost non-effect, non-sound, unmuted scene strip at the current frame.
pub fn scene_strip_for_time_sync_get<'a>(strips:&'a [Strip],channels:&[Channel],
 cfra:i32)->Option<&'a Strip>{
 let mut q:Vec<&Strip>=query_strips_recursive_at_frame(strips,cfra).into_iter()
  .filter(|s|!s.is_effect()&&s.ty!=StripType::Sound&&!render_is_muted(channels,s)).collect();
 q.sort_by(|a,b|b.channel.cmp(&a.channel));
 q.into_iter().find(|s|s.ty==StripType::Scene)}
pub fn scene_strip_frame_range_get(strips:&[Strip],channels:&[Channel],cfra:i32)
 ->Option<ScenePlaybackRange>{
 let s=scene_strip_for_time_sync_get(strips,channels,cfra)?;
 let sfra=s.scene_sfra?;s.scene_id?;
 // Right handle is exclusive: last visible frame is right_handle-1.
 let mut start=give_frame_index(s,s.left_handle() as f32)+sfra as f32+s.anim_startofs as f32;
 let mut end=give_frame_index(s,(s.right_handle()-1) as f32)+sfra as f32+s.anim_startofs as f32;
 if start>end{std::mem::swap(&mut start,&mut end);} // reversed strip time
 Some(ScenePlaybackRange{start_frame:start as i32,end_frame:end as i32})}
/// Strip range when preview-range is off and the editing opts in, else the
/// scene's own playback range.
pub fn scene_playback_range_get(scene:&Scene,strips:&[Strip],channels:&[Channel],
 preview_range:bool,use_scene_strip_range:bool)->ScenePlaybackRange{
 if !preview_range&&use_scene_strip_range{
  if let Some(r)=scene_strip_frame_range_get(strips,channels,scene.cfra){return r;}}
 ScenePlaybackRange{start_frame:scene.sfra,end_frame:scene.efra}}
#[cfg(test)] mod tests{use super::*;
 fn scene_strip()->Strip{let mut s=Strip::new(1,"Scene",StripType::Scene,10.0,2,100);
  s.scene_id=Some(7);s.scene_sfra=Some(1);s}
 #[test] fn topmost_scene_wins(){let mut low=scene_strip();low.channel=1;low.id=2;
  let strips=vec![low,scene_strip()];
  assert_eq!(scene_strip_for_time_sync_get(&strips,&[],20).map(|s|s.id),Some(1));}
 #[test] fn muted_scene_ignored(){let mut s=scene_strip();s.flag|=SEQ_MUTE;
  assert!(scene_strip_for_time_sync_get(&[s],&[],20).is_none());}
 #[test] fn range_math(){let r=scene_strip_frame_range_get(&[scene_strip()],&[],20).unwrap();
  assert_eq!(r.start_frame,1);assert_eq!(r.end_frame,100);}
 #[test] fn fallback_range(){let sc=Scene::default();
  assert_eq!(scene_playback_range_get(&sc,&[],&[],false,true).end_frame,250);}
}
