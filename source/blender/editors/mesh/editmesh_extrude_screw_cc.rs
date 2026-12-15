//! Screw operator: helical extrusion of selected profile.
//! Original: `source/blender/editors/mesh/editmesh_extrude_screw.cc` (231 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_extrude_screw.cc";
pub const ORIGINAL_LINES: u32 = 231;
pub const STATUS: &str = "written-partial: BMesh spin operator, view-axis invoke defaults and RNA registration";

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

use std::f32::consts::TAU;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ScrewProps{pub steps:i32,pub turns:i32,
 pub center:Vec3,pub axis:Vec3}
impl Default for ScrewProps{fn default()->Self{Self{steps:9,turns:1,
 center:Vec3::default(),axis:Vec3::new(0.,0.,1.)}}}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub props:&'static str}
pub const OPERATOR:OperatorDef=OperatorDef{idname:"MESH_OT_screw",
 name:"Screw",
 description:"Extrude selected vertices in screw-shaped rotation around the cursor in indicated viewport",
 props:"steps int=9 1..100000; turns int=1 1..100000; center float[3]; axis float[3]"};
/// Screw pitch: distance along axis between first/last selected profile
/// verts projected on axis, divided by turns (upstream derives offset
/// from profile extent). Explicit pitch overrides when nonzero.
pub fn screw_pitch(profile:&[Vec3],axis:Vec3,turns:i32)->f32{
 if profile.is_empty()||turns==0{return 0.0;}
 let a=axis.normalized();
 let proj:Vec<f32>=profile.iter().map(|p|p.dot(a)).collect();
 let extent=proj.iter().copied().fold(f32::MIN,f32::max)
  -proj.iter().copied().fold(f32::MAX,f32::min);
 extent/turns as f32}
/// Exec: rotate+translate copies of selected profile, bridging
/// consecutive rings with quads. Zero axis cancels (failed_axis_len).
pub fn edbm_screw_exec(mesh:&Mesh,props:&ScrewProps,pitch:f32)
 ->Option<Mesh>{
 if props.axis.len()<1e-8||props.steps<1{return None;}
 let selected:Vec<usize>=(0..mesh.positions.len())
  .filter(|&v|mesh.vert_select.get(v).copied().unwrap_or(false)).collect();
 if selected.is_empty(){return None;}
 let profile:Vec<Vec3>=selected.iter().map(|&v|mesh.positions[v]).collect();
 let pitch=if pitch!=0.0{pitch}
  else{screw_pitch(&profile,props.axis,props.turns)};
 let total_steps=(props.steps*props.turns.max(1)) as usize;
 let mut out=mesh.clone();
 let mut rings:Vec<Vec<usize>>=vec![selected.clone()];
 for step in 1..=total_steps{
  let t=step as f32/total_steps as f32;
  let angle=TAU*props.turns as f32*t;
  let lift=props.axis.normalized().scale(pitch*props.turns as f32*t);
  let mut ring=Vec::new();
  for &v in &selected{
   let p=rotate_around(mesh.positions[v],props.center,props.axis,angle)
    .add(lift);
   out.positions.push(p);out.vert_select.push(true);
   ring.push(out.positions.len()-1);}
  rings.push(ring);}
 for w in rings.windows(2){
  for i in 0..w[0].len().saturating_sub(1){
   out.faces.push(vec![w[0][i],w[0][i+1],w[1][i+1],w[1][i]]);}}
 Some(out)}
/// Invoke defaults: center = cursor, axis = view axis.
pub fn edbm_screw_invoke(cursor:Vec3,view_axis:Vec3)->ScrewProps{
 ScrewProps{center:cursor,axis:view_axis,..Default::default()}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn screw_helix(){
  let mesh=Mesh{positions:vec![Vec3::new(1.,0.,0.),Vec3::new(1.,0.,0.5)],
   vert_select:vec![true,true],..Default::default()};
  let out=edbm_screw_exec(&mesh,&ScrewProps{steps:4,..Default::default()},
   1.0).unwrap();
  assert_eq!(out.positions.len(),2+8);
  let last=*out.positions.last().unwrap();
  assert!((last.z-1.5).abs()<1e-5); // full turn back to x, lifted by pitch
  assert!((last.x-1.0).abs()<1e-5);}
 #[test]fn zero_axis_cancels(){
  let mesh=Mesh{positions:vec![Vec3::new(1.,0.,0.)],
   vert_select:vec![true],..Default::default()};
  assert!(edbm_screw_exec(&mesh,&ScrewProps{axis:Vec3::default(),
   ..Default::default()},1.0).is_none());}
}
