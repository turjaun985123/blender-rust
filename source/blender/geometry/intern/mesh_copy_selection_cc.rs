//! Copy the selected part of a mesh into a new mesh. Selection domain may be
//! point/edge/face/corner; a face is copied iff selected (face domain), or all
//! its corners/verts/edges selected (other domains, matching upstream rules).
//! Keep-verts / keep-edges variants retain unselected verts/edges as loose
//! geometry. Returns None when nothing is selected (upstream nullopt) or when
//! everything is selected and no filtering is needed is still a copy here.
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_copy_selection.cc";
pub const ORIGINAL_LINES:u32=488;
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
pub enum AttrDomain{Point,Edge,Face,Corner}
fn selected_faces(m:&Mesh,sel:&[bool],domain:AttrDomain)->Vec<bool>{
 (0..m.faces_num()).map(|f|{let r=m.face_range(f);match domain{
  AttrDomain::Face=>sel.get(f).copied().unwrap_or(false),
  AttrDomain::Corner=>!r.is_empty()&&r.clone().all(|c|sel.get(c).copied().unwrap_or(false)),
  AttrDomain::Point=>!r.is_empty()&&r.clone().all(|c|sel.get(m.corner_verts[c] as usize).copied().unwrap_or(false)),
  AttrDomain::Edge=>!r.is_empty()&&r.all(|c|{let e=m.corner_edges[c];e>=0&&sel.get(e as usize).copied().unwrap_or(false)}),
 }}).collect()}
fn selected_edges(m:&Mesh,sel:&[bool],domain:AttrDomain,faces:&[bool])->Vec<bool>{
 let mut out=vec![false;m.edges_num()];
 match domain{
  AttrDomain::Edge=>for i in 0..out.len(){out[i]=sel.get(i).copied().unwrap_or(false);},
  AttrDomain::Point=>for (i,e) in m.edges.iter().enumerate(){
   out[i]=e.iter().all(|&v|sel.get(v as usize).copied().unwrap_or(false));},
  AttrDomain::Face|AttrDomain::Corner=>{
   for f in 0..m.faces_num(){if faces[f]{for c in m.face_range(f){let e=m.corner_edges[c];
    if e>=0{out[e as usize]=true;}}}}}}
 out}
fn remap_verts(keep:&[bool])->Vec<i32>{let mut n=0;keep.iter().map(|&k|if k{let v=n;n+=1;v}else{-1}).collect()}
fn build(m:&Mesh,face_sel:&[bool],edge_sel:&[bool],vert_keep:&[bool])->Mesh{
 let vmap=remap_verts(vert_keep);let mut out=Mesh::default();out.face_offsets=vec![0];
 for (i,p) in m.positions.iter().enumerate(){if vert_keep[i]{out.positions.push(*p);}}
 let mut emap=vec![-1i32;m.edges_num()];
 for (i,e) in m.edges.iter().enumerate(){if edge_sel[i]&&vert_keep[e[0] as usize]&&vert_keep[e[1] as usize]{
  emap[i]=out.edges.len() as i32;out.edges.push([vmap[e[0] as usize],vmap[e[1] as usize]]);}}
 for f in 0..m.faces_num(){if !face_sel[f]{continue;}
  for c in m.face_range(f){out.corner_verts.push(vmap[m.corner_verts[c] as usize]);
   let e=m.corner_edges[c];out.corner_edges.push(if e>=0{emap[e as usize]}else{-1});
   if c<m.uvs.len(){out.uvs.push(m.uvs[c]);}}
  out.face_offsets.push(out.corner_verts.len() as i32);}
 out}
fn copy_impl(m:&Mesh,sel:&[bool],domain:AttrDomain,keep_verts:bool,keep_edges:bool)->Option<Mesh>{
 if !sel.iter().any(|v|*v){return None;}
 let faces=selected_faces(m,sel,domain);
 let mut edges=selected_edges(m,sel,domain,&faces);
 if keep_edges{edges.iter_mut().for_each(|e|*e=true);}
 let mut verts=vec![keep_verts;m.verts_num()];
 if domain==AttrDomain::Point&&!keep_verts{
  for i in 0..verts.len(){verts[i]=sel.get(i).copied().unwrap_or(false);}}
 for (i,e) in m.edges.iter().enumerate(){if edges[i]{verts[e[0] as usize]=true;verts[e[1] as usize]=true;}}
 for f in 0..m.faces_num(){if faces[f]{for c in m.face_range(f){verts[m.corner_verts[c] as usize]=true;}}}
 Some(build(m,&faces,&edges,&verts))}
pub fn mesh_copy_selection(m:&Mesh,sel:&[bool],domain:AttrDomain)->Option<Mesh>{copy_impl(m,sel,domain,false,false)}
pub fn mesh_copy_selection_keep_verts(m:&Mesh,sel:&[bool],domain:AttrDomain)->Option<Mesh>{copy_impl(m,sel,domain,true,false)}
pub fn mesh_copy_selection_keep_edges(m:&Mesh,sel:&[bool],domain:AttrDomain)->Option<Mesh>{copy_impl(m,sel,domain,true,true)}
#[cfg(test)]mod tests{use super::*;
 fn two_quads()->Mesh{let mut m=Mesh::default();
  m.positions=vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[2.0,0.0,0.0],[0.0,1.0,0.0],[1.0,1.0,0.0],[2.0,1.0,0.0]];
  m.edges=vec![[0,1],[1,2],[3,4],[4,5],[0,3],[1,4],[2,5]];
  m.face_offsets=vec![0,4,8];m.corner_verts=vec![0,1,4,3,1,2,5,4];m.rebuild_corner_edges();m}
 #[test]fn copy_face(){let m=two_quads();
  let out=mesh_copy_selection(&m,&[true,false],AttrDomain::Face).unwrap();
  assert_eq!((out.verts_num(),out.faces_num(),out.edges_num()),(4,1,4));
  assert!(mesh_copy_selection(&m,&[false,false],AttrDomain::Face).is_none());
  let kept=mesh_copy_selection_keep_verts(&m,&[true,false],AttrDomain::Face).unwrap();
  assert_eq!(kept.verts_num(),6);
  let ke=mesh_copy_selection_keep_edges(&m,&[true,false],AttrDomain::Face).unwrap();
  assert_eq!(ke.edges_num(),7);
  // Point domain: face copied only if all its verts selected.
  let p=mesh_copy_selection(&m,&[true,true,false,true,true,false],AttrDomain::Point).unwrap();
  assert_eq!(p.faces_num(),1);}}
