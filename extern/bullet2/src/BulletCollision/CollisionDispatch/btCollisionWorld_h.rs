//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionWorld.h` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionWorld.h";
pub const ORIGINAL_LINES: u32 = 513;
pub const STATUS: &str = "written-partial: btCollisionWorld::rayTest/contactTest/convexSweepTest dispatch through dispatcher+broadphase, debug-draw and serialization bodies unported; callback/filter/AABB logic ported";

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

/// Broadphase proxy identity plus collision filtering (btBroadphaseProxy fields
/// that the world callbacks consult).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Proxy{pub object_id:u32,pub filter_group:i32,pub filter_mask:i32}
impl Proxy{pub fn collides_with(self,group:i32,mask:i32)->bool{(self.filter_group&mask)!=0&&(group&self.filter_mask)!=0}}
#[derive(Clone,Debug,PartialEq)]
pub struct CollisionObject{pub id:u32,pub transform:Transform,pub local_aabb:Aabb,pub filter_group:i32,pub filter_mask:i32,pub is_static:bool}
impl CollisionObject{
 pub fn world_aabb(&self)->Aabb{self.transform.aabb_of(self.local_aabb)}
 pub fn proxy(&self)->Proxy{Proxy{object_id:self.id,filter_group:self.filter_group,filter_mask:self.filter_mask}}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LocalShapeInfo{pub shape_part:i32,pub triangle_index:i32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LocalRayResult{pub object_id:u32,pub shape_info:Option<LocalShapeInfo>,pub hit_normal_local:Vec3,pub hit_fraction:f32}
/// btCollisionWorld::RayResultCallback. `add_single_result` returns the new
/// closest-hit fraction, exactly as upstream uses the return to prune.
pub trait RayResultCallback{
 fn needs_collision(&self,proxy:Proxy)->bool;
 fn add_single_result(&mut self,result:&LocalRayResult,normal_in_world_space:bool)->f32;
 fn closest_hit_fraction(&self)->f32;
 fn has_hit(&self)->bool{self.closest_hit_fraction()<1.0}
}
#[derive(Clone,Copy,Debug)]
pub struct ClosestRayResultCallback{pub ray_from:Vec3,pub ray_to:Vec3,pub closest_hit_fraction:f32,pub hit_object:Option<u32>,pub hit_point:Vec3,pub hit_normal:Vec3,pub filter_group:i32,pub filter_mask:i32}
impl ClosestRayResultCallback{
 pub fn new(from:Vec3,to:Vec3)->Self{Self{ray_from:from,ray_to:to,closest_hit_fraction:1.0,hit_object:None,hit_point:Vec3::ZERO,hit_normal:Vec3::ZERO,filter_group:-1,filter_mask:-1}}
}
impl RayResultCallback for ClosestRayResultCallback{
 fn needs_collision(&self,p:Proxy)->bool{p.collides_with(self.filter_group,self.filter_mask)}
 fn add_single_result(&mut self,r:&LocalRayResult,_world:bool)->f32{
   debug_assert!(r.hit_fraction<=self.closest_hit_fraction);
   self.closest_hit_fraction=r.hit_fraction;self.hit_object=Some(r.object_id);
   self.hit_point=self.ray_from+(self.ray_to-self.ray_from)*r.hit_fraction;
   self.hit_normal=r.hit_normal_local;self.closest_hit_fraction}
 fn closest_hit_fraction(&self)->f32{self.closest_hit_fraction}
}
#[derive(Clone,Debug,Default)]
pub struct AllHitsRayResultCallback{pub ray_from:Vec3,pub ray_to:Vec3,pub closest_hit_fraction:f32,pub objects:Vec<u32>,pub hit_points:Vec<Vec3>,pub hit_fractions:Vec<f32>,pub hit_normals:Vec<Vec3>,pub filter_group:i32,pub filter_mask:i32}
impl AllHitsRayResultCallback{pub fn new(from:Vec3,to:Vec3)->Self{Self{ray_from:from,ray_to:to,closest_hit_fraction:1.0,filter_group:-1,filter_mask:-1,..Default::default()}}}
impl RayResultCallback for AllHitsRayResultCallback{
 fn needs_collision(&self,p:Proxy)->bool{p.collides_with(self.filter_group,self.filter_mask)}
 fn add_single_result(&mut self,r:&LocalRayResult,_w:bool)->f32{
   self.objects.push(r.object_id);self.hit_fractions.push(r.hit_fraction);self.hit_normals.push(r.hit_normal_local);
   self.hit_points.push(self.ray_from+(self.ray_to-self.ray_from)*r.hit_fraction);
   if r.hit_fraction<self.closest_hit_fraction{self.closest_hit_fraction=r.hit_fraction;}
   1.0} // upstream returns 1 so later hits are not pruned
 fn closest_hit_fraction(&self)->f32{self.closest_hit_fraction}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LocalConvexResult{pub hit_object:u32,pub shape_info:Option<LocalShapeInfo>,pub hit_normal_local:Vec3,pub hit_point_local:Vec3,pub hit_fraction:f32}
pub trait ConvexResultCallback{
 fn needs_collision(&self,proxy:Proxy)->bool;
 fn add_single_result(&mut self,result:&LocalConvexResult,normal_in_world_space:bool)->f32;
 fn closest_hit_fraction(&self)->f32;
 fn has_hit(&self)->bool{self.closest_hit_fraction()<1.0}
}
#[derive(Clone,Copy,Debug)]
pub struct ClosestConvexResultCallback{pub convex_from:Vec3,pub convex_to:Vec3,pub closest_hit_fraction:f32,pub hit_object:Option<u32>,pub hit_point:Vec3,pub hit_normal:Vec3,pub filter_group:i32,pub filter_mask:i32}
impl ClosestConvexResultCallback{pub fn new(from:Vec3,to:Vec3)->Self{Self{convex_from:from,convex_to:to,closest_hit_fraction:1.0,hit_object:None,hit_point:Vec3::ZERO,hit_normal:Vec3::ZERO,filter_group:-1,filter_mask:-1}}}
impl ConvexResultCallback for ClosestConvexResultCallback{
 fn needs_collision(&self,p:Proxy)->bool{p.collides_with(self.filter_group,self.filter_mask)}
 fn add_single_result(&mut self,r:&LocalConvexResult,_w:bool)->f32{self.closest_hit_fraction=r.hit_fraction;self.hit_object=Some(r.hit_object);self.hit_point=r.hit_point_local;self.hit_normal=r.hit_normal_local;self.closest_hit_fraction}
 fn closest_hit_fraction(&self)->f32{self.closest_hit_fraction}
}
/// ContactResultCallback::addSingleResult payload (manifold point reduced to data).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ContactPoint{pub object_a:u32,pub object_b:u32,pub part_id_a:i32,pub index_a:i32,pub part_id_b:i32,pub index_b:i32,pub position_on_b:Vec3,pub normal_on_b:Vec3,pub distance:f32}
pub trait ContactResultCallback{
 fn needs_collision(&self,proxy:Proxy)->bool{let _=proxy;true}
 fn add_single_result(&mut self,point:&ContactPoint)->f32;
}
#[derive(Default,Debug)]
pub struct CollectContacts{pub points:Vec<ContactPoint>}
impl ContactResultCallback for CollectContacts{fn add_single_result(&mut self,p:&ContactPoint)->f32{self.points.push(*p);0.0}}
/// The world: object registry, AABB maintenance and broadphase pair enumeration.
/// Narrowphase dispatch lives in the dispatcher port, not here.
#[derive(Default,Debug)]
pub struct CollisionWorld{pub objects:Vec<CollisionObject>,pub force_update_all_aabbs:bool}
impl CollisionWorld{
 pub fn new()->Self{Self::default()}
 pub fn add_collision_object(&mut self,obj:CollisionObject){if !self.objects.iter().any(|o|o.id==obj.id){self.objects.push(obj);}}
 pub fn remove_collision_object(&mut self,id:u32)->bool{let n=self.objects.len();self.objects.retain(|o|o.id!=id);self.objects.len()!=n}
 pub fn num_collision_objects(&self)->usize{self.objects.len()}
 pub fn object(&self,id:u32)->Option<&CollisionObject>{self.objects.iter().find(|o|o.id==id)}
 pub fn update_single_aabb(&mut self,id:u32,transform:Transform){if let Some(o)=self.objects.iter_mut().find(|o|o.id==id){o.transform=transform;}}
 /// Overlapping pairs honouring both filter directions, sorted for determinism.
 pub fn compute_overlapping_pairs(&self)->Vec<(u32,u32)>{
  let mut pairs=Vec::new();
  for i in 0..self.objects.len(){for j in i+1..self.objects.len(){
   let (a,b)=(&self.objects[i],&self.objects[j]);
   if a.is_static&&b.is_static{continue;}
   if !a.proxy().collides_with(b.filter_group,b.filter_mask){continue;}
   if a.world_aabb().overlaps(b.world_aabb()){pairs.push((a.id.min(b.id),a.id.max(b.id)));}}}
  pairs.sort_unstable();pairs.dedup();pairs}
 /// AABB-level ray test feeding a callback; shape-accurate tests are the
 /// dispatcher's job. Fraction is along from->to, normal faces the ray.
 pub fn ray_test_aabb<C:RayResultCallback>(&self,from:Vec3,to:Vec3,cb:&mut C){
  let dir=to-from;
  for o in &self.objects{
   if !cb.needs_collision(o.proxy()){continue;}
   if let Some((t0,t1))=o.world_aabb().ray_interval(from,dir){
    let frac=if t0>=0.0{t0}else if t1>=0.0{0.0}else{continue};
    if frac>cb.closest_hit_fraction()||frac>1.0{continue;}
    let hit=from+dir*frac;let c=o.world_aabb().center();let h=o.world_aabb().half_extents();
    let d=hit-c;let mut axis=0;let mut best=f32::MIN;
    for i in 0..3{let v=if h.axis(i)>1e-9{(d.axis(i)/h.axis(i)).abs()}else{0.0};if v>best{best=v;axis=i;}}
    let sign=if d.axis(axis)>=0.0{1.0}else{-1.0};
    let normal=Vec3::ZERO.with_axis(axis,sign);
    cb.add_single_result(&LocalRayResult{object_id:o.id,shape_info:None,hit_normal_local:normal,hit_fraction:frac},true);}}}
 /// Objects whose AABB contains/overlaps a query box (contactTest broadphase).
 pub fn objects_in_aabb(&self,query:Aabb)->Vec<u32>{self.objects.iter().filter(|o|o.world_aabb().overlaps(query)).map(|o|o.id).collect()}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn closest_keeps_nearest(){let mut w=CollisionWorld::new();
  for (id,x) in [(1,5.0),(2,2.0)]{w.add_collision_object(CollisionObject{id,transform:Transform::new(Vec3::new(x,0.0,0.0),Quat::IDENTITY),local_aabb:Aabb::from_center_half(Vec3::ZERO,Vec3::splat(0.5)),filter_group:1,filter_mask:-1,is_static:false});}
  let mut cb=ClosestRayResultCallback::new(Vec3::ZERO,Vec3::new(10.0,0.0,0.0));w.ray_test_aabb(Vec3::ZERO,Vec3::new(10.0,0.0,0.0),&mut cb);
  assert_eq!(cb.hit_object,Some(2));assert!((cb.closest_hit_fraction-0.15).abs()<1e-6);}
 #[test]fn filter_blocks_pair(){let mut w=CollisionWorld::new();
  w.add_collision_object(CollisionObject{id:1,transform:Transform::IDENTITY,local_aabb:Aabb::from_center_half(Vec3::ZERO,Vec3::splat(1.0)),filter_group:2,filter_mask:4,is_static:false});
  w.add_collision_object(CollisionObject{id:2,transform:Transform::IDENTITY,local_aabb:Aabb::from_center_half(Vec3::ZERO,Vec3::splat(1.0)),filter_group:8,filter_mask:16,is_static:false});
  assert!(w.compute_overlapping_pairs().is_empty());}}
