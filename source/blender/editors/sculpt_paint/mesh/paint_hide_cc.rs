// Hide/show visibility: masked/all/invert/grow-shrink/gesture operators.
// Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_hide.cc";
pub const ORIGINAL_LINES: u32 = 1534;
pub const STATUS: &str = "written-partial: PBVH/grids/BMesh storage, undo push, gesture raycast and RNA registration as stand-in state/descriptors";

pub const VERTEX_ITERATION_THRESHOLD:f32=50000.0;
pub const MASK_THRESHOLD:f32=0.5;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum VisAction{Hide=0,Show=1}
pub fn action_to_hide(a:VisAction)->bool{a==VisAction::Hide}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum PbvhKind{Mesh,Grids,BMesh}
#[derive(Clone,Debug,Default)]
pub struct Visibility{pub hide_vert:Option<Vec<bool>>,pub hide_poly:Vec<bool>,
 pub hide_edge:Vec<bool>,pub mask:Vec<f32>}
/// Flush vert hide to faces: face hidden iff all its verts hidden;
/// edges hidden iff both endpoint verts hidden.
pub fn flush_face_changes(faces:&[Vec<usize>],hide_vert:&[bool],hide_poly:&mut[bool]){
 for(f,face)in faces.iter().enumerate(){
  hide_poly[f]=!face.is_empty()&&face.iter().all(|v|hide_vert[*v]);}}
pub fn flush_edge_changes(edges:&[(usize,usize)],hide_vert:&[bool],hide_edge:&mut[bool]){
 for(e,(a,b))in edges.iter().enumerate(){hide_edge[e]=hide_vert[*a]&&hide_vert[*b];}}
/// sync_all_from_faces (BMesh path semantics): hide all verts/edges of
/// faces, then unhide those attached to visible faces. Mesh/grids use
/// mesh_hide_face_flush with same result.
pub fn sync_all_from_faces(faces:&[Vec<usize>],hide_poly:&[bool],verts_num:usize)->Vec<bool>{
 let mut hide=vec![false;verts_num];
 for face in faces{for v in face{hide[*v]=true;}}
 for(f,face)in faces.iter().enumerate(){if !hide_poly[f]{for v in face{hide[*v]=false;}}}
 hide}
pub fn mesh_show_all(vis:&mut Visibility,faces:&[Vec<usize>])->Vec<usize>{
 // Changed nodes upstream = nodes containing a hidden vert; here verts.
 let changed:Vec<usize>=vis.hide_vert.as_ref().map(|h|
  h.iter().enumerate().filter(|(_,v)|**v).map(|(i,_)|i).collect()).unwrap_or_default();
 vis.hide_vert=None;
 let shown=vec![false;vis.mask.len().max(changed.len())];
 let mut poly=vec![false;faces.len()];flush_face_changes(faces,&shown,&mut poly);
 vis.hide_poly=poly;changed}
pub fn grids_show_all(grid_hidden:&mut Vec<Vec<bool>>)->bool{
 let any=grid_hidden.iter().any(|g|g.iter().any(|b|*b));
 if !any&&grid_hidden.is_empty(){return false;}
 grid_hidden.clear();true}
pub fn partialvis_all_update(vis:&mut Visibility,action:VisAction){
 let value=action_to_hide(action);
 match &mut vis.hide_vert{Some(h)=>h.fill(value),
  None=>{if action==VisAction::Hide{vis.hide_vert=Some(vec![true;vis.mask.len()]);}}}}
/// Masked: verts with mask > 0.5 take the action value. Show with no
/// hide attribute is a no-op; show with empty mask shows all.
pub fn partialvis_masked_update(vis:&mut Visibility,action:VisAction,faces:&[Vec<usize>]){
 if action==VisAction::Show&&vis.hide_vert.is_none(){return;}
 if action==VisAction::Show&&vis.mask.is_empty(){mesh_show_all(vis,faces);return;}
 if vis.mask.is_empty(){return;}
 let value=action_to_hide(action);
 let hide=vis.hide_vert.get_or_insert_with(||vec![false;vis.mask.len()]);
 for i in 0..vis.mask.len().min(hide.len()){if vis.mask[i]>MASK_THRESHOLD{hide[i]=value;}}}
pub fn invert_visibility(vis:&mut Visibility){
 match &mut vis.hide_vert{Some(h)=>for v in h{*v=!*v;},
  None=>{vis.hide_vert=Some(vec![true;vis.mask.len()])}}}
#[derive(Clone,Debug)]
pub struct DualBuffer{pub front:Vec<bool>,pub back:Vec<bool>}
impl DualBuffer{pub fn new(init:&[bool])->Self{Self{front:init.to_vec(),back:init.to_vec()}}
 pub fn read(&self,count:usize)->&[bool]{if count%2==0{&self.front}else{&self.back}}
 pub fn write(&mut self,count:usize)->&mut[bool]{if count%2==0{&mut self.back}else{&mut self.front}}}
/// Grow/shrink one step: for hidden faces, neighbors (prev/next corner
/// verts) of verts already at target value take that value.
pub fn affect_visibility(faces:&[Vec<usize>],hide_poly:&[bool],read:&[bool],
 write:&mut[bool],value:bool){
 for(f,face)in faces.iter().enumerate(){if !hide_poly[f]{continue;}
  let n=face.len();for c in 0..n{let vert=face[c];if read[vert]!=value{continue;}
   write[face[(c+n-1)%n]]=value;write[face[(c+1)%n]]=value;}}}
pub fn grow_shrink_visibility(vis:&mut Visibility,faces:&[Vec<usize>],
 action:VisAction,iterations:usize)->bool{
 let Some(hide)=&vis.hide_vert else{return false;}; // fully visible: no boundary
 let mut buffers=DualBuffer::new(hide);
 let value=action_to_hide(action);
 for i in 0..iterations{
  let read=buffers.read(i).to_vec();
  let mut poly=vis.hide_poly.clone();
  flush_face_changes(faces,&read,&mut poly);
  affect_visibility(faces,&poly,&read,buffers.write(i),value);
  let written=buffers.write(i).to_vec();
  flush_face_changes(faces,&written,&mut vis.hide_poly);}
 if iterations>0{let last=buffers.write(iterations-1).to_vec();
  vis.hide_vert=Some(last);}
 true}
pub fn auto_iterations(num_verts:usize)->i32{(num_verts as f32/VERTEX_ITERATION_THRESHOLD)as i32+1}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum SelectionType{Outside,Inside}
/// Gesture update: selected (inside/outside per area) verts take value.
pub fn partialvis_gesture_update(vis:&mut Visibility,action:VisAction,
 selected:&[bool],area:SelectionType){
 if action==VisAction::Show&&vis.hide_vert.is_none(){return;}
 let value=action_to_hide(action);
 let hide=vis.hide_vert.get_or_insert_with(||vec![false;selected.len()]);
 for i in 0..selected.len().min(hide.len()){
  let hit=match area{SelectionType::Inside=>selected[i],SelectionType::Outside=>!selected[i]};
  if hit{hide[i]=value;}}}
#[derive(Clone,Debug,PartialEq)]
pub struct OperatorDef{pub name:&'static str,pub idname:&'static str,
 pub description:&'static str,pub flags:&'static str}
pub fn operator_defs()->Vec<OperatorDef>{vec![
 OperatorDef{name:"Hide/Show Masked",idname:"PAINT_OT_hide_show_masked",
  description:"Hide/show all masked vertices above a threshold",flags:"REGISTER"},
 OperatorDef{name:"Hide/Show All",idname:"PAINT_OT_hide_show_all",
  description:"Hide/show all vertices",flags:"REGISTER"},
 OperatorDef{name:"Invert Visibility",idname:"PAINT_OT_visibility_invert",
  description:"Invert the visibility of all vertices",flags:"REGISTER"},
 OperatorDef{name:"Visibility Filter",idname:"PAINT_OT_visibility_filter",
  description:"Edit the visibility of the current mesh",flags:"REGISTER|UNDO"},
 OperatorDef{name:"Hide/Show",idname:"PAINT_OT_hide_show",
  description:"Hide/show some vertices",flags:"REGISTER"},
 OperatorDef{name:"Hide/Show Lasso",idname:"PAINT_OT_hide_show_lasso_gesture",
  description:"Hide/show some vertices",flags:"REGISTER|DEPENDS_ON_CURSOR"},
 OperatorDef{name:"Hide/Show Line",idname:"PAINT_OT_hide_show_line_gesture",
  description:"Hide/show some vertices",flags:"REGISTER"},
 OperatorDef{name:"Hide/Show Polyline",idname:"PAINT_OT_hide_show_polyline_gesture",
  description:"Hide/show some vertices",flags:"REGISTER|DEPENDS_ON_CURSOR"}]}
/// RNA property descriptors: action enum items and filter props.
pub const ACTION_ITEMS:&[(i32,&str,&str,&str)]=&[
 (0,"HIDE","Hide","Hide vertices"),(1,"SHOW","Show","Show vertices")];
pub const FILTER_ACTION_ITEMS:&[(i32,&str,&str,&str)]=&[
 (1,"GROW","Grow Visibility","Grow the visibility by one face based on mesh topology"),
 (0,"SHRINK","Shrink Visibility","Shrink the visibility by one face based on mesh topology")];
pub const AREA_ITEMS:&[(&str,&str,&str)]=&[
 ("OUTSIDE","Outside","Hide or show vertices outside the selection"),
 ("Inside","Inside","Hide or show vertices inside the selection")];
pub const ITERATIONS_DEFAULT:i32=1;pub const ITERATIONS_RANGE:(i32,i32)=(1,100);
pub const AUTO_ITERATION_DEFAULT:bool=true;
pub fn undo_label(action:VisAction)->&'static str{match action{
 VisAction::Hide=>"Hide area",VisAction::Show=>"Show area"}}
#[cfg(test)]mod tests{use super::*;
 fn strip()->(Visibility,Vec<Vec<usize>>){
  (Visibility{hide_vert:Some(vec![false,false,true,false]),hide_poly:vec![false,false],
   hide_edge:vec![],mask:vec![0.0,0.9,0.1,0.6]},
   vec![vec![0,1,2],vec![1,3,2]])}
 #[test]fn masked_threshold(){let(mut v,f)=strip();
  partialvis_masked_update(&mut v,VisAction::Hide,&f);
  assert_eq!(v.hide_vert.unwrap(),vec![false,true,true,true]);}
 #[test]fn sync_faces(){let hide=sync_all_from_faces(&[vec![0,1],vec![1,2]],&[true,false],3);
  assert_eq!(hide,vec![true,false,false]);}
 #[test]fn invert_and_show_all(){let(mut v,f)=strip();invert_visibility(&mut v);
  assert_eq!(v.hide_vert.clone().unwrap(),vec![true,true,false,true]);
  mesh_show_all(&mut v,&f);assert!(v.hide_vert.is_none());}
 #[test]fn auto_iter(){assert_eq!(auto_iterations(0),1);assert_eq!(auto_iterations(50000),2);
  assert_eq!(auto_iterations(149999),3);}
 #[test]fn gesture_outside(){let(mut v,_)=strip();
  partialvis_gesture_update(&mut v,VisAction::Hide,&[true,false,false,false],SelectionType::Outside);
  assert_eq!(v.hide_vert.unwrap(),vec![false,true,true,true]);}
 #[test]fn grow_shrink_no_hide_noop(){let mut v=Visibility{mask:vec![0.0;3],..Default::default()};
  assert!(!grow_shrink_visibility(&mut v,&[vec![0,1,2]],VisAction::Show,1));}}
