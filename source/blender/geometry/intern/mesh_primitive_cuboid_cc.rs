//! Cuboid primitive: subdivided box. Vertices are generated per face-grid with
//! shared seam vertices deduplicated by exact position key, so the result is a
//! closed manifold mesh (upstream shares verts across faces the same way).
//! Face order: +Z,-Z,+X,-X,+Y,-Y grids; UVs span each face 0..1.
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_primitive_cuboid.cc";
pub const ORIGINAL_LINES:u32=410;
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

#[derive(Clone,Copy,Debug)]
pub struct CuboidConfig{pub size:[f32;3],pub verts:[i32;3]}
impl CuboidConfig{pub fn clamped(self)->Self{Self{size:self.size,verts:[self.verts[0].max(2),self.verts[1].max(2),self.verts[2].max(2)]}}}
struct Builder{m:Mesh,map:std::collections::HashMap<(i64,i64,i64),i32>}
impl Builder{
 fn vert(&mut self,p:[f32;3])->i32{
  // Quantize to dedupe seam verts generated from different face grids.
  let key=((p[0]*1e6).round() as i64,(p[1]*1e6).round() as i64,(p[2]*1e6).round() as i64);
  if let Some(&i)=self.map.get(&key){return i;}
  self.m.positions.push(p);let i=self.m.positions.len() as i32-1;self.map.insert(key,i);i}
 fn quad(&mut self,pts:[[f32;3];4],uvs:[[f32;2];4]){
  for p in pts{let v=self.vert(p);self.m.corner_verts.push(v);}
  self.m.uvs.extend(uvs);self.m.face_offsets.push(self.m.corner_verts.len() as i32);}
}
/// One subdivided face: origin corner, two in-plane axes (full extents), counts.
fn face_grid(b:&mut Builder,origin:[f32;3],axis_u:[f32;3],axis_v:[f32;3],nu:usize,nv:usize){
 let pt=|i:usize,j:usize|add(origin,add(scale(axis_u,i as f32/(nu-1) as f32),scale(axis_v,j as f32/(nv-1) as f32)));
 let uv=|i:usize,j:usize|[i as f32/(nu-1) as f32,j as f32/(nv-1) as f32];
 for i in 0..nu-1{for j in 0..nv-1{
  b.quad([pt(i,j),pt(i+1,j),pt(i+1,j+1),pt(i,j+1)],[uv(i,j),uv(i+1,j),uv(i+1,j+1),uv(i,j+1)]);}}}
pub fn calculate_positions(cfg:CuboidConfig)->Vec<[f32;3]>{create_cuboid_mesh(cfg).positions}
pub fn create_cuboid_mesh(cfg:CuboidConfig)->Mesh{
 let cfg=cfg.clamped();let [sx,sy,sz]=cfg.size;let [nx,ny,nz]=[cfg.verts[0] as usize,cfg.verts[1] as usize,cfg.verts[2] as usize];
 let (hx,hy,hz)=(sx/2.0,sy/2.0,sz/2.0);
 let mut b=Builder{m:Mesh::default(),map:Default::default()};b.m.face_offsets=vec![0];
 // Winding chosen so normals point outward for each face.
 face_grid(&mut b,[-hx,-hy,hz],[sx,0.0,0.0],[0.0,sy,0.0],nx,ny);          // +Z
 face_grid(&mut b,[hx,-hy,-hz],[-sx,0.0,0.0],[0.0,sy,0.0],nx,ny);         // -Z
 face_grid(&mut b,[hx,-hy,-hz],[0.0,sy,0.0],[0.0,0.0,sz],ny,nz);          // +X
 face_grid(&mut b,[-hx,hy,-hz],[0.0,-sy,0.0],[0.0,0.0,sz],ny,nz);         // -X
 face_grid(&mut b,[hx,hy,-hz],[-sx,0.0,0.0],[0.0,0.0,sz],nx,nz);          // +Y
 face_grid(&mut b,[-hx,-hy,-hz],[sx,0.0,0.0],[0.0,0.0,sz],nx,nz);         // -Y
 let mut m=b.m;
 // Unique edges from face corners.
 use std::collections::HashSet;let mut seen=HashSet::new();
 for f in 0..m.faces_num(){let vs=m.face_verts(f);for k in 0..vs.len(){let(a,bb)=(vs[k],vs[(k+1)%vs.len()]);
  if seen.insert((a.min(bb),a.max(bb))){m.edges.push([a,bb]);}}}
 m.rebuild_corner_edges();m}
pub fn cuboid_vert_count(cfg:CuboidConfig)->usize{let c=cfg.clamped();let[x,y,z]=[c.verts[0] as usize,c.verts[1] as usize,c.verts[2] as usize];
 2*(x*y+x*z+y*z)-4*(x+y+z)+8}
#[cfg(test)]mod tests{use super::*;
 #[test]fn unit_cube(){let m=create_cuboid_mesh(CuboidConfig{size:[2.0;3],verts:[2;3]});
  assert_eq!((m.verts_num(),m.edges_num(),m.faces_num()),(8,12,6));
  assert_eq!(m.bounds(),Some(([-1.0;3],[1.0;3])));}
 #[test]fn subdivided(){let cfg=CuboidConfig{size:[1.0,2.0,3.0],verts:[3,4,5]};
  let m=create_cuboid_mesh(cfg);assert_eq!(m.verts_num(),cuboid_vert_count(cfg));
  assert_eq!(m.faces_num(),2*(2*3+2*4+3*4));
  // Closed manifold: Euler V-E+F=2.
  assert_eq!(m.verts_num() as i64-m.edges_num() as i64+m.faces_num() as i64,2);}}
