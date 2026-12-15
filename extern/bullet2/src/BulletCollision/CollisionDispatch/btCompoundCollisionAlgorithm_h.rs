//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btCompoundCollisionAlgorithm.h` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCompoundCollisionAlgorithm.h";
pub const ORIGINAL_LINES: u32 = 99;
pub const STATUS: &str = "written";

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
pub struct Quat{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
impl Quat{
 pub const IDENTITY:Self=Self{x:0.0,y:0.0,z:0.0,w:1.0};
 pub fn from_axis_angle(axis:Vec3,angle:f32)->Self{let a=axis.normalized();let s=(angle*0.5).sin();Self{x:a.x*s,y:a.y*s,z:a.z*s,w:(angle*0.5).cos()}}
 pub fn conjugate(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z,w:self.w}}
 pub fn normalized(self)->Self{let l=(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w).sqrt();if l>1e-12{Self{x:self.x/l,y:self.y/l,z:self.z/l,w:self.w/l}}else{Self::IDENTITY}}
 pub fn rotate(self,v:Vec3)->Vec3{let q=Vec3::new(self.x,self.y,self.z);v+q.cross(q.cross(v)+v*self.w)*2.0}
 pub fn mul(self,o:Self)->Self{Self{x:self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,y:self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,z:self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,w:self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z}.normalized()}
 /// Row-major rotation matrix columns are images of basis axes.
 pub fn basis(self)->[Vec3;3]{[self.rotate(Vec3::new(1.0,0.0,0.0)),self.rotate(Vec3::new(0.0,1.0,0.0)),self.rotate(Vec3::new(0.0,0.0,1.0))]}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Transform{pub origin:Vec3,pub rotation:Quat}
impl Transform{
 pub const IDENTITY:Self=Self{origin:Vec3::ZERO,rotation:Quat::IDENTITY};
 pub fn new(origin:Vec3,rotation:Quat)->Self{Self{origin,rotation:rotation.normalized()}}
 pub fn apply(self,p:Vec3)->Vec3{self.origin+self.rotation.rotate(p)}
 pub fn apply_dir(self,d:Vec3)->Vec3{self.rotation.rotate(d)}
 pub fn inverse(self)->Self{let r=self.rotation.conjugate();Self{origin:r.rotate(-self.origin),rotation:r}}
 pub fn compose(self,o:Self)->Self{Self{origin:self.apply(o.origin),rotation:self.rotation.mul(o.rotation)}}
 pub fn aabb_of(self,local:Aabb)->Aabb{let c=self.apply(local.center());let h=local.half_extents();let b=self.rotation.basis();
  let e=Vec3::new(b[0].x.abs()*h.x+b[1].x.abs()*h.y+b[2].x.abs()*h.z,b[0].y.abs()*h.x+b[1].y.abs()*h.y+b[2].y.abs()*h.z,b[0].z.abs()*h.x+b[1].z.abs()*h.y+b[2].z.abs()*h.z);
  Aabb::from_center_half(c,e)}
}

/// btShapePairCallback: decides whether a child pair gets an algorithm.
pub type ShapePairCallback=fn(child_shape_type:i32,other_shape_type:i32)->bool;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ChildAlgorithm{pub child_index:usize,pub swapped:bool,pub manifold_count:usize}
/// btCompoundCollisionAlgorithm state: one child algorithm slot per compound
/// child, created lazily and removed when the child AABBs stop overlapping.
#[derive(Clone,Debug)]
pub struct CompoundCollisionAlgorithm{
 pub is_swapped:bool,
 pub child_algorithms:Vec<Option<ChildAlgorithm>>,
 pub child_manifolds:Vec<Vec<usize>>, // manifold ids per child slot
 pub closest_point_distance_threshold:f32,
 pub shape_pair_callback:Option<ShapePairCallback>,
}
impl CompoundCollisionAlgorithm{
 pub fn new(num_children:usize,is_swapped:bool)->Self{Self{is_swapped,child_algorithms:vec![None;num_children],child_manifolds:vec![Vec::new();num_children],closest_point_distance_threshold:0.0,shape_pair_callback:None}}
 pub fn set_shape_pair_callback(&mut self,cb:ShapePairCallback){self.shape_pair_callback=Some(cb);}
 /// Preallocate slots (upstream preallocateChildAlgorithms) without creating
 /// algorithms: slots exist but stay empty until first overlap.
 pub fn preallocate_child_algorithms(&mut self,num_children:usize){
   if self.child_algorithms.len()<num_children{self.child_algorithms.resize(num_children,None);self.child_manifolds.resize(num_children,Vec::new());}}
 pub fn ensure_child(&mut self,index:usize)->bool{
   if index>=self.child_algorithms.len(){return false;}
   if self.child_algorithms[index].is_none(){self.child_algorithms[index]=Some(ChildAlgorithm{child_index:index,swapped:self.is_swapped,manifold_count:0});true}else{false}}
 pub fn remove_child_algorithm(&mut self,index:usize){
   if index<self.child_algorithms.len(){self.child_algorithms[index]=None;self.child_manifolds[index].clear();}}
 pub fn remove_child_algorithms(&mut self){for s in &mut self.child_algorithms{*s=None;}for m in &mut self.child_manifolds{m.clear();}}
 pub fn active_child_count(&self)->usize{self.child_algorithms.iter().filter(|s|s.is_some()).count()}
 pub fn add_manifold(&mut self,child:usize,manifold_id:usize){
   if child<self.child_manifolds.len()&&!self.child_manifolds[child].contains(&manifold_id){
     self.child_manifolds[child].push(manifold_id);
     if let Some(c)=&mut self.child_algorithms[child]{c.manifold_count=self.child_manifolds[child].len();}}}
 pub fn all_manifold_ids(&self)->Vec<usize>{self.child_manifolds.iter().flatten().copied().collect()}
 /// CreateFunc / SwappedCreateFunc distinction.
 pub fn create(num_children:usize)->Self{Self::new(num_children,false)}
 pub fn create_swapped(num_children:usize)->Self{Self::new(num_children,true)}
 /// Child world transform: compound transform composed with child local.
 pub fn child_world_transform(compound:Transform,child_local:Transform)->Transform{compound.compose(child_local)}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn lazy_slots(){let mut a=CompoundCollisionAlgorithm::create(3);assert_eq!(a.active_child_count(),0);
  assert!(a.ensure_child(1));assert!(!a.ensure_child(1));a.add_manifold(1,7);a.add_manifold(1,7);
  assert_eq!(a.all_manifold_ids(),vec![7]);a.remove_child_algorithms();assert_eq!(a.active_child_count(),0);}}
