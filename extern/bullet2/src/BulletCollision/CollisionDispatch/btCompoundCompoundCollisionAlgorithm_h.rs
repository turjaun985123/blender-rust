//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btCompoundCompoundCollisionAlgorithm.h` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCompoundCompoundCollisionAlgorithm.h";
pub const ORIGINAL_LINES: u32 = 82;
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

/// One (childA, childB) algorithm slot of the compound-vs-compound algorithm.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PairSlot{pub child_a:usize,pub child_b:usize,pub manifold_count:usize}
/// btCompoundCompoundCollisionAlgorithm: a lazily-filled matrix of child-pair
/// algorithms, indexed [a * num_b + b] as upstream's flat array.
#[derive(Clone,Debug)]
pub struct CompoundCompoundCollisionAlgorithm{
 pub num_children_a:usize,pub num_children_b:usize,
 pub child_algorithms:Vec<Option<PairSlot>>,
 pub manifolds:Vec<Vec<usize>>,
}
impl CompoundCompoundCollisionAlgorithm{
 pub fn new(num_a:usize,num_b:usize)->Self{Self{num_children_a:num_a,num_children_b:num_b,child_algorithms:vec![None;num_a*num_b],manifolds:vec![Vec::new();num_a*num_b]}}
 pub fn index(&self,a:usize,b:usize)->Option<usize>{if a<self.num_children_a&&b<self.num_children_b{Some(a*self.num_children_b+b)}else{None}}
 pub fn ensure_pair(&mut self,a:usize,b:usize)->bool{
   match self.index(a,b){Some(i)if self.child_algorithms[i].is_none()=>{self.child_algorithms[i]=Some(PairSlot{child_a:a,child_b:b,manifold_count:0});true}_=>false}}
 pub fn remove_pair(&mut self,a:usize,b:usize){if let Some(i)=self.index(a,b){self.child_algorithms[i]=None;self.manifolds[i].clear();}}
 pub fn remove_child_algorithms(&mut self){for s in &mut self.child_algorithms{*s=None;}for m in &mut self.manifolds{m.clear();}}
 pub fn active_pair_count(&self)->usize{self.child_algorithms.iter().filter(|s|s.is_some()).count()}
 pub fn add_manifold(&mut self,a:usize,b:usize,id:usize){
   if let Some(i)=self.index(a,b){if !self.manifolds[i].contains(&id){self.manifolds[i].push(id);
     if let Some(s)=&mut self.child_algorithms[i]{s.manifold_count=self.manifolds[i].len();}}}}
 pub fn all_manifold_ids(&self)->Vec<usize>{let mut o=Vec::new();for l in &self.manifolds{for id in l{if !o.contains(id){o.push(*id);}}}o}
 /// Pairs involving one child of A (row) or of B (column), for partial removal
 /// when a child shape is deleted from a compound.
 pub fn pairs_for_child_a(&self,a:usize)->Vec<(usize,usize)>{(0..self.num_children_b).filter(|&b|self.index(a,b).map_or(false,|i|self.child_algorithms[i].is_some())).map(|b|(a,b)).collect()}
 pub fn pairs_for_child_b(&self,b:usize)->Vec<(usize,usize)>{(0..self.num_children_a).filter(|&a|self.index(a,b).map_or(false,|i|self.child_algorithms[i].is_some())).map(|a|(a,b)).collect()}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn matrix_slots(){let mut a=CompoundCompoundCollisionAlgorithm::new(2,3);
  assert!(a.ensure_pair(1,2));assert!(!a.ensure_pair(1,2));assert!(!a.ensure_pair(2,0));
  a.add_manifold(1,2,9);assert_eq!(a.all_manifold_ids(),vec![9]);
  assert_eq!(a.pairs_for_child_a(1),vec![(1,2)]);a.remove_pair(1,2);assert_eq!(a.active_pair_count(),0);}}
