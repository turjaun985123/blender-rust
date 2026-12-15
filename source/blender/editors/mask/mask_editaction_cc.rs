//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/mask/mask_editaction.cc";
pub const ORIGINAL_LINES: u32 = 351;
pub const STATUS: &str = "written-partial: action-editor KeyframeEditData plumbing and notifier/tagging on delete/duplicate";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{pub fn new(x:f32,y:f32)->Self{Self{x,y}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
 pub fn len(self)->f32{(self.x*self.x+self.y*self.y).sqrt()}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum HandleType{Free,Auto,Vector,Aligned,AutoClamped}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MaskPoint{pub co:Vec2,pub handle_left:Vec2,pub handle_right:Vec2,
 pub feather_offset:Vec2,pub feather_weight:f32,pub selected:bool,pub handle_type:HandleType}
impl Default for MaskPoint{fn default()->Self{Self{co:Vec2::default(),
 handle_left:Vec2::default(),handle_right:Vec2::default(),feather_offset:Vec2::default(),
 feather_weight:1.0,selected:false,handle_type:HandleType::Free}}}
#[derive(Clone,Debug,Default)]
pub struct MaskSpline{pub points:Vec<MaskPoint>,pub cyclic:bool,pub hidden:bool,
 pub no_fill:bool,pub selected:bool}
#[derive(Clone,Debug,Default)]
pub struct MaskLayer{pub name:String,pub splines:Vec<MaskSpline>,pub hide_view:bool,
 pub hide_select:bool,pub alpha:f32}
#[derive(Clone,Debug,Default)]
pub struct Mask{pub name:String,pub layers:Vec<MaskLayer>,pub active_layer:usize}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub flags:&'static str,
 pub poll:&'static str,pub exec:&'static str,pub invoke:&'static str,
 pub props:&'static [&'static str]}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct LayerShape{pub frame:i32,pub selected:bool}
#[derive(Clone,Debug,Default)]
pub struct AnimatedLayer{pub shapes:Vec<LayerShape>}
impl AnimatedLayer{
 pub fn is_animated(&self)->bool{!self.shapes.is_empty()}
 pub fn sort(&mut self){self.shapes.sort_by_key(|s|s.frame);}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SelectMode{Select,Deselect,Invert}
fn apply(sel:&mut bool,mode:SelectMode){
 match mode{SelectMode::Select=>*sel=true,SelectMode::Deselect=>*sel=false,
  SelectMode::Invert=>*sel=!*sel}}
/// ED_masklayer_frames_looper: visit shapes, stop when callback returns false.
pub fn frames_looper<F:FnMut(&LayerShape)->bool>(layer:&AnimatedLayer,mut f:F)->usize{
 let mut visited=0;for s in &layer.shapes{visited+=1;if !f(s){break;}}visited}
/// ED_masklayer_make_cfra_list.
pub fn make_cfra_list(layer:&AnimatedLayer,only_selected:bool)->Vec<i32>{
 layer.shapes.iter().filter(|s|!only_selected||s.selected).map(|s|s.frame).collect()}
pub fn frame_select_check(layer:&AnimatedLayer)->bool{
 layer.shapes.iter().any(|s|s.selected)}
/// ED_mask_select_frames / frame_select_set.
pub fn select_frames(layer:&mut AnimatedLayer,mode:SelectMode){
 for s in &mut layer.shapes{apply(&mut s.selected,mode);}}
/// ED_mask_select_frame: the shape at exactly `frame`.
pub fn select_frame(layer:&mut AnimatedLayer,frame:i32,mode:SelectMode)->bool{
 let mut hit=false;
 for s in &mut layer.shapes{if s.frame==frame{apply(&mut s.selected,mode);hit=true;}}
 hit}
/// Box/region select over a frame range (inclusive, order-insensitive).
pub fn frames_select_box(layer:&mut AnimatedLayer,a:i32,b:i32,mode:SelectMode)->usize{
 let (lo,hi)=(a.min(b),a.max(b));let mut n=0;
 for s in &mut layer.shapes{if s.frame>=lo&&s.frame<=hi{apply(&mut s.selected,mode);n+=1;}}
 n}
/// Delete selected shapes; reports whether animated-ness changed.
pub fn frames_delete(layer:&mut AnimatedLayer)->(usize,bool){
 let was=layer.is_animated();let before=layer.shapes.len();
 layer.shapes.retain(|s|!s.selected);
 (before-layer.shapes.len(),was!=layer.is_animated())}
/// Duplicate selected shapes onto the next free frame after each original.
pub fn frames_duplicate(layer:&mut AnimatedLayer)->usize{
 let taken:Vec<i32>=layer.shapes.iter().map(|s|s.frame).collect();
 let mut added=Vec::new();
 for s in layer.shapes.iter().filter(|s|s.selected){
  let mut f=s.frame+1;
  while taken.contains(&f)||added.iter().any(|a:&LayerShape|a.frame==f){f+=1;}
  added.push(LayerShape{frame:f,selected:true});}
 let n=added.len();layer.shapes.extend(added);layer.sort();n}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SnapMode{NearestFrame,NearestSecond,CurrentFrame,NearMarker}
/// ED_masklayer_snap_frames for selected shapes.
pub fn snap_frames(layer:&mut AnimatedLayer,mode:SnapMode,fps:i32,
 current_frame:i32,markers:&[i32])->usize{
 let mut changed=0;
 for s in layer.shapes.iter_mut().filter(|s|s.selected){
  let target=match mode{
   SnapMode::NearestFrame=>s.frame,
   SnapMode::NearestSecond=>{let f=fps.max(1);
    ((s.frame as f32/f as f32).round() as i32)*f},
   SnapMode::CurrentFrame=>current_frame,
   SnapMode::NearMarker=>markers.iter().copied()
    .min_by_key(|m|(m-s.frame).abs()).unwrap_or(s.frame)};
  if target!=s.frame{s.frame=target;changed+=1;}}
 layer.sort();changed}
#[cfg(test)] mod tests{use super::*;
 #[test] fn frames(){let mut l=AnimatedLayer{shapes:vec![
   LayerShape{frame:1,selected:true},LayerShape{frame:10,selected:false},
   LayerShape{frame:25,selected:true}]};
  assert_eq!(make_cfra_list(&l,true),vec![1,25]);
  assert_eq!(frames_select_box(&mut l,30,5,SelectMode::Select),2);
  assert_eq!(snap_frames(&mut l,SnapMode::NearestSecond,24,1,&[]),2);
  let (deleted,_)=frames_delete(&mut l);assert_eq!(deleted,3);}}
