//! Rust conversion of upstream Blender file `source/blender/sequencer/intern/render.cc` (commit 7d892b4e).
//! Self-contained stand-in types; no upstream code copied.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/render.cc";
pub const ORIGINAL_LINES: u32 = 2347;
pub const STATUS: &str = "written-partial: GPU/compositor, movie/image/scene/mask source rendering and cache omitted; strip-stack compositing, blend modes, transform/crop preprocess and recursion logic implemented on owned RGBA buffers";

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

//! Sequencer rendering core: render data, strip stack compositing with
//! blend modes and early-outs, transform/crop preprocessing, color-space
//! tagging, multiview naming and missing-media placeholder.
use std::collections::HashSet;
#[derive(Clone,Debug,PartialEq)]
pub struct Image{pub width:i32,pub height:i32,pub channels:usize,pub pixels:Vec<f32>,
 pub colorspace:String,pub is_float:bool}
impl Image{
 pub fn new(width:i32,height:i32)->Self{let n=(width.max(0)*height.max(0)) as usize;
  Self{width,height,channels:4,pixels:vec![0.0;n*4],colorspace:String::new(),is_float:true}}
 pub fn solid(width:i32,height:i32,rgba:[f32;4])->Self{let mut im=Self::new(width,height);
  for px in im.pixels.chunks_exact_mut(4){px.copy_from_slice(&rgba);}im}
 pub fn is_opaque(&self)->bool{self.channels>=4&&
  self.pixels.chunks_exact(self.channels.max(1)).all(|p|p[3]>=0.999)}
 pub fn multiply(&mut self,fmul:f32,multiply_alpha:bool){
  for px in self.pixels.chunks_exact_mut(self.channels.max(1)){
   for c in px.iter_mut().take(3){*c*=fmul;}
   if multiply_alpha&&px.len()>3{px[3]*=fmul;}}}
}
#[derive(Clone,Debug,Default)]
pub struct SeqResult{pub image:Option<Image>,pub translation:[f32;2],
 pub is_opaque_before_transform:bool}
impl SeqResult{pub fn invalid()->Self{Self::default()}
 pub fn from_image(image:Image)->Self{let op=image.is_opaque();
  Self{image:Some(image),translation:[0.0,0.0],is_opaque_before_transform:op}}
 pub fn is_valid(&self)->bool{self.image.is_some()}}
#[derive(Clone,Debug,Default)]
pub struct SeqRenderState{pub scenes_in_progress:HashSet<usize>,
 pub strips_in_progress:HashSet<usize>,pub is_current_frame:bool}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct StripScreenQuad{pub v0:[f32;2],pub v1:[f32;2],pub v2:[f32;2],pub v3:[f32;2]}
impl StripScreenQuad{pub fn is_empty(&self)->bool{
 self.v0==self.v1&&self.v2==self.v3&&self.v0==self.v2}
 pub fn bounds(&self)->([f32;2],[f32;2]){let cs=[self.v0,self.v1,self.v2,self.v3];
  let mut lo=cs[0];let mut hi=cs[0];
  for c in cs{lo=[lo[0].min(c[0]),lo[1].min(c[1])];hi=[hi[0].max(c[0]),hi[1].max(c[1])];}(lo,hi)}}
#[derive(Clone,Debug)]
pub struct RenderData{pub scene:Scene,pub width:i32,pub height:i32,pub preview:bool,
 pub render_size:i32,pub use_proxies:bool}
impl RenderData{pub fn new(scene:Scene)->Self{let(w,h)=(scene.width,scene.height);
 Self{scene,width:w,height:h,preview:false,render_size:100,use_proxies:false}}}
pub fn render_new_render_data(scene:Scene,preview:bool)->RenderData{
 let mut rd=RenderData::new(scene);rd.preview=preview;rd}
/// Proxy render-size enum to scale factor (25/50/75/100 percent, scene scale).
pub fn get_render_scale_factor(render_size:i32,scene_render_scale:i16)->f32{
 let base=match render_size{0=>1.0,1=>0.25,2=>0.5,3=>0.75,_=>1.0};
 base*(scene_render_scale as f32/100.0)}
pub fn seq_imbuf_assign_sequencer_space(scene:&Scene,ibuf:&mut Image){
 ibuf.colorspace=if scene.sequencer_space.is_empty(){
  "Linear Rec.709".to_string()}else{scene.sequencer_space.clone()};}
fn ensure_ibuf_is_color_space(ibuf:&mut Image,make_float:bool,to:&str){
 if make_float{ibuf.is_float=true;}ibuf.colorspace=to.to_string();}
pub fn ensure_ibuf_is_sequencer_space(scene:&Scene,ibuf:&mut Image,make_float:bool){
 let target=if scene.sequencer_space.is_empty(){"Linear Rec.709".to_string()}
  else{scene.sequencer_space.clone()};
 ensure_ibuf_is_color_space(ibuf,make_float,&target);}
pub fn ensure_ibuf_is_linear_space(ibuf:&mut Image,make_float:bool){
 ensure_ibuf_is_color_space(ibuf,make_float,"Linear Rec.709");}
/// Expand 1/3-channel buffers to RGBA, as most sequencer code assumes 4.
pub fn ensure_ibuf_is_rgba(ibuf:&mut Image){
 if ibuf.channels==4{return;}
 let n=(ibuf.width.max(0)*ibuf.height.max(0)) as usize;let old=ibuf.channels.max(1);
 let mut out=vec![0.0;n*4];
 for i in 0..n{let src=&ibuf.pixels[i*old..(i+1)*old.min(ibuf.pixels.len()-i*old)];
  out[i*4]=src[0];out[i*4+1]=*src.get(1).unwrap_or(&src[0]);
  out[i*4+2]=*src.get(2).unwrap_or(&src[0]);out[i*4+3]=*src.get(3).unwrap_or(&1.0);}
 ibuf.pixels=out;ibuf.channels=4;}
pub fn render_is_muted(channels:&[Channel],strip:&Strip)->bool{
 strip.muted()||channels.iter().any(|c|c.index==strip.channel&&c.is_muted())}
pub fn sequencer_use_transform(strip:&Strip)->bool{
 strip.use_transform||strip.offset!=[0.0,0.0]||strip.scale!=[1.0,1.0]
  ||strip.rotation!=0.0||strip.flag&(SEQ_FLIPX|SEQ_FLIPY)!=0}
pub fn sequencer_use_crop(strip:&Strip)->bool{strip.use_crop&&strip.crop!=[0;4]}
pub fn seq_input_have_to_preprocess(strip:&Strip)->bool{
 sequencer_use_transform(strip)||sequencer_use_crop(strip)
  ||strip.flag&SEQ_MULTIPLY_ALPHA!=0}
pub fn get_strip_screen_quad(context:&RenderData,strip:&Strip)->StripScreenQuad{
 let size=if strip.source_size[0]>0{strip.source_size}else{[context.width,context.height]};
 let (hw,hh)=(size[0] as f32*strip.scale[0]/2.0,size[1] as f32*strip.scale[1]/2.0);
 let c=[context.width as f32/2.0+strip.offset[0],context.height as f32/2.0+strip.offset[1]];
 let (cos,sin)=(strip.rotation.cos(),strip.rotation.sin());
 let corner=|x:f32,y:f32|[c[0]+x*cos-y*sin,c[1]+x*sin+y*cos];
 StripScreenQuad{v0:corner(-hw,-hh),v1:corner(hw,-hh),v2:corner(hw,hh),v3:corner(-hw,hh)}}
fn is_quad_a_inside_b(a:&StripScreenQuad,b:&StripScreenQuad)->bool{
 let (alo,ahi)=a.bounds();let (blo,bhi)=b.bounds();
 alo[0]>=blo[0]&&alo[1]>=blo[1]&&ahi[0]<=bhi[0]&&ahi[1]<=bhi[1]}
pub fn is_strip_covering_screen(context:&RenderData,strip:&Strip)->bool{
 let q=get_strip_screen_quad(context,strip);let (lo,hi)=q.bounds();
 lo[0]<=0.0&&lo[1]<=0.0&&hi[0]>=context.width as f32&&hi[1]>=context.height as f32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum StripEarlyOut{None,ReplaceBelow,Transparent}
/// Blend modes where an opaque upper strip hides everything below.
pub fn strip_get_early_out_for_blend_mode(strip:&Strip)->StripEarlyOut{
 if strip.blend_opacity<=0.0{return StripEarlyOut::Transparent;}
 match strip.blend_mode{0|11=>StripEarlyOut::ReplaceBelow,_=>StripEarlyOut::None}}
pub fn seq_must_swap_input_in_blend_mode(strip:&Strip)->bool{strip.blend_mode==12}
fn blend_pixel(mode:u32,below:[f32;4],above:[f32;4],opacity:f32)->[f32;4]{
 let a=(above[3]*opacity).clamp(0.0,1.0);
 let mix=|b:f32,t:f32|b+(t-b)*a;
 match mode{
  0=>[above[0],above[1],above[2],above[3]*opacity], // replace
  9=>[below[0]+above[0]*a,below[1]+above[1]*a,below[2]+above[2]*a,below[3].max(a)], // add
  10=>[below[0]-above[0]*a,below[1]-above[1]*a,below[2]-above[2]*a,below[3]], // sub
  14=>[mix(below[0],below[0]*above[0]),mix(below[1],below[1]*above[1]),
       mix(below[2],below[2]*above[2]),below[3]], // mul
  43=>{let s=|b:f32,t:f32|1.0-(1.0-b)*(1.0-t);
       [mix(below[0],s(below[0],above[0])),mix(below[1],s(below[1],above[1])),
        mix(below[2],s(below[2],above[2])),below[3]]} // screen
  _=>[mix(below[0],above[0]),mix(below[1],above[1]),mix(below[2],above[2]),
      a+below[3]*(1.0-a)], // alpha over / cross family
 }}
/// Composite `above` onto `below` in place (same dimensions assumed).
pub fn composite_over(below:&mut Image,above:&Image,strip:&Strip){
 let opacity=(strip.blend_opacity/100.0).clamp(0.0,1.0)*strip.mul;
 let n=below.pixels.len().min(above.pixels.len());
 for i in (0..n).step_by(4){
  let b=[below.pixels[i],below.pixels[i+1],below.pixels[i+2],below.pixels[i+3]];
  let a=[above.pixels[i],above.pixels[i+1],above.pixels[i+2],above.pixels[i+3]];
  let out=blend_pixel(strip.blend_mode,b,a,opacity);
  below.pixels[i..i+4].copy_from_slice(&out);}}
/// Crop then nearest-neighbour scale/translate into render size.
pub fn sequencer_preprocess_transform_crop(input:&Image,strip:&Strip,
 out_w:i32,out_h:i32)->Image{
 let (cl,cr,ct,cb)=if sequencer_use_crop(strip){
  (strip.crop[0],strip.crop[1],strip.crop[2],strip.crop[3])}else{(0,0,0,0)};
 let src_w=(input.width-cl-cr).max(1);let src_h=(input.height-ct-cb).max(1);
 let mut out=Image::new(out_w,out_h);
 let (cos,sin)=((-strip.rotation).cos(),(-strip.rotation).sin());
 for y in 0..out_h{for x in 0..out_w{
  let dx=(x as f32-out_w as f32/2.0-strip.offset[0])/strip.scale[0].max(1e-6);
  let dy=(y as f32-out_h as f32/2.0-strip.offset[1])/strip.scale[1].max(1e-6);
  let rx=dx*cos-dy*sin;let ry=dx*sin+dy*cos;
  let mut sx=(rx+src_w as f32/2.0) as i32+cl;
  let mut sy=(ry+src_h as f32/2.0) as i32+ct;
  if strip.flag&SEQ_FLIPX!=0{sx=input.width-1-sx;}
  if strip.flag&SEQ_FLIPY!=0{sy=input.height-1-sy;}
  if sx>=0&&sy>=0&&sx<input.width&&sy<input.height{
   let si=((sy*input.width+sx) as usize)*4;let di=((y*out_w+x) as usize)*4;
   out.pixels[di..di+4].copy_from_slice(&input.pixels[si..si+4]);}}}
 if strip.flag&SEQ_MULTIPLY_ALPHA!=0{
  for px in out.pixels.chunks_exact_mut(4){let a=px[3];px[0]*=a;px[1]*=a;px[2]*=a;}}
 out}
pub fn create_missing_media_image(width:i32,height:i32)->Image{
 // Magenta/black checker placeholder for missing media.
 let mut im=Image::new(width,height);
 for y in 0..height{for x in 0..width{
  let i=((y*width+x) as usize)*4;
  let on=((x/16)+(y/16))%2==0;
  im.pixels[i..i+4].copy_from_slice(if on{&[1.0,0.0,1.0,1.0]}else{&[0.0,0.0,0.0,1.0]});}}
 im}
/// Multiview: strip uses views and filepath carries a view token.
pub fn seq_strip_do_multiview_render(strip:&Strip,filepath:&str)->Option<String>{
 if strip.flag&SEQ_USE_VIEWS==0{return None;}
 for token in ["%L","%R","_L.","_R.","left","right"]{
  if filepath.contains(token){return Some(token.to_string());}}None}
/// Render one strip's owned source image (color/text/effect inputs are
/// resolved by the stack renderer; file sources are the caller's job).
pub fn seq_render_strip(context:&RenderData,state:&mut SeqRenderState,strip:&Strip,
 source:Option<Image>)->SeqResult{
 if !state.strips_in_progress.insert(strip.id){return SeqResult::invalid();}
 let result=match strip.ty{
  StripType::Color=>SeqResult::from_image(
   Image::solid(context.width,context.height,strip.color)),
  StripType::Sound|StripType::SoundHd=>SeqResult::invalid(),
  _=>match source{Some(img)=>SeqResult::from_image(img),None=>SeqResult::invalid()}};
 state.strips_in_progress.remove(&strip.id);
 let mut result=result;
 if let Some(img)=result.image.take(){
  let mut img=img;ensure_ibuf_is_rgba(&mut img);
  ensure_ibuf_is_sequencer_space(&context.scene,&mut img,
   strip.flag&SEQ_MAKE_FLOAT!=0);
  result.is_opaque_before_transform=img.is_opaque();
  result.image=Some(if seq_input_have_to_preprocess(strip){
   sequencer_preprocess_transform_crop(&img,strip,context.width,context.height)}
   else{img});}
 result}
/// Composite all strips intersecting `frame`, bottom channel first, with
/// opaque early-out skipping hidden lower strips.
pub fn seq_render_give_ibuf_seqbase(context:&RenderData,state:&mut SeqRenderState,
 strips:&[Strip],channels:&[Channel],frame:f32,
 sources:&dyn Fn(&Strip)->Option<Image>)->SeqResult{
 let mut visible:Vec<&Strip>=strips.iter()
  .filter(|s|s.intersects_frame(frame as i32)&&!render_is_muted(channels,s)
   &&s.ty.generates_image()).collect();
 visible.sort_by_key(|s|s.channel);
 // Early-out: drop strips below the topmost opaque replace/alpha-over.
 let mut start=0;
 for (i,s) in visible.iter().enumerate(){
  if strip_get_early_out_for_blend_mode(s)==StripEarlyOut::ReplaceBelow
   &&is_strip_covering_screen(context,s){start=i;}}
 let mut canvas=Image::solid(context.width,context.height,[0.0,0.0,0.0,0.0]);
 let mut any=false;
 for strip in &visible[start..]{
  if strip_get_early_out_for_blend_mode(strip)==StripEarlyOut::Transparent{continue;}
  let res=seq_render_strip(context,state,strip,sources(strip));
  if let Some(img)=res.image{any=true;
   if img.width==canvas.width&&img.height==canvas.height{
    composite_over(&mut canvas,&img,strip);}}}
 if any{SeqResult::from_image(canvas)}else{SeqResult::invalid()}}
pub fn render_give_ibuf_direct(context:&RenderData,strip:&Strip,
 source:Option<Image>)->SeqResult{
 let mut state=SeqRenderState::default();
 seq_render_strip(context,&mut state,strip,source)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn rgba_expansion(){let mut im=Image{width:1,height:1,channels:3,
  pixels:vec![0.2,0.4,0.6],colorspace:String::new(),is_float:false};
  ensure_ibuf_is_rgba(&mut im);assert_eq!(im.pixels,vec![0.2,0.4,0.6,1.0]);}
 #[test] fn alpha_over_blend(){let mut below=Image::solid(1,1,[1.0,0.0,0.0,1.0]);
  let above=Image::solid(1,1,[0.0,0.0,1.0,0.5]);
  let s=Strip::new(1,"A",StripType::Image,1.0,1,10);
  composite_over(&mut below,&above,&s);
  assert!((below.pixels[0]-0.5).abs()<1e-6);assert!((below.pixels[2]-0.5).abs()<1e-6);}
 #[test] fn stack_order_and_mute(){let sc=Scene{width:2,height:2,..Default::default()};
  let ctx=RenderData::new(sc);
  let mut red=Strip::new(1,"R",StripType::Color,1.0,1,10);red.color=[1.0,0.0,0.0,1.0];
  let mut blue=Strip::new(2,"B",StripType::Color,1.0,2,10);blue.color=[0.0,0.0,1.0,1.0];
  blue.flag|=SEQ_MUTE;let mut state=SeqRenderState::default();
  let res=seq_render_give_ibuf_seqbase(&ctx,&mut state,&[red,blue],&[],5.0,&|_|None);
  assert!(res.is_valid());assert_eq!(res.image.unwrap().pixels[0],1.0);}
 #[test] fn recursion_blocked(){let ctx=RenderData::new(Scene::default());
  let s=Strip::new(1,"C",StripType::Color,1.0,1,10);
  let mut state=SeqRenderState::default();state.strips_in_progress.insert(1);
  assert!(!seq_render_strip(&ctx,&mut state,&s,None).is_valid());}
 #[test] fn scale_factor(){assert_eq!(get_render_scale_factor(2,100),0.5);}
}
