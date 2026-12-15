//! Spin operator: rotational extrusion/duplication.
//! Original: `source/blender/editors/mesh/editmesh_extrude_spin.cc` (231 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_extrude_spin.cc";
pub const ORIGINAL_LINES: u32 = 231;
pub const STATUS: &str = "written-partial: BMesh spin operator, auto-merge weld, view-axis invoke and RNA registration";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(
  self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn len(self)->f32{self.dot(self).sqrt()}
 pub fn normalized(self)->Self{let l=self.len();
  if l>1e-8{self.scale(1.0/l)}else{Self::default()}}}
/// Rodrigues rotation of point around axis through center.
pub fn rotate_around(p:Vec3,center:Vec3,axis:Vec3,angle:f32)->Vec3{
 let a=axis.normalized();let v=p.sub(center);
 let (s,c)=(angle.sin(),angle.cos());
 center.add(v.scale(c)).add(a.cross(v).scale(s))
  .add(a.scale(a.dot(v)*(1.0-c)))}
#[derive(Clone,Debug,Default)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,
 pub faces:Vec<Vec<usize>>,pub vert_select:Vec<bool>}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SpinProps{pub steps:i32,pub dupli:bool,pub angle:f32,
 pub use_auto_merge:bool,pub use_normal_flip:bool,
 pub center:Vec3,pub axis:Vec3}
impl Default for SpinProps{fn default()->Self{Self{steps:12,dupli:false,
 angle:std::f32::consts::FRAC_PI_2,use_auto_merge:true,
 use_normal_flip:false,center:Vec3::default(),axis:Vec3::new(0.,0.,1.)}}}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub props:&'static str,
 pub gizmo_groups:&'static str}
pub const OPERATOR:OperatorDef=OperatorDef{idname:"MESH_OT_spin",
 name:"Spin",
 description:"Extrude selected vertices in a circle around the cursor in indicated viewport",
 props:"steps int=12 0..1000000; dupli bool skip_save; angle=90deg; use_auto_merge=true; use_normal_flip; center float[3]; axis float[3]",
 gizmo_groups:"MESH_GGT_spin; MESH_GGT_spin_redo (USE_GIZMO)"};
/// Poll-property: dupli disables auto-merge/normal-flip props upstream.
pub fn edbm_spin_poll_property(props:&SpinProps,prop:&str)->bool{
 if props.dupli&&(prop=="use_auto_merge"||prop=="use_normal_flip"){
  return false;}
 true}
/// Exec: steps copies rotated by angle/steps each; bridge rings unless
/// dupli; full revolution + auto_merge welds last ring to first
/// (represented by reusing first ring indices for final bridge).
pub fn edbm_spin_exec(mesh:&Mesh,props:&SpinProps)->Option<Mesh>{
 if props.axis.len()<1e-8||props.steps<0{return None;}
 let selected:Vec<usize>=(0..mesh.positions.len())
  .filter(|&v|mesh.vert_select.get(v).copied().unwrap_or(false)).collect();
 if selected.is_empty()||props.steps==0{return Some(mesh.clone());}
 let steps=props.steps as usize;
 let full_turn=(props.angle.abs()-std::f32::consts::TAU).abs()<1e-4;
 let mut out=mesh.clone();
 let mut rings:Vec<Vec<usize>>=vec![selected.clone()];
 for step in 1..=steps{
  if step==steps&&full_turn&&props.use_auto_merge&&!props.dupli{
   rings.push(selected.clone());continue;}
  let angle=props.angle*step as f32/steps as f32;
  let mut ring=Vec::new();
  for &v in &selected{
   out.positions.push(rotate_around(mesh.positions[v],props.center,
    props.axis,angle));
   out.vert_select.push(true);ring.push(out.positions.len()-1);}
  rings.push(ring);}
 if !props.dupli{
  for w in rings.windows(2){
   for i in 0..w[0].len().saturating_sub(1){
    let quad=vec![w[0][i],w[0][i+1],w[1][i+1],w[1][i]];
    out.faces.push(if props.use_normal_flip{
     quad.into_iter().rev().collect()}else{quad});}}}
 Some(out)}
/// Invoke: center=cursor, axis=view axis; exec immediately (redo gizmo).
pub fn edbm_spin_invoke(cursor:Vec3,view_axis:Vec3)->SpinProps{
 SpinProps{center:cursor,axis:view_axis,..Default::default()}}
#[cfg(test)]
mod tests{use super::*;
 fn profile()->Mesh{Mesh{
  positions:vec![Vec3::new(1.,0.,0.),Vec3::new(1.,0.,1.)],
  vert_select:vec![true,true],..Default::default()}}
 #[test]fn quarter_spin(){
  let out=edbm_spin_exec(&profile(),
   &SpinProps{steps:1,..Default::default()}).unwrap();
  let p=out.positions[2];
  assert!(p.x.abs()<1e-6&&(p.y-1.0).abs()<1e-6);
  assert_eq!(out.faces.len(),1);}
 #[test]fn full_turn_auto_merge(){
  let out=edbm_spin_exec(&profile(),&SpinProps{steps:4,
   angle:std::f32::consts::TAU,..Default::default()}).unwrap();
  // 3 intermediate rings only; final ring reuses originals.
  assert_eq!(out.positions.len(),2+6);
  assert_eq!(out.faces.len(),4);}
 #[test]fn dupli_no_faces(){
  let out=edbm_spin_exec(&profile(),&SpinProps{steps:2,dupli:true,
   ..Default::default()}).unwrap();
  assert!(out.faces.is_empty());
  assert!(!edbm_spin_poll_property(
   &SpinProps{dupli:true,..Default::default()},"use_auto_merge"));}
}
