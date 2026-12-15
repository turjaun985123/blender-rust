//! Cylinder/cone primitive. Side is `side_segments` quad rings between bottom
//! and top circles; caps per fill type (none / n-gon / triangle fan), with
//! optional concentric fill rings. Radius 0 at an end gives a cone apex ring
//! (verts coincide, as upstream). Selection outputs mark top/bottom/side faces.
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_primitive_cylinder_cone.cc";
pub const ORIGINAL_LINES:u32=733;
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
pub enum ConeFillType{None=0,NGon=1,Triangles=2}
#[derive(Clone,Debug,Default)]
pub struct ConeAttributeOutputs{pub top:Vec<bool>,pub bottom:Vec<bool>,pub side:Vec<bool>}
#[derive(Clone,Copy,Debug)]
pub struct ConeConfig{pub radius_top:f32,pub radius_bottom:f32,pub depth:f32,
 pub circle_segments:i32,pub side_segments:i32,pub fill_segments:i32,pub fill_type:ConeFillType}
impl ConeConfig{
 pub fn seg(&self)->usize{self.circle_segments.max(3) as usize}
 pub fn side_rings(&self)->usize{self.side_segments.max(1) as usize}
 pub fn fill_rings(&self)->usize{if self.fill_type==ConeFillType::None{0}else{self.fill_segments.max(1) as usize}}
 pub fn total_quad_rings(&self)->usize{self.side_rings()}
 pub fn total_verts(&self)->usize{
  let seg=self.seg();let mut n=seg*(self.side_rings()+1);
  if self.fill_type!=ConeFillType::None{
   // Each cap: (fill_rings-1) inner rings + centre vert for triangle fill;
   // n-gon fill with extra rings also needs centre to close inner ring.
   n+=2*((self.fill_rings()-1)*seg+1);}n}
}
pub fn calculate_bounds_cylinder(cfg:ConeConfig)->([f32;3],[f32;3]){
 let r=cfg.radius_top.abs().max(cfg.radius_bottom.abs());let h=cfg.depth.abs()/2.0;
 ([-r,-r,-h],[r,r,h])}
pub fn create_cylinder_or_cone_mesh(cfg:ConeConfig)->(Mesh,ConeAttributeOutputs){
 let seg=cfg.seg();let side=cfg.side_rings();let fill=cfg.fill_rings();
 let mut m=Mesh::default();m.face_offsets=vec![0];
 let mut out=ConeAttributeOutputs::default();
 let ring_pos=|radius:f32,z:f32,s:usize|{let th=2.0*std::f32::consts::PI*s as f32/seg as f32;
  [radius*th.cos(),radius*th.sin(),z]};
 // Side rings bottom (0) to top (side).
 for r in 0..=side{let t=r as f32/side as f32;
  let radius=cfg.radius_bottom+(cfg.radius_top-cfg.radius_bottom)*t;
  let z=-cfg.depth/2.0+cfg.depth*t;
  for s in 0..seg{m.positions.push(ring_pos(radius,z,s));}}
 let side_vert=|r:usize,s:usize|((r*seg+(s%seg)) as i32);
 let mut push_face=|m:&mut Mesh,out:&mut ConeAttributeOutputs,vs:&[i32],uvs:&[[f32;2]],kind:u8|{
  m.corner_verts.extend(vs);m.uvs.extend(uvs);m.face_offsets.push(m.corner_verts.len() as i32);
  out.top.push(kind==2);out.bottom.push(kind==1);out.side.push(kind==0);};
 for r in 0..side{for s in 0..seg{
  let (u0,u1)=(s as f32/seg as f32,(s+1) as f32/seg as f32);
  let (v0,v1)=(r as f32/side as f32,(r+1) as f32/side as f32);
  push_face(&mut m,&mut out,
   &[side_vert(r,s),side_vert(r,s+1),side_vert(r+1,s+1),side_vert(r+1,s)],
   &[[u0,v0],[u1,v0],[u1,v1],[u0,v1]],0);}}
 // Caps. kind: 1 bottom (normal -Z), 2 top (+Z).
 for &(is_top,radius,z,kind) in &[(false,cfg.radius_bottom,-cfg.depth/2.0,1u8),(true,cfg.radius_top,cfg.depth/2.0,2u8)]{
  if cfg.fill_type==ConeFillType::None{continue;}
  let outer_ring=if is_top{side}else{0};
  if fill==1&&cfg.fill_type==ConeFillType::NGon{
   let vs:Vec<i32>=(0..seg).map(|s|side_vert(outer_ring,if is_top{s}else{seg-1-s})).collect();
   let uvs:Vec<[f32;2]>=(0..seg).map(|s|{let p=m.positions[vs[s] as usize];
     [0.5+if radius.abs()>1e-9{p[0]/(2.0*radius)}else{0.0},
      0.5+if radius.abs()>1e-9{p[1]/(2.0*radius)}else{0.0}]}).collect();
   push_face(&mut m,&mut out,&vs,&uvs,kind);continue;}
  // Concentric rings shrinking toward centre; last step is a triangle fan.
  let mut prev:Vec<i32>=(0..seg).map(|s|side_vert(outer_ring,s)).collect();
  for fr in 1..fill{let t=fr as f32/fill as f32;let rr=radius*(1.0-t);
   let base=m.positions.len() as i32;
   for s in 0..seg{m.positions.push(ring_pos(rr,z,s));}
   let cur:Vec<i32>=(0..seg).map(|s|base+s as i32).collect();
   for s in 0..seg{let s1=(s+1)%seg;
    let vs=if is_top{vec![prev[s],prev[s1],cur[s1],cur[s]]}else{vec![prev[s1],prev[s],cur[s],cur[s1]]};
    let uvs:Vec<[f32;2]>=vs.iter().map(|&v|{let p=m.positions[v as usize];
     [0.5+if radius.abs()>1e-9{p[0]/(2.0*radius)}else{0.0},0.5+if radius.abs()>1e-9{p[1]/(2.0*radius)}else{0.0}]}).collect();
    push_face(&mut m,&mut out,&vs,&uvs,kind);}
   prev=cur;}
  let centre=m.positions.len() as i32;m.positions.push([0.0,0.0,z]);
  for s in 0..seg{let s1=(s+1)%seg;
   let vs=if is_top{vec![prev[s],prev[s1],centre]}else{vec![prev[s1],prev[s],centre]};
   push_face(&mut m,&mut out,&vs,&[[0.0,0.0],[1.0,0.0],[0.5,0.5]],kind);}
 }
 use std::collections::HashSet;let mut seen=HashSet::new();
 for f in 0..m.faces_num(){let vs=m.face_verts(f);for k in 0..vs.len(){let(a,b)=(vs[k],vs[(k+1)%vs.len()]);
  if a!=b&&seen.insert((a.min(b),a.max(b))){m.edges.push([a,b]);}}}
 m.rebuild_corner_edges();(m,out)}
#[cfg(test)]mod tests{use super::*;
 fn cfg(fill:ConeFillType)->ConeConfig{ConeConfig{radius_top:1.0,radius_bottom:1.0,depth:2.0,
  circle_segments:8,side_segments:1,fill_segments:1,fill_type:fill}}
 #[test]fn cylinder_ngon(){let(m,o)=create_cylinder_or_cone_mesh(cfg(ConeFillType::NGon));
  assert_eq!((m.verts_num(),m.faces_num()),(16,10));
  assert_eq!(o.side.iter().filter(|v|**v).count(),8);
  assert_eq!(o.top.iter().filter(|v|**v).count(),1);
  assert_eq!(m.verts_num() as i64-m.edges_num() as i64+m.faces_num() as i64,2);}
 #[test]fn cone_triangles_and_open(){let mut c=cfg(ConeFillType::Triangles);c.radius_top=0.0;
  let(m,_)=create_cylinder_or_cone_mesh(c);assert_eq!(m.faces_num(),8+16);
  let(m2,_)=create_cylinder_or_cone_mesh(cfg(ConeFillType::None));
  assert_eq!(m2.faces_num(),8);
  let mut c3=cfg(ConeFillType::Triangles);c3.fill_segments=3;c3.side_segments=2;
  let(m3,_)=create_cylinder_or_cone_mesh(c3);
  assert_eq!(m3.verts_num(),c3.total_verts());}}
