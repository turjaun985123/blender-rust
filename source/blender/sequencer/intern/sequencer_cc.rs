//! Rust conversion of upstream Blender file `source/blender/sequencer/intern/sequencer.cc` (commit 7d892b4e).
//! Self-contained stand-in types; no upstream code copied.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/sequencer.cc";
pub const ORIGINAL_LINES: u32 = 1398;
pub const STATUS: &str = "written-partial: blend-file IO, depsgraph evaluation and ID user counting omitted; allocation, editing/meta-stack, duplication, tool settings and eval bookkeeping implemented";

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

//! Core sequencer data management: strip allocation/freeing, editing and
//! meta-stack handling, duplication, tool settings and strip evaluation.
#[derive(Clone,Debug,PartialEq)]
pub struct ToolSettings{pub fit_method:i32,pub snap_mode:i16,pub snap_flag:i16,
 pub snap_distance:i32,pub overlap_mode:i32,pub ripple_flag:i32,pub pivot_point:i32}
impl Default for ToolSettings{fn default()->Self{Self{fit_method:0,snap_mode:0,snap_flag:0,
 snap_distance:10,overlap_mode:0,ripple_flag:0,pivot_point:0}}}
#[derive(Clone,Debug)]
pub struct MetaStackEntry{pub old_strip:Option<usize>,pub parent_strip:Option<usize>,
 pub disp_range:[i32;2]}
#[derive(Clone,Debug,Default)]
pub struct Editing{pub strips:Vec<Strip>,pub channels:Vec<Channel>,
 pub act_strip:Option<usize>,pub meta_stack:Vec<MetaStackEntry>,
 pub tool_settings:Option<ToolSettings>,pub edit_point:Option<i32>,pub next_id:usize}
impl Editing{
 pub fn new()->Self{Self{next_id:1,..Default::default()}}
 pub fn current_strips(&self)->&[Strip]{
  // With a meta stack, current strips are the entered meta's children;
  // the owned model resolves that through the parent id.
  if let Some(top)=self.meta_stack.last(){
   if let Some(pid)=top.parent_strip{
    if let Some(meta)=find_strip(&self.strips,pid){return &meta.children;}}}
  &self.strips}
 pub fn current_channels(&self)->&[Channel]{&self.channels}
 pub fn edit_point(&self)->Option<i32>{self.edit_point}
 pub fn edit_point_set(&mut self,frame:Option<i32>){self.edit_point=frame;}
}
pub fn editing_get(scene_has_editing:bool)->bool{scene_has_editing}
pub fn editing_ensure(ed:&mut Option<Editing>)->&mut Editing{
 ed.get_or_insert_with(Editing::new)}
pub fn editing_free(ed:&mut Option<Editing>){*ed=None;}
pub fn tool_settings_init()->ToolSettings{ToolSettings::default()}
pub fn tool_settings_ensure(ed:&mut Editing)->&mut ToolSettings{
 ed.tool_settings.get_or_insert_with(ToolSettings::default)}
pub fn tool_settings_copy(ts:&ToolSettings)->ToolSettings{ts.clone()}
pub fn tool_settings_fit_method_get(ed:&Editing)->i32{
 ed.tool_settings.as_ref().map(|t|t.fit_method).unwrap_or(0)}
pub fn tool_settings_snap_mode_get(ed:&Editing)->i16{
 ed.tool_settings.as_ref().map(|t|t.snap_mode).unwrap_or(0)}
pub fn tool_settings_snap_flag_get(ed:&Editing)->i16{
 ed.tool_settings.as_ref().map(|t|t.snap_flag).unwrap_or(0)}
pub fn tool_settings_snap_distance_get(ed:&Editing)->i32{
 ed.tool_settings.as_ref().map(|t|t.snap_distance).unwrap_or(10)}
pub fn tool_settings_fit_method_set(ed:&mut Editing,v:i32){tool_settings_ensure(ed).fit_method=v;}
pub fn tool_settings_overlap_mode_set(ed:&mut Editing,v:i32){tool_settings_ensure(ed).overlap_mode=v;}
pub fn tool_settings_overlap_mode_get(ed:&Editing)->i32{
 ed.tool_settings.as_ref().map(|t|t.overlap_mode).unwrap_or(0)}
pub fn tool_settings_ripple_flag_get(ed:&Editing)->i32{
 ed.tool_settings.as_ref().map(|t|t.ripple_flag).unwrap_or(0)}
pub fn tool_settings_pivot_point_get(ed:&Editing)->i32{
 ed.tool_settings.as_ref().map(|t|t.pivot_point).unwrap_or(0)}
pub fn is_valid_strip_channel(strip:&Strip)->bool{
 strip.channel>=1&&strip.channel<=MAX_CHANNELS}
/// Allocate a strip of `ty` at a frame/channel with type defaults.
pub fn strip_alloc(ed:&mut Editing,timeline_frame:i32,channel:i32,ty:StripType)->usize{
 let id=ed.next_id;ed.next_id+=1;
 let mut s=Strip::new(id,"",ty,timeline_frame as f32,channel,1);
 s.name=format!("{ty:?}");ed.strips.push(s);id}
fn free_recursive(strips:&mut Vec<Strip>,id:usize)->bool{
 if let Some(pos)=strips.iter().position(|s|s.id==id){strips.remove(pos);return true;}
 strips.iter_mut().any(|s|free_recursive(&mut s.children,id))}
pub fn strip_free(ed:&mut Editing,id:usize){
 // Cache must be freed by caller first (editing list left invalid upstream).
 if ed.act_strip==Some(id){ed.act_strip=None;}
 free_recursive(&mut ed.strips,id);}
pub fn seq_free_strip_recurse(ed:&mut Editing,id:usize){strip_free(ed,id);}
pub fn active_seqbase_is_meta(ed:&Editing)->bool{!ed.meta_stack.is_empty()}
pub fn meta_stack_active_get(ed:&Editing)->Option<&MetaStackEntry>{ed.meta_stack.last()}
/// Enter a meta strip (or leave to top level with None).
pub fn meta_stack_set(ed:&mut Editing,dst:Option<usize>){
 match dst{None=>ed.meta_stack.clear(),
  Some(id)=>{let range=find_strip(&ed.strips,id)
    .map(|s|[s.left_handle(),s.right_handle()]).unwrap_or([0,0]);
   ed.meta_stack.push(MetaStackEntry{old_strip:ed.act_strip,
    parent_strip:Some(id),disp_range:range});}}}
pub fn meta_stack_pop(ed:&mut Editing)->Option<usize>{
 ed.meta_stack.pop().and_then(|e|e.parent_strip)}
/// Duplicate a strip subtree with fresh ids; effect inputs and connections
/// are remapped when their targets are inside the duplicated set.
pub fn strip_duplicate_recursive(strip:&Strip,next_id:&mut usize)->Strip{
 let mut map=std::collections::HashMap::new();
 fn clone_rec(s:&Strip,next:&mut usize,map:&mut std::collections::HashMap<usize,usize>)->Strip{
  let mut c=s.clone();c.id=*next;*next+=1;map.insert(s.id,c.id);
  c.children=s.children.iter().map(|ch|clone_rec(ch,next,map)).collect();c}
 let mut dup=clone_rec(strip,next_id,&mut map);
 fn fix(s:&mut Strip,map:&std::collections::HashMap<usize,usize>){
  s.input1=s.input1.and_then(|i|map.get(&i).copied());
  s.input2=s.input2.and_then(|i|map.get(&i).copied());
  s.connections.retain(|c|map.contains_key(c));
  for c in s.connections.iter_mut(){*c=map[c];}
  for ch in s.children.iter_mut(){fix(ch,map);}}
 fix(&mut dup,&map);dup}
pub fn seqbase_duplicate_recursive(strips:&[Strip],next_id:&mut usize)->Vec<Strip>{
 strips.iter().map(|s|strip_duplicate_recursive(s,next_id)).collect()}
/// Evaluation pass bookkeeping: mute sound under muted channels/metas and
/// report which strips need sound updates.
pub fn eval_strips(ed:&mut Editing)->Vec<usize>{let mut dirty=Vec::new();
 fn walk(strips:&mut [Strip],channels:&[Channel],parent_muted:bool,dirty:&mut Vec<usize>){
  for s in strips.iter_mut(){
   let ch_muted=channels.iter().any(|c|c.index==s.channel&&c.is_muted());
   let muted=parent_muted||ch_muted||s.muted();
   if s.ty==StripType::Sound&&muted&&!s.muted(){s.flag|=SEQ_MUTE;dirty.push(s.id);}
   walk(&mut s.children,channels,muted,dirty);}}
 let channels=ed.channels.clone();walk(&mut ed.strips,&channels,false,&mut dirty);dirty}
pub fn scene_sequencer_is_used(strips:&[Strip],scene_id:usize)->bool{
 strips.iter().any(|s|(s.ty==StripType::Scene&&s.scene_id==Some(scene_id))
  ||scene_sequencer_is_used(&s.children,scene_id))}
impl Strip{
 pub fn is_effect_with_inputs(&self)->bool{self.effect_num_inputs()!=0}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ModifierKind{ColorBalance,Curves,HueCorrect,BrightContrast,Mask,WhiteBalance,
 Tonemap,Compositor,Equalizer,Pitch,Echo,Compressor}
impl ModifierKind{pub fn is_type_sound(self)->bool{
 matches!(self,ModifierKind::Equalizer|ModifierKind::Pitch|ModifierKind::Echo|ModifierKind::Compressor)}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn alloc_and_free(){let mut ed=Editing::new();
  let id=strip_alloc(&mut ed,10,2,StripType::Movie);
  assert_eq!(ed.strips[0].channel,2);ed.act_strip=Some(id);
  strip_free(&mut ed,id);assert!(ed.strips.is_empty());assert_eq!(ed.act_strip,None);}
 #[test] fn meta_stack_roundtrip(){let mut ed=Editing::new();
  let id=strip_alloc(&mut ed,1,1,StripType::Meta);
  meta_stack_set(&mut ed,Some(id));assert!(active_seqbase_is_meta(&ed));
  assert_eq!(meta_stack_pop(&mut ed),Some(id));assert!(!active_seqbase_is_meta(&ed));}
 #[test] fn duplicate_remaps_inputs(){let mut fx=Strip::new(5,"Cross",StripType::Cross,1.0,3,10);
  fx.input1=Some(5);let mut next=100;
  let dup=strip_duplicate_recursive(&fx,&mut next);
  assert_eq!(dup.id,100);assert_eq!(dup.input1,Some(100));}
 #[test] fn tool_settings_defaults(){let mut ed=Editing::new();
  assert_eq!(tool_settings_snap_distance_get(&ed),10);
  tool_settings_fit_method_set(&mut ed,2);assert_eq!(tool_settings_fit_method_get(&ed),2);}
 #[test] fn channel_validity(){let s=Strip::new(1,"A",StripType::Image,1.0,1,10);
  assert!(is_valid_strip_channel(&s));}
}
