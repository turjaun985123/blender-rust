//! Mesh to curves. Edges mode: walk edge graph into poly splines, breaking at
//! branch verts (degree != 2) and at selected-edge boundaries; closed loops
//! become cyclic curves. Faces mode: each selected face becomes a cyclic
//! curve. Point attributes carried via `point_vert_map` (curve point -> vert).
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_to_curve_convert.cc";
pub const ORIGINAL_LINES:u32=359;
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
pub struct CurvesGeometry{pub positions:Vec<[f32;3]>,pub curve_offsets:Vec<i32>,
 pub cyclic:Vec<bool>,pub point_vert_map:Vec<i32>}
impl CurvesGeometry{pub fn curves_num(&self)->usize{self.cyclic.len()}
 pub fn points_num(&self)->usize{self.positions.len()}}
pub fn create_curve_from_vert_indices(m:&Mesh,vert_indices:&[i32],curve_offsets:&[i32],
    cyclic:&[bool])->CurvesGeometry{
 let mut out=CurvesGeometry::default();
 out.positions=vert_indices.iter().map(|&v|m.positions[v as usize]).collect();
 out.point_vert_map=vert_indices.to_vec();
 out.curve_offsets=curve_offsets.to_vec();out.cyclic=cyclic.to_vec();out}
pub fn mesh_edges_to_curves_convert(m:&Mesh,edge_selection:&[bool])->CurvesGeometry{
 // Adjacency over selected edges: vert -> [(edge, other vert)].
 let mut adj:Vec<Vec<(i32,i32)>>=vec![Vec::new();m.verts_num()];
 let mut sel_edges:Vec<i32>=Vec::new();
 for (i,e) in m.edges.iter().enumerate(){
  if edge_selection.get(i).copied().unwrap_or(false){
   sel_edges.push(i as i32);
   adj[e[0] as usize].push((i as i32,e[1]));adj[e[1] as usize].push((i as i32,e[0]));}}
 let mut used=vec![false;m.edges_num()];
 let mut vert_indices:Vec<i32>=Vec::new();let mut offsets=vec![0i32];let mut cyclic=Vec::new();
 // Walk from branch/end verts first so chains are maximal.
 let mut starts:Vec<i32>=(0..m.verts_num() as i32).filter(|&v|adj[v as usize].len()!=2&&!adj[v as usize].is_empty()).collect();
 starts.extend(0..m.verts_num() as i32);
 for start in starts{
  loop{
   // Find an unused edge at `start`.
   let Some(&(e0,next)) = adj[start as usize].iter().find(|&&(e,_)|!used[e as usize]) else {break;};
   let mut chain=vec![start];let mut cur=start;let mut e=e0;let mut nxt=next;let mut is_cyclic=false;
   loop{
    used[e as usize]=true;
    if nxt==start&&adj[start as usize].len()==2{is_cyclic=true;break;}
    chain.push(nxt);cur=nxt;
    if adj[cur as usize].len()!=2{break;}
    let Some(&(e2,n2)) = adj[cur as usize].iter().find(|&&(ee,_)|ee!=e&&!used[ee as usize]) else {break;};
    e=e2;nxt=n2;
    if nxt==start{used[e as usize]=true;is_cyclic=true;break;}
   }
   if chain.len()>=2{vert_indices.extend(&chain);offsets.push(vert_indices.len() as i32);cyclic.push(is_cyclic);}
   if adj[start as usize].len()==2{break;} // loop component handled once
  }}
 create_curve_from_vert_indices(m,&vert_indices,&offsets,&cyclic)}
pub fn mesh_faces_to_curves_convert(m:&Mesh,face_selection:&[bool])->CurvesGeometry{
 let mut vert_indices=Vec::new();let mut offsets=vec![0i32];let mut cyclic=Vec::new();
 for f in 0..m.faces_num(){if !face_selection.get(f).copied().unwrap_or(false){continue;}
  for c in m.face_range(f){vert_indices.push(m.corner_verts[c]);}
  offsets.push(vert_indices.len() as i32);cyclic.push(true);}
 create_curve_from_vert_indices(m,&vert_indices,&offsets,&cyclic)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn edges_and_faces(){let mut m=Mesh::default();
  m.positions=vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[2.0,0.0,0.0],[2.0,1.0,0.0],[0.0,1.0,0.0]];
  m.edges=vec![[0,1],[1,2],[2,3],[3,4],[4,0],[1,3]];
  m.face_offsets=vec![0,4];m.corner_verts=vec![0,1,3,4];m.rebuild_corner_edges();
  let loop_only=mesh_edges_to_curves_convert(&m,&[true,true,true,true,true,false]);
  assert_eq!(loop_only.curves_num(),1);assert!(loop_only.cyclic[0]);
  assert_eq!(loop_only.points_num(),5);
  let branched=mesh_edges_to_curves_convert(&m,&[true;6]);
  assert!(branched.curves_num()>=2);
  assert_eq!(branched.point_vert_map.len(),branched.points_num());
  let faces=mesh_faces_to_curves_convert(&m,&[true]);
  assert_eq!((faces.curves_num(),faces.points_num()),(1,4));assert!(faces.cyclic[0]);}}
