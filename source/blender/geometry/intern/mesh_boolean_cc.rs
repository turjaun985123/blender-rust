//! Mesh boolean dispatch (exact MeshArr / float BMesh / Manifold solvers).
//! Named approximation: the exact GMP arrangement kernel, the BMesh float
//! solver and the Manifold library are substituted with face-centroid
//! classification against the other operand (ray-cast point-in-mesh) plus
//! segment/triangle intersecting-edge detection. Exact for disjoint and
//! fully-contained operands; intersecting faces are kept/dropped whole
//! rather than split along intersection curves.
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_boolean.cc";
pub const ORIGINAL_LINES:u32=1296;
pub const STATUS:&str="written-partial: exact GMP MeshArr, BMesh float and Manifold kernels substituted with face-centroid classification approximation; intersection faces not split";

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

#[derive(Clone,Debug,Default)]
pub struct MeshOffsets{pub vert_start:Vec<i32>,pub face_start:Vec<i32>,
 pub edge_start:Vec<i32>,pub corner_start:Vec<i32>}
impl MeshOffsets{pub fn new(meshes:&[&Mesh])->Self{
 let mut o=MeshOffsets{vert_start:vec![0],face_start:vec![0],edge_start:vec![0],corner_start:vec![0]};
 for m in meshes{
  o.vert_start.push(o.vert_start.last().unwrap()+m.verts_num() as i32);
  o.face_start.push(o.face_start.last().unwrap()+m.faces_num() as i32);
  o.edge_start.push(o.edge_start.last().unwrap()+m.edges_num() as i32);
  o.corner_start.push(o.corner_start.last().unwrap()+m.corners_num() as i32);}o}}
pub fn mesh_id_for_face(face_id:i32,o:&MeshOffsets)->i32{
 for i in 0..o.face_start.len()-1{if face_id>=o.face_start[i]&&face_id<o.face_start[i+1]{return i as i32;}}-1}
/// Corner interpolation weights for a point in a triangle (barycentric);
/// used when an output corner has no direct source corner.
#[derive(Clone,Copy,Debug)]
pub struct CornerInterpolation{pub corners:[i32;3],pub weights:[f32;3]}
pub fn calc_corner_interpolation(p:[f32;3],a:[f32;3],b:[f32;3],c:[f32;3])->[f32;3]{
 let(v0,v1,v2)=(sub(b,a),sub(c,a),sub(p,a));
 let(d00,d01,d11)=(dot(v0,v0),dot(v0,v1),dot(v1,v1));
 let(d20,d21)=(dot(v2,v0),dot(v2,v1));
 let denom=d00*d11-d01*d01;
 if denom.abs()<1e-14{return [1.0,0.0,0.0];}
 let v=(d11*d20-d01*d21)/denom;let w=(d00*d21-d01*d20)/denom;
 [1.0-v-w,v,w]}
pub fn clean_float3(p:[f32;3])->[f32;3]{p.map(|x|if x==0.0{0.0}else{x})}
/// Main entry: transforms applied, non-manifold operands reported, solver
/// dispatch (all solvers share the classification approximation here).
pub fn mesh_boolean(meshes:&[&Mesh],transforms:&[Mat4],_material_remaps:&[Vec<i16>],
    op_params:BooleanOpParameters,solver:Solver)->(Option<Mesh>,Vec<i32>,BooleanError){
 let mut error=BooleanError::default();
 if meshes.is_empty(){error.kind=BooleanErrorType::UnknownError;return (None,Vec::new(),error);}
 let owned:Vec<Mesh>=meshes.iter().enumerate().map(|(i,m)|{
  match transforms.get(i){Some(t)=>transformed(m,t),None=>(*m).clone()}}).collect();
 for (i,m) in owned.iter().enumerate(){
  if m.faces_num()>0&&!is_manifold(m){error.non_manifold_mesh_indices.push(i as i32);}}
 if !error.non_manifold_mesh_indices.is_empty()&&solver==Solver::Manifold{
  error.kind=BooleanErrorType::NonManifold;}
 let refs:Vec<&Mesh>=owned.iter().collect();
 let result=boolean_classify(&refs,op_params.boolean_mode);
 let mut edges=Vec::new();
 if owned.len()>=2{edges=intersecting_edges(&owned[0],&owned[1]);}
 (Some(result),edges,error)}
#[cfg(test)]mod tests{use super::*;
 pub fn cube(lo:f32,hi:f32)->Mesh{let mut m=Mesh::default();
  m.positions=vec![[lo,lo,lo],[hi,lo,lo],[hi,hi,lo],[lo,hi,lo],
   [lo,lo,hi],[hi,lo,hi],[hi,hi,hi],[lo,hi,hi]];
  m.face_offsets=vec![0,4,8,12,16,20,24];
  m.corner_verts=vec![0,3,2,1, 4,5,6,7, 0,1,5,4, 2,3,7,6, 1,2,6,5, 3,0,4,7];
  m.edges=vec![[0,1],[1,2],[2,3],[3,0],[4,5],[5,6],[6,7],[7,4],[0,4],[1,5],[2,6],[3,7]];
  m.rebuild_corner_edges();m}
 #[test]fn disjoint_and_contained(){let a=cube(-1.0,1.0);let far=cube(5.0,7.0);
  let (u,_,e)=mesh_boolean(&[&a,&far],&[],&[],BooleanOpParameters::new(Operation::Union),Solver::MeshArr);
  assert_eq!(e.kind,BooleanErrorType::NoError);
  assert_eq!(u.unwrap().faces_num(),12);
  let inner=cube(-0.5,0.5);
  let (i,_,_)=mesh_boolean(&[&a,&inner],&[],&[],BooleanOpParameters::new(Operation::Intersect),Solver::Manifold);
  assert_eq!(i.unwrap().faces_num(),6);
  let (d,_,_)=mesh_boolean(&[&a,&inner],&[],&[],BooleanOpParameters::new(Operation::Difference),Solver::Float);
  assert_eq!(d.unwrap().faces_num(),12); // outer shell + flipped inner shell
  assert!(point_inside_mesh(&a,[0.0;3]));assert!(!point_inside_mesh(&a,[3.0,0.0,0.0]));
  assert!(is_manifold(&a));}}
