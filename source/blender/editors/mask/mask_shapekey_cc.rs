//! Mask shape-key insert/clear/feather-reset/rekey and auto-key.
//! Original: `source/blender/editors/mask/mask_shapekey.cc` (465 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mask/mask_shapekey.cc";
pub const ORIGINAL_LINES: u32 = 465;
pub const STATUS: &str = "written-partial: dopesheet frame selection, animation-data evaluation and RNA registration";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct PointShape{pub co:[f32;2],pub handle_left:[f32;2],
 pub handle_right:[f32;2],pub feather_weight:f32}
#[derive(Clone,Debug,Default)]
pub struct MaskPoint{pub shape:PointShape,pub selected:bool}
#[derive(Clone,Debug,Default)]
pub struct MaskSpline{pub points:Vec<MaskPoint>}
#[derive(Clone,Debug,Default)]
pub struct LayerShape{pub frame:i32,pub data:Vec<PointShape>,pub selected:bool}
#[derive(Clone,Debug,Default)]
pub struct MaskLayer{pub splines:Vec<MaskSpline>,pub shapes:Vec<LayerShape>}
impl MaskLayer{
 pub fn flatten(&self)->Vec<PointShape>{
  self.splines.iter().flat_map(|s|&s.points).map(|p|p.shape).collect()}
 pub fn point_count(&self)->usize{
  self.splines.iter().map(|s|s.points.len()).sum()}
 fn apply_flat(&mut self,data:&[PointShape]){
  let mut i=0;for s in &mut self.splines{for p in &mut s.points{
   if let Some(d)=data.get(i){p.shape=*d;}i+=1;}}}
}
#[derive(Clone,Debug,Default)]
pub struct Mask{pub layers:Vec<MaskLayer>,pub active_layer:Option<usize>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OpStatus{Finished,Cancelled}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub props:&'static str}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"MASK_OT_shape_key_insert",name:"Insert Shape Key",
  description:"Insert mask shape keyframe for active mask layer at the current frame",props:""},
 OperatorDef{idname:"MASK_OT_shape_key_clear",name:"Clear Shape Key",
  description:"Remove mask shape keyframe for active mask layer at the current frame",props:""},
 OperatorDef{idname:"MASK_OT_shape_key_feather_reset",name:"Feather Reset Animation",
  description:"Reset feather weights on all selected points animation values",props:""},
 OperatorDef{idname:"MASK_OT_shape_key_rekey",name:"Re-Key Points of Selected Shapes",
  description:"Recalculate animation data on selected points for frames selected in the dopesheet",
  props:"location bool=true; feather bool=true"},
];
pub fn select_only_layer_shape(layer:&mut MaskLayer,frame:i32){
 for s in &mut layer.shapes{s.selected=s.frame==frame;}}
fn active(mask:&mut Mask)->Option<&mut MaskLayer>{
 let i=mask.active_layer?;mask.layers.get_mut(i)}
/// Insert (or replace) shape key at frame for the active layer.
pub fn shape_key_insert_exec(mask:&mut Mask,frame:i32)->OpStatus{
 let Some(layer)=active(mask)else{return OpStatus::Cancelled};
 let data=layer.flatten();
 if let Some(s)=layer.shapes.iter_mut().find(|s|s.frame==frame){
  s.data=data;
 }else{
  layer.shapes.push(LayerShape{frame,data,selected:false});
  layer.shapes.sort_by_key(|s|s.frame);
 }
 select_only_layer_shape(layer,frame);OpStatus::Finished}
pub fn shape_key_clear_exec(mask:&mut Mask,frame:i32)->OpStatus{
 let Some(layer)=active(mask)else{return OpStatus::Cancelled};
 let before=layer.shapes.len();
 layer.shapes.retain(|s|s.frame!=frame);
 if layer.shapes.len()!=before{OpStatus::Finished}else{OpStatus::Cancelled}}
/// Reset feather weights of selected points in every stored shape to the
/// current (live) feather weight, matching upstream animation reset.
pub fn shape_key_feather_reset_exec(mask:&mut Mask)->OpStatus{
 let Some(layer)=active(mask)else{return OpStatus::Cancelled};
 let live=layer.flatten();
 let selected:Vec<bool>=layer.splines.iter().flat_map(|s|&s.points)
  .map(|p|p.selected).collect();
 if !selected.iter().any(|&s|s){return OpStatus::Cancelled;}
 for shape in &mut layer.shapes{
  for (i,d) in shape.data.iter_mut().enumerate(){
   if selected.get(i).copied().unwrap_or(false){
    if let Some(l)=live.get(i){d.feather_weight=l.feather_weight;}}}}
 OpStatus::Finished}
/// Rekey: copy live location/feather of selected points into shapes whose
/// frames are selected in the dopesheet.
pub fn shape_key_rekey_exec(mask:&mut Mask,location:bool,feather:bool)->OpStatus{
 let Some(layer)=active(mask)else{return OpStatus::Cancelled};
 if !location&&!feather{return OpStatus::Cancelled;}
 let live=layer.flatten();
 let selected:Vec<bool>=layer.splines.iter().flat_map(|s|&s.points)
  .map(|p|p.selected).collect();
 let mut any=false;
 for shape in &mut layer.shapes{
  if !shape.selected{continue;} any=true;
  for (i,d) in shape.data.iter_mut().enumerate(){
   if !selected.get(i).copied().unwrap_or(false){continue;}
   if let Some(l)=live.get(i){
    if location{d.co=l.co;d.handle_left=l.handle_left;d.handle_right=l.handle_right;}
    if feather{d.feather_weight=l.feather_weight;}
   }}}
 if any{OpStatus::Finished}else{OpStatus::Cancelled}}
/// Interpolated shape at a frame (linear between neighbouring keys).
pub fn shape_at_frame(layer:&MaskLayer,frame:i32)->Option<Vec<PointShape>>{
 if layer.shapes.is_empty(){return None;}
 if let Some(s)=layer.shapes.iter().find(|s|s.frame==frame){
  return Some(s.data.clone());}
 let before=layer.shapes.iter().filter(|s|s.frame<frame).last();
 let after=layer.shapes.iter().find(|s|s.frame>frame);
 match (before,after){
  (Some(a),None)=>Some(a.data.clone()),
  (None,Some(b))=>Some(b.data.clone()),
  (Some(a),Some(b))=>{
   let t=(frame-a.frame) as f32/(b.frame-a.frame) as f32;
   let lerp=|x:[f32;2],y:[f32;2]|[x[0]+(y[0]-x[0])*t,x[1]+(y[1]-x[1])*t];
   Some(a.data.iter().zip(&b.data).map(|(x,y)|PointShape{
    co:lerp(x.co,y.co),handle_left:lerp(x.handle_left,y.handle_left),
    handle_right:lerp(x.handle_right,y.handle_right),
    feather_weight:x.feather_weight+(y.feather_weight-x.feather_weight)*t,
   }).collect())}
  (None,None)=>None,
 }
}
/// Auto-key one layer if it already has shape keys (upstream behaviour).
pub fn ed_mask_layer_shape_auto_key(layer:&mut MaskLayer,frame:i32)->bool{
 if layer.shapes.is_empty(){return false;}
 let data=layer.flatten();
 if let Some(s)=layer.shapes.iter_mut().find(|s|s.frame==frame){s.data=data;}
 else{layer.shapes.push(LayerShape{frame,data,selected:false});
  layer.shapes.sort_by_key(|s|s.frame);}
 true}
pub fn ed_mask_layer_shape_auto_key_all(mask:&mut Mask,frame:i32)->bool{
 let mut any=false;
 for l in &mut mask.layers{any|=ed_mask_layer_shape_auto_key(l,frame);}
 any}
pub fn ed_mask_layer_shape_auto_key_select(mask:&mut Mask,frame:i32)->bool{
 // Only layers with a selected point are auto-keyed.
 let mut any=false;
 for l in &mut mask.layers{
  let sel=l.splines.iter().flat_map(|s|&s.points).any(|p|p.selected);
  if sel{any|=ed_mask_layer_shape_auto_key(l,frame);}}
 any}
#[cfg(test)]
mod tests{use super::*;
 fn mask()->Mask{Mask{layers:vec![MaskLayer{splines:vec![MaskSpline{points:vec![
  MaskPoint{shape:PointShape{co:[0.0,0.0],feather_weight:1.0,..Default::default()},
   selected:true}]}..Default::default()}],active_layer:Some(0)}}
 #[test]fn insert_interp_clear(){let mut m=mask();
  assert_eq!(shape_key_insert_exec(&mut m,1),OpStatus::Finished);
  m.layers[0].splines[0].points[0].shape.co=[2.0,0.0];
  shape_key_insert_exec(&mut m,11);
  let mid=shape_at_frame(&m.layers[0],6).unwrap();
  assert!((mid[0].co[0]-1.0).abs()<1e-6);
  assert_eq!(shape_key_clear_exec(&mut m,11),OpStatus::Finished);
  assert_eq!(shape_key_clear_exec(&mut m,11),OpStatus::Cancelled);}
 #[test]fn feather_reset(){let mut m=mask();
  shape_key_insert_exec(&mut m,1);
  m.layers[0].splines[0].points[0].shape.feather_weight=0.25;
  shape_key_feather_reset_exec(&mut m);
  assert_eq!(m.layers[0].shapes[0].data[0].feather_weight,0.25);}
}
