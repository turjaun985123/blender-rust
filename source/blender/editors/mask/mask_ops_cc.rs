//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/mask/mask_ops.cc";
pub const ORIGINAL_LINES: u32 = 2375;
pub const STATUS: &str = "written-partial: modal slide-point/curvature interaction, menu invocation, parent/shape-key auto-key and notifier plumbing";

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

pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"MASK_OT_new",name:"New Mask",flags:"OPTYPE_REGISTER|OPTYPE_UNDO",
  poll:"mask_new_poll",exec:"mask_new_exec",invoke:"",props:&["name"]},
 OperatorDef{idname:"MASK_OT_layer_new",name:"Add Mask Layer",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_mask_poll",
  exec:"mask_layer_new_exec",invoke:"",props:&["name"]},
 OperatorDef{idname:"MASK_OT_layer_remove",name:"Remove Mask Layer",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_mask_poll",
  exec:"mask_layer_remove_exec",invoke:"",props:&[]},
 OperatorDef{idname:"MASK_OT_slide_point",name:"Slide Point",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_mask_visible_splines_poll",
  exec:"",invoke:"slide_point_invoke",props:&["slide_feather","is_new_point"]},
 OperatorDef{idname:"MASK_OT_slide_spline_curvature",name:"Slide Spline Curvature",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_mask_visible_splines_poll",
  exec:"",invoke:"slide_spline_curvature_invoke",props:&[]},
 OperatorDef{idname:"MASK_OT_cyclic_toggle",name:"Toggle Cyclic",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_mask_visible_splines_poll",
  exec:"cyclic_toggle_exec",invoke:"",props:&[]},
 OperatorDef{idname:"MASK_OT_delete",name:"Delete",flags:"OPTYPE_REGISTER|OPTYPE_UNDO",
  poll:"ED_maskedit_mask_visible_splines_poll",exec:"delete_exec",
  invoke:"delete_invoke",props:&[]},
 OperatorDef{idname:"MASK_OT_switch_direction",name:"Switch Direction",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_mask_visible_splines_poll",
  exec:"mask_switch_direction_exec",invoke:"",props:&[]},
 OperatorDef{idname:"MASK_OT_normals_make_consistent",name:"Recalculate Handles",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_mask_visible_splines_poll",
  exec:"mask_normals_make_consistent_exec",invoke:"",props:&[]},
 OperatorDef{idname:"MASK_OT_handle_type_set",name:"Set Handle Type",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_mask_visible_splines_poll",
  exec:"set_handle_type_exec",invoke:"WM_menu_invoke",props:&["type"]},
 OperatorDef{idname:"MASK_OT_hide_view_clear",name:"Clear Restrict View",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_mask_poll",
  exec:"mask_hide_view_clear_exec",invoke:"",props:&["select"]},
 OperatorDef{idname:"MASK_OT_hide_view_set",name:"Set Restrict View",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_mask_poll",
  exec:"mask_hide_view_set_exec",invoke:"",props:&["unselected"]},
 OperatorDef{idname:"MASK_OT_feather_weight_clear",name:"Clear Feather Weight",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_mask_visible_splines_poll",
  exec:"mask_feather_weight_clear_exec",invoke:"",props:&[]},
 OperatorDef{idname:"MASK_OT_layer_move",name:"Move Layer",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"mask_layer_move_poll",
  exec:"mask_layer_move_exec",invoke:"",props:&["direction"]},
 OperatorDef{idname:"MASK_OT_move_to_layer",name:"Move to Layer",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"mask_move_to_layer_poll",
  exec:"mask_move_to_layer_exec",invoke:"mask_move_to_layer_invoke",
  props:&["target_layer_name","add_new_layer"]},
 OperatorDef{idname:"MASK_OT_duplicate",name:"Duplicate Mask",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_mask_visible_splines_poll",
  exec:"mask_duplicate_exec",invoke:"",props:&[]},
 OperatorDef{idname:"MASK_OT_copy_splines",name:"Copy Splines",flags:"OPTYPE_REGISTER",
  poll:"ED_maskedit_mask_poll",exec:"copy_splines_exec",invoke:"",props:&[]},
 OperatorDef{idname:"MASK_OT_paste_splines",name:"Paste Splines",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"paste_splines_poll",
  exec:"paste_splines_exec",invoke:"",props:&[]},
];
pub const HANDLE_TYPE_ITEMS:&[&str]=&["FREE","VECTOR","ALIGNED","AUTO","AUTO_CLAMPED"];
pub const LAYER_MOVE_DIRECTIONS:&[&str]=&["UP","DOWN"];
/// ED_mask_new / ED_mask_layer_ensure.
pub fn ed_mask_new(name:&str)->Mask{
 Mask{name:if name.is_empty(){"Mask".into()}else{name.into()},
  layers:vec![MaskLayer{name:"Layer".into(),alpha:1.0,..Default::default()}],
  active_layer:0}}
pub fn ed_mask_layer_ensure(mask:&mut Mask)->(usize,bool){
 if mask.layers.is_empty(){
  mask.layers.push(MaskLayer{name:"Layer".into(),alpha:1.0,..Default::default()});
  mask.active_layer=0;(0,true)}
 else{(mask.active_layer.min(mask.layers.len()-1),false)}}
pub fn layer_new(mask:&mut Mask,name:&str)->usize{
 let n=if name.is_empty(){format!("Layer.{{:03}}",mask.layers.len())}else{name.into()};
 mask.layers.push(MaskLayer{name:n,alpha:1.0,..Default::default()});
 mask.active_layer=mask.layers.len()-1;mask.active_layer}
pub fn layer_remove(mask:&mut Mask)->bool{
 if mask.layers.len()<=1{return false;}
 mask.layers.remove(mask.active_layer.min(mask.layers.len()-1));
 mask.active_layer=mask.active_layer.min(mask.layers.len()-1);true}
/// Slide selected points (or their feather offsets) by a delta.
pub fn slide_points(layer:&mut MaskLayer,delta:Vec2,slide_feather:bool)->usize{
 let mut n=0;
 for s in &mut layer.splines{for p in &mut s.points{if p.selected{
  if slide_feather{p.feather_offset=p.feather_offset.add(delta);}
  else{p.co=p.co.add(delta);p.handle_left=p.handle_left.add(delta);
   p.handle_right=p.handle_right.add(delta);}
  n+=1;}}}
 n}
pub fn cyclic_toggle(layer:&mut MaskLayer)->usize{
 let mut n=0;for s in &mut layer.splines{
  if s.selected||s.points.iter().any(|p|p.selected){s.cyclic=!s.cyclic;n+=1;}}n}
/// Delete selected points; drop splines left empty. Returns points removed.
pub fn delete_selected(layer:&mut MaskLayer)->usize{
 let mut removed=0;
 for s in &mut layer.splines{let before=s.points.len();
  s.points.retain(|p|!p.selected);removed+=before-s.points.len();}
 layer.splines.retain(|s|!s.points.is_empty());removed}
/// Switch direction: reverse point order and swap handles.
pub fn switch_direction(s:&mut MaskSpline){
 s.points.reverse();
 for p in &mut s.points{std::mem::swap(&mut p.handle_left,&mut p.handle_right);}}
/// Recalculate handles: align handles along neighbour direction.
pub fn normals_make_consistent(s:&mut MaskSpline){
 let n=s.points.len();if n<2{return;}
 let cos:Vec<Vec2>=s.points.iter().map(|p|p.co).collect();
 for i in 0..n{
  let prev=cos[if i==0{if s.cyclic{n-1}else{0}}else{i-1}];
  let next=cos[if i+1>=n{if s.cyclic{0}else{n-1}}else{i+1}];
  let dir=next.sub(prev);let len=dir.len().max(1e-6);
  let unit=dir.scale(1.0/len);
  let dist=next.sub(prev).len()/6.0;
  s.points[i].handle_left=s.points[i].co.sub(unit.scale(dist));
  s.points[i].handle_right=s.points[i].co.add(unit.scale(dist));}}
pub fn handle_type_set(layer:&mut MaskLayer,ht:HandleType)->usize{
 let mut n=0;for s in &mut layer.splines{for p in &mut s.points{
  if p.selected{p.handle_type=ht;n+=1;}}}n}
pub fn hide_view_set(mask:&mut Mask,unselected_only:bool){
 for l in &mut mask.layers{
  let any_sel=l.splines.iter().any(|s|s.selected);
  if !unselected_only||!any_sel{l.hide_view=true;}}}
pub fn hide_view_clear(mask:&mut Mask,select:bool){
 for l in &mut mask.layers{l.hide_view=false;
  if select{for s in &mut l.splines{s.selected=true;}}}}
pub fn feather_weight_clear(layer:&mut MaskLayer)->usize{
 let mut n=0;for s in &mut layer.splines{for p in &mut s.points{
  if p.selected{p.feather_weight=0.0;p.feather_offset=Vec2::default();n+=1;}}}n}
/// Move active layer up/down; false at the ends.
pub fn layer_move(mask:&mut Mask,up:bool)->bool{
 let i=mask.active_layer;
 if up&&i+1<mask.layers.len(){mask.layers.swap(i,i+1);mask.active_layer=i+1;true}
 else if !up&&i>0{mask.layers.swap(i,i-1);mask.active_layer=i-1;true}
 else{false}}
/// Move selected splines to a named layer, creating it when allowed.
pub fn move_to_layer(mask:&mut Mask,target:&str,add_new:bool)->Option<usize>{
 let src=mask.active_layer;
 let mut moving:Vec<MaskSpline>=Vec::new();
 mask.layers[src].splines.retain(|s|{
  if s.selected{moving.push(s.clone());false}else{true}});
 if moving.is_empty(){return None;}
 let dst=match mask.layers.iter().position(|l|l.name==target){
  Some(i)=>i,
  None if add_new=>{mask.layers.push(MaskLayer{name:target.into(),alpha:1.0,
    ..Default::default()});mask.layers.len()-1}
  None=>{mask.layers[src].splines.extend(moving);return None;}};
 mask.layers[dst].splines.extend(moving);Some(dst)}
pub fn duplicate_selected(layer:&mut MaskLayer)->usize{
 let copies:Vec<MaskSpline>=layer.splines.iter().filter(|s|s.selected).cloned().collect();
 let n=copies.len();layer.splines.extend(copies);n}
/// Clipboard stand-in for copy/paste splines.
#[derive(Clone,Debug,Default)]
pub struct SplineClipboard{pub splines:Vec<MaskSpline>}
impl SplineClipboard{
 pub fn copy_from(&mut self,layer:&MaskLayer){
  self.splines=layer.splines.iter().filter(|s|s.selected).cloned().collect();}
 pub fn paste_into(&self,layer:&mut MaskLayer)->usize{
  layer.splines.extend(self.splines.iter().cloned());self.splines.len()}
 pub fn paste_poll(&self,has_mask:bool)->bool{has_mask&&!self.splines.is_empty()}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ops(){let mut m=ed_mask_new("");
  layer_new(&mut m,"Top");assert_eq!(m.layers.len(),2);
  assert!(layer_move(&mut m,false));assert_eq!(m.active_layer,0);
  let mut s=MaskSpline{selected:true,..Default::default()};
  s.points=vec![MaskPoint{co:Vec2::new(0.0,0.0),selected:true,..Default::default()},
   MaskPoint{co:Vec2::new(1.0,0.0),..Default::default()}];
  m.layers[0].splines.push(s);
  assert_eq!(move_to_layer(&mut m,"Top",false),Some(1));
  assert_eq!(delete_selected(&mut m.layers[1]),1);
  assert_eq!(OPERATORS.len(),18);}}
