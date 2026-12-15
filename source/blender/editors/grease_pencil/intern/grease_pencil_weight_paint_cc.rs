//! Rust conversion of `source/blender/editors/grease_pencil/intern/grease_pencil_weight_paint.cc` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_weight_paint.cc";
pub const ORIGINAL_LINES: u32 = 912;
pub const STATUS: &str = "written-partial: cursor sampling, armature modifier evaluation and RNA registration recorded as actions; weight math over stand-in vertex groups/bones";

use std::collections::HashMap;
#[derive(Clone,Debug,Default)]
pub struct VertexGroups{pub names:Vec<String>,pub weights:Vec<HashMap<usize,f32>>,pub active:Option<usize>}
impl VertexGroups{
 pub fn new(points:usize)->Self{Self{names:vec![],weights:vec![HashMap::new();points],active:None}}
 pub fn lookup_or_add(&mut self,name:&str)->usize{
  if let Some(i)=self.names.iter().position(|n|n==name){i}else{self.names.push(name.into());self.names.len()-1}}
 pub fn get(&self,point:usize,group:usize)->f32{self.weights.get(point).and_then(|m|m.get(&group)).copied().unwrap_or(0.0)}
 pub fn set(&mut self,point:usize,group:usize,w:f32){
  if point>=self.weights.len(){return;}let w=w.clamp(0.0,1.0);
  if w<=0.0{self.weights[point].remove(&group);}else{self.weights[point].insert(group,w);}}
 pub fn total(&self,point:usize)->f32{self.weights[point].values().sum()}}
#[derive(Clone,Debug)]pub struct Bone{pub name:String,pub deform:bool,pub head:[f32;3],pub tail:[f32;3],pub parent:Option<usize>,pub envelope_radius:f32}
pub fn get_bone_deformed_vertex_group_names(bones:&[Bone])->Vec<String>{
 bones.iter().filter(|b|b.deform).map(|b|b.name.clone()).collect()}
pub fn foreach_bone_in_armature_ex<F:FnMut(&Bone)>(bones:&[Bone],deform_only:bool,mut f:F){
 for b in bones{if !deform_only||b.deform{f(b);}}}
pub fn foreach_bone_in_armature<F:FnMut(&Bone)>(bones:&[Bone],f:F){foreach_bone_in_armature_ex(bones,false,f)}
pub fn add_armature_vertex_groups(groups:&mut VertexGroups,bones:&[Bone])->Vec<usize>{
 get_bone_deformed_vertex_group_names(bones).iter().map(|n|groups.lookup_or_add(n)).collect()}
pub fn get_skinnable_bones_and_deform_group_names(bones:&[Bone])->Vec<(usize,String)>{
 bones.iter().enumerate().filter(|(_,b)|b.deform).map(|(i,b)|(i,b.name.clone())).collect()}
pub fn get_root_and_tips_of_bones(bones:&[Bone])->Vec<([f32;3],[f32;3])>{
 bones.iter().filter(|b|b.deform).map(|b|(b.head,b.tail)).collect()}
pub fn lookup_or_add_deform_group_index(groups:&mut VertexGroups,name:&str)->usize{groups.lookup_or_add(name)}
fn dist_point_segment(p:[f32;3],a:[f32;3],b:[f32;3])->f32{
 let ab=[b[0]-a[0],b[1]-a[1],b[2]-a[2]];let ap=[p[0]-a[0],p[1]-a[1],p[2]-a[2]];
 let den=ab.iter().map(|v|v*v).sum::<f32>();let t=if den>1e-12{(ap.iter().zip(ab).map(|(x,y)|x*y).sum::<f32>()/den).clamp(0.0,1.0)}else{0.0};
 let q=[a[0]+ab[0]*t,a[1]+ab[1]*t,a[2]+ab[2]*t];
 ((p[0]-q[0]).powi(2)+(p[1]-q[1]).powi(2)+(p[2]-q[2]).powi(2)).sqrt()}
pub fn add_armature_envelope_weights(groups:&mut VertexGroups,positions:&[[f32;3]],bones:&[Bone]){
 let idx=add_armature_vertex_groups(groups,bones);
 let deform:Vec<&Bone>=bones.iter().filter(|b|b.deform).collect();
 for (pi,p) in positions.iter().enumerate(){for (bi,b) in deform.iter().enumerate(){
   let d=dist_point_segment(*p,b.head,b.tail);let r=b.envelope_radius.max(1e-6);
   let w=(1.0-d/r).clamp(0.0,1.0);if w>0.0{groups.set(pi,idx[bi],w);}}}
 normalize_vertex_weights(groups,true);}
pub fn add_armature_automatic_weights(groups:&mut VertexGroups,positions:&[[f32;3]],bones:&[Bone]){
 // Inverse-distance-squared falloff stand-in for heat diffusion.
 let idx=add_armature_vertex_groups(groups,bones);
 let deform:Vec<&Bone>=bones.iter().filter(|b|b.deform).collect();
 for (pi,p) in positions.iter().enumerate(){for (bi,b) in deform.iter().enumerate(){
   let d=dist_point_segment(*p,b.head,b.tail);groups.set(pi,idx[bi],1.0/(0.01+d*d));}}
 normalize_vertex_weights(groups,true);}
pub fn normalize_vertex_weights_try(groups:&mut VertexGroups,lock_active:bool)->bool{
 let mut changed=false;
 for pi in 0..groups.weights.len(){let total=groups.total(pi);if total<=1e-9||(total-1.0).abs()<1e-6{continue;}
  if lock_active{if let Some(active)=groups.active{
    let locked=groups.get(pi,active);let rest=total-locked;if rest<=1e-9{continue;}
    let scale=(1.0-locked)/rest;let keys:Vec<usize>=groups.weights[pi].keys().copied().collect();
    for k in keys{if k!=active{let w=groups.get(pi,k)*scale;groups.set(pi,k,w);}}changed=true;continue;}}
  let keys:Vec<usize>=groups.weights[pi].keys().copied().collect();
  for k in keys{let w=groups.get(pi,k)/total;groups.set(pi,k,w);}changed=true;}
 changed}
pub fn normalize_vertex_weights(groups:&mut VertexGroups,lock_active:bool)->bool{normalize_vertex_weights_try(groups,lock_active)}
#[derive(Clone,Debug,PartialEq)]pub enum Action{TagGeometry,Notifier(&'static str),CursorSample,UndoPush}
pub fn weight_sample_invoke(groups:&VertexGroups,point:Option<usize>)->Option<f32>{
 let active=groups.active?;point.map(|p|groups.get(p,active))}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum WeightToolDirection{Add,Subtract}
pub fn toggle_weight_tool_direction_exec(dir:&mut WeightToolDirection)->Vec<Action>{
 *dir=match dir{WeightToolDirection::Add=>WeightToolDirection::Subtract,WeightToolDirection::Subtract=>WeightToolDirection::Add};
 vec![Action::Notifier("NC_TOOL|NA_EDITED")]}
pub fn toggle_weight_tool_direction_poll(mode:&str)->bool{mode=="WEIGHT_PAINT"}
pub fn grease_pencil_weight_invert_exec(groups:&mut VertexGroups,selected:&[bool])->(&'static str,Vec<Action>){
 let Some(active)=groups.active else{return ("CANCELLED",vec![])};
 for pi in 0..groups.weights.len(){if selected.get(pi).copied().unwrap_or(false){
   let w=1.0-groups.get(pi,active);groups.set(pi,active,w);}}
 ("FINISHED",vec![Action::TagGeometry,Action::UndoPush])}
pub fn grease_pencil_vertex_group_weight_poll(groups:&VertexGroups)->bool{groups.active.is_some()}
pub fn vertex_group_smooth_exec(groups:&mut VertexGroups,curves:&[(usize,usize,bool)],factor:f32,iterations:usize)->(&'static str,Vec<Action>){
 let Some(active)=groups.active else{return ("CANCELLED",vec![])};
 for _ in 0..iterations{let old:Vec<f32>=(0..groups.weights.len()).map(|p|groups.get(p,active)).collect();
  for &(start,len,cyclic) in curves{for j in 0..len{
    let prev=if j>0{old[start+j-1]}else if cyclic{old[start+len-1]}else{old[start+j]};
    let next=if j+1<len{old[start+j+1]}else if cyclic{old[start]}else{old[start+j]};
    let avg=(prev+next)*0.5;let w=old[start+j]+(avg-old[start+j])*factor.clamp(0.0,1.0);
    groups.set(start+j,active,w);}}}
 ("FINISHED",vec![Action::TagGeometry])}
pub fn vertex_group_normalize_exec(groups:&mut VertexGroups,lock_active:bool)->(&'static str,Vec<Action>){
 // Normalize active group only: scale so max selected weight is 1 is not
 // upstream; upstream normalizes per-vertex total with active handling.
 if normalize_vertex_weights(groups,lock_active){("FINISHED",vec![Action::TagGeometry])}else{("CANCELLED",vec![])}}
pub fn vertex_group_normalize_all_exec(groups:&mut VertexGroups,lock_active:bool)->(&'static str,Vec<Action>){
 if normalize_vertex_weights(groups,lock_active){("FINISHED",vec![Action::TagGeometry,Action::UndoPush])}else{("CANCELLED",vec![])}}
#[derive(Clone,Debug)]pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub description:&'static str,pub flag:&'static str,pub properties:&'static[&'static str]}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"GREASE_PENCIL_OT_weight_sample",name:"Weight Paint Sample Weight",description:"Sample weight from a point",flag:"OPTYPE_UNDO|OPTYPE_DEPENDS_ON_CURSOR",properties:&[]},
 OperatorDef{idname:"GREASE_PENCIL_OT_weight_toggle_direction",name:"Weight Paint Toggle Direction",description:"Toggle Add/Subtract for the weight paint draw tool",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",properties:&[]},
 OperatorDef{idname:"GREASE_PENCIL_OT_weight_invert",name:"Invert Weight",description:"Invert the weight of active vertex group",flag:"OPTYPE_UNDO|OPTYPE_REGISTER",properties:&[]},
 OperatorDef{idname:"GREASE_PENCIL_OT_vertex_group_smooth",name:"Smooth Vertex Group",description:"Smooth the weights of the active vertex group",flag:"OPTYPE_UNDO|OPTYPE_REGISTER",properties:&["factor","iterations","expand"]},
 OperatorDef{idname:"GREASE_PENCIL_OT_vertex_group_normalize",name:"Normalize Vertex Group",description:"Normalize weights of the active vertex group",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",properties:&["lock_active"]},
 OperatorDef{idname:"GREASE_PENCIL_OT_vertex_group_normalize_all",name:"Normalize All Vertex Groups",description:"Normalize all vertex groups",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",properties:&["lock_active"]},
];
pub fn ed_operatortypes_grease_pencil_weight_paint()->&'static[OperatorDef]{OPERATORS}
#[cfg(test)]mod tests{use super::*;
 #[test]fn normalize_and_smooth(){let mut g=VertexGroups::new(3);let a=g.lookup_or_add("A");let b=g.lookup_or_add("B");g.active=Some(a);
  g.set(0,a,0.2);g.set(0,b,0.2);normalize_vertex_weights(&mut g,false);assert!((g.total(0)-1.0).abs()<1e-6);
  g.set(0,a,0.0);g.set(1,a,1.0);g.set(2,a,0.0);vertex_group_smooth_exec(&mut g,&[(0,3,false)],1.0,1);assert!(g.get(1,a)<1.0);}
 #[test]fn envelope(){let mut g=VertexGroups::new(1);let bones=vec![Bone{name:"root".into(),deform:true,head:[0.0;3],tail:[0.0,1.0,0.0],parent:None,envelope_radius:1.0}];
  add_armature_envelope_weights(&mut g,&[[0.0,0.5,0.0]],&bones);assert!((g.total(0)-1.0).abs()<1e-6);}}
