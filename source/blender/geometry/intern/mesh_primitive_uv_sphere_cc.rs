//! UV sphere: pole verts + rings of quads + triangle fans at poles, seam UVs
//! duplicated per corner (u wraps 0..1 around, v 0 at bottom pole).
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_primitive_uv_sphere.cc";
pub const ORIGINAL_LINES:u32=345;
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

pub fn calculate_bounds_radial_primitive(radius:f32)->([f32;3],[f32;3]){([-radius;3],[radius;3])}
pub fn sphere_vert_total(segments:usize,rings:usize)->usize{2+segments*rings.saturating_sub(1)}
pub fn sphere_face_total(segments:usize,rings:usize)->usize{segments*rings}
pub fn sphere_corner_total(segments:usize,rings:usize)->usize{
 // 2 fans of triangles + (rings-2) quad bands (when rings>=2).
 if rings<2{segments*3}else{2*segments*3+(rings-2)*segments*4}}
pub fn sphere_edge_total(segments:usize,rings:usize)->usize{
 // Euler: E = V + F - 2 for closed sphere.
 sphere_vert_total(segments,rings)+sphere_face_total(segments,rings)-2}
pub fn create_uv_sphere_mesh(segments:i32,rings:i32,radius:f32)->Mesh{
 let seg=segments.max(3) as usize;let rings=rings.max(1) as usize;
 let mut m=Mesh::default();m.face_offsets=vec![0];
 // Vert 0 = top pole, then ring rows top->bottom, last = bottom pole.
 m.positions.push([0.0,0.0,radius]);
 for r in 1..rings{let phi=std::f32::consts::PI*r as f32/rings as f32;
  let (z,rad)=(radius*phi.cos(),radius*phi.sin());
  for s in 0..seg{let th=2.0*std::f32::consts::PI*s as f32/seg as f32;
   m.positions.push([rad*th.cos(),rad*th.sin(),z]);}}
 let bottom=m.positions.len() as i32;m.positions.push([0.0,0.0,-radius]);
 let ring_vert=|r:usize,s:usize|->i32{1+((r-1)*seg+(s%seg)) as i32}; // r in 1..rings
 let u=|s:usize|s as f32/seg as f32;
 let v=|r:usize|1.0-r as f32/rings as f32;
 let mut face=|m:&mut Mesh,vs:&[i32],uvs:&[[f32;2]]|{
  m.corner_verts.extend(vs);m.uvs.extend(uvs);m.face_offsets.push(m.corner_verts.len() as i32);};
 if rings==1{ // Degenerate: single fan top->bottom is not closed; emit bipyramid via equator ring.
  // Upstream clamps rings>=2 in practice; keep a closed fallback.
  return create_uv_sphere_mesh(segments,2,radius);}
 for s in 0..seg{ // top fan
  face(&mut m,&[0,ring_vert(1,s+1),ring_vert(1,s)],
   &[[u(s)+0.5/seg as f32,1.0],[u(s+1),v(1)],[u(s),v(1)]]);}
 for r in 1..rings-1{for s in 0..seg{
  face(&mut m,&[ring_vert(r,s),ring_vert(r,s+1),ring_vert(r+1,s+1),ring_vert(r+1,s)],
   &[[u(s),v(r)],[u(s+1),v(r)],[u(s+1),v(r+1)],[u(s),v(r+1)]]);}}
 for s in 0..seg{ // bottom fan
  face(&mut m,&[bottom,ring_vert(rings-1,s),ring_vert(rings-1,s+1)],
   &[[u(s)+0.5/seg as f32,0.0],[u(s),v(rings-1)],[u(s+1),v(rings-1)]]);}
 use std::collections::HashSet;let mut seen=HashSet::new();
 for f in 0..m.faces_num(){let vs=m.face_verts(f);for k in 0..vs.len(){let(a,b)=(vs[k],vs[(k+1)%vs.len()]);
  if seen.insert((a.min(b),a.max(b))){m.edges.push([a,b]);}}}
 m.rebuild_corner_edges();m}
pub fn calculate_bounds_uv_sphere(radius:f32)->([f32;3],[f32;3]){calculate_bounds_radial_primitive(radius)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn counts(){let m=create_uv_sphere_mesh(8,4,2.0);
  assert_eq!(m.verts_num(),sphere_vert_total(8,4));
  assert_eq!(m.faces_num(),sphere_face_total(8,4));
  assert_eq!(m.corners_num(),sphere_corner_total(8,4));
  assert_eq!(m.edges_num(),sphere_edge_total(8,4));
  for p in &m.positions{assert!((length(*p)-2.0).abs()<1e-4);}
  assert_eq!(m.verts_num() as i64-m.edges_num() as i64+m.faces_num() as i64,2);}}
