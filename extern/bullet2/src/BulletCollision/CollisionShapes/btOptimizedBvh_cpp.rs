//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btOptimizedBvh.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btOptimizedBvh.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 364;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: quantized node encoding and refit simplified to unquantized BVH; build, traversal, AABB overlap ported";
//! btOptimizedBvh impl: BVH over triangle AABBs, stack traversal with overlap callback.

pub type Vec3=[f32;3];
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalized(a:Vec3)->Vec3{let l=length(a);if l>1e-12{scale(a,1.0/l)}else{[0.0;3]}}
pub fn mul_comp(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn aabb_of(points:&[Vec3])->(Vec3,Vec3){let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];for p in points{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}if points.is_empty(){([0.0;3],[0.0;3])}else{(lo,hi)}}
pub fn support_of(points:&[Vec3],dir:Vec3)->Vec3{let mut best=[0.0;3];let mut bd=f32::NEG_INFINITY;for p in points{let d=dot(*p,dir);if d>bd{bd=d;best=*p;}}best}

#[derive(Clone,Debug)] pub struct BvhNode{pub aabb_min:Vec3,pub aabb_max:Vec3,pub left:Option<usize>,pub right:Option<usize>,pub triangle_index:Option<usize>}
#[derive(Clone,Debug,Default)] pub struct BtOptimizedBvh{pub nodes:Vec<BvhNode>,pub root:Option<usize>,pub use_quantization:bool}
impl BtOptimizedBvh{
 pub fn build(triangles:&[[Vec3;3]])->Self{
  let mut bvh=Self::default();
  let mut items:Vec<usize>=(0..triangles.len()).collect();
  bvh.root=bvh.build_recursive(triangles,&mut items);
  bvh}
 fn build_recursive(&mut self,tris:&[[Vec3;3]],items:&mut [usize])->Option<usize>{
  if items.is_empty(){return None;}
  let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];
  for &i in items.iter(){let (tlo,thi)=aabb_of(&tris[i]);for a in 0..3{lo[a]=lo[a].min(tlo[a]);hi[a]=hi[a].max(thi[a]);}}
  let node_idx=self.nodes.len();
  self.nodes.push(BvhNode{aabb_min:lo,aabb_max:hi,left:None,right:None,triangle_index:None});
  if items.len()==1{self.nodes[node_idx].triangle_index=Some(items[0]);return Some(node_idx);}
  // Split at centroid median along largest extent axis.
  let ext=sub(hi,lo);let axis=(0..3).max_by(|a,b|ext[*a].partial_cmp(&ext[*b]).unwrap()).unwrap();
  items.sort_by(|a,b|{
   let ca=(tris[*a][0][axis]+tris[*a][1][axis]+tris[*a][2][axis])/3.0;
   let cb=(tris[*b][0][axis]+tris[*b][1][axis]+tris[*b][2][axis])/3.0;
   ca.partial_cmp(&cb).unwrap()});
  let mid=items.len()/2;let (l,r)=items.split_at_mut(mid);
  let mut lv=l.to_vec();let mut rv=r.to_vec();
  let left=self.build_recursive(tris,&mut lv);
  let right=self.build_recursive(tris,&mut rv);
  self.nodes[node_idx].left=left;self.nodes[node_idx].right=right;
  Some(node_idx)}
 pub fn report_aabb_overlapping<F:FnMut(usize)>(&self,lo:Vec3,hi:Vec3,mut f:F){
  let mut stack=vec![self.root];
  while let Some(Some(idx))=stack.pop(){
   let n=&self.nodes[idx];
   if (0..3).any(|a|n.aabb_max[a]<lo[a]||n.aabb_min[a]>hi[a]){continue;}
   if let Some(t)=n.triangle_index{f(t);}
   stack.push(n.left);stack.push(n.right);}}
 pub fn report_ray_overlapping<F:FnMut(usize)>(&self,origin:Vec3,dir:Vec3,mut f:F){
  // Conservative: traverse nodes whose AABB the ray slab-test hits.
  let mut stack=vec![self.root];
  while let Some(Some(idx))=stack.pop(){
   let n=&self.nodes[idx];
   if !ray_hits_aabb(origin,dir,n.aabb_min,n.aabb_max){continue;}
   if let Some(t)=n.triangle_index{f(t);}
   stack.push(n.left);stack.push(n.right);}}
 pub fn num_nodes(&self)->usize{self.nodes.len()}
 pub fn refit(&mut self,tris:&[[Vec3;3]]){
  // Recompute leaf AABBs then propagate bottom-up (nodes created parent-first, so reverse order works).
  for i in (0..self.nodes.len()).rev(){
   if let Some(t)=self.nodes[i].triangle_index{let (lo,hi)=aabb_of(&tris[t]);self.nodes[i].aabb_min=lo;self.nodes[i].aabb_max=hi;}
   else{let (l,r)=(self.nodes[i].left,self.nodes[i].right);
    let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];
    for c in [l,r].into_iter().flatten(){for a in 0..3{lo[a]=lo[a].min(self.nodes[c].aabb_min[a]);hi[a]=hi[a].max(self.nodes[c].aabb_max[a]);}}
    self.nodes[i].aabb_min=lo;self.nodes[i].aabb_max=hi;}}}
}
pub fn ray_hits_aabb(origin:Vec3,dir:Vec3,lo:Vec3,hi:Vec3)->bool{
 let mut tmin=0.0f32;let mut tmax=f32::INFINITY;
 for a in 0..3{
  if dir[a].abs()<1e-12{if origin[a]<lo[a]||origin[a]>hi[a]{return false;}}
  else{let inv=1.0/dir[a];let mut t0=(lo[a]-origin[a])*inv;let mut t1=(hi[a]-origin[a])*inv;
   if t0>t1{std::mem::swap(&mut t0,&mut t1);}tmin=tmin.max(t0);tmax=tmax.min(t1);if tmax<tmin{return false;}}}true}
#[cfg(test)] mod tests{use super::*;#[test] fn overlap(){let tris=vec![[[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],[[10.0,0.0,0.0],[11.0,0.0,0.0],[10.0,1.0,0.0]]];let b=BtOptimizedBvh::build(&tris);let mut hits=Vec::new();b.report_aabb_overlapping([-1.0;3],[2.0;3],|t|hits.push(t));assert_eq!(hits,vec![0]);}}
