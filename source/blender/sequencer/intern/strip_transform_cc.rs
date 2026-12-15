//! Rust conversion of upstream Blender file `source/blender/sequencer/intern/strip_transform.cc` (commit 7d892b4e).
//! Self-contained stand-in types; no upstream code copied.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/strip_transform.cc";
pub const ORIGINAL_LINES: u32 = 978;
pub const STATUS: &str = "written-partial: full ripple/overwrite operator integration simplified to range math; overlap, shuffle, translate and image-transform geometry implemented";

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

//! Transform overlap handling: translate, shuffle, ripple ranges, overwrite
//! trim/split decisions, and image transform geometry (origin, matrix, quad).
pub fn transform_single_image_check(strip:&Strip)->bool{
 strip.ty==StripType::Image&&strip.elems.len()<=1}
pub fn transform_is_locked(channels:&[Channel],strip:&Strip)->bool{
 strip.locked()||channels.iter().any(|c|c.index==strip.channel&&c.is_locked())}
pub fn transform_strip_can_be_translated(strip:&Strip)->bool{!strip.locked()}
pub fn transform_test_overlap_pair(a:&Strip,b:&Strip)->bool{
 a.id!=b.id&&a.channel==b.channel&&a.left_handle()<b.right_handle()
  &&b.left_handle()<a.right_handle()}
pub fn transform_test_overlap(strips:&[Strip],test:&Strip)->bool{
 strips.iter().any(|s|transform_test_overlap_pair(s,test))}
pub fn transform_translate_strip(strip:&mut Strip,delta:i32){
 strip.start+=delta as f32;strip.startdisp+=delta;strip.enddisp+=delta;}
fn strips_overlap_at_offset(strips:&[Strip],strip:&Strip,delta:i32,channel:i32)->bool{
 let mut probe=strip.clone();transform_translate_strip(&mut probe,delta);
 probe.channel=channel;transform_test_overlap(strips,&probe)}
/// Smallest horizontal shift (either direction) clearing overlaps.
pub fn shuffle_frame_offset_get(strips:&[Strip],strip:&Strip)->i32{
 if !transform_test_overlap(strips,strip){return 0;}
 for d in 1..10000{for cand in [d,-d]{
  if !strips_overlap_at_offset(strips,strip,cand,strip.channel){return cand;}}}0}
pub fn transform_shuffle_horizontal(strips:&mut [Strip],id:usize)->i32{
 let Some(strip)=find_strip(strips,id).cloned()else{return 0};
 let others:Vec<Strip>=strips.iter().filter(|s|s.id!=id).cloned().collect();
 let d=shuffle_frame_offset_get(&others,&strip);
 if let Some(s)=find_strip_mut(strips,id){transform_translate_strip(s,d);}d}
fn shuffle_channel_is_free(strips:&[Strip],strip:&Strip,channel:i32)->bool{
 !strips_overlap_at_offset(strips,strip,0,channel)}
/// Move strip to nearest free channel (searching upward first).
pub fn transform_shuffle_vertical(strips:&mut [Strip],id:usize)->i32{
 let Some(strip)=find_strip(strips,id).cloned()else{return 0};
 let others:Vec<Strip>=strips.iter().filter(|s|s.id!=id).cloned().collect();
 if shuffle_channel_is_free(&others,&strip,strip.channel){return strip.channel;}
 for ch in 1..=MAX_CHANNELS{if shuffle_channel_is_free(&others,&strip,ch){
  if let Some(s)=find_strip_mut(strips,id){s.channel_set(ch);}return ch;}}
 strip.channel}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RippleRange{pub channel:i32,pub start_frame:i32,pub offset:i32}
pub fn transform_ripple_ranges_get(strips:&[Strip],moved_ids:&[usize],offset:i32)
 ->Vec<RippleRange>{
 let mut ranges:Vec<RippleRange>=Vec::new();
 for s in strips{if moved_ids.contains(&s.id){
  if let Some(r)=ranges.iter_mut().find(|r|r.channel==s.channel){
   r.start_frame=r.start_frame.min(s.left_handle());}
  else{ranges.push(RippleRange{channel:s.channel,start_frame:s.left_handle(),offset});}}}
 ranges}
pub fn transform_strip_is_on_rippled_channel(range:&RippleRange,strip:&Strip)->bool{
 strip.channel==range.channel&&strip.left_handle()>=range.start_frame}
/// Shift every non-moved strip at/after the ripple point by the offset.
pub fn transform_strips_after_frame(strips:&mut [Strip],frame:i32,delta:i32,
 exclude:&[usize]){
 for s in strips.iter_mut(){
  if s.left_handle()>=frame&&!exclude.contains(&s.id)&&!s.locked(){
   transform_translate_strip(s,delta);}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OverwriteAction{None,TrimLeft,TrimRight,Split,Remove}
/// What overwriting `target` with `source` must do to the target.
pub fn overwrite_action(source:&Strip,target:&Strip)->OverwriteAction{
 if !transform_test_overlap_pair(source,target){return OverwriteAction::None;}
 let (sl,sr)=(source.left_handle(),source.right_handle());
 let (tl,tr)=(target.left_handle(),target.right_handle());
 if sl<=tl&&sr>=tr{OverwriteAction::Remove}
 else if sl>tl&&sr<tr{OverwriteAction::Split}
 else if sl<=tl{OverwriteAction::TrimLeft}else{OverwriteAction::TrimRight}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Side{None,Left,Right,Both}
pub fn strip_selected_handles_get(strip:&Strip)->Side{
 match (strip.flag&SEQ_LEFTSEL!=0,strip.flag&SEQ_RIGHTSEL!=0){
  (true,true)=>Side::Both,(true,false)=>Side::Left,
  (false,true)=>Side::Right,(false,false)=>Side::None}}
pub fn strip_int_bounds_get(strip:&Strip)->[i32;4]{
 [strip.left_handle(),strip.right_handle(),strip.channel,strip.channel+1]}
// Image transform geometry.
pub fn image_transform_mirror_factor_get(strip:&Strip)->[f32;2]{
 [if strip.flag&SEQ_FLIPX!=0{-1.0}else{1.0},
  if strip.flag&SEQ_FLIPY!=0{-1.0}else{1.0}]}
pub fn strip_source_size_get(scene:&Scene,strip:&Strip)->[i32;2]{
 if strip.source_size[0]>0{strip.source_size}else{[scene.width,scene.height]}}
pub fn image_transform_box_size_get(scene:&Scene,strip:&Strip)->[i32;2]{
 let src=strip_source_size_get(scene,strip);
 if strip.use_crop{[(src[0]-strip.crop[0]-strip.crop[1]).max(1),
  (src[1]-strip.crop[2]-strip.crop[3]).max(1)]}else{src}}
pub fn image_transform_origin_get(scene:&Scene,strip:&Strip)->[f32;2]{
 [scene.width as f32/2.0+strip.offset[0],scene.height as f32/2.0+strip.offset[1]]}
/// 3x3 row-major matrix: translate(origin) * rotate * scale * mirror.
pub fn image_transform_matrix_get(scene:&Scene,strip:&Strip,apply_rotation:bool)
 ->[[f32;3];3]{
 let origin=image_transform_origin_get(scene,strip);
 let mirror=image_transform_mirror_factor_get(strip);
 let (sx,sy)=(strip.scale[0]*mirror[0],strip.scale[1]*mirror[1]);
 let rot=if apply_rotation{strip.rotation}else{0.0};
 let (c,s)=(rot.cos(),rot.sin());
 [[c*sx,-s*sy,origin[0]],[s*sx,c*sy,origin[1]],[0.0,0.0,1.0]]}
pub fn image_transform_quad_get(scene:&Scene,strip:&Strip,apply_rotation:bool)
 ->[[f32;2];4]{
 let size=image_transform_box_size_get(scene,strip);
 let (hw,hh)=(size[0] as f32/2.0,size[1] as f32/2.0);
 let m=image_transform_matrix_get(scene,strip,apply_rotation);
 [[-hw,-hh],[hw,-hh],[hw,hh],[-hw,hh]].map(|p|
  [m[0][0]*p[0]+m[0][1]*p[1]+m[0][2],m[1][0]*p[0]+m[1][1]*p[1]+m[1][2]])}
pub fn image_preview_unit_to_px(scene:&Scene,co:[f32;2])->[f32;2]{
 [co[0]*scene.width as f32,co[1]*scene.height as f32]}
pub fn image_preview_unit_from_px(scene:&Scene,co:[f32;2])->[f32;2]{
 [co[0]/scene.width.max(1) as f32,co[1]/scene.height.max(1) as f32]}
pub fn image_transform_bounding_box_from_strips_get(scene:&Scene,strips:&[Strip])
 ->Option<([f32;2],[f32;2])>{
 let mut lo=[f32::MAX,f32::MAX];let mut hi=[f32::MIN,f32::MIN];let mut any=false;
 for s in strips{for p in image_transform_quad_get(scene,s,true){any=true;
  lo=[lo[0].min(p[0]),lo[1].min(p[1])];hi=[hi[0].max(p[0]),hi[1].max(p[1])];}}
 if any{Some((lo,hi))}else{None}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn overlap_and_shuffle(){let a=Strip::new(1,"A",StripType::Image,1.0,1,50);
  let b=Strip::new(2,"B",StripType::Image,10.0,1,50);
  assert!(transform_test_overlap_pair(&a,&b));
  let mut v=vec![a,b];transform_shuffle_horizontal(&mut v,2);
  assert!(!transform_test_overlap_pair(&v[0],&v[1]));}
 #[test] fn shuffle_vertical_finds_channel(){
  let mut v=vec![Strip::new(1,"A",StripType::Image,1.0,1,50),
                 Strip::new(2,"B",StripType::Image,1.0,1,50)];
  assert_eq!(transform_shuffle_vertical(&mut v,2),2);}
 #[test] fn overwrite_decisions(){let src=Strip::new(1,"S",StripType::Image,20.0,1,10);
  let tgt=Strip::new(2,"T",StripType::Image,1.0,1,100);
  assert_eq!(overwrite_action(&src,&tgt),OverwriteAction::Split);}
 #[test] fn quad_centered(){let sc=Scene::default();
  let mut s=Strip::new(1,"A",StripType::Image,1.0,1,10);s.source_size=[200,100];
  let q=image_transform_quad_get(&sc,&s,false);
  assert_eq!(q[0],[860.0,490.0]);assert_eq!(q[2],[1060.0,590.0]);}
 #[test] fn ripple_shifts_after(){let mut v=vec![
  Strip::new(1,"A",StripType::Image,1.0,1,10),Strip::new(2,"B",StripType::Image,20.0,1,10)];
  transform_strips_after_frame(&mut v,15,5,&[1]);assert_eq!(v[1].left_handle(),25);}
}
