//! Split selected edges: duplicate vertices so faces on either side of a
//! selected edge no longer share verts. Algorithm mirrors upstream grouping:
//! at each vertex, face corners are grouped by connectivity through
//! *unselected* edges; each group (plus each loose selected edge end) gets its
//! own copy of the vertex. Unselected edges keep shared verts within a group.
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_split_edges.cc";
pub const ORIGINAL_LINES:u32=710;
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

use std::collections::HashMap;
/// Corner groups at one vertex: union corners joined around a face through an
/// unselected edge incident to this vertex.
pub fn calc_corner_groups_for_vertex(m:&Mesh,vert:i32,selected:&[bool],
    vert_corners:&[usize])->Vec<Vec<usize>>{
 // Map corner -> (face, position in face)
 let mut corner_face:HashMap<usize,(usize,usize)>=HashMap::new();
 for f in 0..m.faces_num(){let r=m.face_range(f);
  for (k,c) in r.enumerate(){corner_face.insert(c,(f,k));}}
 let n=vert_corners.len();
 let mut parent:Vec<usize>=(0..n).collect();
 fn find(p:&mut Vec<usize>,mut x:usize)->usize{while p[x]!=x{p[x]=p[p[x]];x=p[x];}x}
 // For each corner, the two incident face edges are corner_edges[c] (to next)
 // and corner_edges[prev corner] (from prev). If that edge is unselected and
 // the neighbouring corner at this same vert exists in another face sharing
 // the edge, union them. Simpler equivalent: union corners whose faces share
 // an unselected edge incident to `vert`.
 let mut edge_to_corners:HashMap<i32,Vec<usize>>=HashMap::new();
 for (idx,&c) in vert_corners.iter().enumerate(){
  let (f,k)=corner_face[&c];let r=m.face_range(f);let len=r.len();
  let prev_c=r.start+(k+len-1)%len;
  for e in [m.corner_edges[c],m.corner_edges[prev_c]]{
   if e>=0&&!selected.get(e as usize).copied().unwrap_or(false){
    edge_to_corners.entry(e).or_default().push(idx);}}
 let _=vert;
 for (_,idxs) in edge_to_corners{for w in idxs.windows(2){
  let (a,b)=(find(&mut parent,w[0]),find(&mut parent,w[1]));if a!=b{parent[a]=b;}}
 let mut groups:HashMap<usize,Vec<usize>>=HashMap::new();
 for i in 0..n{let r=find(&mut parent,i);groups.entry(r).or_default().push(vert_corners[i]);}
 let mut out:Vec<Vec<usize>>=groups.into_values().collect();
 out.sort_by_key(|g|g[0]);out}
pub fn split_edges(m:&Mesh,selected_edges:&[i32])->Mesh{
 let mut selected=vec![false;m.edges_num()];
 for &e in selected_edges{if e>=0&&(e as usize)<selected.len(){selected[e as usize]=true;}}
 if !selected.iter().any(|v|*v){return m.clone();}
 // Corners per vertex.
 let mut vert_corners:Vec<Vec<usize>>=vec![Vec::new();m.verts_num()];
 for (c,&v) in m.corner_verts.iter().enumerate(){if v>=0{vert_corners[v as usize].push(c);}}
 let mut out=Mesh::default();
 // new vert index per corner; loose-edge endpoint verts assigned separately.
 let mut corner_new_vert=vec![-1i32;m.corners_num()];
 // First copy per original vert reuses order; extra groups append.
 let mut first_vert=vec![-1i32;m.verts_num()];
 for v in 0..m.verts_num(){
  if vert_corners[v].is_empty(){continue;}
  for group in calc_corner_groups_for_vertex(m,v as i32,&selected,&vert_corners[v]){
   let nv=out.positions.len() as i32;out.positions.push(m.positions[v]);
   if first_vert[v]<0{first_vert[v]=nv;}
   for c in group{corner_new_vert[c]=nv;}}
 // Loose verts (no corners) and loose edges.
 let mut loose_vert=vec![-1i32;m.verts_num()];
 for v in 0..m.verts_num(){if vert_corners[v].is_empty(){
  loose_vert[v]=out.positions.len() as i32;out.positions.push(m.positions[v]);}}
 // Edge endpoints: for unselected edge, both faces (if any) share group vert;
 // pick the corner vert from any incident face, else first/loose.
 // For selected edge, each side needs its own edge copy (handled below).
 let edge_endpoint=|m:&Mesh,edge:i32,vert:i32,corner_new_vert:&[i32],first_vert:&[i32],loose_vert:&[i32]|->i32{
  // Find a corner of a face using this edge at this vert.
  for f in 0..m.faces_num(){let r=m.face_range(f);
   for c in r.clone(){if m.corner_verts[c]==vert{
    let len=r.len();let k=c-r.start;let prev_c=r.start+(k+len-1)%len;
    if m.corner_edges[c]==edge||m.corner_edges[prev_c]==edge{return corner_new_vert[c];}}}}
  if first_vert[vert as usize]>=0{first_vert[vert as usize]}else{loose_vert[vert as usize]}};
 // Build new edges: unselected -> one; selected -> one per incident face side
 // (or one if loose). Track map (old edge, face or -1) -> new edge.
 let mut edge_map:HashMap<(i32,i32),i32>=HashMap::new();
 for (ei,e) in m.edges.iter().enumerate(){
  if !selected[ei]{
   let a=edge_endpoint(m,ei as i32,e[0],&corner_new_vert,&first_vert,&loose_vert);
   let b=edge_endpoint(m,ei as i32,e[1],&corner_new_vert,&first_vert,&loose_vert);
   edge_map.insert((ei as i32,-1),out.edges.len() as i32);out.edges.push([a,b]);
  }else{
   let mut sides:Vec<i32>=Vec::new();
   for f in 0..m.faces_num(){if m.face_range(f).any(|c|m.corner_edges[c]==ei as i32){sides.push(f as i32);}}
   if sides.is_empty(){sides.push(-1);}
   for side in sides{
    // Endpoint verts from that face's corners when available.
    let endpoint_for=|vert:i32|->i32{
     if side>=0{let r=m.face_range(side as usize);
      for c in r.clone(){if m.corner_verts[c]==vert{
       let len=r.len();let k=c-r.start;let prev_c=r.start+(k+len-1)%len;
       if m.corner_edges[c]==ei as i32||m.corner_edges[prev_c]==ei as i32{return corner_new_vert[c];}}}}
     edge_endpoint(m,ei as i32,vert,&corner_new_vert,&first_vert,&loose_vert)};
    let a=endpoint_for(e[0]);let b=endpoint_for(e[1]);
    edge_map.insert((ei as i32,side),out.edges.len() as i32);out.edges.push([a,b]);}
  }}
 out.face_offsets=vec![0];
 for f in 0..m.faces_num(){for c in m.face_range(f){
   out.corner_verts.push(corner_new_vert[c]);
   let e=m.corner_edges[c];
   let key=if e>=0&&selected[e as usize]{(e,f as i32)}else{(e,-1)};
   out.corner_edges.push(if e>=0{*edge_map.get(&key).unwrap_or(&-1)}else{-1});
   if c<m.uvs.len(){out.uvs.push(m.uvs[c]);}}
  out.face_offsets.push(out.corner_verts.len() as i32);}
 out}
#[cfg(test)]mod tests{use super::*;
 fn two_quads()->Mesh{let mut m=Mesh::default();
  m.positions=vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[2.0,0.0,0.0],[0.0,1.0,0.0],[1.0,1.0,0.0],[2.0,1.0,0.0]];
  m.edges=vec![[0,1],[1,2],[3,4],[4,5],[0,3],[1,4],[2,5]];
  m.face_offsets=vec![0,4,8];m.corner_verts=vec![0,1,4,3,1,2,5,4];m.rebuild_corner_edges();m}
 #[test]fn split_shared_edge(){let m=two_quads();
  // Edge 5 is the shared vertical edge [1,4].
  let out=split_edges(&m,&[5]);
  assert_eq!(out.faces_num(),2);
  assert_eq!(out.verts_num(),8); // verts 1 and 4 duplicated
  let f0=out.face_verts(0);let f1=out.face_verts(1);
  assert!(f0.iter().all(|v|!f1.contains(v)||out.positions[*v as usize][0]!=1.0));
  assert_eq!(split_edges(&m,&[]).verts_num(),6);}}
