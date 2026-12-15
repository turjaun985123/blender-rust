//! Rust conversion of upstream Blender file `source/blender/sequencer/intern/utils.cc` (commit 7d892b4e).
//! Self-contained stand-in types; no upstream code copied.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/utils.cc";
pub const ORIGINAL_LINES: u32 = 444;
pub const STATUS: &str = "written-partial: ID-property storage and movie-reader FFI omitted; naming, lookup and metadata logic implemented";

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

//! Strip naming uniqueness, seqbase lookup, topmost strip, alpha mode from
//! extension, validity and image-fit scale helpers.
use std::collections::HashSet;
pub fn sequencer_strip_generates_image(strip:&Strip)->bool{strip.ty.generates_image()}
pub fn get_default_stripname_by_type(ty:StripType)->&'static str{use StripType::*;
 match ty{Image=>"Image",Meta=>"Meta",Scene=>"Scene",Movie=>"Movie",Sound|SoundHd=>"Sound",
 MovieClip=>"Clip",Mask=>"Mask",Cross=>"Cross",Add=>"Add",Sub=>"Subtract",AlphaOver=>"Alpha Over",
 AlphaUnder=>"Alpha Under",GamCross=>"Gamma Cross",Mul=>"Multiply",Compositor=>"Compositor",
 Wipe=>"Wipe",Glow=>"Glow",Color=>"Color",Speed=>"Speed Control",Multicam=>"Multicam",
 Adjustment=>"Adjustment",GaussianBlur=>"Gaussian Blur",Text=>"Text",ColorMix=>"Color Mix",
 OverDropRemoved|TransformLegacy=>"Effect"}}
pub fn strip_give_name(strip:&Strip)->&str{if strip.name.is_empty(){
 get_default_stripname_by_type(strip.ty)}else{&strip.name}}
fn collect_names(strips:&[Strip],out:&mut HashSet<String>){
 for s in strips{out.insert(s.name.clone());collect_names(&s.children,out);}}
/// Make `strip`'s name unique within the seqbase by appending .001, .002, ...
/// (name field is capped at 64 bytes upstream).
pub fn ensure_unique_name(strips:&[Strip],strip:&mut Strip){
 // `strips` is the seqbase excluding `strip` itself.
 let mut taken=HashSet::new();collect_names(strips,&mut taken);
 if !taken.contains(&strip.name){return;}
 let base=strip.name.clone();
 for i in 1..1000{let cand=format!("{base}.{i:03}");
  if !taken.contains(&cand){strip.name=cand.chars().take(63).collect();return;}}}
pub fn strip_unique_name_set(strips:&[Strip],strip:&mut Strip){ensure_unique_name(strips,strip);}
/// Seqbase (as id path) containing `id`, searching meta children recursively.
/// Returns the parent meta id, or None for the top level / not found.
pub fn get_seqbase_from_strip(strips:&[Strip],id:usize)->Option<Option<usize>>{
 for s in strips{if s.id==id{return Some(None);}
  if s.ty==StripType::Meta{
   if s.children.iter().any(|c|c.id==id){return Some(Some(s.id));}
   if let Some(found)=get_seqbase_from_strip(&s.children,id){
    return Some(found.or(Some(s.id)));}}}None}
pub fn get_strip_by_name<'a>(strips:&'a [Strip],name:&str,recursive:bool)->Option<&'a Strip>{
 for s in strips{if s.name==name{return Some(s);}
  if recursive{if let Some(f)=get_strip_by_name(&s.children,name,true){return Some(f);}}}None}
pub fn strip_from_strip_elem<'a>(strips:&'a [Strip],elem_name:&str)->Option<&'a Strip>{
 strips.iter().find(|s|s.elems.iter().any(|e|e==elem_name))}
/// Highest-channel unmuted image-generating strip intersecting `frame`.
pub fn strip_topmost_get(strips:&[Strip],frame:i32)->Option<&Strip>{
 strips.iter().filter(|s|s.intersects_frame(frame)&&!s.muted()&&s.ty.generates_image())
  .max_by_key(|s|s.channel)}
pub fn active_mask_get(strips:&[Strip])->Option<&Strip>{
 strips.iter().find(|s|s.ty==StripType::Mask&&s.selected())}
/// Straight alpha for formats known to store it unassociated, premultiplied
/// otherwise (mirrors the extension table used on image/movie add).
pub fn alpha_mode_from_file_extension(strip:&mut Strip){
 let ext=strip.filepath.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
 strip.alpha_mode=if matches!(ext.as_str(),"png"|"tga"|"exr"|"tif"|"tiff"){0}else{1};}
pub fn strip_has_valid_data(strip:&Strip)->bool{use StripType::*;
 match strip.ty{Image|Movie|Sound|SoundHd=>!strip.filepath.is_empty()||!strip.elems.is_empty(),
  Scene=>strip.scene_id.is_some(),MovieClip|Mask=>strip.scene_id.is_some(),
  Meta=>true,_=>strip.effect_num_inputs()==0||strip.input1.is_some()}}
/// Scale factors to fit source into target preserving aspect (fit), or to
/// fill it (crop overflow), per image-fit method.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ImageFitMethod{Fit,Fill,Stretch}
pub fn set_scale_to_fit(source:[i32;2],target:[i32;2],method:ImageFitMethod)->[f32;2]{
 if source[0]<=0||source[1]<=0||target[0]<=0||target[1]<=0{return [1.0,1.0];}
 let sx=target[0] as f32/source[0] as f32;let sy=target[1] as f32/source[1] as f32;
 match method{ImageFitMethod::Fit=>{let s=sx.min(sy);[s,s]}
  ImageFitMethod::Fill=>{let s=sx.max(sy);[s,s]}ImageFitMethod::Stretch=>[sx,sy]}}
pub fn movie_metadata_invalidate(strip:&mut Strip){strip.elems.clear();}
#[cfg(test)] mod tests{use super::*;
 #[test] fn unique_name_suffix(){let a=Strip::new(1,"Clip",StripType::Movie,1.0,1,10);
  let mut b=Strip::new(2,"Clip",StripType::Movie,1.0,2,10);
  ensure_unique_name(&[a],&mut b);assert_eq!(b.name,"Clip.001");}
 #[test] fn topmost_by_channel(){let a=Strip::new(1,"A",StripType::Image,1.0,1,10);
  let b=Strip::new(2,"B",StripType::Image,1.0,5,10);
  assert_eq!(strip_topmost_get(&[a,b],5).map(|s|s.id),Some(2));}
 #[test] fn alpha_by_extension(){let mut s=Strip::new(1,"A",StripType::Image,1.0,1,10);
  s.filepath="x.PNG".into();alpha_mode_from_file_extension(&mut s);assert_eq!(s.alpha_mode,0);
  s.filepath="x.mp4".into();alpha_mode_from_file_extension(&mut s);assert_eq!(s.alpha_mode,1);}
 #[test] fn fit_scale(){assert_eq!(set_scale_to_fit([100,100],[200,100],ImageFitMethod::Fit),[1.0,1.0]);
  assert_eq!(set_scale_to_fit([100,100],[200,100],ImageFitMethod::Fill),[2.0,2.0]);}
 #[test] fn default_names(){assert_eq!(get_default_stripname_by_type(StripType::AlphaOver),"Alpha Over");}
}
