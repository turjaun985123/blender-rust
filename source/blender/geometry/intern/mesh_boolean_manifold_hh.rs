//! Declaration of the Manifold-library boolean solver entry point.
//! Solver/operation/error enums mirror GEO_mesh_boolean.hh values exactly.
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_boolean_manifold.hh";
pub const ORIGINAL_LINES:u32=22;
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Solver{MeshArr=0,Float=1,Manifold=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Operation{Intersect=0,Union=1,Difference=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BooleanErrorType{NoError=0,NonManifold=1,ResultTooBig=2,SolverNotAvailable=3,UnknownError=4}
#[derive(Clone,Debug,Default)]
pub struct BooleanError{pub kind:BooleanErrorType,pub non_manifold_mesh_indices:Vec<i32>}
impl Default for BooleanErrorType{fn default()->Self{Self::NoError}}
#[derive(Clone,Copy,Debug)]
pub struct BooleanOpParameters{pub boolean_mode:Operation,pub no_self_intersections:bool,
 pub no_nested_components:bool,pub watertight:bool}
impl BooleanOpParameters{pub fn new(mode:Operation)->Self{Self{boolean_mode:mode,
 no_self_intersections:true,no_nested_components:true,watertight:true}}}
/// 4x4 transform, column-major like float4x4 (translation in column 3).
pub type Mat4=[f32;16];
pub const IDENTITY:Mat4=[1.0,0.0,0.0,0.0, 0.0,1.0,0.0,0.0, 0.0,0.0,1.0,0.0, 0.0,0.0,0.0,1.0];
pub fn transform_point(m:&Mat4,p:[f32;3])->[f32;3]{
 [m[0]*p[0]+m[4]*p[1]+m[8]*p[2]+m[12],
  m[1]*p[0]+m[5]*p[1]+m[9]*p[2]+m[13],
  m[2]*p[0]+m[6]*p[1]+m[10]*p[2]+m[14]]}
pub fn translation(x:f32,y:f32,z:f32)->Mat4{let mut m=IDENTITY;m[12]=x;m[13]=y;m[14]=z;m}
#[cfg(test)]mod tests{use super::*;
 #[test]fn enums_and_transform(){assert_eq!(Solver::Manifold as i32,2);
  assert_eq!(Operation::Difference as i32,2);
  assert_eq!(transform_point(&translation(1.0,2.0,3.0),[1.0;3]),[2.0,3.0,4.0]);}}
