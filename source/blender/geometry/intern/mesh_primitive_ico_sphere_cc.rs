//! Ico-sphere: icosahedron subdivided `subdivisions` times, projected to radius.
//! Upstream delegates subdivision to BMesh; here the same midpoint scheme is
//! implemented directly (each triangle -> 4, shared midpoints cached by edge).
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_primitive_ico_sphere.cc";
pub const ORIGINAL_LINES:u32=65;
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

pub fn calculate_bounds_ico_sphere(radius:f32)->([f32;3],[f32;3]){([-radius;3],[radius;3])}
fn base_icosahedron()->(Vec<[f32;3]>,Vec<[i32;3]>){ 
 let t=(1.0+5.0f32.sqrt())/2.0;
 let v=[[-1.0,t,0.0],[1.0,t,0.0],[-1.0,-t,0.0],[1.0,-t,0.0],[0.0,-1.0,t],[0.0,1.0,t],[0.0,-1.0,-t],[0.0,1.0,-t],[t,0.0,-1.0],[t,0.0,1.0],[-t,0.0,-1.0],[-t,0.0,1.0]];
 let f=[[0,11,5],[0,5,1],[0,1,7],[0,7,10],[0,10,11],[1,5,9],[5,11,4],[11,10,2],[10,7,6],[7,1,8],[3,9,4],[3,4,2],[3,2,6],[3,6,8],[3,8,9],[4,9,5],[2,4,11],[6,2,10],[8,6,7],[9,8,1]];
 (v.iter().map(|p|normalize(*p)).collect(),f.to_vec())}
pub fn create_ico_sphere_mesh(subdivisions:i32,radius:f32)->Mesh{
 let (mut verts,mut faces)=base_icosahedron();
 for _ in 0..subdivisions.max(0){
  use std::collections::HashMap;let mut cache:HashMap<(i32,i32),i32>=HashMap::new();
  let mut mid=|a:i32,b:i32,verts:&mut Vec<[f32;3]>|->i32{
   let key=(a.min(b),a.max(b));
   if let Some(&i)=cache.get(&key){return i;}
   let p=normalize(scale(add(verts[a as usize],verts[b as usize]),0.5));
   verts.push(p);let i=verts.len() as i32-1;cache.insert(key,i);i};
  let mut next=Vec::with_capacity(faces.len()*4);
  for f in &faces{let ab=mid(f[0],f[1],&mut verts);let bc=mid(f[1],f[2],&mut verts);let ca=mid(f[2],f[0],&mut verts);
   next.extend([[f[0],ab,ca],[f[1],bc,ab],[f[2],ca,bc],[ab,bc,ca]]);}
  faces=next;}
 let mut m=Mesh::default();
 m.positions=verts.iter().map(|p|scale(*p,radius)).collect();
 m.face_offsets=(0..=faces.len() as i32).map(|i|i*3).collect();
 for f in &faces{m.corner_verts.extend(f);}
 // Unique undirected edges in first-seen order.
 use std::collections::HashSet;let mut seen=HashSet::new();
 for f in &faces{for k in 0..3{let(a,b)=(f[k],f[(k+1)%3]);if seen.insert((a.min(b),a.max(b))){m.edges.push([a,b]);}}}
 m.rebuild_corner_edges();m}
#[cfg(test)]mod tests{use super::*;
 #[test]fn counts(){let m0=create_ico_sphere_mesh(0,2.0);
  assert_eq!((m0.verts_num(),m0.faces_num(),m0.edges_num()),(12,20,30));
  let m1=create_ico_sphere_mesh(1,1.0);assert_eq!((m1.verts_num(),m1.faces_num()),(42,80));
  let m2=create_ico_sphere_mesh(2,1.0);assert_eq!((m2.verts_num(),m2.faces_num()),(162,320));
  for p in &m1.positions{assert!((length(*p)-1.0).abs()<1e-5);}}}
