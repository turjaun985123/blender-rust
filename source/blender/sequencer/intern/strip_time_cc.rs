//! Rust conversion of upstream Blender file `source/blender/sequencer/intern/strip_time.cc` (commit 7d892b4e).
//! Self-contained stand-in types; no upstream code copied.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/strip_time.cc";
pub const ORIGINAL_LINES: u32 = 706;
pub const STATUS: &str = "written-partial: movieclip/sound FFI for source fps and depsgraph sound moves omitted; frame/handle/gap/slip math implemented";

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

//! Strip timing: frame-index mapping, handles, meta range, effect range,
//! gaps, slip, boundbox and next/previous edit search.
pub fn strip_retiming_evaluate(strip:&Strip,frame_index:f32)->f32{
 let keys=&strip.retiming_keys;if keys.is_empty(){return frame_index;}
 let x=frame_index as f64;
 if x<=keys[0].strip_frame_index{return keys[0].retiming_factor;}
 for w in keys.windows(2){let(a,b)=(w[0],w[1]);
  if x<=b.strip_frame_index{let span=(b.strip_frame_index-a.strip_frame_index).max(1e-9);
   let t=((x-a.strip_frame_index)/span) as f32;
   return a.retiming_factor+(b.retiming_factor-a.retiming_factor)*t;}}
 keys[keys.len()-1].retiming_factor}
pub fn transform_single_image_check(strip:&Strip)->bool{
 strip.ty==StripType::Image&&strip.elems.len()<=1}
/// Timeline frame -> content frame index, honouring reverse, playback-rate,
/// retiming and strobe; -1 when the content range is empty.
pub fn give_frame_index(scene:&Scene,strip:&Strip,timeline_frame:f32)->f32{
 let sta=strip.content_start();
 let end=if strip.is_effect(){strip.right_handle() as f32}else{strip.content_end()-1.0};
 if end<sta{return -1.0;}
 if transform_single_image_check(strip){return 0.0;}
 let mut idx=if strip.flag&SEQ_REVERSE_FRAMES!=0{end-timeline_frame}else{timeline_frame-sta};
 idx=idx.max(0.0);
 idx*=strip.source_playback_rate_factor(scene.fps);
 if !strip.retiming_keys.is_empty(){
  idx=strip_retiming_evaluate(strip,idx)*strip.source_duration() as f32;}
 let max=if strip.is_effect(){end-sta}else{(strip.source_duration()-1) as f32};
 idx=idx.clamp(0.0,max.max(0.0));
 if strip.strobe>1.0{idx-=idx%strip.strobe;}
 idx}
fn metastrip_start_get(meta:&Strip)->i32{(meta.start+meta.startofs) as i32}
fn metastrip_end_get(meta:&Strip)->i32{
 (meta.start+meta.source_duration() as f32-meta.end_offset()) as i32}
/// Sound bounds of a strip clipped by enclosing meta range [start,end).
pub fn strip_sound_bounds_in_meta(strip:&Strip,start:i32,end:i32)->((i32,i32),i32){
 let mut startofs=strip.startofs as i32;let mut endofs=strip.end_offset() as i32;
 if strip.startofs+strip.start<start as f32{startofs=start-strip.start as i32;}
 if strip.start+strip.source_duration() as f32-strip.end_offset()>end as f32{
  endofs=strip.start as i32+strip.source_duration()-end;}
 ((strip.start as i32+startofs,strip.start as i32+strip.source_duration()-endofs),startofs)}
pub fn sound_bounds_get(strip:&Strip,metas:&[&Strip])->(i32,i32){
 if metas.is_empty(){return (strip.left_handle(),strip.right_handle());}
 let start=metas.iter().map(|m|metastrip_start_get(m)).max().unwrap();
 let end=metas.iter().map(|m|metastrip_end_get(m)).min().unwrap();
 strip_sound_bounds_in_meta(strip,start,end).0}
/// Recompute meta content range from children, preserving handle positions.
pub fn time_update_meta_strip_range(meta:&mut Strip){
 if meta.children.is_empty(){return;}
 let (strip_start,strip_end)=(meta.left_handle(),meta.right_handle());
 let min=meta.children.iter().map(|s|s.left_handle()).min().unwrap();
 let max=meta.children.iter().map(|s|s.right_handle()).max().unwrap();
 meta.start=(min+meta.anim_startofs) as f32;
 meta.len=max-meta.anim_endofs-meta.start as i32;
 meta.startofs=(strip_start-meta.start as i32) as f32;meta.startdisp=strip_start;
 meta.set_end_offset(meta.start+meta.content_duration() as f32-strip_end as f32);
 meta.enddisp=strip_end;}
fn transition_inputs_have_wrong_order(a:&Strip,b:&Strip)->bool{
 a.left_handle()>b.left_handle()}
/// Effect strip range: transitions span the input intersection (swapping
/// wrongly ordered inputs), other effects the union.
pub fn strip_time_effect_range_set(strip:&mut Strip,inputs:&[&Strip]){
 if inputs.is_empty(){return;}
 let is_transition=strip.effect_num_inputs()==2&&inputs.len()==2;
 let (lo,hi)=if is_transition{
  let (a,b)=if transition_inputs_have_wrong_order(inputs[0],inputs[1]){
   (inputs[1],inputs[0])}else{(inputs[0],inputs[1])};
  (a.left_handle().max(b.left_handle()),a.right_handle().min(b.right_handle()))}
 else{(inputs.iter().map(|s|s.left_handle()).min().unwrap(),
       inputs.iter().map(|s|s.right_handle()).max().unwrap())};
 strip.startdisp=lo;strip.enddisp=hi.max(lo);strip.start=lo as f32;strip.len=(hi-lo).max(0);}
pub fn strip_time_update_effects_strip_range(effects:&mut [Strip],all:&[Strip]){
 for e in effects.iter_mut(){let ins:Vec<&Strip>=[e.input1,e.input2].into_iter().flatten()
  .filter_map(|id|find_strip(all,id)).collect();strip_time_effect_range_set(e,&ins);}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct GapInfo{pub gap_start_frame:i32,pub gap_length:i32,pub gap_exists:bool}
pub fn seq_time_gap_info_get(strips:&[Strip],initial_frame:i32)->GapInfo{
 let mut iv:Vec<(i32,i32)>=strips.iter().map(|s|(s.left_handle(),s.right_handle()))
  .filter(|&(_,r)|r>initial_frame).collect();iv.sort();
 let mut cursor=initial_frame;
 for (l,r) in iv{if l>cursor{return GapInfo{gap_start_frame:cursor,
  gap_length:l-cursor,gap_exists:true};}cursor=cursor.max(r);}
 GapInfo{gap_start_frame:0,gap_length:0,gap_exists:false}}
/// Slip content inside fixed handles, clamped so content still covers them
/// unless hold frames are allowed by existing offsets.
pub fn time_slip_strip(strip:&mut Strip,delta:i32){
 let max_left=(strip.startofs as i32).max(0);
 let max_right=(strip.end_offset() as i32).max(0);
 let d=delta.clamp(-max_right,max_left);
 strip.start-=d as f32;strip.startofs+=d as f32;strip.endofs-=d as f32;}
/// Next/previous edit point (handle) strictly beyond `frame` in `dir`.
pub fn time_find_next_prev_edit(strips:&[Strip],frame:i32,dir:i32)->Option<i32>{
 let mut pts:Vec<i32>=strips.iter().flat_map(|s|[s.left_handle(),s.right_handle()]).collect();
 pts.sort();pts.dedup();
 if dir>=0{pts.into_iter().find(|&p|p>frame)}else{pts.into_iter().rev().find(|&p|p<frame)}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct RectF{pub xmin:f32,pub xmax:f32,pub ymin:f32,pub ymax:f32}
pub fn timeline_init_boundbox()->RectF{RectF{xmin:1e9,xmax:-1e9,ymin:1e9,ymax:-1e9}}
pub fn timeline_expand_boundbox(strips:&[Strip],rect:&mut RectF){
 for s in strips{rect.xmin=rect.xmin.min(s.left_handle() as f32);
  rect.xmax=rect.xmax.max(s.right_handle() as f32);
  rect.ymin=rect.ymin.min(s.channel as f32);rect.ymax=rect.ymax.max((s.channel+1) as f32);
  timeline_expand_boundbox(&s.children,rect);}}
pub fn timeline_boundbox(strips:&[Strip])->RectF{
 let mut r=timeline_init_boundbox();timeline_expand_boundbox(strips,&mut r);r}
impl Strip{
 pub fn content_start_set(&mut self,timeline_frame:i32){
  let delta=timeline_frame as f32-self.start;self.start+=delta;
  self.startdisp+=delta as i32;self.enddisp+=delta as i32;}
 pub fn left_handle_set(&mut self,timeline_frame:i32){
  if self.is_effect(){self.startdisp=timeline_frame;}
  else{self.startofs=(timeline_frame as f32-self.start).max(-self.anim_startofs as f32);}}
 pub fn right_handle_set(&mut self,timeline_frame:i32){
  if self.is_effect(){self.enddisp=timeline_frame;}
  else{self.endofs=self.start+self.content_duration() as f32-timeline_frame as f32;}}
 pub fn handles_set(&mut self,left:i32,right:i32){
  debug_assert!(left<right);self.left_handle_set(left);self.right_handle_set(right);}
 pub fn source_duration_set(&mut self,d:i32){self.len=d;}
 pub fn rounded_sound_offset(&self,scene_fps:f32)->i32{
  if self.ty!=StripType::Sound{0}else{(self.sound_offset*scene_fps).round() as i32}}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn frame_index_basic(){let sc=Scene::default();
  let s=Strip::new(1,"M",StripType::Movie,10.0,1,100);
  assert_eq!(give_frame_index(&sc,&s,10.0),0.0);
  assert_eq!(give_frame_index(&sc,&s,25.0),15.0);
  assert_eq!(give_frame_index(&sc,&s,500.0),99.0);}
 #[test] fn frame_index_reverse_and_strobe(){let sc=Scene::default();
  let mut s=Strip::new(1,"M",StripType::Movie,10.0,1,100);s.flag|=SEQ_REVERSE_FRAMES;
  assert_eq!(give_frame_index(&sc,&s,10.0),99.0);
  s.flag=0;s.strobe=4.0;assert_eq!(give_frame_index(&sc,&s,25.0),12.0);}
 #[test] fn meta_range_from_children(){let mut m=Strip::new(1,"Meta",StripType::Meta,5.0,2,10);
  m.children.push(Strip::new(2,"A",StripType::Image,5.0,1,20));
  m.children.push(Strip::new(3,"B",StripType::Image,30.0,1,20));
  time_update_meta_strip_range(&mut m);assert_eq!(m.start,5.0);assert_eq!(m.len,45);}
 #[test] fn slip_clamped(){let mut s=Strip::new(1,"M",StripType::Movie,10.0,1,100);
  s.startofs=10.0;s.endofs=10.0;time_slip_strip(&mut s,50);assert_eq!(s.startofs,20.0);
  assert_eq!(s.left_handle(),20);}
 #[test] fn next_prev_edit(){let a=Strip::new(1,"A",StripType::Image,10.0,1,20);
  assert_eq!(time_find_next_prev_edit(&[a.clone()],15,1),Some(30));
  assert_eq!(time_find_next_prev_edit(&[a],15,-1),Some(10));}
}
