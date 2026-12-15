//! Rust conversion of upstream Blender file `source/blender/sequencer/intern/strip_add.cc` (commit 7d892b4e).
//! Self-contained stand-in types; no upstream code copied.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/strip_add.cc";
pub const ORIGINAL_LINES: u32 = 687;
pub const STATUS: &str = "written-partial: file loading, ID creation and thumbnail/proxy jobs omitted; strip construction and reload bookkeeping implemented";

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

//! Strip creation from load data: scene/movieclip/mask/effect/image/sound/
//! meta/movie strips, naming, view transform defaults and reload handling.
#[derive(Clone,Debug)]
pub struct LoadData{pub name:String,pub filepath:String,pub dirpath:String,
 pub start_frame:i32,pub channel:i32,pub length:i32,pub files:Vec<String>,
 pub scene_id:Option<usize>,pub scene_sfra:Option<i32>,pub sound_len:Option<i32>,
 pub view_transform:String,pub fit_method:i32,pub streamindex:i32}
impl Default for LoadData{fn default()->Self{Self{name:String::new(),filepath:String::new(),
 dirpath:String::new(),start_frame:1,channel:1,length:0,files:Vec::new(),scene_id:None,
 scene_sfra:None,sound_len:None,view_transform:String::new(),fit_method:0,streamindex:0}}}
pub fn default_strip_length(scene_fps:f64)->i32{(scene_fps.round() as i32).max(1)}
pub fn add_load_data_init(name:&str,filepath:&str,start_frame:i32,channel:i32)->LoadData{
 LoadData{name:name.to_string(),filepath:filepath.to_string(),start_frame,channel,..Default::default()}}
fn base_name(path:&str)->String{let f=path.rsplit(['/', '\\']).next().unwrap_or(path);
 f.rsplit_once('.').map(|(a,_)|a.to_string()).unwrap_or_else(||f.to_string())}
fn strip_add_set_name(strip:&mut Strip,load:&LoadData){
 strip.name=if !load.name.is_empty(){load.name.clone()}
  else if !load.filepath.is_empty(){base_name(&load.filepath)}
  else{format!("{:?}",strip.ty)};}
fn strip_add_generic_update(strip:&mut Strip,load:&LoadData){
 strip.startdisp=strip.left_handle();strip.enddisp=strip.right_handle();
 strip.streamindex=load.streamindex;}
fn make(id:usize,ty:StripType,load:&LoadData,fallback_len:i32)->Strip{
 let len=if load.length>0{load.length}else{fallback_len};
 let mut s=Strip::new(id,"",ty,load.start_frame as f32,load.channel,len);
 s.filepath=load.filepath.clone();s.dirpath=load.dirpath.clone();
 s.scene_id=load.scene_id;s.scene_sfra=load.scene_sfra;
 strip_add_set_name(&mut s,load);strip_add_generic_update(&mut s,load);s}
pub fn add_scene_strip(id:usize,load:&LoadData,scene_len:i32)->Strip{
 let mut s=make(id,StripType::Scene,load,scene_len);
 if load.view_transform.is_empty(){s.view_layer="ViewLayer".into();}
 s}
pub fn add_movieclip_strip(id:usize,load:&LoadData,clip_len:i32)->Strip{
 make(id,StripType::MovieClip,load,clip_len)}
pub fn add_mask_strip(id:usize,load:&LoadData,scene_fps:f64)->Strip{
 make(id,StripType::Mask,load,default_strip_length(scene_fps))}
pub fn add_effect_strip(id:usize,ty:StripType,load:&LoadData,
 input1:Option<&Strip>,input2:Option<&Strip>)->Strip{
 let mut s=make(id,ty,load,1);s.input1=input1.map(|i|i.id);s.input2=input2.map(|i|i.id);
 let ins:Vec<&Strip>=[input1,input2].into_iter().flatten().collect();
 if !ins.is_empty(){
  let lo=ins.iter().map(|i|i.left_handle()).min().unwrap();
  let hi=ins.iter().map(|i|i.right_handle()).max().unwrap();
  // Two-input transitions live on the overlap of their inputs.
  let (lo,hi)=if ins.len()==2{(ins.iter().map(|i|i.left_handle()).max().unwrap(),
   ins.iter().map(|i|i.right_handle()).min().unwrap())}else{(lo,hi)};
  s.startdisp=lo;s.enddisp=hi.max(lo);s.start=lo as f32;s.len=(hi-lo).max(0);
  if load.channel<=0{s.channel=ins.iter().map(|i|i.channel).max().unwrap_or(1)+1;}}
 s}
pub fn add_image_set_directory(strip:&mut Strip,dirpath:&str){strip.dirpath=dirpath.to_string();}
pub fn add_image_load_file(strip:&mut Strip,strip_frame:usize,filename:&str){
 if strip.elems.len()<=strip_frame{strip.elems.resize(strip_frame+1,String::new());}
 strip.elems[strip_frame]=filename.to_string();}
pub fn add_image_init_alpha_mode(strip:&mut Strip){
 let ext=strip.filepath.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
 strip.alpha_mode=if matches!(ext.as_str(),"png"|"tga"|"exr"|"tif"|"tiff"){0}else{1};}
pub fn add_image_strip(id:usize,load:&LoadData,scene_fps:f64)->Strip{
 let mut s=make(id,StripType::Image,load,default_strip_length(scene_fps));
 s.elems=load.files.clone();
 if s.elems.len()<=1{s.flag|=SEQ_SINGLE_FRAME_CONTENT;}
 add_image_init_alpha_mode(&mut s);s}
pub fn add_sound_strip(id:usize,load:&LoadData)->Strip{
 let mut s=make(id,StripType::Sound,load,load.sound_len.unwrap_or(1));
 s.sound_len=load.sound_len;s.flag|=SEQ_AUDIO_DRAW_WAVEFORM_FLAG;s}
pub const SEQ_AUDIO_DRAW_WAVEFORM_FLAG:u32=1<<27;
pub fn add_meta_strip(id:usize,load:&LoadData,children:Vec<Strip>)->Strip{
 let mut s=make(id,StripType::Meta,load,1);s.children=children;
 if !s.children.is_empty(){
  let lo=s.children.iter().map(|c|c.left_handle()).min().unwrap();
  let hi=s.children.iter().map(|c|c.right_handle()).max().unwrap();
  s.start=lo as f32;s.len=hi-lo;s.startdisp=lo;s.enddisp=hi;}
 s}
pub fn add_movie_strip(id:usize,load:&LoadData,movie_len:i32,fps:f32)->Strip{
 let mut s=make(id,StripType::Movie,load,movie_len);
 s.media_playback_rate=fps;add_image_init_alpha_mode(&mut s);s}
/// Reload from a (possibly new) file, optionally preserving handle range.
pub fn add_reload_new_file(strip:&mut Strip,new_filepath:&str,new_len:i32,lock_range:bool){
 let (l,r)=(strip.left_handle(),strip.right_handle());
 strip.filepath=new_filepath.to_string();
 if new_len>0{strip.len=new_len;}
 if lock_range{strip.startofs=(l as f32-strip.start).max(0.0);
  strip.endofs=(strip.start+strip.content_duration() as f32-r as f32).max(0.0);}
 strip_add_generic_update(strip,&LoadData::default());}
pub fn add_update_source_duration(strip:&mut Strip,new_len:i32){
 if new_len>0{strip.len=new_len;}}
pub fn add_movie_reload_if_needed(strip:&mut Strip,current_len:i32)->bool{
 if current_len>0&&current_len!=strip.len{strip.len=current_len;true}else{false}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn image_single_frame(){let mut l=add_load_data_init("","/x/pic.png",5,2);
  l.files=vec!["pic.png".into()];let s=add_image_strip(1,&l,24.0);
  assert_eq!(s.name,"pic");assert!(s.flag&SEQ_SINGLE_FRAME_CONTENT!=0);assert_eq!(s.len,24);}
 #[test] fn effect_on_overlap(){let a=Strip::new(1,"A",StripType::Movie,1.0,1,50);
  let b=Strip::new(2,"B",StripType::Movie,40.0,2,50);
  let l=LoadData{channel:3,..Default::default()};
  let e=add_effect_strip(3,StripType::Cross,&l,Some(&a),Some(&b));
  assert_eq!((e.startdisp,e.enddisp),(40,51));}
 #[test] fn meta_range(){let kids=vec![Strip::new(2,"A",StripType::Image,10.0,1,20),
  Strip::new(3,"B",StripType::Image,40.0,1,20)];
  let m=add_meta_strip(1,&LoadData::default(),kids);
  assert_eq!((m.start,m.len),(10.0,50));}
 #[test] fn reload_lock_range(){let mut s=Strip::new(1,"M",StripType::Movie,10.0,1,100);
  add_reload_new_file(&mut s,"/y.mp4",200,true);
  assert_eq!(s.left_handle(),10);assert_eq!(s.right_handle(),110);}
}
