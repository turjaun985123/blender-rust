// Rust conversion of upstream Blender file `source/blender/sequencer/intern/strip_relations.cc` (commit 7d892b4e).
// Self-contained stand-in types; no upstream code copied.
// #![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/strip_relations.cc";
pub const ORIGINAL_LINES: u32 = 479;
pub const STATUS: &str = "written-partial: preview-cache storage and depsgraph tagging omitted; invalidation ranges, recursion checks and uid logic implemented";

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

// Cache invalidation relations, scene-recursion checks and session UIDs.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CacheCleanup{All,Unused,FinalOnly}
pub const CACHE_STORE_RAW:u32=1<<0; pub const CACHE_STORE_FINAL_OUT:u32=1<<3;
pub const CACHE_PREFETCH_ENABLE:u32=1<<10;
#[derive(Clone,Debug,Default)]
pub struct CacheState{pub flag:u32,pub entries:Vec<(usize,i32)>,pub budget_bytes:usize,
 pub used_bytes:usize,pub entry_bytes:usize}
impl CacheState{
 pub fn new(flag:u32,budget_bytes:usize)->Self{Self{flag,entries:Vec::new(),
  budget_bytes,used_bytes:0,entry_bytes:1<<20}}
 pub fn store(&mut self,strip:usize,frame:i32){
  if !self.entries.contains(&(strip,frame)){self.entries.push((strip,frame));
   self.used_bytes+=self.entry_bytes;}}
 pub fn is_full(&self)->bool{self.budget_bytes>0&&self.used_bytes>=self.budget_bytes}
 pub fn cleanup(&mut self,mode:CacheCleanup){
  match mode{CacheCleanup::All=>{self.entries.clear();self.used_bytes=0;}
   CacheCleanup::Unused|CacheCleanup::FinalOnly=>{self.evict_to_budget();}}}
 pub fn evict_to_budget(&mut self)->bool{let mut evicted=false;
  while self.is_full()&&!self.entries.is_empty(){
   self.entries.remove(0);self.used_bytes=self.used_bytes.saturating_sub(self.entry_bytes);
   evicted=true;}evicted}
 pub fn invalidate_range(&mut self,strip:usize,range:(i32,i32)){
  self.entries.retain(|&(id,f)|!(id==strip&&f>=range.0&&f<range.1));
  self.used_bytes=self.entries.len()*self.entry_bytes;}
}
pub fn is_cache_full(cache:&CacheState)->bool{cache.is_full()}
pub fn evict_caches_if_full(cache:&mut CacheState)->bool{
 if cache.is_full(){cache.evict_to_budget()}else{false}}
pub fn cache_cleanup(cache:&mut CacheState,mode:CacheCleanup){cache.cleanup(mode);}
pub fn cache_settings_changed(cache:&mut CacheState,new_flag:u32){
 cache.flag=new_flag;
 if new_flag&(CACHE_STORE_RAW|CACHE_STORE_FINAL_OUT)==0{cache.cleanup(CacheCleanup::All);}}
/// Frame range affected by a strip including effects consuming it.
pub fn update_range_with_effects(strip:&Strip,all:&[Strip])->(i32,i32){
 let mut range=(strip.left_handle(),strip.right_handle());
 for s in all{if s.input1==Some(strip.id)||s.input2==Some(strip.id){
  range.0=range.0.min(s.left_handle());range.1=range.1.max(s.right_handle());
  let sub=update_range_with_effects(s,all);
  range.0=range.0.min(sub.0);range.1=range.1.max(sub.1);}}range}
pub fn relations_invalidate_cache_raw(cache:&mut CacheState,strip:&Strip){
 cache.invalidate_range(strip.id,(strip.left_handle(),strip.right_handle()));}
pub fn relations_invalidate_cache(cache:&mut CacheState,strip:&Strip,all:&[Strip]){
 let range=update_range_with_effects(strip,all);
 cache.invalidate_range(strip.id,range);
 for s in all{if s.input1==Some(strip.id)||s.input2==Some(strip.id){
  cache.invalidate_range(s.id,range);}}}
pub fn relations_invalidate_scene_strips(cache:&mut CacheState,strips:&[Strip],scene_id:usize){
 for s in strips{if s.ty==StripType::Scene&&s.scene_id==Some(scene_id){
   relations_invalidate_cache_raw(cache,s);}
  relations_invalidate_scene_strips(cache,&s.children,scene_id);}}
pub fn relations_invalidate_generator_strips(cache:&mut CacheState,strips:&[Strip]){
 for s in strips{if matches!(s.ty,StripType::Color|StripType::Text|StripType::Adjustment){
   relations_invalidate_cache_raw(cache,s);}
  relations_invalidate_generator_strips(cache,&s.children);}}
pub fn relations_free_imbuf(cache:&mut CacheState,for_render:bool){
 if !for_render{cache.cleanup(CacheCleanup::All);}}
pub fn relations_refresh_all(cache:&mut CacheState,strips:&[Strip]){
 for s in strips{relations_invalidate_cache(cache,s,strips);}}
/// True when rendering `scene_id` would recurse through scene strips.
pub fn relations_check_scene_recursion(strips:&[Strip],scene_id:usize,
 scene_strips:&dyn Fn(usize)->Vec<Strip>)->bool{
 fn walk(strips:&[Strip],target:usize,seen:&mut Vec<usize>,
  f:&dyn Fn(usize)->Vec<Strip>)->bool{
  for s in strips{
   if s.ty==StripType::Scene{if let Some(sid)=s.scene_id{
    if sid==target{return true;}
    if !seen.contains(&sid){seen.push(sid);
     if walk(&f(sid),target,seen,f){return true;}}}}
   if walk(&s.children,target,seen,f){return true;}}false}
 walk(strips,scene_id,&mut Vec::new(),scene_strips)}
pub fn relations_render_loop_check(main_id:usize,strip:&Strip,all:&[Strip])->bool{
 // A strip renders in a loop if it (transitively) consumes itself.
 fn reaches(from:&Strip,target:usize,all:&[Strip],depth:usize)->bool{
  if depth>64{return false;}
  [from.input1,from.input2].into_iter().flatten().any(|id|
   id==target||find_strip(all,id).map(|s|reaches(s,target,all,depth+1)).unwrap_or(false))}
 strip.id==main_id||reaches(strip,main_id,all,0)}
pub fn exists_in_seqbase(strip_id:usize,strips:&[Strip])->bool{
 strips.iter().any(|s|s.id==strip_id||exists_in_seqbase(strip_id,&s.children))}
static NEXT_UID:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
pub fn relations_session_uid_generate(strip:&mut Strip){
 strip.session_uid=NEXT_UID.fetch_add(1,std::sync::atomic::Ordering::Relaxed);}
pub fn relations_check_uids_unique(strips:&[Strip])->Vec<u64>{
 let mut seen=std::collections::HashSet::new();let mut dup=Vec::new();
 fn walk(strips:&[Strip],seen:&mut std::collections::HashSet<u64>,dup:&mut Vec<u64>){
  for s in strips{if s.session_uid!=0&&!seen.insert(s.session_uid){dup.push(s.session_uid);}
   walk(&s.children,seen,dup);}}
 walk(strips,&mut seen,&mut dup);dup}
#[cfg(test)] mod tests{use super::*;
 #[test] fn cache_evicts_oldest(){let mut c=CacheState::new(CACHE_STORE_RAW,2<<20);
  c.store(1,1);c.store(1,2);c.store(1,3);assert!(is_cache_full(&c));
  assert!(evict_caches_if_full(&mut c));assert_eq!(c.entries.len(),1);}
 #[test] fn range_includes_effects(){let a=Strip::new(1,"A",StripType::Movie,10.0,1,50);
  let mut fx=Strip::new(2,"Glow",StripType::Glow,5.0,2,80);fx.input1=Some(1);
  let all=vec![a.clone(),fx];assert_eq!(update_range_with_effects(&a,&all),(5,85));}
 #[test] fn recursion_detected(){let mut s=Strip::new(1,"Scene",StripType::Scene,1.0,1,10);
  s.scene_id=Some(7);
  assert!(relations_check_scene_recursion(&[s],7,&|_|vec![]));}
 #[test] fn uids_unique(){let mut a=Strip::new(1,"A",StripType::Image,1.0,1,10);
  let mut b=a.clone();b.id=2;
  relations_session_uid_generate(&mut a);relations_session_uid_generate(&mut b);
  assert!(relations_check_uids_unique(&[a,b]).is_empty());}
}
