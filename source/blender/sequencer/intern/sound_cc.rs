//! Rust conversion of upstream Blender file `source/blender/sequencer/intern/sound.cc` (commit 7d892b4e).
//! Self-contained stand-in types; no upstream code copied.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/sound.cc";
pub const ORIGINAL_LINES: u32 = 581;
pub const STATUS: &str = "written-partial: Audaspace sound graph omitted; length/bounds/pitch and equalizer/pitch/echo/compressor parameter logic implemented";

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

//! Sound strip length/bounds updates, pitch, and sound-modifier parameters
//! (equalizer graphs, pitch, echo, compressor) with parameter hashing.
pub const MODIFIER_EQUALIZER:i32=1; pub const MODIFIER_PITCH:i32=2;
pub const MODIFIER_ECHO:i32=3; pub const MODIFIER_COMPRESSOR:i32=4;
#[derive(Clone,Debug,PartialEq)]
pub struct EqCurve{pub min_x:f32,pub max_x:f32,pub points:Vec<(f32,f32)>}
impl EqCurve{pub fn gain_at(&self,freq:f32)->f32{
 if self.points.is_empty(){return 1.0;}
 let x=freq.clamp(self.min_x,self.max_x);
 for w in self.points.windows(2){let((x0,y0),(x1,y1))=(w[0],w[1]);
  if x>=x0&&x<=x1{let t=if x1>x0{(x-x0)/(x1-x0)}else{0.0};return y0+(y1-y0)*t;}}
 self.points[self.points.len()-1].1}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct SoundEqualizer{pub graphs:Vec<EqCurve>}
impl SoundEqualizer{
 pub fn add_graph(&mut self,min_x:f32,max_x:f32)->usize{
  self.graphs.push(EqCurve{min_x,max_x,points:vec![(min_x,1.0),(max_x,1.0)]});
  self.graphs.len()-1}
 pub fn set_graphs(&mut self,number:usize){
  // Standard band edges spread logarithmically 20 Hz..20 kHz.
  self.graphs.clear();
  for i in 0..number{let lo=20.0*(1000.0f32).powf(i as f32/number.max(1) as f32);
   let hi=20.0*(1000.0f32).powf((i+1) as f32/number.max(1) as f32);
   self.add_graph(lo,hi);}}
 pub fn total_gain(&self,freq:f32)->f32{self.graphs.iter().map(|g|g.gain_at(freq)).product()}}
pub fn sound_equalizer_add(eq:&mut SoundEqualizer,min_x:f32,max_x:f32)->usize{
 eq.add_graph(min_x,max_x)}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct PitchParams{pub pitch:f32,pub preserve_duration:bool}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct EchoParams{pub delay:f32,pub feedback:f32,pub mix:f32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct CompressorParams{pub threshold:f32,pub ratio:f32,pub attack:f32,
 pub release:f32,pub makeup_gain:f32}
impl CompressorParams{pub fn gain_reduction_db(&self,input_db:f32)->f32{
 if input_db<=self.threshold{0.0}else{(self.threshold-input_db)*(1.0-1.0/self.ratio.max(1.0))}}}
fn hash_params(values:&[f32])->u64{let mut h:u64=0xcbf29ce484222325;
 for v in values{for b in v.to_bits().to_le_bytes(){h^=b as u64;h=h.wrapping_mul(0x100000001b3);}}h}
pub fn equalizer_params_hash(eq:&SoundEqualizer)->u64{
 let mut vals=Vec::new();for g in &eq.graphs{vals.push(g.min_x);vals.push(g.max_x);
  for p in &g.points{vals.push(p.0);vals.push(p.1);}}hash_params(&vals)}
pub fn pitch_params_hash(p:&PitchParams)->u64{hash_params(&[p.pitch])}
pub fn echo_params_hash(p:&EchoParams)->u64{hash_params(&[p.delay,p.feedback,p.mix])}
pub fn compressor_params_hash(p:&CompressorParams)->u64{
 hash_params(&[p.threshold,p.ratio,p.attack,p.release,p.makeup_gain])}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SoundModifierWorkerInfo{pub kind:i32,pub name:&'static str,pub recreates_on_change:bool}
pub fn sound_modifier_worker_info_get(kind:i32)->Option<SoundModifierWorkerInfo>{
 Some(match kind{MODIFIER_EQUALIZER=>SoundModifierWorkerInfo{kind,name:"Equalizer",recreates_on_change:true},
  MODIFIER_PITCH=>SoundModifierWorkerInfo{kind,name:"Pitch",recreates_on_change:true},
  MODIFIER_ECHO=>SoundModifierWorkerInfo{kind,name:"Echo",recreates_on_change:true},
  MODIFIER_COMPRESSOR=>SoundModifierWorkerInfo{kind,name:"Compressor",recreates_on_change:true},
  _=>return None})}
/// Refresh sound strip lengths from their sound data, recursing into metas.
pub fn sound_update_length(strips:&mut [Strip])->usize{let mut n=0;
 for s in strips.iter_mut(){n+=sound_update_length(&mut s.children);
  if s.ty==StripType::Sound{if let Some(len)=s.sound_len{
   if len>0&&len!=s.len{s.len=len;n+=1;}}}}n}
pub fn sound_update_bounds(strip:&mut Strip){
 strip.startdisp=strip.left_handle();strip.enddisp=strip.right_handle();}
pub fn sound_update_bounds_all(strips:&mut [Strip]){
 for s in strips.iter_mut(){sound_update_bounds(s);sound_update_bounds_all(&mut s.children);}}
/// Replace sound reference (by filepath) wherever it occurs.
pub fn sound_update(strips:&mut [Strip],old_path:&str,new_path:&str,new_len:i32)->usize{
 let mut n=0;for s in strips.iter_mut(){
  n+=sound_update(&mut s.children,old_path,new_path,new_len);
  if s.ty==StripType::Sound&&s.filepath==old_path{
   s.filepath=new_path.to_string();s.sound_len=Some(new_len);s.len=new_len;n+=1;}}n}
/// Effective pitch: strip speed, corrected unless pitch correction is on.
pub fn sound_pitch_get(strip:&Strip)->f32{
 const PITCH_CORRECTION:u32=1<<31;
 if strip.flag&PITCH_CORRECTION!=0{1.0}else{strip.speed_factor.max(0.0)}}
/// Audible gain at a frame: volume, pan law and mute.
pub fn sound_gain_at(strip:&Strip,frame:i32)->(f32,f32){
 if strip.muted()||!strip.intersects_frame(frame){return (0.0,0.0);}
 let pan=strip.pan.clamp(-2.0,2.0)/2.0;
 let l=strip.volume*(1.0-pan.max(0.0));let r=strip.volume*(1.0+pan.min(0.0));(l,r)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn eq_bands(){let mut eq=SoundEqualizer::default();eq.set_graphs(3);
  assert_eq!(eq.graphs.len(),3);assert!((eq.total_gain(1000.0)-1.0).abs()<1e-6);}
 #[test] fn hashes_differ(){let a=EchoParams{delay:0.3,feedback:0.4,mix:0.5};
  let b=EchoParams{delay:0.4,..a};assert_ne!(echo_params_hash(&a),echo_params_hash(&b));}
 #[test] fn compressor_curve(){let c=CompressorParams{threshold:-12.0,ratio:4.0,
  attack:0.01,release:0.1,makeup_gain:0.0};
  assert_eq!(c.gain_reduction_db(-20.0),0.0);assert!(c.gain_reduction_db(0.0)<0.0);}
 #[test] fn length_and_pitch(){let mut s=Strip::new(1,"S",StripType::Sound,1.0,1,10);
  s.sound_len=Some(48);s.speed_factor=2.0;
  let mut v=vec![s];assert_eq!(sound_update_length(&mut v),1);assert_eq!(v[0].len,48);
  assert_eq!(sound_pitch_get(&v[0]),2.0);}
}
