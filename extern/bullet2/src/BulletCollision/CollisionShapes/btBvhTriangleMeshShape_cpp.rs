//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionShapes/btBvhTriangleMeshShape.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btBvhTriangleMeshShape.cpp";
pub const ORIGINAL_LINES: u32 = 462;
pub const STATUS: &str = "written-partial: btOptimizedBvh build from btStridingMeshInterface, quantization and serialization bodies unported; mesh construction, scaling and refit behaviour ported";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn splat(v:f32)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->f32{self.dot(self)}
 pub fn length(self)->f32{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn abs(self)->Self{Self::new(self.x.abs(),self.y.abs(),self.z.abs())}
 pub fn min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn axis(self,i:usize)->f32{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn with_axis(mut self,i:usize,v:f32)->Self{match i{0=>self.x=v,1=>self.y=v,_=>self.z=v}self}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::Mul<f32> for Vec3{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<f32> for Vec3{type Output=Self;fn div(self,s:f32)->Self{self*(1.0/s)}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Aabb{pub min:Vec3,pub max:Vec3}
impl Aabb{
 pub fn new(min:Vec3,max:Vec3)->Self{Self{min:min.min(max),max:min.max(max)}}
 pub fn from_center_half(c:Vec3,h:Vec3)->Self{Self::new(c-h,c+h)}
 pub fn center(self)->Vec3{(self.min+self.max)*0.5}
 pub fn half_extents(self)->Vec3{(self.max-self.min)*0.5}
 pub fn overlaps(self,o:Self)->bool{self.min.x<=o.max.x&&self.max.x>=o.min.x&&self.min.y<=o.max.y&&self.max.y>=o.min.y&&self.min.z<=o.max.z&&self.max.z>=o.min.z}
 pub fn contains_point(self,p:Vec3)->bool{p.x>=self.min.x&&p.x<=self.max.x&&p.y>=self.min.y&&p.y<=self.max.y&&p.z>=self.min.z&&p.z<=self.max.z}
 pub fn expanded(self,m:f32)->Self{Self::new(self.min-Vec3::splat(m),self.max+Vec3::splat(m))}
 pub fn union(self,o:Self)->Self{Self::new(self.min.min(o.min),self.max.max(o.max))}
 /// Slab ray test; returns (t_enter,t_exit) in units of `dir`.
 pub fn ray_interval(self,origin:Vec3,dir:Vec3)->Option<(f32,f32)>{
  let (mut lo,mut hi)=(f32::NEG_INFINITY,f32::INFINITY);
  for i in 0..3{let (o,d,a,b)=(origin.axis(i),dir.axis(i),self.min.axis(i),self.max.axis(i));
   if d.abs()<1e-12{if o<a||o>b{return None;}}
   else{let (mut t0,mut t1)=((a-o)/d,(b-o)/d);if t0>t1{std::mem::swap(&mut t0,&mut t1);}lo=lo.max(t0);hi=hi.min(t1);if lo>hi{return None;}}}
  Some((lo,hi))}
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Triangle{pub v:[Vec3;3]}
impl Triangle{
 pub fn aabb(&self)->Aabb{Aabb::new(self.v[0].min(self.v[1]).min(self.v[2]),self.v[0].max(self.v[1]).max(self.v[2]))}
 pub fn centroid(&self)->Vec3{(self.v[0]+self.v[1]+self.v[2])*(1.0/3.0)}
 pub fn normal(&self)->Vec3{(self.v[1]-self.v[0]).cross(self.v[2]-self.v[0]).normalized()}
 /// Moller-Trumbore ray test; returns (t, u, v) with t in dir units.
 pub fn ray_intersect(&self,origin:Vec3,dir:Vec3)->Option<(f32,f32,f32)>{
  let e1=self.v[1]-self.v[0];let e2=self.v[2]-self.v[0];
  let p=dir.cross(e2);let det=e1.dot(p);
  if det.abs()<1e-12{return None;}
  let inv=1.0/det;let tv=origin-self.v[0];
  let u=tv.dot(p)*inv;if !(0.0..=1.0).contains(&u){return None;}
  let q=tv.cross(e1);let v=dir.dot(q)*inv;
  if v<0.0||u+v>1.0{return None;}
  let t=e2.dot(q)*inv;if t<0.0{None}else{Some((t,u,v))}}
}
#[derive(Clone,Debug)]
pub struct BvhNode{pub aabb:Aabb,pub left:Option<usize>,pub right:Option<usize>,pub first:usize,pub count:usize}
/// btBvhTriangleMeshShape reduced to its btOptimizedBvh: median-split tree
/// over triangle centroids, leaf size like upstream's default.
#[derive(Clone,Debug)]
pub struct BvhTriangleMesh{
 pub triangles:Vec<Triangle>,pub order:Vec<usize>,pub nodes:Vec<BvhNode>,
 pub margin:f32,pub local_scaling:Vec3,pub use_quantization:bool,
}
impl BvhTriangleMesh{
 pub fn new(triangles:Vec<Triangle>)->Self{
  let mut mesh=Self{triangles,order:Vec::new(),nodes:Vec::new(),margin:0.0,local_scaling:Vec3::splat(1.0),use_quantization:true};
  mesh.build();mesh}
 pub fn build(&mut self){
  self.order=(0..self.triangles.len()).collect();self.nodes.clear();
  if !self.triangles.is_empty(){self.build_node(0,self.triangles.len());}}
 fn build_node(&mut self,first:usize,count:usize)->usize{
  let mut aabb=self.triangles[self.order[first]].aabb();
  for i in first+1..first+count{aabb=aabb.union(self.triangles[self.order[i]].aabb());}
  let node_index=self.nodes.len();
  self.nodes.push(BvhNode{aabb,left:None,right:None,first,count});
  if count>4{
   let extent=aabb.max-aabb.min;
   let axis=if extent.x>=extent.y&&extent.x>=extent.z{0}else if extent.y>=extent.z{1}else{2};
   let tris=&self.triangles;
   self.order[first..first+count].sort_by(|&a,&b|tris[a].centroid().axis(axis).partial_cmp(&tris[b].centroid().axis(axis)).unwrap());
   let mid=count/2;
   let left=self.build_node(first,mid);
   let right=self.build_node(first+mid,count-mid);
   self.nodes[node_index].left=Some(left);self.nodes[node_index].right=Some(right);
   self.nodes[node_index].count=0;}
  node_index}
 pub fn aabb(&self)->Option<Aabb>{self.nodes.first().map(|n|n.aabb.expanded(self.margin))}
 pub fn num_triangles(&self)->usize{self.triangles.len()}
 /// processAllTriangles within a query AABB (BVH traversal).
 pub fn triangles_in_aabb(&self,query:Aabb)->Vec<usize>{
  let mut out=Vec::new();if self.nodes.is_empty(){return out;}
  let mut stack=vec![0usize];
  while let Some(n)=stack.pop(){let node=&self.nodes[n];
   if !node.aabb.overlaps(query){continue;}
   if node.count>0{for i in node.first..node.first+node.count{
     let ti=self.order[i];if self.triangles[ti].aabb().overlaps(query){out.push(ti);}}}
   else{if let Some(l)=node.left{stack.push(l);}if let Some(r)=node.right{stack.push(r);}}}
  out.sort_unstable();out}
 /// Closest ray hit through the BVH; returns (triangle, t, point, normal).
 pub fn ray_cast(&self,origin:Vec3,dir:Vec3,max_t:f32)->Option<(usize,f32,Vec3,Vec3)>{
  let mut best:Option<(usize,f32)>=None;
  if self.nodes.is_empty(){return None;}
  let mut stack=vec![0usize];
  while let Some(n)=stack.pop(){let node=&self.nodes[n];
   match node.aabb.ray_interval(origin,dir){Some((t0,t1))if t1>=0.0&&t0<=best.map_or(max_t,|(_,t)|t)=>{},_=>continue}
   if node.count>0{for i in node.first..node.first+node.count{
     let ti=self.order[i];
     if let Some((t,_,_))=self.triangles[ti].ray_intersect(origin,dir){
       if t<=max_t&&best.map_or(true,|(_,bt)|t<bt){best=Some((ti,t));}}}}
   else{if let Some(l)=node.left{stack.push(l);}if let Some(r)=node.right{stack.push(r);}}}
  best.map(|(ti,t)|(ti,t,origin+dir*t,self.triangles[ti].normal()))}
 /// refit: recompute node AABBs bottom-up after vertex edits (partial refit
 /// upstream does the same for dynamic meshes).
 pub fn refit(&mut self){
  for n in (0..self.nodes.len()).rev(){
   let node=self.nodes[n].clone();
   self.nodes[n].aabb=if node.count>0{
     let mut a=self.triangles[self.order[node.first]].aabb();
     for i in node.first+1..node.first+node.count{a=a.union(self.triangles[self.order[i]].aabb());}a}
   else{let l=self.nodes[node.left.unwrap()].aabb;let r=self.nodes[node.right.unwrap()].aabb;l.union(r)};}}
}

/// setLocalScaling scales vertices and rebuilds (upstream rebuilds the BVH).
pub fn set_local_scaling(mesh:&mut BvhTriangleMesh,scaling:Vec3){
 let ratio=Vec3::new(scaling.x/mesh.local_scaling.x,scaling.y/mesh.local_scaling.y,scaling.z/mesh.local_scaling.z);
 for tri in &mut mesh.triangles{for v in &mut tri.v{
   *v=Vec3::new(v.x*ratio.x,v.y*ratio.y,v.z*ratio.z);}}
 mesh.local_scaling=scaling;mesh.build();}
/// calculateLocalInertia for a concave mesh: upstream returns zero (static).
pub fn calculate_local_inertia(_mesh:&BvhTriangleMesh,_mass:f32)->Vec3{Vec3::ZERO}
#[cfg(test)]mod tests{use super::*;
 #[test]fn scaling_rebuilds(){let mut m=BvhTriangleMesh::new(vec![
   Triangle{v:[Vec3::ZERO,Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,0.0,1.0)]}]);
  set_local_scaling(&mut m,Vec3::splat(2.0));
  assert_eq!(m.aabb().unwrap().max.x,2.0);
  assert_eq!(calculate_local_inertia(&m,1.0),Vec3::ZERO);}}
