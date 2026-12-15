//! Rust conversion of `source/blender/editors/include/ED_anim_filter_draw.hh` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_anim_filter_draw.hh";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial: legacy UI tree/key drawing recorded as draw actions; closest-key search and layout math over stand-in channels";

#[derive(Clone,Copy,Debug,PartialEq)]pub struct View2D{pub x_min:f32,pub x_max:f32,pub y_min:f32,pub y_max:f32,pub width:i32,pub height:i32}
impl View2D{
 pub fn region_to_view(&self,x:i32,y:i32)->(f32,f32){
  (self.x_min+(x as f32/self.width.max(1)as f32)*(self.x_max-self.x_min),
   self.y_min+(y as f32/self.height.max(1)as f32)*(self.y_max-self.y_min))}
 pub fn view_to_region(&self,x:f32,y:f32)->(f32,f32){
  ((x-self.x_min)/(self.x_max-self.x_min)*self.width as f32,
   (y-self.y_min)/(self.y_max-self.y_min)*self.height as f32)}}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct KeyPoint{pub frame:f32,pub value:f32,pub selected:bool,pub handle_type:u8,pub is_extreme:bool}
#[derive(Clone,Debug)]
pub struct AnimationChannel{pub name:String,pub y_center:f32,pub height:f32,pub keys:Vec<KeyPoint>,pub children:Vec<AnimationChannel>}
impl AnimationChannel{
 pub fn contains_y(&self,y:f32)->bool{(y-self.y_center).abs()<=self.height*0.5}
 pub fn walk<'a>(&'a self,out:&mut Vec<&'a AnimationChannel>){out.push(self);for c in &self.children{c.walk(out);}}}
pub type SummaryChannel=AnimationChannel;
#[derive(Clone,Copy,Debug)]
pub struct KeyDrawSettings{pub draw_handle_types:bool,pub draw_extremes:bool,pub show_summary:bool}
impl Default for KeyDrawSettings{fn default()->Self{Self{draw_handle_types:false,draw_extremes:false,show_summary:true}}}
#[derive(Clone,Debug,PartialEq)]
pub enum DrawAction{
 DrawTreeRow{name:String,depth:usize,y:f32},
 DrawKey{frame:f32,y:f32,selected:bool,shape:&'static str},
 DrawSummaryLine{y:f32,from_frame:f32,to_frame:f32}}
pub fn draw_channel_tree(root:&AnimationChannel)->Vec<DrawAction>{
 fn rec(ch:&AnimationChannel,depth:usize,out:&mut Vec<DrawAction>){
  out.push(DrawAction::DrawTreeRow{name:ch.name.clone(),depth,y:ch.y_center});
  for c in &ch.children{rec(c,depth+1,out);}}
 let mut out=Vec::new();rec(root,0,&mut out);out}
pub fn key_shape(key:&KeyPoint,settings:&KeyDrawSettings)->&'static str{
 if settings.draw_extremes&&key.is_extreme{"diamond_extreme"}
 else if settings.draw_handle_types&&key.handle_type!=0{"diamond_handle"}
 else{"diamond"}}
pub fn draw_dopesheet_key_area(root:&SummaryChannel,v2d:&View2D,settings:&KeyDrawSettings)->Vec<DrawAction>{
 let mut channels=Vec::new();root.walk(&mut channels);let mut out=Vec::new();
 for (idx,ch) in channels.iter().enumerate(){
  if idx==0&&!settings.show_summary{continue;}
  let visible:Vec<&KeyPoint>=ch.keys.iter().filter(|k|k.frame>=v2d.x_min&&k.frame<=v2d.x_max).collect();
  if settings.show_summary&&visible.len()>1{
   out.push(DrawAction::DrawSummaryLine{y:ch.y_center,from_frame:visible.first().unwrap().frame,to_frame:visible.last().unwrap().frame});}
  for k in visible{out.push(DrawAction::DrawKey{frame:k.frame,y:ch.y_center,selected:k.selected,shape:key_shape(k,settings)});}}
 out}
pub fn dopesheet_key_area_closest_to_pos<'a>(root:&'a SummaryChannel,v2d:&View2D,region_position:(i32,i32),visit_root:bool)->Option<(&'a AnimationChannel,&'a KeyPoint)>{
 let (vx,vy)=v2d.region_to_view(region_position.0,region_position.1);
 let mut channels=Vec::new();root.walk(&mut channels);
 let mut best:Option<(&AnimationChannel,&KeyPoint,f32)>=None;
 for (idx,ch) in channels.iter().enumerate(){
  if idx==0&&!visit_root{continue;}
  for k in &ch.keys{
   let dx=k.frame-vx;let dy=ch.y_center-vy;let d=dx*dx+dy*dy;
   if best.map_or(true,|(_,_,bd)|d<bd){best=Some((ch,k,d));}}}
 best.map(|(c,k,_)|(c,k))}
#[cfg(test)]mod tests{use super::*;
 #[test]fn closest_and_draw(){let root=AnimationChannel{name:"Summary".into(),y_center:10.0,height:10.0,
   keys:vec![KeyPoint{frame:1.0,value:0.0,selected:false,handle_type:0,is_extreme:false}],
   children:vec![AnimationChannel{name:"X".into(),y_center:0.0,height:10.0,
     keys:vec![KeyPoint{frame:5.0,value:0.0,selected:true,handle_type:0,is_extreme:true}],children:vec![]}]};
  let v2d=View2D{x_min:0.0,x_max:10.0,y_min:-5.0,y_max:15.0,width:100,height:100};
  let (ch,key)=dopesheet_key_area_closest_to_pos(&root,&v2d,(50,25),false).unwrap();
  assert_eq!(ch.name,"X");assert_eq!(key.frame,5.0);
  assert_eq!(draw_channel_tree(&root).len(),2);
  assert!(!draw_dopesheet_key_area(&root,&v2d,&KeyDrawSettings::default()).is_empty());}}
