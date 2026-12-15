//! Convert a BMesh-operator result to a Mesh. Stand-in BMesh is an explicit
//! vert/edge/face list; conversion preserves order, drops faces with <3 verts
//! or repeated verts, and rebuilds corner edges.
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_from_bmesh_operator.cc";
pub const ORIGINAL_LINES:u32=58;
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

#[derive(Clone,Debug,Default)]
pub struct BMeshStandIn{pub positions:Vec<[f32;3]>,pub edges:Vec<[i32;2]>,
 pub faces:Vec<Vec<i32>>,pub face_materials:Vec<i32>,pub edge_seam:Vec<bool>,pub edge_sharp:Vec<bool>}
#[derive(Clone,Debug,Default)]
pub struct MeshFromBMesh{pub mesh:Mesh,pub face_materials:Vec<i32>,pub edge_seam:Vec<bool>,pub edge_sharp:Vec<bool>}
pub fn create_mesh_from_bmesh_operator(bm:&BMeshStandIn)->MeshFromBMesh{
 let mut out=MeshFromBMesh::default();out.mesh.positions=bm.positions.clone();
 out.mesh.edges=bm.edges.clone();out.edge_seam=bm.edge_seam.clone();out.edge_sharp=bm.edge_sharp.clone();
 out.mesh.face_offsets=vec![0];
 for (fi,f) in bm.faces.iter().enumerate(){
  let mut uniq=f.clone();uniq.sort_unstable();uniq.dedup();
  if f.len()<3||uniq.len()!=f.len(){continue;}
  if f.iter().any(|&v|v<0||v as usize>=bm.positions.len()){continue;}
  out.mesh.corner_verts.extend(f);
  out.mesh.face_offsets.push(out.mesh.corner_verts.len() as i32);
  out.face_materials.push(bm.face_materials.get(fi).copied().unwrap_or(0));}
 out.mesh.rebuild_corner_edges();out}
#[cfg(test)]mod tests{use super::*;
 #[test]fn convert(){let bm=BMeshStandIn{positions:vec![[0.0;3],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
   edges:vec![[0,1],[1,2],[2,3],[3,0]],faces:vec![vec![0,1,2,3],vec![0,0,1]],
   face_materials:vec![2,0],..Default::default()};
  let out=create_mesh_from_bmesh_operator(&bm);
  assert_eq!(out.mesh.faces_num(),1);assert_eq!(out.face_materials,vec![2]);
  assert!(out.mesh.corner_edges.iter().all(|&e|e>=0));}}
