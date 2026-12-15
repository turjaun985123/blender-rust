//! Rust conversion of upstream Blender file `source/blender/sequencer/intern/strip_connect.cc` (commit 7d892b4e).
//! Self-contained stand-in types; no upstream code copied.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/strip_connect.cc";
pub const ORIGINAL_LINES: u32 = 162;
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

//! One-way strip connections: pairs that must move/select together. Each
//! connection is stored on both strips pointing at each other.
use std::collections::HashSet;
pub fn connections_duplicate(src:&Strip)->Vec<usize>{src.connections.clone()}
fn connection_remove(strip:&mut Strip,other:usize){strip.connections.retain(|&c|c!=other);}
/// Disconnect one strip from all partners; true if anything was removed.
pub fn disconnect_one(strips:&mut [Strip],id:usize)->bool{
 let partners=find_strip(strips,id).map(|s|s.connections.clone()).unwrap_or_default();
 if partners.is_empty(){return false;}
 for p in &partners{if let Some(s)=find_strip_mut(strips,*p){connection_remove(s,id);}}
 if let Some(s)=find_strip_mut(strips,id){s.connections.clear();}true}
/// Disconnect every strip in the set from partners outside the set.
pub fn disconnect_set(strips:&mut [Strip],ids:&HashSet<usize>)->bool{
 let mut changed=false;
 for id in ids.iter().copied().collect::<Vec<_>>(){
  let partners=find_strip(strips,id).map(|s|s.connections.clone()).unwrap_or_default();
  for p in partners{if !ids.contains(&p){changed=true;
   if let Some(s)=find_strip_mut(strips,p){connection_remove(s,id);}
   if let Some(s)=find_strip_mut(strips,id){connection_remove(s,p);}}}}
 changed}
/// Remove connections that are not reciprocated.
pub fn cut_one_way_connections(strips:&mut [Strip],id:usize){
 let partners=find_strip(strips,id).map(|s|s.connections.clone()).unwrap_or_default();
 let bad:Vec<usize>=partners.into_iter().filter(|p|
  !find_strip(strips,*p).map(|s|s.connections.contains(&id)).unwrap_or(false)).collect();
 if let Some(s)=find_strip_mut(strips,id){for b in bad{connection_remove(s,b);}}}
/// Cut connections from the set to strips outside it.
pub fn cut_outside_connections(strips:&mut [Strip],ids:&HashSet<usize>){
 disconnect_set(strips,ids);}
pub fn connect_pair(strips:&mut [Strip],a:usize,b:usize){
 if a==b{return;}
 for (x,y) in [(a,b),(b,a)]{if let Some(s)=find_strip_mut(strips,x){
  if !s.connections.contains(&y){s.connections.push(y);}}}}
/// Connect all strips in the set pairwise (a clique), as selection connect does.
pub fn connect_set(strips:&mut [Strip],ids:&[usize]){
 for i in 0..ids.len(){for j in i+1..ids.len(){connect_pair(strips,ids[i],ids[j]);}}}
/// Transitive closure of connected strips, including the strip itself.
pub fn connected_strips_get(strips:&[Strip],id:usize)->HashSet<usize>{
 let mut seen=HashSet::new();let mut stack=vec![id];
 while let Some(cur)=stack.pop(){if seen.insert(cur){
  if let Some(s)=find_strip(strips,cur){stack.extend(s.connections.iter().copied());}}}seen}
pub fn is_strip_connected(strips:&[Strip],id:usize)->bool{
 find_strip(strips,id).map(|s|!s.connections.is_empty()).unwrap_or(false)}
pub fn are_strips_connected_together(strips:&[Strip],ids:&[usize])->bool{
 if ids.len()<2{return false;}
 let closure=connected_strips_get(strips,ids[0]);
 ids.iter().all(|id|closure.contains(id))}
#[cfg(test)] mod tests{use super::*;
 fn three()->Vec<Strip>{(1..=3).map(|i|Strip::new(i,"S",StripType::Image,1.0,i as i32,10)).collect()}
 #[test] fn connect_and_closure(){let mut v=three();connect_pair(&mut v,1,2);connect_pair(&mut v,2,3);
  assert!(is_strip_connected(&v,1));assert!(are_strips_connected_together(&v,&[1,3]));
  assert_eq!(connected_strips_get(&v,1).len(),3);}
 #[test] fn disconnect_reciprocal(){let mut v=three();connect_set(&mut v,&[1,2,3]);
  assert!(disconnect_one(&mut v,2));assert!(!is_strip_connected(&v,2));
  assert!(are_strips_connected_together(&v,&[1,3]));}
 #[test] fn one_way_cut(){let mut v=three();v[0].connections.push(2);
  cut_one_way_connections(&mut v,1);assert!(v[0].connections.is_empty());}
 #[test] fn outside_cut_keeps_inside(){let mut v=three();connect_set(&mut v,&[1,2,3]);
  cut_outside_connections(&mut v,&HashSet::from([1,2]));
  assert!(are_strips_connected_together(&v,&[1,2]));assert!(!is_strip_connected(&v,3));}
}
