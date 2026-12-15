// Rust conversion of upstream Blender file `source/blender/sequencer/intern/strip_retiming.cc` (commit 7d892b4e).
// Self-contained stand-in types; no upstream code copied.
// #![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/strip_retiming.cc";
pub const ORIGINAL_LINES: u32 = 1379;
pub const STATUS: &str = "written-partial: arc-segment tangent geometry approximated by smoothstep blend; key management, freeze/transition, speed and selection logic implemented";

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

// Retiming keys: evaluation, freeze frames, speed transitions, key
// add/remove/move, speed get/set and key selection.
pub const SEQ_SPEED_TRANSITION_IN:u32=1<<0; pub const SEQ_SPEED_TRANSITION_OUT:u32=1<<1;
pub const SEQ_FREEZE_FRAME_IN:u32=1<<2; pub const SEQ_FREEZE_FRAME_OUT:u32=1<<3;
pub const SEQ_KEY_SELECTED:u32=1<<4;
pub fn retiming_keys_get(strip:&Strip)->&[RetimingKey]{&strip.retiming_keys}
pub fn retiming_keys_count(strip:&Strip)->usize{strip.retiming_keys.len()}
pub fn retiming_has_keys(strip:&Strip)->bool{!strip.retiming_keys.is_empty()}
pub fn retiming_is_allowed(strip:&Strip)->bool{
 matches!(strip.ty,StripType::Movie|StripType::Image|StripType::Sound|StripType::Scene
  |StripType::MovieClip|StripType::Meta)}
pub fn retiming_show_keys(strip:&Strip)->bool{
 strip.flag&SEQ_SHOW_RETIMING!=0&&retiming_is_allowed(strip)}
pub fn retiming_is_last_key(strip:&Strip,index:usize)->bool{
 index+1==strip.retiming_keys.len()}
pub fn retiming_last_key_get(strip:&Strip)->Option<&RetimingKey>{strip.retiming_keys.last()}
pub fn retiming_key_index_get(strip:&Strip,frame:f64)->Option<usize>{
 strip.retiming_keys.iter().position(|k|(k.strip_frame_index-frame).abs()<1e-6)}
/// Fake keys sit just outside the visible handle range at content bounds.
pub fn left_fake_key_frame_get(strip:&Strip)->i32{strip.left_handle()-1}
pub fn right_fake_key_frame_get(strip:&Strip)->i32{strip.right_handle()}
pub fn fake_retiming_key_init(strip:&Strip,frame:i32)->RetimingKey{
 // Upstream: strip_frame_index is relative to content start, not absolute.
 let dur=strip.source_duration().max(1) as f32;
 let rel=frame-strip.left_handle();
 let factor=(rel as f32/dur).clamp(0.0,1.0);
 RetimingKey::new(rel as f64,factor)}
pub fn retiming_data_ensure(strip:&mut Strip){
 if strip.retiming_keys.is_empty()&&retiming_is_allowed(strip){
  // Upstream retiming_data_ensure: keys at index 0 and source_duration.
  let l=RetimingKey::new(0.0,0.0);
  let r=RetimingKey::new(strip.source_duration() as f64,1.0);
  strip.retiming_keys=vec![l,r];}}
pub fn retiming_data_clear(strip:&mut Strip){strip.retiming_keys.clear();}
pub fn ensure_left_and_right_keys(strip:&mut Strip){
 retiming_data_ensure(strip);
 strip.retiming_keys.sort_by(|a,b|a.strip_frame_index.partial_cmp(&b.strip_frame_index).unwrap());}
pub fn realize_fake_keys(strip:&mut Strip){ensure_left_and_right_keys(strip);}
pub fn retiming_key_get_by_frame(strip:&Strip,frame:i32)->Option<usize>{
 strip.retiming_keys.iter().position(|k|(k.strip_frame_index-frame as f64).abs()<0.5)}
pub fn retiming_find_segment_start_key(strip:&Strip,frame_index:f32)->Option<usize>{
 let mut found=None;
 for (i,k) in strip.retiming_keys.iter().enumerate(){
  if k.strip_frame_index<=frame_index as f64{found=Some(i);}else{break;}}found}
pub fn retiming_key_frame_get(strip:&Strip,key:&RetimingKey)->i32{
 strip.left_handle()+(key.strip_frame_index.round() as i32)}
/// Segment speed: content frames advanced per timeline frame, relative to 1.
pub fn retiming_key_speed_get(strip:&Strip,index:usize)->f32{
 let keys=&strip.retiming_keys;
 if keys.len()<2||index>=keys.len(){return 1.0;}
 let (a,b)=if index+1<keys.len(){(keys[index],keys[index+1])}
  else{(keys[index-1],keys[index])};
 let dt=(b.strip_frame_index-a.strip_frame_index) as f32;
 if dt<=0.0{return 0.0;}
 (b.retiming_factor-a.retiming_factor)*strip.source_duration() as f32/dt}
pub fn retiming_key_is_freeze_frame(key:&RetimingKey)->bool{
 key.flag&(SEQ_FREEZE_FRAME_IN|SEQ_FREEZE_FRAME_OUT)!=0}
pub fn retiming_key_is_transition_type(key:&RetimingKey)->bool{
 key.flag&(SEQ_SPEED_TRANSITION_IN|SEQ_SPEED_TRANSITION_OUT)!=0}
pub fn retiming_key_is_transition_start(key:&RetimingKey)->bool{
 key.flag&SEQ_SPEED_TRANSITION_IN!=0}
pub fn retiming_transition_start_get(strip:&Strip,index:usize)->Option<usize>{
 if strip.retiming_keys.get(index).map(|k|k.flag&SEQ_SPEED_TRANSITION_OUT!=0).unwrap_or(false){
  index.checked_sub(1)}else{Some(index)}}
/// Evaluate retiming: frame index -> factor in [0,1] of content range.
/// Transition segments blend with a smoothstep (arc approximation).
pub fn strip_retiming_evaluate(strip:&Strip,frame_index:f32)->f32{
 let keys=&strip.retiming_keys;if keys.is_empty(){return frame_index;}
 let x=frame_index as f64;
 if x<=keys[0].strip_frame_index{return keys[0].retiming_factor;}
 for w in keys.windows(2){let(a,b)=(w[0],w[1]);
  if x<=b.strip_frame_index{
   let span=(b.strip_frame_index-a.strip_frame_index).max(1e-9);
   let mut t=((x-a.strip_frame_index)/span) as f32;
   if retiming_key_is_transition_type(&a)||retiming_key_is_transition_type(&b){
    t=t*t*(3.0-2.0*t);}
   return a.retiming_factor+(b.retiming_factor-a.retiming_factor)*t;}}
 keys[keys.len()-1].retiming_factor}
fn insert_key_sorted(strip:&mut Strip,key:RetimingKey)->usize{
 let pos=strip.retiming_keys.iter()
  .position(|k|k.strip_frame_index>key.strip_frame_index)
  .unwrap_or(strip.retiming_keys.len());
 strip.retiming_keys.insert(pos,key);pos}
pub fn retiming_add_key(strip:&mut Strip,frame:i32)->Option<usize>{
 if !retiming_is_allowed(strip){return None;}
 ensure_left_and_right_keys(strip);
 if let Some(i)=retiming_key_get_by_frame(strip,frame){return Some(i);}
 let rel=(frame-strip.left_handle()) as f64;
 let factor=strip_retiming_evaluate(strip,rel as f32);
 Some(insert_key_sorted(strip,RetimingKey::new(rel,factor)))}
pub fn retiming_key_add_new_for_strip(strip:&mut Strip,frame:i32)->Option<usize>{
 retiming_add_key(strip,frame)}
/// Freeze frame: pair of keys with equal factor spanning `duration` frames.
pub fn retiming_add_freeze_frame(strip:&mut Strip,frame:i32,duration:i32)->Option<usize>{
 let start=retiming_add_key(strip,frame)?;
 let factor=strip.retiming_keys[start].retiming_factor;
 strip.retiming_keys[start].flag|=SEQ_FREEZE_FRAME_IN;
 let rel=(frame+duration.max(1)-strip.left_handle()) as f64;
 let mut end=RetimingKey::new(rel,factor);end.flag|=SEQ_FREEZE_FRAME_OUT;
 // Shift later keys right by the freeze duration.
 for k in strip.retiming_keys.iter_mut().skip(start+1){k.strip_frame_index+=duration as f64;}
 Some(insert_key_sorted(strip,end))}
/// Speed transition between two keys: mark segment ends as transition pair.
pub fn retiming_add_transition(strip:&mut Strip,frame:i32,duration:i32)->Option<usize>{
 let start=retiming_add_key(strip,frame)?;
 strip.retiming_keys[start].flag|=SEQ_SPEED_TRANSITION_IN;
 let end=retiming_add_key(strip,frame+duration.max(1))?;
 strip.retiming_keys[end].flag|=SEQ_SPEED_TRANSITION_OUT;
 strip.retiming_keys[end].original_strip_frame_index=
  strip.retiming_keys[end].strip_frame_index;
 Some(start)}
pub fn retiming_remove_key(strip:&mut Strip,index:usize){
 if index<strip.retiming_keys.len(){
  let key=strip.retiming_keys.remove(index);
  // Removing one half of a freeze/transition pair clears the partner flag.
  let partner_flag=if key.flag&SEQ_FREEZE_FRAME_IN!=0{SEQ_FREEZE_FRAME_OUT}
   else if key.flag&SEQ_FREEZE_FRAME_OUT!=0{SEQ_FREEZE_FRAME_IN}
   else if key.flag&SEQ_SPEED_TRANSITION_IN!=0{SEQ_SPEED_TRANSITION_OUT}
   else if key.flag&SEQ_SPEED_TRANSITION_OUT!=0{SEQ_SPEED_TRANSITION_IN}else{0};
  if partner_flag!=0{for k in strip.retiming_keys.iter_mut(){k.flag&=!partner_flag;}}}}
pub fn retiming_remove_multiple_keys(strip:&mut Strip,indices:&[usize]){
 let mut sorted=indices.to_vec();sorted.sort_unstable_by(|a,b|b.cmp(a));
 for i in sorted{retiming_remove_key(strip,i);}}
pub fn retiming_reset(strip:&mut Strip){
 retiming_data_clear(strip);retiming_data_ensure(strip);}
/// Move a key to a new frame, clamped between neighbours.
pub fn retiming_key_frame_set(strip:&mut Strip,index:usize,frame:i32){
 if index>=strip.retiming_keys.len(){return;}
 let rel=(frame-strip.left_handle()) as f64;
 let lo=if index>0{strip.retiming_keys[index-1].strip_frame_index+1.0}else{0.0};
 let hi=if index+1<strip.retiming_keys.len(){
  strip.retiming_keys[index+1].strip_frame_index-1.0}
  else{strip.source_duration() as f64};
 strip.retiming_keys[index].strip_frame_index=rel.clamp(lo,hi.max(lo));}
/// Set segment speed by moving the next key's factor.
pub fn retiming_key_speed_set(strip:&mut Strip,index:usize,speed:f32){
 if index+1>=strip.retiming_keys.len(){return;}
 let (a,b)=(strip.retiming_keys[index],strip.retiming_keys[index+1]);
 let dt=(b.strip_frame_index-a.strip_frame_index) as f32;
 let dur=strip.source_duration().max(1) as f32;
 strip.retiming_keys[index+1].retiming_factor=
  (a.retiming_factor+speed.max(0.0)*dt/dur).clamp(0.0,1.0);}
pub fn retiming_transition_key_frame_set(strip:&mut Strip,index:usize,frame:i32){
 retiming_key_frame_set(strip,index,frame);}
// Selection.
pub fn retiming_keys_are_selected(strips:&[Strip])->bool{
 strips.iter().any(|s|s.retiming_keys.iter().any(|k|k.flag&SEQ_KEY_SELECTED!=0))}
pub fn retiming_selection_clear(strips:&mut [Strip])->bool{let mut any=false;
 for s in strips.iter_mut(){for k in s.retiming_keys.iter_mut(){
  if k.flag&SEQ_KEY_SELECTED!=0{any=true;k.flag&=!SEQ_KEY_SELECTED;}}}any}
pub fn retiming_selection_append(key:&mut RetimingKey){key.flag|=SEQ_KEY_SELECTED;}
pub fn retiming_selection_remove(key:&mut RetimingKey){key.flag&=!SEQ_KEY_SELECTED;}
pub fn retiming_selection_copy(dst:&mut RetimingKey,src:&RetimingKey){
 dst.flag=(dst.flag&!SEQ_KEY_SELECTED)|(src.flag&SEQ_KEY_SELECTED);}
pub fn retiming_selection_get(strips:&[Strip])->Vec<(usize,usize)>{
 let mut out=Vec::new();
 for s in strips{for (i,k) in s.retiming_keys.iter().enumerate(){
  if k.flag&SEQ_KEY_SELECTED!=0{out.push((s.id,i));}}}out}
pub fn retiming_selection_contains(strip:&Strip,index:usize)->bool{
 strip.retiming_keys.get(index).map(|k|k.flag&SEQ_KEY_SELECTED!=0).unwrap_or(false)}
pub fn retiming_selection_has_whole_transition(strip:&Strip,index:usize)->bool{
 let Some(start)=retiming_transition_start_get(strip,index)else{return false};
 retiming_selection_contains(strip,start)&&retiming_selection_contains(strip,start+1)}
/// Sound animation follows retiming: report (frame, speed) samples.
pub fn retiming_sound_animation_data(strip:&Strip)->Vec<(i32,f32)>{
 (0..strip.retiming_keys.len()).map(|i|
  (retiming_key_frame_get(strip,&strip.retiming_keys[i]),
   retiming_key_speed_get(strip,i))).collect()}
#[cfg(test)] mod tests{use super::*;
 fn movie()->Strip{let mut s=Strip::new(1,"M",StripType::Movie,10.0,1,100);
  retiming_data_ensure(&mut s);s}
 #[test] fn ensure_bounds(){let s=movie();assert_eq!(retiming_keys_count(&s),2);
  assert_eq!(strip_retiming_evaluate(&s,0.0),0.0);
  assert!((strip_retiming_evaluate(&s,100.0)-1.0).abs()<1e-6);}
 #[test] fn add_and_speed(){let mut s=movie();
  let i=retiming_add_key(&mut s,60).unwrap();
  assert!((retiming_key_speed_get(&s,i)-1.0).abs()<0.01);
  retiming_key_speed_set(&mut s,i,0.5);
  assert!((retiming_key_speed_get(&s,i)-0.5).abs()<0.01);}
 #[test] fn freeze_holds_factor(){let mut s=movie();
  retiming_add_freeze_frame(&mut s,40,20);
  let a=strip_retiming_evaluate(&s,35.0);let b=strip_retiming_evaluate(&s,45.0);
  assert!((a-b).abs()<1e-6);}
 #[test] fn remove_and_reset(){let mut s=movie();retiming_add_key(&mut s,60);
  assert_eq!(retiming_keys_count(&s),3);retiming_reset(&mut s);
  assert_eq!(retiming_keys_count(&s),2);}
 #[test] fn selection(){let mut s=movie();
  retiming_selection_append(&mut s.retiming_keys[0]);
  assert!(retiming_keys_are_selected(&[s.clone()]));
  assert!(retiming_selection_clear(&mut [s]));}
}
