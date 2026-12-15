//! Rust equivalent of upstream `source/blender/editors/transform/transform_snap_sequencer.cc` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_snap_sequencer.cc";
pub const ORIGINAL_LINES: u32 = 656;
pub const STATUS: &str = "written-partial: sequencer strip/render access via stand-ins; drag-drop drawing as point list";

/// DNA eSequencerSnapMode / eSequencerSnapFlag bits.
pub mod seq_snap{pub const TO_STRIPS:u32=1<<0;pub const TO_CURRENT_FRAME:u32=1<<1;pub const TO_STRIP_HOLD:u32=1<<2;
 pub const TO_MARKERS:u32=1<<3;pub const TO_PREVIEW_BORDERS:u32=1<<4;pub const TO_PREVIEW_CENTER:u32=1<<5;
 pub const TO_STRIPS_PREVIEW:u32=1<<6;pub const TO_RETIMING:u32=1<<7;pub const TO_INCREMENT:u32=1<<8;pub const TO_FRAME_RANGE:u32=1<<9;
 pub const IGNORE_MUTED:u32=1<<0;pub const IGNORE_SOUND:u32=1<<1;pub const CURRENT_FRAME_TO_STRIPS:u32=1<<2;
 pub const TO_ALL_CHANNEL_STRIPS:u32=1<<3;
 pub const DEFAULT_MODE:u32=TO_STRIPS|TO_CURRENT_FRAME|TO_STRIP_HOLD|TO_MARKERS|TO_RETIMING|TO_PREVIEW_BORDERS|TO_PREVIEW_CENTER|TO_STRIPS_PREVIEW|TO_FRAME_RANGE;}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum StripKind{#[default]Movie,Sound,Image,Effect,Meta,Text}
#[derive(Clone,Debug,Default)] pub struct Strip{pub name:String,pub channel:i32,pub start:i32,pub end:i32,
 pub hold_start:i32,pub hold_end:i32,pub kind:StripKind,pub muted:bool,pub selected:bool,
 pub preview_rect:[f32;4],pub retiming_keys:Vec<i32>}
impl Strip{pub fn is_effect(&self)->bool{self.kind==StripKind::Effect}
 pub fn contains_frame(&self,f:i32)->bool{f>=self.start&&f<self.end}}
#[derive(Clone,Debug,Default)] pub struct TransSeqSnapData{pub sources_timeline:Vec<i32>,pub targets_timeline:Vec<i32>,
 pub sources_preview:Vec<[f32;2]>,pub targets_preview:Vec<[f32;2]>}
#[derive(Clone,Debug)] pub struct TransInfo{pub snap_mode:u32,pub snap_flag:u32,pub current_frame:i32,pub markers:Vec<i32>,
 pub frame_range:[i32;2],pub preview_size:[f32;2],pub view_zoom:f32,pub strips:Vec<Strip>,pub active_channel:i32,
 pub snap_source:[f32;3],pub snap_target:[f32;3],pub value:f32}
impl Default for TransInfo{fn default()->Self{Self{snap_mode:seq_snap::DEFAULT_MODE,snap_flag:seq_snap::TO_ALL_CHANNEL_STRIPS,
 current_frame:1,markers:Vec::new(),frame_range:[1,250],preview_size:[1920.0,1080.0],view_zoom:1.0,
 strips:Vec::new(),active_channel:1,snap_source:[0.0;3],snap_target:[0.0;3],value:0.0}}}
pub fn snap_distance_view_threshold_get(t:&TransInfo)->f32{let z=if t.view_zoom>0.0{t.view_zoom}else{1.0};30.0/z}
pub fn snap_distance_frame_threshold_get(t:&TransInfo)->i32{snap_distance_view_threshold_get(t).round() as i32}
fn strip_usable(t:&TransInfo,s:&Strip)->bool{
 if s.muted&&t.snap_flag&seq_snap::IGNORE_MUTED!=0{return false;}
 if s.kind==StripKind::Sound&&t.snap_flag&seq_snap::IGNORE_SOUND!=0{return false;}
 if t.snap_flag&seq_snap::TO_ALL_CHANNEL_STRIPS==0&&s.channel!=t.active_channel{return false;}true}
pub fn query_strip_sources_timeline(t:&TransInfo)->Vec<i32>{
 t.strips.iter().filter(|s|s.selected).flat_map(|s|[s.start,s.end]).collect()}
pub fn query_strip_targets_timeline(t:&TransInfo)->Vec<i32>{let mut out=Vec::new();
 if t.snap_mode&seq_snap::TO_CURRENT_FRAME!=0{out.push(t.current_frame);}
 if t.snap_mode&seq_snap::TO_MARKERS!=0{out.extend(&t.markers);}
 if t.snap_mode&seq_snap::TO_FRAME_RANGE!=0{out.extend(t.frame_range);}
 for s in t.strips.iter().filter(|s|strip_usable(t,s)&&!s.selected){
  if t.snap_mode&seq_snap::TO_STRIPS!=0{out.extend([s.start,s.end]);}
  if t.snap_mode&seq_snap::TO_STRIP_HOLD!=0&&!s.is_effect(){out.extend([s.hold_start,s.hold_end]);}
  if t.snap_mode&seq_snap::TO_RETIMING!=0{out.extend(&s.retiming_keys);}}
 out.sort_unstable();out.dedup();out}
pub fn query_strip_sources_preview(t:&TransInfo)->Vec<[f32;2]>{
 t.strips.iter().filter(|s|s.selected).flat_map(|s|{let r=s.preview_rect;
  [[r[0],r[1]],[r[2],r[1]],[r[0],r[3]],[r[2],r[3]],[(r[0]+r[2])*0.5,(r[1]+r[3])*0.5]]}).collect()}
pub fn query_strip_targets_preview(t:&TransInfo)->Vec<[f32;2]>{let mut out=Vec::new();let [w,h]=t.preview_size;
 if t.snap_mode&seq_snap::TO_PREVIEW_BORDERS!=0{out.extend([[0.0,0.0],[w,0.0],[0.0,h],[w,h],[w*0.5,0.0],[w*0.5,h],[0.0,h*0.5],[w,h*0.5]]);}
 if t.snap_mode&seq_snap::TO_PREVIEW_CENTER!=0{out.push([w*0.5,h*0.5]);}
 if t.snap_mode&seq_snap::TO_STRIPS_PREVIEW!=0{for s in t.strips.iter().filter(|s|strip_usable(t,s)&&!s.selected){
   let r=s.preview_rect;out.extend([[r[0],r[1]],[r[2],r[3]],[(r[0]+r[2])*0.5,(r[1]+r[3])*0.5]]);}}
 out}
pub fn cmp_fn(a:&i32,b:&i32)->std::cmp::Ordering{a.cmp(b)}
pub fn build_sources_timeline(t:&TransInfo)->Vec<i32>{query_strip_sources_timeline(t)}
pub fn build_sources_timeline_retiming(t:&TransInfo)->Vec<i32>{
 t.strips.iter().filter(|s|s.selected).flat_map(|s|s.retiming_keys.iter().copied()).collect()}
pub fn build_sources_preview(t:&TransInfo)->Vec<[f32;2]>{query_strip_sources_preview(t)}
pub fn build_targets_timeline(t:&TransInfo)->Vec<i32>{query_strip_targets_timeline(t)}
pub fn build_targets_preview(t:&TransInfo)->Vec<[f32;2]>{query_strip_targets_preview(t)}
pub fn build_snap_data_timeline(t:&TransInfo)->TransSeqSnapData{TransSeqSnapData{
 sources_timeline:build_sources_timeline(t),targets_timeline:build_targets_timeline(t),..Default::default()}}
pub fn build_snap_data_preview(t:&TransInfo)->TransSeqSnapData{TransSeqSnapData{
 sources_preview:build_sources_preview(t),targets_preview:build_targets_preview(t),..Default::default()}}
pub fn snap_sequencer_data_build(t:&TransInfo)->TransSeqSnapData{TransSeqSnapData{
 sources_timeline:build_sources_timeline(t),targets_timeline:build_targets_timeline(t),
 sources_preview:build_sources_preview(t),targets_preview:build_targets_preview(t)}}
pub fn snap_sequencer_data_free(_data:TransSeqSnapData){}
fn best_timeline_delta(sources:&[i32],targets:&[i32],threshold:i32)->Option<(i32,i32,i32)>{
 let mut best:Option<(i32,i32,i32)>=None;
 for &s in sources{for &tg in targets{let d=tg-s;
  if d.abs()<=threshold&&best.map(|b|d.abs()<b.2.abs()).unwrap_or(true){best=Some((s,tg,d));}}}best}
pub fn snap_calc_timeline(t:&mut TransInfo,data:&TransSeqSnapData)->bool{
 match best_timeline_delta(&data.sources_timeline,&data.targets_timeline,snap_distance_frame_threshold_get(t)){
  Some((s,tg,_))=>{t.snap_source=[s as f32,0.0,0.0];t.snap_target=[tg as f32,0.0,0.0];true}None=>false}}
pub fn snap_calc_preview(t:&mut TransInfo,data:&TransSeqSnapData)->bool{
 let thr=snap_distance_view_threshold_get(t);let mut best:Option<([f32;2],[f32;2],f32)>=None;
 for s in &data.sources_preview{for tg in &data.targets_preview{
  let d=((tg[0]-s[0]).powi(2)+(tg[1]-s[1]).powi(2)).sqrt();
  if d<=thr&&best.map(|b|d<b.2).unwrap_or(true){best=Some((*s,*tg,d));}}}
 match best{Some((s,tg,_))=>{t.snap_source=[s[0],s[1],0.0];t.snap_target=[tg[0],tg[1],0.0];true}None=>false}}
pub fn snap_sequencer_calc(t:&mut TransInfo)->bool{let data=snap_sequencer_data_build(t);
 snap_calc_timeline(t,&data)||snap_calc_preview(t,&data)}
pub fn snap_sequencer_apply_seqslide(t:&TransInfo,vec:&mut [f32]){
 if !vec.is_empty(){vec[0]+=t.snap_target[0]-t.snap_source[0];}}
pub fn snap_sequencer_image_apply_translate(t:&TransInfo,vec:&mut [f32;2]){
 vec[0]+=t.snap_target[0]-t.snap_source[0];vec[1]+=t.snap_target[1]-t.snap_source[1];}
pub fn snap_sequencer_calc_drag_drop_impl(t:&TransInfo,frame:i32,channel:i32)->Option<(i32,i32)>{
 let data=snap_sequencer_data_build(t);
 let delta=best_timeline_delta(&[frame],&data.targets_timeline,snap_distance_frame_threshold_get(t))
  .map(|(_,_,d)|d).unwrap_or(0);
 Some((frame+delta,channel.max(1)))}
pub fn snap_sequencer_calc_drag_drop(t:&TransInfo,frame:i32,channel:i32)->Option<(i32,i32)>{
 snap_sequencer_calc_drag_drop_impl(t,frame,channel)}
pub fn snap_sequencer_draw_drag_drop(t:&TransInfo,snap_point:[f32;2])->Vec<[f32;2]>{
 let _=t;vec![snap_point,[snap_point[0],0.0]]}
#[cfg(test)] mod tests{use super::*;
 fn info()->TransInfo{let mut t=TransInfo::default();t.view_zoom=10.0;t.current_frame=50;
  t.strips=vec![Strip{start:40,end:60,selected:true,..Default::default()},
   Strip{start:63,end:80,hold_start:63,hold_end:80,..Default::default()}];t}
 #[test] fn timeline_snaps_to_strip_start(){let mut t=info();assert!(snap_sequencer_calc(&mut t));
  assert_eq!(t.snap_target[0]-t.snap_source[0],3.0);}
 #[test] fn muted_ignored(){let mut t=info();t.snap_flag|=seq_snap::IGNORE_MUTED;t.strips[1].muted=true;
  t.snap_mode=seq_snap::TO_STRIPS;assert!(!query_strip_targets_timeline(&t).contains(&63));}
 #[test] fn preview_center_target(){let t=TransInfo::default();
  assert!(query_strip_targets_preview(&t).contains(&[960.0,540.0]));}}
