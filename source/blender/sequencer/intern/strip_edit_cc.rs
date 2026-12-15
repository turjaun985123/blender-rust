//! Rust conversion of upstream Blender file `source/blender/sequencer/intern/strip_edit.cc` (commit 7d892b4e).
//! Self-contained stand-in types; no upstream code copied.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/strip_edit.cc";
pub const ORIGINAL_LINES: u32 = 587;
pub const STATUS: &str = "written-partial: animation-data duplication on split and report strings simplified; swap/mute/move/split/gap logic implemented";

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

//! Editing operations: swap, mute propagation, removal, move to meta,
//! split (with hold offsets) and gap removal.
pub fn edit_strip_swap(a:&mut Strip,b:&mut Strip)->Result<(),&'static str>{
 if a.locked()||b.locked(){return Err("locked strip");}
 std::mem::swap(&mut a.channel,&mut b.channel);
 let (sa,sb)=(a.start,b.start);
 a.start=sb;b.start=sa;
 a.startdisp=a.left_handle();a.enddisp=a.right_handle();
 b.startdisp=b.left_handle();b.enddisp=b.right_handle();Ok(())}
fn update_muting_recursive(strip:&mut Strip,parent_muted:bool){
 let muted=parent_muted||strip.muted();
 if strip.ty==StripType::Meta{
  for c in strip.children.iter_mut(){update_muting_recursive(c,muted);}}
 if muted&&strip.ty==StripType::Sound{strip.flag|=SEQ_MUTE;}}
/// Sound inside muted metas is muted; channel mute also propagates.
pub fn edit_update_muting(strips:&mut [Strip],channels:&[Channel]){
 for s in strips.iter_mut(){
  let ch_muted=channels.iter().any(|c|c.index==s.channel&&c.is_muted());
  update_muting_recursive(s,ch_muted);}}
pub fn edit_flag_for_removal(strip:&mut Strip){strip.flagged_for_removal=true;}
pub fn edit_remove_flagged_strips(strips:&mut Vec<Strip>){
 strips.retain(|s|!s.flagged_for_removal);
 for s in strips.iter_mut(){edit_remove_flagged_strips(&mut s.children);}}
pub fn edit_move_strip_to_seqbase(strips:&mut Vec<Strip>,id:usize,
 target:&mut Vec<Strip>)->bool{
 if let Some(pos)=strips.iter().position(|s|s.id==id){
  target.push(strips.remove(pos));true}else{false}}
pub fn edit_move_strip_to_meta(strips:&mut Vec<Strip>,id:usize,meta_id:usize)->bool{
 let Some(pos)=strips.iter().position(|s|s.id==id)else{return false};
 if id==meta_id{return false;}
 let strip=strips.remove(pos);
 if let Some(meta)=strips.iter_mut().find(|s|s.id==meta_id&&s.ty==StripType::Meta){
  meta.children.push(strip);true}else{strips.push(strip);false}}
pub fn edit_frame_splits_strip(strip:&Strip,frame:i32)->bool{
 frame>strip.left_handle()&&frame<strip.right_handle()}
pub fn edit_split_strips_get(strips:&[Strip],frame:i32,selected_only:bool)->Vec<usize>{
 strips.iter().filter(|s|edit_frame_splits_strip(s,frame)&&(!selected_only||s.selected()))
  .map(|s|s.id).collect()}
/// Split at `frame`: left keeps handles up to frame, right starts at frame
/// with its content offset advanced (hold frames become start offset).
pub fn edit_strip_split(strip:&Strip,frame:i32,new_id:usize)->Option<(Strip,Strip)>{
 if !edit_frame_splits_strip(strip,frame){return None;}
 let mut left=strip.clone();let mut right=strip.clone();right.id=new_id;
 if strip.is_effect(){left.enddisp=frame;right.startdisp=frame;}
 else{left.endofs=strip.start+strip.content_duration() as f32-frame as f32;
  right.startofs=frame as f32-strip.start;}
 left.flag&=!SEQ_RIGHTSEL;right.flag&=!SEQ_LEFTSEL;
 Some((left,right))}
pub fn edit_strips_split(strips:&mut Vec<Strip>,frame:i32,next_id:&mut usize)->Vec<usize>{
 let ids=edit_split_strips_get(strips,frame,false);let mut created=Vec::new();
 for id in ids{if let Some(pos)=strips.iter().position(|s|s.id==id){
  if let Some((l,r))=edit_strip_split(&strips[pos].clone(),frame,*next_id){
   *next_id+=1;created.push(r.id);strips[pos]=l;strips.push(r);}}}created}
/// Remove gaps: shift strips after `initial_frame` left so each channel's
/// strips become contiguous, honouring locked strips as barriers.
pub fn edit_remove_gaps(strips:&mut [Strip],initial_frame:i32)->bool{
 let mut changed=false;
 let mut channels:Vec<i32>=strips.iter().map(|s|s.channel).collect();
 channels.sort();channels.dedup();
 for ch in channels{
  let mut cursor=initial_frame;
  let mut idx:Vec<usize>=strips.iter().enumerate()
   .filter(|(_,s)|s.channel==ch&&s.right_handle()>initial_frame)
   .map(|(i,_)|i).collect();
  idx.sort_by_key(|&i|strips[i].left_handle());
  for i in idx{let s=&mut strips[i];
   if s.locked(){cursor=cursor.max(s.right_handle());continue;}
   let gap=s.left_handle()-cursor;
   if gap>0{s.start-=gap as f32;s.startdisp-=gap;s.enddisp-=gap;changed=true;}
   cursor=cursor.max(s.right_handle());}}
 changed}
pub fn edit_strip_name_set(strips:&[Strip],strip:&mut Strip,new_name:&str){
 strip.name=new_name.chars().take(63).collect();
 let taken:Vec<String>=strips.iter().filter(|s|s.id!=strip.id).map(|s|s.name.clone()).collect();
 if taken.contains(&strip.name){let base=strip.name.clone();
  for i in 1..1000{let c=format!("{base}.{i:03}");
   if !taken.contains(&c){strip.name=c;break;}}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn split_offsets(){let s=Strip::new(1,"M",StripType::Movie,10.0,1,100);
  let (l,r)=edit_strip_split(&s,40,2).unwrap();
  assert_eq!(l.right_handle(),40);assert_eq!(r.left_handle(),40);
  assert_eq!(r.startofs,30.0);assert!(edit_strip_split(&s,10,2).is_none());}
 #[test] fn swap_positions(){let mut a=Strip::new(1,"A",StripType::Image,1.0,1,10);
  let mut b=Strip::new(2,"B",StripType::Image,20.0,2,10);
  edit_strip_swap(&mut a,&mut b).unwrap();
  assert_eq!((a.start,a.channel),(20.0,2));assert_eq!((b.start,b.channel),(1.0,1));}
 #[test] fn gaps_removed(){let mut v=vec![Strip::new(1,"A",StripType::Image,1.0,1,10),
  Strip::new(2,"B",StripType::Image,30.0,1,10)];
  assert!(edit_remove_gaps(&mut v,1));assert_eq!(v[1].left_handle(),11);}
 #[test] fn move_to_meta(){let mut v=vec![Strip::new(1,"Meta",StripType::Meta,1.0,2,50),
  Strip::new(2,"A",StripType::Image,1.0,1,10)];
  assert!(edit_move_strip_to_meta(&mut v,2,1));assert_eq!(v[0].children.len(),1);}
}
