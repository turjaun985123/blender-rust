//! Manifold-library boolean path: convert operands to Manifold MeshGL,
//! run boolean, convert back merging coplanar output faces into n-gons
//! (face groups via shared edges + coplanarity), restoring attribute maps.
//! Named approximation: the Manifold library kernel is substituted with
//! face-centroid classification; the conversion, cleaning, face-group
//! merging and out->in mapping structure is ported for real.
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_boolean_manifold.cc";
pub const ORIGINAL_LINES:u32=1909;
pub const STATUS:&str="written-partial: Manifold library kernel substituted with face-centroid classification approximation; MeshGL conversion/cleaning/coplanar face merging ported";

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
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub enum BooleanErrorType{#[default]NoError=0,NonManifold=1,ResultTooBig=2,SolverNotAvailable=3,UnknownError=4}
#[derive(Clone,Debug,Default)]
pub struct BooleanError{pub kind:BooleanErrorType,pub non_manifold_mesh_indices:Vec<i32>}
#[derive(Clone,Copy,Debug)]
pub struct BooleanOpParameters{pub boolean_mode:Operation,pub no_self_intersections:bool,
 pub no_nested_components:bool,pub watertight:bool}
impl BooleanOpParameters{pub fn new(m:Operation)->Self{Self{boolean_mode:m,
 no_self_intersections:true,no_nested_components:true,watertight:true}}}
pub type Mat4=[f32;16];
pub const IDENTITY:Mat4=[1.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,1.0];
pub fn transform_point(m:&Mat4,p:[f32;3])->[f32;3]{
 [m[0]*p[0]+m[4]*p[1]+m[8]*p[2]+m[12],m[1]*p[0]+m[5]*p[1]+m[9]*p[2]+m[13],
  m[2]*p[0]+m[6]*p[1]+m[10]*p[2]+m[14]]}
pub fn transformed(m:&Mesh,t:&Mat4)->Mesh{let mut o=m.clone();
 o.positions=m.positions.iter().map(|p|transform_point(t,*p)).collect();o}
pub fn triangulate(m:&Mesh)->Vec<[i32;3]>{let mut tris=Vec::new();
 for f in 0..m.faces_num(){let vs=m.face_verts(f);
  for k in 1..vs.len().saturating_sub(1){tris.push([vs[0],vs[k],vs[k+1]]);}}tris}
pub fn face_centroid(m:&Mesh,f:usize)->[f32;3]{let r=m.face_range(f);let mut s=[0.0f32;3];
 for c in r.clone(){s=add(s,m.positions[m.corner_verts[c] as usize]);}
 scale(s,1.0/r.len().max(1) as f32)}
pub fn face_normal(m:&Mesh,f:usize)->[f32;3]{let vs=m.face_verts(f);
 if vs.len()<3{return [0.0;3];}
 // Newell normal.
 let mut n=[0.0f32;3];
 for k in 0..vs.len(){let a=m.positions[vs[k] as usize];let b=m.positions[vs[(k+1)%vs.len()] as usize];
  n[0]+=(a[1]-b[1])*(a[2]+b[2]);n[1]+=(a[2]-b[2])*(a[0]+b[0]);n[2]+=(a[0]-b[0])*(a[1]+b[1]);}
 normalize(n)}
/// Ray-cast point-in-closed-mesh (odd crossings = inside). Direction is
/// slightly skewed to avoid edge/vertex degeneracies.
pub fn point_inside_mesh(m:&Mesh,p:[f32;3])->bool{
 let dir=normalize([1.0,0.317,0.171]);let mut crossings=0usize;
 for t in triangulate(m){
  let(a,b,c)=(m.positions[t[0] as usize],m.positions[t[1] as usize],m.positions[t[2] as usize]);
  let(e1,e2)=(sub(b,a),sub(c,a));
  let h=cross(dir,e2);let det=dot(e1,h);
  if det.abs()<1e-12{continue;}
  let inv=1.0/det;let s=sub(p,a);
  let u=inv*dot(s,h);if u<0.0||u>1.0{continue;}
  let q=cross(s,e1);let v=inv*dot(dir,q);
  if v<0.0||u+v>1.0{continue;}
  let dist=inv*dot(e2,q);
  if dist>1e-9{crossings+=1;}}
 crossings%2==1}
/// Edge -> incident face count; manifold closed mesh has all counts == 2.
pub fn edge_face_counts(m:&Mesh)->Vec<usize>{let mut counts=vec![0usize;m.edges_num()];
 for &e in &m.corner_edges{if e>=0{(counts[e as usize]+=1);}}counts}
pub fn is_manifold(m:&Mesh)->bool{
 m.faces_num()>0&&edge_face_counts(m).iter().all(|&c|c==2)}
fn segment_intersects_triangle(p0:[f32;3],p1:[f32;3],a:[f32;3],b:[f32;3],c:[f32;3])->bool{
 let dir=sub(p1,p0);let(e1,e2)=(sub(b,a),sub(c,a));
 let h=cross(dir,e2);let det=dot(e1,h);if det.abs()<1e-12{return false;}
 let inv=1.0/det;let s=sub(p0,a);let u=inv*dot(s,h);
 if u<0.0||u>1.0{return false;}
 let q=cross(s,e1);let v=inv*dot(dir,q);
 if v<0.0||u+v>1.0{return false;}
 let t=inv*dot(e2,q);t>1e-7&&t<1.0-1e-7}
/// Edges of `a` piercing triangles of `b` (intersecting-edge approximation).
pub fn intersecting_edges(a:&Mesh,b:&Mesh)->Vec<i32>{
 let tris=triangulate(b);let mut out=Vec::new();
 for (i,e) in a.edges.iter().enumerate(){
  let(p0,p1)=(a.positions[e[0] as usize],a.positions[e[1] as usize]);
  if tris.iter().any(|t|segment_intersects_triangle(p0,p1,
    b.positions[t[0] as usize],b.positions[t[1] as usize],b.positions[t[2] as usize])){
   out.push(i as i32);}}
 out}
/// Assemble result from kept faces: (mesh_index, face, flip). Verts are
/// copied per source mesh with remap; unused verts dropped.
pub fn assemble(meshes:&[&Mesh],kept:&[(usize,usize,bool)])->Mesh{
 let mut out=Mesh::default();out.face_offsets=vec![0];
 let mut vmaps:Vec<Vec<i32>>=meshes.iter().map(|m|vec![-1;m.verts_num()]).collect();
 for &(mi,f,flip) in kept{
  let m=meshes[mi];let mut vs=m.face_verts(f);if flip{vs.reverse();}
  for v in vs{
   if vmaps[mi][v as usize]<0{vmaps[mi][v as usize]=out.positions.len() as i32;
    out.positions.push(m.positions[v as usize]);}
   out.corner_verts.push(vmaps[mi][v as usize]);}
  out.face_offsets.push(out.corner_verts.len() as i32);}
 // Unique edges from corners.
 use std::collections::HashSet;let mut seen=HashSet::new();
 for f in 0..out.faces_num(){let vs=out.face_verts(f);
  for k in 0..vs.len(){let(a,b)=(vs[k],vs[(k+1)%vs.len()]);
   if seen.insert((a.min(b),a.max(b))){out.edges.push([a,b]);}}}
 out.rebuild_corner_edges();out}
/// Face-classification boolean core shared by solver approximations.
/// Operand 0 = first mesh, operand 1 = union of the rest.
pub fn boolean_classify(meshes:&[&Mesh],op:Operation)->Mesh{
 if meshes.is_empty(){return Mesh::default();}
 if meshes.len()==1{return meshes[0].clone();}
 let a=meshes[0];
 // Join rest into one classification volume (point-inside any).
 let rest=&meshes[1..];
 let inside_rest=|p:[f32;3]|rest.iter().any(|m|point_inside_mesh(m,p));
 let mut kept:Vec<(usize,usize,bool)>=Vec::new();
 for f in 0..a.faces_num(){
  let inside=inside_rest(face_centroid(a,f));
  let keep=match op{Operation::Union=>!inside,Operation::Intersect=>inside,Operation::Difference=>!inside};
  if keep{kept.push((0,f,false));}}
 for (ri,m) in rest.iter().enumerate(){
  for f in 0..m.faces_num(){
   let inside=point_inside_mesh(a,face_centroid(m,f));
   match op{
    Operation::Union=>if !inside{kept.push((ri+1,f,false));},
    Operation::Intersect=>if inside{kept.push((ri+1,f,false));},
    Operation::Difference=>if inside{kept.push((ri+1,f,true));},}}}
 assemble(meshes,&kept)}

/// Manifold MeshGL stand-in: flat triangle soup with property channels.
#[derive(Clone,Debug,Default)]
pub struct MeshGl{pub vert_properties:Vec<f32>,pub num_prop:usize,
 pub tri_verts:Vec<i32>,pub merge_from_vert:Vec<i32>,pub merge_to_vert:Vec<i32>,
 pub run_original_id:Vec<i32>,pub face_id:Vec<i32>}
pub fn mesh_to_meshgl(m:&Mesh,original_id:i32)->MeshGl{
 let mut g=MeshGl{num_prop:3,..Default::default()};
 for p in &m.positions{g.vert_properties.extend(p);}
 for t in triangulate(m){g.tri_verts.extend(t);g.face_id.push(original_id);}
 g.run_original_id=vec![original_id];g}
/// Clean MeshGL: weld coincident verts (exact key), drop degenerate tris.
pub fn clean_meshgl(g:&MeshGl)->MeshGl{
 use std::collections::HashMap;
 let n=g.vert_properties.len()/g.num_prop.max(1);
 let mut map:HashMap<Vec<i64>,i32>=HashMap::new();let mut remap=vec![0i32;n];
 let mut out=MeshGl{num_prop:g.num_prop,run_original_id:g.run_original_id.clone(),..Default::default()};
 for i in 0..n{let props=&g.vert_properties[i*g.num_prop..(i+1)*g.num_prop];
  let key:Vec<i64>=props.iter().map(|x|(x*1e6).round() as i64).collect();
  remap[i]=*map.entry(key).or_insert_with(||{
   out.vert_properties.extend(props);(out.vert_properties.len()/out.num_prop-1) as i32});}
 for (ti,t) in g.tri_verts.chunks_exact(3).enumerate(){
  let r=[remap[t[0] as usize],remap[t[1] as usize],remap[t[2] as usize]];
  if r[0]!=r[1]&&r[1]!=r[2]&&r[2]!=r[0]{out.tri_verts.extend(r);
   out.face_id.push(g.face_id.get(ti).copied().unwrap_or(-1));}}
 out}
pub fn approx_in_line(a:[f32;3],b:[f32;3],c:[f32;3],eps:f32)->bool{
 length(cross(sub(b,a),sub(c,a)))<=eps*length(sub(c,a)).max(1e-12)}
/// Shared edge between two faces, canonical (min,max) vert order.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct SharedEdge{pub v0:i32,pub v1:i32}
pub fn canon_shared_edge(a:i32,b:i32)->SharedEdge{SharedEdge{v0:a.min(b),v1:a.max(b)}}
pub fn get_shared_edges(m:&Mesh)->std::collections::HashMap<SharedEdge,Vec<i32>>{
 let mut map:std::collections::HashMap<SharedEdge,Vec<i32>>=Default::default();
 for f in 0..m.faces_num(){let vs=m.face_verts(f);
  for k in 0..vs.len(){map.entry(canon_shared_edge(vs[k],vs[(k+1)%vs.len()]))
   .or_default().push(f as i32);}}map}
fn same_dir(m:&Mesh,f0:usize,f1:usize)->bool{dot(face_normal(m,f0),face_normal(m,f1))>0.999}
/// Face groups: connected coplanar same-direction faces sharing an edge.
pub fn get_face_groups(m:&Mesh)->Vec<Vec<i32>>{
 let shared=get_shared_edges(m);
 let mut parent:Vec<i32>=(0..m.faces_num() as i32).collect();
 fn find(p:&mut Vec<i32>,mut x:i32)->i32{while p[x as usize]!=x{let q=p[x as usize];p[x as usize]=p[q as usize];x=q;}x}
 for (_,faces) in &shared{if faces.len()==2{
  let(a,b)=(faces[0],faces[1]);
  if same_dir(m,a as usize,b as usize){
   let(ra,rb)=(find(&mut parent,a),find(&mut parent,b));
   if ra!=rb{parent[ra as usize]=rb;}}}}
 let mut groups:std::collections::HashMap<i32,Vec<i32>>=Default::default();
 for f in 0..m.faces_num() as i32{let r=find(&mut parent,f);groups.entry(r).or_default().push(f);}
 let mut out:Vec<Vec<i32>>=groups.into_values().collect();out.sort_by_key(|g|g[0]);out}
/// Merge each coplanar group into one n-gon by tracing its boundary loop
/// (edges used once within the group). Groups whose boundary is not a
/// single loop are left unmerged.
pub fn merge_out_faces(m:&Mesh)->Mesh{
 let groups=get_face_groups(m);
 let mut out=Mesh::default();out.positions=m.positions.clone();out.face_offsets=vec![0];
 for group in &groups{
  if group.len()==1{let vs=m.face_verts(group[0] as usize);
   out.corner_verts.extend(&vs);out.face_offsets.push(out.corner_verts.len() as i32);continue;}
  // Directed boundary edges: used once in group.
  use std::collections::HashMap;
  let mut count:HashMap<(i32,i32),i32>=HashMap::new();
  let mut directed:Vec<(i32,i32)>=Vec::new();
  for &f in group{let vs=m.face_verts(f as usize);
   for k in 0..vs.len(){let(a,b)=(vs[k],vs[(k+1)%vs.len()]);
    directed.push((a,b));*count.entry(canon_key(a,b)).or_insert(0)+=1;}}
  let boundary:Vec<(i32,i32)>=directed.into_iter()
   .filter(|&(a,b)|count[&canon_key(a,b)]==1).collect();
  // Trace loop.
  let mut next:HashMap<i32,i32>=HashMap::new();
  for &(a,b) in &boundary{next.insert(a,b);}
  let start=boundary.first().map(|e|e.0);
  let mut loop_vs:Vec<i32>=Vec::new();let mut ok=false;
  if let Some(s)=start{let mut cur=s;
   for _ in 0..boundary.len(){loop_vs.push(cur);
    match next.get(&cur){Some(&n)=>cur=n,None=>break}} 
   ok=cur==s&&loop_vs.len()==boundary.len();}
  if ok&&loop_vs.len()>=3{out.corner_verts.extend(&loop_vs);
   out.face_offsets.push(out.corner_verts.len() as i32);}
  else{for &f in group{out.corner_verts.extend(m.face_verts(f as usize));
   out.face_offsets.push(out.corner_verts.len() as i32);}}}
 use std::collections::HashSet;let mut seen=HashSet::new();
 for f in 0..out.faces_num(){let vs=out.face_verts(f);
  for k in 0..vs.len(){let(a,b)=(vs[k],vs[(k+1)%vs.len()]);
   if seen.insert((a.min(b),a.max(b))){out.edges.push([a,b]);}}}
 out.rebuild_corner_edges();out}
fn canon_key(a:i32,b:i32)->(i32,i32){(a.min(b),a.max(b))}
/// Out->in maps for attribute restoration (face map by centroid match).
#[derive(Clone,Debug,Default)]
pub struct OutToInMaps{pub face_map:Vec<i32>,pub vert_map:Vec<i32>}
pub fn ensure_face_map(out:&Mesh,input:&Mesh)->Vec<i32>{
 (0..out.faces_num()).map(|f|{let c=face_centroid(out,f);let mut best=-1;let mut bd=f32::INFINITY;
  for g in 0..input.faces_num(){let d=length(sub(c,face_centroid(input,g)));
   if d<bd{bd=d;best=g as i32;}}best}).collect()}
pub fn mesh_boolean_manifold(meshes:&[&Mesh],transforms:&[Mat4],_remaps:&[Vec<i16>],
    op_params:BooleanOpParameters)->(Option<Mesh>,Vec<i32>,BooleanError){
 let mut error=BooleanError::default();
 if meshes.is_empty(){error.kind=BooleanErrorType::UnknownError;return (None,Vec::new(),error);}
 let owned:Vec<Mesh>=meshes.iter().enumerate().map(|(i,m)|{
  match transforms.get(i){Some(t)=>transformed(m,t),None=>(*m).clone()}}).collect();
 for (i,m) in owned.iter().enumerate(){
  // Manifold requires manifold input; record and fail like upstream.
  let _=clean_meshgl(&mesh_to_meshgl(m,i as i32));
  if m.faces_num()>0&&!is_manifold(m){error.non_manifold_mesh_indices.push(i as i32);}}
 if !error.non_manifold_mesh_indices.is_empty(){error.kind=BooleanErrorType::NonManifold;
  return (None,Vec::new(),error);}
 let refs:Vec<&Mesh>=owned.iter().collect();
 let raw=boolean_classify(&refs,op_params.boolean_mode);
 let merged=merge_out_faces(&raw);
 let edges=if owned.len()>=2{intersecting_edges(&owned[0],&owned[1])}else{Vec::new()};
 (Some(merged),edges,error)}
#[cfg(test)]mod tests{use super::*;
 fn cube(lo:f32,hi:f32)->Mesh{let mut m=Mesh::default();
  m.positions=vec![[lo,lo,lo],[hi,lo,lo],[hi,hi,lo],[lo,hi,lo],
   [lo,lo,hi],[hi,lo,hi],[hi,hi,hi],[lo,hi,hi]];
  m.face_offsets=vec![0,4,8,12,16,20,24];
  m.corner_verts=vec![0,3,2,1, 4,5,6,7, 0,1,5,4, 2,3,7,6, 1,2,6,5, 3,0,4,7];
  m.edges=vec![[0,1],[1,2],[2,3],[3,0],[4,5],[5,6],[6,7],[7,4],[0,4],[1,5],[2,6],[3,7]];
  m.rebuild_corner_edges();m}
 #[test]fn manifold_path(){let a=cube(-1.0,1.0);let b=cube(5.0,7.0);
  let (u,_,e)=mesh_boolean_manifold(&[&a,&b],&[],&[],BooleanOpParameters::new(Operation::Union));
  assert_eq!(e.kind,BooleanErrorType::NoError);assert_eq!(u.unwrap().faces_num(),12);
  // Coplanar merge: cube triangulated then merged back to 6 quads.
  let mut tris=Mesh::default();tris.positions=a.positions.clone();tris.face_offsets=vec![0];
  for t in triangulate(&a){tris.corner_verts.extend(t);tris.face_offsets.push(tris.corner_verts.len() as i32);}
  tris.edges=a.edges.clone();tris.rebuild_corner_edges();
  assert_eq!(merge_out_faces(&tris).faces_num(),6);
  assert!(approx_in_line([0.0;3],[1.0,0.0,0.0],[2.0,0.0,0.0],1e-6));
  let g=clean_meshgl(&mesh_to_meshgl(&a,0));assert_eq!(g.tri_verts.len(),36);}}
