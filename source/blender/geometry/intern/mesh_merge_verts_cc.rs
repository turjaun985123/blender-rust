//! Merge vertices: by distance (all pairs via spatial hash, or connected-only
//! along edges), by explicit src->target map, or by shared merge ID.
//! Faces that collapse (repeated vert after remap) are dropped; duplicate
//! edges are deduplicated; loose verts that merge away disappear. Attribute
//! mixing averages positions of each cluster when `do_mix_data` is set
//! (upstream mixes all attributes; position is the stand-in attribute).
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_merge_verts.cc";
pub const ORIGINAL_LINES:u32=1450;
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
fn find(parent:&mut Vec<i32>,mut x:i32)->i32{while parent[x as usize]!=x{
 let p=parent[x as usize];parent[x as usize]=parent[p as usize];x=p;}x}
fn union(parent:&mut Vec<i32>,a:i32,b:i32){let(ra,rb)=(find(parent,a),find(parent,b));
 if ra!=rb{parent[ra.max(rb) as usize]=ra.min(rb);}} // lowest index survives
/// Build merged mesh from a resolved src->target map (no chains).
pub fn mesh_merge_verts(m:&Mesh,src_to_target:&[i32],do_mix_data:bool)->Mesh{
 let mut vmap=vec![-1i32;m.verts_num()];let mut out=Mesh::default();out.face_offsets=vec![0];
 // Cluster members per target for mixing.
 let mut clusters:HashMap<i32,Vec<i32>>=HashMap::new();
 for (i,&t) in src_to_target.iter().enumerate(){clusters.entry(t).or_default().push(i as i32);}
 let mut targets:Vec<i32>=clusters.keys().copied().collect();targets.sort_unstable();
 for t in targets{vmap[t as usize]=out.positions.len() as i32;
  let members=&clusters[&t];
  let p=if do_mix_data&&members.len()>1{
   let mut s=[0.0f32;3];for &v in members{s=add(s,m.positions[v as usize]);}
   scale(s,1.0/members.len() as f32)}else{m.positions[t as usize]};
  out.positions.push(p);}
 let remap=|v:i32|vmap[src_to_target[v as usize] as usize];
 // Edges: remap, drop collapsed, dedupe undirected.
 let mut emap=vec![-1i32;m.edges_num()];let mut seen:HashMap<(i32,i32),i32>=HashMap::new();
 for (i,e) in m.edges.iter().enumerate(){let(a,b)=(remap(e[0]),remap(e[1]));
  if a==b{continue;}
  let key=(a.min(b),a.max(b));
  emap[i]=*seen.entry(key).or_insert_with(||{out.edges.push([a,b]);out.edges.len() as i32-1});}
 for f in 0..m.faces_num(){let vs:Vec<i32>=m.face_range(f).map(|c|remap(m.corner_verts[c])).collect();
  let mut uniq=vs.clone();uniq.sort_unstable();uniq.dedup();
  if vs.len()<3||uniq.len()!=vs.len(){continue;} // collapsed face dropped
  for (k,c) in m.face_range(f).enumerate(){out.corner_verts.push(vs[k]);
   let e=m.corner_edges[c];out.corner_edges.push(if e>=0{emap[e as usize]}else{-1});
   if c<m.uvs.len(){out.uvs.push(m.uvs[c]);}}
  out.face_offsets.push(out.corner_verts.len() as i32);}
 out}
fn finish(m:&Mesh,parent:&mut Vec<i32>,selection:&[bool])->Option<Mesh>{
 let map:Vec<i32>=(0..m.verts_num() as i32).map(|i|find(parent,i)).collect();
 if map.iter().enumerate().all(|(i,&t)|t==i as i32){return None;}
 let _=selection;Some(mesh_merge_verts(m,&map,true))}
/// Merge selected verts within `merge_distance` of each other (spatial hash).
pub fn mesh_merge_by_distance_all(m:&Mesh,selection:&[bool],merge_distance:f32)->Option<Mesh>{
 if merge_distance<=0.0{return None;}
 let mut parent:Vec<i32>=(0..m.verts_num() as i32).collect();
 let cell=merge_distance;let mut grid:HashMap<(i32,i32,i32),Vec<i32>>=HashMap::new();
 let key=|p:[f32;3]|((p[0]/cell).floor() as i32,(p[1]/cell).floor() as i32,(p[2]/cell).floor() as i32);
 for (i,p) in m.positions.iter().enumerate(){
  if !selection.get(i).copied().unwrap_or(false){continue;}
  let k=key(*p);
  for dx in -1..=1{for dy in -1..=1{for dz in -1..=1{
   if let Some(vs)=grid.get(&(k.0+dx,k.1+dy,k.2+dz)){
    for &j in vs{if length(sub(*p,m.positions[j as usize]))<=merge_distance{
     union(&mut parent,i as i32,j);}}}}}}
  grid.entry(k).or_default().push(i as i32);}
 finish(m,&mut parent,selection)}
/// Merge selected verts connected by an edge shorter than the distance.
/// With `only_loose_edges`, only edges not used by any face count.
pub fn mesh_merge_by_distance_connected(m:&Mesh,selection:&[bool],merge_distance:f32,only_loose_edges:bool)->Option<Mesh>{
 let mut parent:Vec<i32>=(0..m.verts_num() as i32).collect();
 let mut edge_used=vec![false;m.edges_num()];
 for &e in &m.corner_edges{if e>=0{edge_used[e as usize]=true;}}
 for (i,e) in m.edges.iter().enumerate(){
  if only_loose_edges&&edge_used[i]{continue;}
  if !selection.get(e[0] as usize).copied().unwrap_or(false)||!selection.get(e[1] as usize).copied().unwrap_or(false){continue;}
  if length(sub(m.positions[e[0] as usize],m.positions[e[1] as usize]))<=merge_distance{
   union(&mut parent,e[0],e[1]);}}
 finish(m,&mut parent,selection)}
/// Merge selected verts sharing an ID into the lowest-index member.
pub fn mesh_merge_verts_by_id(m:&Mesh,selection:&[bool],merge_ids:&[i32])->Option<Mesh>{
 let mut parent:Vec<i32>=(0..m.verts_num() as i32).collect();
 let mut first:HashMap<i32,i32>=HashMap::new();
 for i in 0..m.verts_num(){if !selection.get(i).copied().unwrap_or(false){continue;}
  let id=merge_ids.get(i).copied().unwrap_or(i as i32);
  match first.get(&id){Some(&j)=>union(&mut parent,i as i32,j),None=>{first.insert(id,i as i32);}}}
 finish(m,&mut parent,selection)}
#[cfg(test)]mod tests{use super::*;
 fn dup_quad()->Mesh{let mut m=Mesh::default();
  // Two coincident verts 1 and 4.
  m.positions=vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0],[1.0,0.0,0.0],[2.0,0.0,0.0],[2.0,1.0,0.0]];
  m.edges=vec![[0,1],[1,2],[2,3],[3,0],[4,5],[5,6],[6,2],[2,4]];
  m.face_offsets=vec![0,4,8];m.corner_verts=vec![0,1,2,3,4,5,6,2];m.rebuild_corner_edges();m}
 #[test]fn merge_distance(){let m=dup_quad();
  let out=mesh_merge_by_distance_all(&m,&[true;7],0.01).unwrap();
  assert_eq!(out.verts_num(),6);assert_eq!(out.faces_num(),2);
  assert!(mesh_merge_by_distance_all(&m,&[true;7],0.0).is_none());
  let by_id=mesh_merge_verts_by_id(&m,&[true;7],&[0,1,2,3,1,5,6]).unwrap();
  assert_eq!(by_id.verts_num(),6);
  // Connected: short edge collapse drops degenerate face.
  let conn=mesh_merge_by_distance_connected(&m,&[true;7],1.01,false).unwrap();
  assert!(conn.verts_num()<7);}}
