//! Shared boolean internals: concatenated-mesh offsets and attribute
//! transfer helpers used by both exact and Manifold solver paths.
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_boolean_intern.hh";
pub const ORIGINAL_LINES:u32=85;
pub const STATUS:&str="written";

#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<[f32;3]>,pub edges:Vec<[i32;2]>,pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,pub corner_edges:Vec<i32>,pub uvs:Vec<[f32;2]>}
impl Mesh{
 pub fn verts_num(&self)->usize{self.positions.len()}
 pub fn edges_num(&self)->usize{self.edges.len()}
 pub fn faces_num(&self)->usize{self.face_offsets.len().saturating_sub(1)}
 pub fn corners_num(&self)->usize{self.corner_verts.len()}
 pub fn face_range(&self,f:usize)->std::ops::Range<usize>{self.face_offsets[f] as usize..self.face_offsets[f+1] as usize}
 pub fn face_verts(&self,f:usize)->Vec<i32>{self.face_range(f).map(|c|self.corner_verts[c]).collect()}
 /// Build corner_edges by matching each corner pair to an edge (undirected).
 pub fn rebuild_corner_edges(&mut self){
  use std::collections::HashMap;
  let mut m:HashMap<(i32,i32),i32>=HashMap::new();
  for (i,e) in self.edges.iter().enumerate(){m.insert((e[0].min(e[1]),e[0].max(e[1])),i as i32);}
  self.corner_edges=Vec::with_capacity(self.corner_verts.len());
  for f in 0..self.faces_num(){let r=self.face_range(f);let n=r.len();
   for k in 0..n{let a=self.corner_verts[r.start+k];let b=self.corner_verts[r.start+(k+1)%n];
    self.corner_edges.push(*m.get(&(a.min(b),a.max(b))).unwrap_or(&-1));}}
 }
 pub fn bounds(&self)->Option<([f32;3],[f32;3])>{
  if self.positions.is_empty(){return None;}
  let(mut lo,mut hi)=(self.positions[0],self.positions[0]);
  for p in &self.positions{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}
  Some((lo,hi))}
}
pub fn sub(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:[f32;3],s:f32)->[f32;3]{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:[f32;3],b:[f32;3])->[f32;3]{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:[f32;3])->f32{dot(a,a).sqrt()}
pub fn normalize(a:[f32;3])->[f32;3]{let l=length(a);if l>1e-12{scale(a,1.0/l)}else{[0.0;3]}}

/// Cumulative element offsets for concatenated meshes; each array has
/// `meshes.len()+1` entries, last = total.
#[derive(Clone,Debug,Default)]
pub struct MeshOffsets{pub vert_start:Vec<i32>,pub face_start:Vec<i32>,
 pub edge_start:Vec<i32>,pub corner_start:Vec<i32>}
impl MeshOffsets{
 pub fn new(meshes:&[&Mesh])->Self{
  let mut o=MeshOffsets{vert_start:vec![0],face_start:vec![0],edge_start:vec![0],corner_start:vec![0]};
  for m in meshes{
   o.vert_start.push(o.vert_start.last().unwrap()+m.verts_num() as i32);
   o.face_start.push(o.face_start.last().unwrap()+m.faces_num() as i32);
   o.edge_start.push(o.edge_start.last().unwrap()+m.edges_num() as i32);
   o.corner_start.push(o.corner_start.last().unwrap()+m.corners_num() as i32);}
  o}
 pub fn meshes_num(&self)->usize{self.vert_start.len()-1}
}
pub fn mesh_id_for_face(face_id:i32,offsets:&MeshOffsets)->i32{
 for i in 0..offsets.meshes_num(){
  if face_id>=offsets.face_start[i]&&face_id<offsets.face_start[i+1]{return i as i32;}}
 -1}
pub fn vertex_range_for_face(face_id:i32,offsets:&MeshOffsets)->std::ops::Range<i32>{
 let id=mesh_id_for_face(face_id,offsets);
 if id<0{return 0..0;}
 offsets.vert_start[id as usize]..offsets.vert_start[id as usize+1]}
/// Gather with -1 -> default value.
pub fn copy_attribute_using_map<T:Copy>(src:&[T],out_to_in_map:&[i32],default:T)->Vec<T>{
 out_to_in_map.iter().map(|&i|if i>=0{src.get(i as usize).copied().unwrap_or(default)}else{default}).collect()}
/// Corner attribute transfer: mapped corners copy, unmapped (-1) corners get
/// the average of their output face's mapped corners (barycentric stand-in),
/// falling back to the source face average via out_to_in_face_map.
pub fn interpolate_corner_attributes(src:&[[f32;2]],output:&Mesh,
    out_to_in_corner_map:&[i32],out_to_in_face_map:&[i32],input:&Mesh)->Vec<[f32;2]>{
 let mut dst=vec![[0.0f32;2];output.corners_num()];
 for f in 0..output.faces_num(){let r=output.face_range(f);
  let mapped:Vec<[f32;2]>=r.clone().filter_map(|c|{let i=out_to_in_corner_map.get(c).copied().unwrap_or(-1);
   if i>=0{src.get(i as usize).copied()}else{None}}).collect();
  let fallback=if !mapped.is_empty(){
    let mut s=[0.0f32;2];for v in &mapped{s[0]+=v[0];s[1]+=v[1];}
    [s[0]/mapped.len() as f32,s[1]/mapped.len() as f32]}
   else{let sf=out_to_in_face_map.get(f).copied().unwrap_or(-1);
    if sf>=0&&(sf as usize)<input.faces_num(){
     let ir=input.face_range(sf as usize);let mut s=[0.0f32;2];let mut n=0usize;
     for c in ir{if let Some(v)=src.get(c){s[0]+=v[0];s[1]+=v[1];n+=1;}}
     if n>0{[s[0]/n as f32,s[1]/n as f32]}else{[0.0;2]}}else{[0.0;2]}};
  for c in r{let i=out_to_in_corner_map.get(c).copied().unwrap_or(-1);
   dst[c]=if i>=0{src.get(i as usize).copied().unwrap_or(fallback)}else{fallback};}}
 dst}
/// Material indices for output faces via per-mesh remaps (-1 = keep original).
pub fn set_material_from_map(out_to_in_face_map:&[i32],material_remaps:&[Vec<i16>],
    meshes:&[&Mesh],offsets:&MeshOffsets,src_materials:&[Vec<i32>])->Vec<i32>{
 out_to_in_face_map.iter().map(|&gf|{
  if gf<0{return 0;}
  let mid=mesh_id_for_face(gf,offsets);if mid<0{return 0;}
  let local=(gf-offsets.face_start[mid as usize]) as usize;
  let orig=src_materials.get(mid as usize).and_then(|v|v.get(local)).copied().unwrap_or(0);
  match material_remaps.get(mid as usize).and_then(|r|r.get(orig as usize)) {
   Some(&mapped) if mapped>=0=>mapped as i32,_=>orig}}).collect()}
/// Join meshes applying per-mesh transforms (identity when missing).
pub fn join_meshes_with_transforms(meshes:&[&Mesh],transforms:&[[f32;16]])->Mesh{
 let mut out=Mesh::default();out.face_offsets=vec![0];
 for (mi,m) in meshes.iter().enumerate(){
  let t=transforms.get(mi);
  let vbase=out.positions.len() as i32;let ebase=out.edges.len() as i32;
  for p in &m.positions{out.positions.push(match t{Some(m4)=>super_transform(m4,*p),None=>*p});}
  for e in &m.edges{out.edges.push([e[0]+vbase,e[1]+vbase]);}
  for f in 0..m.faces_num(){for c in m.face_range(f){
    out.corner_verts.push(m.corner_verts[c]+vbase);
    let e=m.corner_edges[c];out.corner_edges.push(if e>=0{e+ebase}else{-1});
    if c<m.uvs.len(){out.uvs.push(m.uvs[c]);}}
   out.face_offsets.push(out.corner_verts.len() as i32);}}
 let _=meshes;out}
fn super_transform(m:&[f32;16],p:[f32;3])->[f32;3]{
 [m[0]*p[0]+m[4]*p[1]+m[8]*p[2]+m[12],m[1]*p[0]+m[5]*p[1]+m[9]*p[2]+m[13],
  m[2]*p[0]+m[6]*p[1]+m[10]*p[2]+m[14]]}
#[cfg(test)]mod tests{use super::*;
 fn tri()->Mesh{let mut m=Mesh::default();
  m.positions=vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]];
  m.edges=vec![[0,1],[1,2],[2,0]];m.face_offsets=vec![0,3];
  m.corner_verts=vec![0,1,2];m.uvs=vec![[0.0,0.0],[1.0,0.0],[0.0,1.0]];
  m.rebuild_corner_edges();m}
 #[test]fn offsets_and_join(){let a=tri();let b=tri();
  let off=MeshOffsets::new(&[&a,&b]);
  assert_eq!(off.vert_start,vec![0,3,6]);assert_eq!(mesh_id_for_face(1,&off),1);
  assert_eq!(vertex_range_for_face(1,&off),3..6);
  let joined=join_meshes_with_transforms(&[&a,&b],&[]);
  assert_eq!((joined.verts_num(),joined.faces_num()),(6,2));
  assert_eq!(copy_attribute_using_map(&[10,20],&[1,-1,0],-1),vec![20,-1,10]);
  let mats=set_material_from_map(&[0,1],&[vec![5],vec![]],&[&a,&b],&off,&[vec![0],vec![3]]);
  assert_eq!(mats,vec![5,3]);}}
