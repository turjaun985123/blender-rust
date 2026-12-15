//! Extrude region/context/individual/repeat/cursor operators over stand-in mesh.
//! Original: `source/blender/editors/mesh/editmesh_extrude.cc` (942 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_extrude.cc";
pub const ORIGINAL_LINES: u32 = 942;
pub const STATUS: &str = "written-partial: BMesh extrude operators, mirror exclusion, transform modal and RNA registration";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn cross(self,o:Self)->Self{Self::new(
  self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn len(self)->f32{(self.x*self.x+self.y*self.y+self.z*self.z).sqrt()}
 pub fn normalized(self)->Self{let l=self.len();
  if l>1e-8{self.scale(1.0/l)}else{Self::default()}}}
#[derive(Clone,Debug,Default)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,
 pub faces:Vec<Vec<usize>>,pub vert_select:Vec<bool>,
 pub edge_select:Vec<bool>,pub face_select:Vec<bool>}
impl Mesh{
 pub fn face_normal(&self,f:usize)->Vec3{
  let face=&self.faces[f];if face.len()<3{return Vec3::default();}
  let (a,b,c)=(self.positions[face[0]],self.positions[face[1]],
               self.positions[face[2]]);
  b.sub(a).cross(c.sub(a)).normalized()}
 pub fn centroid(&self,verts:&[usize])->Vec3{
  if verts.is_empty(){return Vec3::default();}
  verts.iter().fold(Vec3::default(),|a,&i|a.add(self.positions[i]))
   .scale(1.0/verts.len() as f32)}
}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub props:&'static str}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"MESH_OT_extrude_repeat",name:"Extrude Repeat",
  description:"Extrude selected vertices, edges or faces repeatedly",
  props:"steps int=10 0..1000000; offset float[3] skip_save; scale_offset=1"},
 OperatorDef{idname:"MESH_OT_extrude_region",name:"Extrude Region",
  description:"Extrude region of faces",
  props:"use_normal_flip; use_dissolve_ortho_edges; transform props"},
 OperatorDef{idname:"MESH_OT_extrude_context",name:"Extrude Context",
  description:"Extrude selection",
  props:"use_normal_flip; use_dissolve_ortho_edges; transform props"},
 OperatorDef{idname:"MESH_OT_extrude_verts_indiv",name:"Extrude Only Vertices",
  description:"Extrude individual vertices only",props:"transform props"},
 OperatorDef{idname:"MESH_OT_extrude_edges_indiv",name:"Extrude Only Edges",
  description:"Extrude individual edges only",
  props:"use_normal_flip; transform props"},
 OperatorDef{idname:"MESH_OT_extrude_faces_indiv",name:"Extrude Individual Faces",
  description:"Extrude individual faces only",props:"transform props"},
 OperatorDef{idname:"MESH_OT_dupli_extrude_cursor",name:"Extrude to Cursor or Add",
  description:"Duplicate and extrude selected vertices, edges or faces towards the mouse cursor",
  props:"rotate_source bool=true"},
];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum HType{Vert,Edge,Face}
/// edbm_extrude_htype_from_em_select: faces > edges > verts by select mode.
pub fn htype_from_select_mode(select_mode:[bool;3])->HType{
 if select_mode[2]{HType::Face}else if select_mode[1]{HType::Edge}
 else{HType::Vert}}
/// Extrude region: duplicate selected faces offset by `offset`, bridge
/// boundary edges (edges used by exactly one selected face) with quads,
/// remove original selected faces.
pub fn extrude_region(mesh:&Mesh,offset:Vec3,normal_flip:bool)->Mesh{
 let mut out=mesh.clone();
 let selected:Vec<usize>=(0..mesh.faces.len())
  .filter(|&f|mesh.face_select.get(f).copied().unwrap_or(false)).collect();
 if selected.is_empty(){return out;}
 // Duplicate verts of selected faces.
 let mut dup=std::collections::HashMap::new();
 for &f in &selected{for &v in &mesh.faces[f]{
  dup.entry(v).or_insert_with(||{
   out.positions.push(mesh.positions[v].add(offset));
   out.vert_select.push(true);out.positions.len()-1});}}
 // Boundary edges: in selected faces, count uses.
 let mut edge_use:std::collections::HashMap<(usize,usize),usize>=
  std::collections::HashMap::new();
 for &f in &selected{let face=&mesh.faces[f];
  for i in 0..face.len(){
   let (a,b)=(face[i],face[(i+1)%face.len()]);
   *edge_use.entry((a.min(b),a.max(b))).or_insert(0)+=1;}}
 let mut new_faces:Vec<Vec<usize>>=mesh.faces.iter().enumerate()
  .filter(|(f,_)|!selected.contains(f)).map(|(_,f)|f.clone()).collect();
 for &f in &selected{
  let face=&mesh.faces[f];
  for i in 0..face.len(){
   let (a,b)=(face[i],face[(i+1)%face.len()]);
   if edge_use[&(a.min(b),a.max(b))]==1{
    let quad=if normal_flip{vec![a,b,dup[&b],dup[&a]]}
     else{vec![b,a,dup[&a],dup[&b]]};
    new_faces.push(quad);}}
  let mut top:Vec<usize>=face.iter().map(|v|dup[v]).collect();
  if normal_flip{top.reverse();}
  new_faces.push(top);}
 out.faces=new_faces;
 out.face_select=vec![false;out.faces.len()];
 out}
/// Extrude individual faces: each face gets its own duplicated verts,
/// offset along its normal by `dist` (or fixed offset if given).
pub fn extrude_faces_indiv(mesh:&Mesh,dist:f32)->Mesh{
 let mut out=mesh.clone();let mut faces=Vec::new();
 for (f,face) in mesh.faces.iter().enumerate(){
  if !mesh.face_select.get(f).copied().unwrap_or(false){
   faces.push(face.clone());continue;}
  let off=mesh.face_normal(f).scale(dist);
  let base=out.positions.len();
  for &v in face{out.positions.push(mesh.positions[v].add(off));
   out.vert_select.push(true);}
  for i in 0..face.len(){
   let (a,b)=(face[i],face[(i+1)%face.len()]);
   faces.push(vec![b,a,base+(i+1)%face.len(),base+i]);}
  faces.push((base..base+face.len()).collect());}
 out.faces=faces;out.face_select=vec![false;out.faces.len()];out}
/// Extrude individual edges: quad strip per selected edge.
pub fn extrude_edges_indiv(mesh:&Mesh,offset:Vec3)->Mesh{
 let mut out=mesh.clone();
 for (e,edge) in mesh.edges.iter().enumerate(){
  if !mesh.edge_select.get(e).copied().unwrap_or(false){continue;}
  let base=out.positions.len();
  for &v in edge{out.positions.push(mesh.positions[v].add(offset));
   out.vert_select.push(true);}
  out.faces.push(vec![edge[1],edge[0],base,base+1]);
  out.edges.push([base,base+1]);}
 out.face_select.resize(out.faces.len(),false);out}
/// Extrude individual verts: new vert + edge per selected vert.
pub fn extrude_verts_indiv(mesh:&Mesh,offset:Vec3)->Mesh{
 let mut out=mesh.clone();
 for v in 0..mesh.positions.len(){
  if mesh.vert_select.get(v).copied().unwrap_or(false){
   out.positions.push(mesh.positions[v].add(offset));
   out.vert_select.push(true);
   out.edges.push([v,out.positions.len()-1]);}}
 out}
/// Extrude repeat: apply region extrude `steps` times, scaling offset.
pub fn extrude_repeat(mesh:&Mesh,steps:usize,offset:Vec3,
 scale_offset:f32)->Mesh{
 let mut current=mesh.clone();let mut off=offset;
 for _ in 0..steps{
  // Keep top faces selected between steps: extrude_region clears
  // selection, so re-select faces whose verts are newest.
  let before=current.positions.len();
  current=extrude_region(&current,off,false);
  let n=current.positions.len();
  current.face_select=current.faces.iter()
   .map(|face|face.iter().all(|&v|v>=before&&v<n)).collect();
  off=off.scale(scale_offset);}
 current}
/// Dupli-extrude to cursor: offset = cursor - selection centroid,
/// optionally rotating source (stand-in records rotation need).
pub fn dupli_extrude_cursor(mesh:&Mesh,cursor:Vec3,rotate_source:bool)
 ->(Mesh,bool){
 let verts:Vec<usize>=(0..mesh.positions.len())
  .filter(|&v|mesh.vert_select.get(v).copied().unwrap_or(false)).collect();
 let offset=cursor.sub(mesh.centroid(&verts));
 (extrude_region(mesh,offset,false),rotate_source)}
/// Mirror exclusion: drop selected edges crossing mirror plane x=0
/// when both endpoints are mirror pair (stand-in of upstream check).
pub fn extrude_edge_exclude_mirror(mesh:&Mesh)->Vec<usize>{
 mesh.edges.iter().enumerate()
  .filter(|(e,edge)|mesh.edge_select.get(*e).copied().unwrap_or(false)
   &&!(mesh.positions[edge[0]].x*mesh.positions[edge[1]].x<0.0))
  .map(|(e,_)|e).collect()}
#[cfg(test)]
mod tests{use super::*;
 fn quad()->Mesh{Mesh{
  positions:vec![Vec3::new(0.,0.,0.),Vec3::new(1.,0.,0.),
   Vec3::new(1.,1.,0.),Vec3::new(0.,1.,0.)],
  edges:vec![[0,1],[1,2],[2,3],[3,0]],
  faces:vec![vec![0,1,2,3]],vert_select:vec![true;4],
  edge_select:vec![true;4],face_select:vec![true]}}
 #[test]fn region_makes_box_open(){
  let out=extrude_region(&quad(),Vec3::new(0.,0.,1.),false);
  assert_eq!(out.positions.len(),8);
  assert_eq!(out.faces.len(),5);} // 4 sides + top
 #[test]fn indiv_and_verts(){
  assert_eq!(extrude_faces_indiv(&quad(),1.0).faces.len(),5);
  assert_eq!(extrude_verts_indiv(&quad(),Vec3::new(0.,0.,1.))
   .positions.len(),8);
  assert_eq!(htype_from_select_mode([true,false,true]),HType::Face);}
 #[test]fn repeat_steps(){
  let out=extrude_repeat(&quad(),2,Vec3::new(0.,0.,1.),1.0);
  assert!(out.positions.iter().any(|p|p.z==2.0));}
}
