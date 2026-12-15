//! Line primitive: `count` verts from start to end (inclusive), chained edges.
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_primitive_line.cc";
pub const ORIGINAL_LINES:u32=55;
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

pub fn create_line_mesh(start:[f32;3],end:[f32;3],count:i32)->Mesh{
 let count=count.max(0) as usize;let mut m=Mesh::default();
 if count==0{m.face_offsets=vec![0];return m;}
 for i in 0..count{let t=if count>1{i as f32/(count-1) as f32}else{0.0};
  m.positions.push(add(start,scale(sub(end,start),t)));}
 for i in 0..count.saturating_sub(1){m.edges.push([i as i32,i as i32+1]);}
 m.face_offsets=vec![0];m}
#[cfg(test)]mod tests{use super::*;
 #[test]fn line(){let m=create_line_mesh([0.0;3],[2.0,0.0,0.0],3);
  assert_eq!(m.positions,vec![[0.0;3],[1.0,0.0,0.0],[2.0,0.0,0.0]]);
  assert_eq!(m.edges,vec![[0,1],[1,2]]);
  assert_eq!(create_line_mesh([1.0;3],[2.0;3],1).positions,vec![[1.0;3]]);
  assert!(create_line_mesh([0.0;3],[1.0;3],0).positions.is_empty());}}
