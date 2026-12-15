//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btCompoundCollisionAlgorithm.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCompoundCollisionAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 390;
pub const STATUS: &str = "written-partial: btCompoundLeafCallback/processCollision dispatch into child algorithms via btDispatcher and manifold refresh unported; child AABB culling, slot lifecycle and TOI reduction ported";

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

#[derive(Clone,Copy,Debug)]
pub struct CompoundChild{pub local_transform:Transform,pub local_aabb:Aabb,pub shape_type:i32}
#[derive(Clone,Copy,Debug)]
pub struct OtherBody{pub transform:Transform,pub aabb:Aabb,pub shape_type:i32}
/// Result of one processCollision pass over the compound children.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ProcessResult{pub tested_children:Vec<usize>,pub culled_children:Vec<usize>,pub removed_children:Vec<usize>}
/// btCompoundCollisionAlgorithm::processCollision culling core: a child is
/// tested only when its world AABB, grown by the closest-point threshold,
/// overlaps the other body's AABB; stale child algorithms are dropped.
pub fn process_collision_children(children:&[CompoundChild],compound:Transform,other:&OtherBody,threshold:f32,active:&mut Vec<bool>,pair_allowed:Option<fn(i32,i32)->bool>)->ProcessResult{
 let mut r=ProcessResult::default();
 if active.len()<children.len(){active.resize(children.len(),false);}
 let other_grown=other.aabb.expanded(threshold);
 for (i,ch) in children.iter().enumerate(){
  if let Some(cb)=pair_allowed{if !cb(ch.shape_type,other.shape_type){r.culled_children.push(i);continue;}}
  let world=compound.compose(ch.local_transform);
  let child_aabb=world.aabb_of(ch.local_aabb).expanded(threshold);
  if child_aabb.overlaps(other_grown){active[i]=true;r.tested_children.push(i);}
  else{r.culled_children.push(i);if active[i]{active[i]=false;r.removed_children.push(i);}}}
 r}
/// calculateTimeOfImpact: earliest child TOI wins; 1.0 means no hit in step.
/// `child_tois` holds per-child fractions already computed by child algorithms.
pub fn calculate_time_of_impact(child_tois:&[Option<f32>])->f32{
 child_tois.iter().flatten().copied().filter(|t|*t>=0.0&&*t<=1.0).fold(1.0,f32::min)}
/// getAllContactManifolds: flatten per-child manifold id lists, de-duplicated.
pub fn all_contact_manifolds(per_child:&[Vec<usize>])->Vec<usize>{
 let mut out=Vec::new();for list in per_child{for id in list{if !out.contains(id){out.push(*id);}}}out}
/// Compound local AABB from children (used to refresh the broadphase proxy).
pub fn compound_local_aabb(children:&[CompoundChild])->Option<Aabb>{
 children.iter().map(|c|c.local_transform.aabb_of(c.local_aabb)).reduce(|a,b|a.union(b))}
#[cfg(test)]mod tests{use super::*;
 fn child(x:f32)->CompoundChild{CompoundChild{local_transform:Transform::new(Vec3::new(x,0.0,0.0),Quat::IDENTITY),local_aabb:Aabb::from_center_half(Vec3::ZERO,Vec3::splat(0.5)),shape_type:0}}
 #[test]fn culls_far_child(){let kids=vec![child(0.0),child(10.0)];
  let other=OtherBody{transform:Transform::IDENTITY,aabb:Aabb::from_center_half(Vec3::ZERO,Vec3::splat(0.5)),shape_type:0};
  let mut active=vec![true,true];let r=process_collision_children(&kids,Transform::IDENTITY,&other,0.0,&mut active,None);
  assert_eq!(r.tested_children,vec![0]);assert_eq!(r.removed_children,vec![1]);assert_eq!(active,vec![true,false]);}
 #[test]fn toi_is_min(){assert_eq!(calculate_time_of_impact(&[None,Some(0.4),Some(0.2)]),0.2);assert_eq!(calculate_time_of_impact(&[None]),1.0);}}
