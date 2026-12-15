//! Mask parent set/clear operators.
//! Original: `source/blender/editors/mask/mask_relationships.cc` (175 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mask/mask_relationships.cc";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written-partial: tracking-object/track lookup, evaluated parent transform and RNA operator registration";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ParentType{None,PointTrack,PlaneTrack}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MaskParent{
 pub parent_type:ParentType,pub object:Option<String>,
 pub sub_parent:Option<String>,pub parent_offset:[f32;2],
}
impl Default for ParentType{fn default()->Self{Self::None}}
#[derive(Clone,Debug,Default)]
pub struct MaskPoint{pub co:[f32;2],pub handle_left:[f32;2],
 pub handle_right:[f32;2],pub selected:bool,pub parent:MaskParent}
#[derive(Clone,Debug,Default)]
pub struct MaskSpline{pub points:Vec<MaskPoint>}
#[derive(Clone,Debug,Default)]
pub struct MaskLayer{pub splines:Vec<MaskSpline>,pub active_spline:Option<usize>}
#[derive(Clone,Debug,Default)]
pub struct Mask{pub layers:Vec<MaskLayer>,pub active_layer:Option<usize>}
#[derive(Clone,Debug,Default)]
pub struct TrackingContext{
 pub object:Option<String>,pub active_track:Option<String>,
 pub active_plane_track:Option<String>,pub is_plane_track:bool,
 pub track_co:[f32;2],
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OpStatus{Finished,Cancelled}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub poll:&'static str,pub flags:&'static str}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"MASK_OT_parent_clear",name:"Clear Parent",
  description:"Clear the mask's parenting",
  poll:"ED_maskedit_mask_visible_splines_poll",flags:"REGISTER|UNDO"},
 OperatorDef{idname:"MASK_OT_parent_set",name:"Make Parent",
  description:"Set the mask's parenting",
  poll:"ED_space_clip_maskedit_mask_poll",flags:"REGISTER|UNDO"},
];
fn for_each_selected(mask:&mut Mask,mut f:impl FnMut(&mut MaskPoint)->bool)->usize{
 let mut n=0;
 for layer in &mut mask.layers{for spline in &mut layer.splines{
  for p in &mut spline.points{if p.selected&&f(p){n+=1;}}}}
 n}
/// mask_parent_clear_exec: clear parenting of every selected point.
pub fn mask_parent_clear_exec(mask:&mut Mask)->OpStatus{
 let n=for_each_selected(mask,|p|{p.parent=MaskParent::default();true});
 if n>0{OpStatus::Finished}else{OpStatus::Cancelled}}
/// mask_parent_set_exec: parent selected points to the active track /
/// plane track, storing offset = point co - track co so the point does
/// not jump when parenting is applied. Handles keep relative offsets
/// implicitly because only the knot parent is stored upstream.
pub fn mask_parent_set_exec(mask:&mut Mask,ctx:&TrackingContext)->OpStatus{
 let (ptype,sub)=if ctx.is_plane_track{
   (ParentType::PlaneTrack,ctx.active_plane_track.clone())
 }else{(ParentType::PointTrack,ctx.active_track.clone())};
 if ctx.object.is_none()||sub.is_none(){return OpStatus::Cancelled;}
 let object=ctx.object.clone(); let track=ctx.track_co;
 let n=for_each_selected(mask,|p|{
  p.parent=MaskParent{parent_type:ptype,object:object.clone(),
   sub_parent:sub.clone(),
   parent_offset:[p.co[0]-track[0],p.co[1]-track[1]]};true});
 if n>0{OpStatus::Finished}else{OpStatus::Cancelled}}
/// Apply a moved track position to a parented point (evaluation side).
pub fn apply_parent(p:&mut MaskPoint,track_co:[f32;2]){
 if p.parent.parent_type==ParentType::None{return;}
 let new=[track_co[0]+p.parent.parent_offset[0],
          track_co[1]+p.parent.parent_offset[1]];
 let d=[new[0]-p.co[0],new[1]-p.co[1]];
 p.co=new;
 p.handle_left=[p.handle_left[0]+d[0],p.handle_left[1]+d[1]];
 p.handle_right=[p.handle_right[0]+d[0],p.handle_right[1]+d[1]];
}
pub fn count_parented(mask:&Mask)->usize{
 mask.layers.iter().flat_map(|l|&l.splines).flat_map(|s|&s.points)
  .filter(|p|p.parent.parent_type!=ParentType::None).count()}
#[cfg(test)]
mod tests{use super::*;
 fn mask()->Mask{Mask{layers:vec![MaskLayer{splines:vec![MaskSpline{points:vec![
  MaskPoint{co:[0.6,0.7],selected:true,..Default::default()},
  MaskPoint{co:[0.1,0.1],selected:false,..Default::default()}]}],
  ..Default::default()}],..Default::default()}}
 #[test]fn set_then_clear(){let mut m=mask();
  let ctx=TrackingContext{object:Some("Clip".into()),
   active_track:Some("Track".into()),track_co:[0.5,0.5],..Default::default()};
  assert_eq!(mask_parent_set_exec(&mut m,&ctx),OpStatus::Finished);
  assert_eq!(count_parented(&m),1);
  let p=&mut m.layers[0].splines[0].points[0];
  assert!((p.parent.parent_offset[0]-0.1).abs()<1e-6);
  apply_parent(p,[0.8,0.5]);assert!((p.co[0]-0.9).abs()<1e-6);
  assert_eq!(mask_parent_clear_exec(&mut m),OpStatus::Finished);
  assert_eq!(count_parented(&m),0);}
 #[test]fn no_track_cancels(){let mut m=mask();
  assert_eq!(mask_parent_set_exec(&mut m,&TrackingContext::default()),
   OpStatus::Cancelled);}
}
