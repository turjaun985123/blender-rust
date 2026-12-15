//! Grid primitive in XY plane, centred at origin, quad faces, full-frame UVs.
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_primitive_grid.cc";
pub const ORIGINAL_LINES:u32=289;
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

fn fill_position_column(pos:&mut Vec<[f32;3]>,x:f32,verts_y:usize,size_y:f32){
 for j in 0..verts_y{let y=if verts_y>1{-size_y/2.0+size_y*j as f32/(verts_y-1) as f32}else{0.0};
  pos.push([x,y,0.0]);}}
pub fn calculate_positions(size_x:f32,size_y:f32,verts_x:usize,verts_y:usize)->Vec<[f32;3]>{
 let mut pos=Vec::with_capacity(verts_x*verts_y);
 for i in 0..verts_x{let x=if verts_x>1{-size_x/2.0+size_x*i as f32/(verts_x-1) as f32}else{0.0};
  fill_position_column(&mut pos,x,verts_y,size_y);}pos}
// Vertex index layout matches upstream: column-major (x outer, y inner).
fn vid(x:usize,y:usize,verts_y:usize)->i32{(x*verts_y+y) as i32}
pub fn calculate_x_edges(verts_x:usize,verts_y:usize)->Vec<[i32;2]>{
 let mut e=Vec::new();for x in 0..verts_x.saturating_sub(1){for y in 0..verts_y{e.push([vid(x,y,verts_y),vid(x+1,y,verts_y)]);}}e}
pub fn calculate_y_edges(verts_x:usize,verts_y:usize)->Vec<[i32;2]>{
 let mut e=Vec::new();for x in 0..verts_x{for y in 0..verts_y.saturating_sub(1){e.push([vid(x,y,verts_y),vid(x,y+1,verts_y)]);}}e}
pub fn calculate_corners(verts_x:usize,verts_y:usize)->(Vec<i32>,Vec<i32>){
 let mut cv=Vec::new();let mut off=vec![0];
 for x in 0..verts_x.saturating_sub(1){for y in 0..verts_y.saturating_sub(1){
  cv.extend([vid(x,y,verts_y),vid(x+1,y,verts_y),vid(x+1,y+1,verts_y),vid(x,y+1,verts_y)]);
  off.push(cv.len() as i32);}} (off,cv)}
pub fn calculate_uvs(verts_x:usize,verts_y:usize)->Vec<[f32;2]>{
 let mut uv=Vec::new();
 let u=|x:usize|if verts_x>1{x as f32/(verts_x-1) as f32}else{0.0};
 let v=|y:usize|if verts_y>1{y as f32/(verts_y-1) as f32}else{0.0};
 for x in 0..verts_x.saturating_sub(1){for y in 0..verts_y.saturating_sub(1){
  uv.extend([[u(x),v(y)],[u(x+1),v(y)],[u(x+1),v(y+1)],[u(x),v(y+1)]]);}}uv}
pub fn create_grid_mesh(size_x:f32,size_y:f32,vertices_x:i32,vertices_y:i32)->Mesh{
 let vx=vertices_x.max(0) as usize;let vy=vertices_y.max(0) as usize;
 let mut m=Mesh::default();
 if vx==0||vy==0{m.face_offsets=vec![0];return m;}
 m.positions=calculate_positions(size_x,size_y,vx,vy);
 m.edges=calculate_x_edges(vx,vy);m.edges.extend(calculate_y_edges(vx,vy));
 let(off,cv)=calculate_corners(vx,vy);m.face_offsets=off;m.corner_verts=cv;
 m.uvs=calculate_uvs(vx,vy);m.rebuild_corner_edges();m}
#[cfg(test)]mod tests{use super::*;
 #[test]fn grid(){let m=create_grid_mesh(2.0,4.0,3,2);
  assert_eq!((m.verts_num(),m.faces_num(),m.corners_num()),(6,2,8));
  assert_eq!(m.edges_num(),2*2+1*3);
  assert_eq!(m.bounds(),Some(([-1.0,-2.0,0.0],[1.0,2.0,0.0])));
  assert_eq!(m.uvs.len(),8);assert!(m.corner_edges.iter().all(|&e|e>=0));}}
