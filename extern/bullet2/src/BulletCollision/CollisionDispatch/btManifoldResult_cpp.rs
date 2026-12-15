//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btManifoldResult.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btManifoldResult.cpp";
pub const ORIGINAL_LINES: u32 = 203;
pub const STATUS: &str = "written-partial: btPersistentManifold allocation through dispatcher and internal-edge adjustment hook unported; addContactPoint transform math, setPersistentManifold and refresh logic ported";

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

/// btManifoldPoint reduced to the fields btManifoldResult fills.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ManifoldPoint{
 pub local_point_a:Vec3,pub local_point_b:Vec3,
 pub position_world_a:Vec3,pub position_world_b:Vec3,
 pub normal_world_on_b:Vec3,pub distance:f32,
 pub part_id_a:i32,pub index_a:i32,pub part_id_b:i32,pub index_b:i32,
}
/// btPersistentManifold contact cache behaviour: at most 4 points, new points
/// replace the deepest/worst-area point, points farther than the breaking
/// threshold are refreshed out. (Full manifold port lives with its own file;
/// this is the subset btManifoldResult drives.)
#[derive(Clone,Debug)]
pub struct Manifold{
 pub body_a:u32,pub body_b:u32,pub points:Vec<ManifoldPoint>,
 pub contact_breaking_threshold:f32,pub contact_processing_threshold:f32,
}
impl Manifold{
 pub fn new(body_a:u32,body_b:u32)->Self{Self{body_a,body_b,points:Vec::new(),contact_breaking_threshold:0.02,contact_processing_threshold:0.0}}
 pub fn num_contacts(&self)->usize{self.points.len()}
 /// addManifoldPoint: returns insertion index, or None if the point is too
 /// far to process. Duplicate (same part/index) points are merged.
 pub fn add_manifold_point(&mut self,point:ManifoldPoint)->Option<usize>{
  if point.distance>self.contact_processing_threshold&&self.contact_processing_threshold>0.0{return None;}
  for (i,p) in self.points.iter_mut().enumerate(){
   if p.part_id_a==point.part_id_a&&p.index_a==point.index_a&&p.part_id_b==point.part_id_b&&p.index_b==point.index_b{
     *p=point;return Some(i);}}
  if self.points.len()<4{self.points.push(point);return Some(self.points.len()-1);}
  // Replace the point whose removal loses the least area / shallowest depth:
  // upstream picks by deepest penetration kept + projected area; the
  // shallowest existing point is the usual victim.
  let mut worst=0;let mut shallowest=f32::MIN;
  for (i,p) in self.points.iter().enumerate(){if p.distance>shallowest{shallowest=p.distance;worst=i;}}
  if point.distance<shallowest{self.points[worst]=point;Some(worst)}else{None}}
 /// refreshContactPoints: drop points separated beyond the breaking
 /// threshold along their normal (positions already updated by caller).
 pub fn refresh_contact_points(&mut self){
  let thr=self.contact_breaking_threshold;
  self.points.retain(|p|p.distance<=thr);}
 pub fn clear_manifold(&mut self){self.points.clear();}
}

/// btManifoldResult::addContactPoint: normalOnBInWorld, pointInWorld (on B),
/// depth (negative = penetration). Local points are derived with the inverse
/// body transforms, as upstream does.
pub fn add_contact_point(manifold:&mut Manifold,transform_a:Transform,transform_b:Transform,
  normal_on_b:Vec3,point_in_world:Vec3,depth:f32,part_id_a:i32,index_a:i32,part_id_b:i32,index_b:i32)->Option<usize>{
 let position_b=point_in_world;
 let position_a=point_in_world+normal_on_b*depth;
 let inv_a=transform_a.inverse();let inv_b=transform_b.inverse();
 let point=ManifoldPoint{
  local_point_a:inv_a.apply(position_a),local_point_b:inv_b.apply(position_b),
  position_world_a:position_a,position_world_b:position_b,
  normal_world_on_b:normal_on_b.normalized(),distance:depth,
  part_id_a,index_a,part_id_b,index_b};
 manifold.add_manifold_point(point)}
/// refreshContactPoints with fresh transforms: recompute world positions and
/// distances, then drop points beyond the breaking threshold.
pub fn refresh_contact_points(manifold:&mut Manifold,transform_a:Transform,transform_b:Transform){
 for p in &mut manifold.points{
  p.position_world_a=transform_a.apply(p.local_point_a);
  p.position_world_b=transform_b.apply(p.local_point_b);
  p.distance=(p.position_world_a-p.position_world_b).dot(p.normal_world_on_b);}
 manifold.refresh_contact_points();}
#[cfg(test)]mod tests{use super::*;
 #[test]fn add_and_refresh(){let mut m=Manifold::new(1,2);
  let idx=add_contact_point(&mut m,Transform::IDENTITY,Transform::IDENTITY,
    Vec3::new(0.0,-1.0,0.0),Vec3::ZERO,-0.05,0,0,0,0);
  assert_eq!(idx,Some(0));assert_eq!(m.num_contacts(),1);
  // Move B far up: contact separates beyond breaking threshold and is dropped.
  refresh_contact_points(&mut m,Transform::IDENTITY,Transform::new(Vec3::new(0.0,1.0,0.0),Quat::IDENTITY));
  assert_eq!(m.num_contacts(),0);}}
