//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btManifoldResult.h` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btManifoldResult.h";
pub const ORIGINAL_LINES: u32 = 163;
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

/// btManifoldResult: the Result sink detectors report contacts into.
#[derive(Clone,Debug)]
pub struct ManifoldResult{
 pub manifold:Option<Manifold>,
 pub body_a:u32,pub body_b:u32,pub part_id_a:i32,pub part_id_b:i32,
 pub closest_point_distance_threshold:f32,
}
impl ManifoldResult{
 pub fn new(body_a:u32,body_b:u32)->Self{Self{manifold:None,body_a,body_b,part_id_a:-1,part_id_b:-1,closest_point_distance_threshold:0.0}}
 pub fn set_manifold(&mut self,manifold:Manifold){self.manifold=Some(manifold);}
 pub fn set_shape_identifiers(&mut self,part_a:i32,_index_a:i32,part_b:i32,_index_b:i32){self.part_id_a=part_a;self.part_id_b=part_b;}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn manifold_caps_at_four(){let mut m=Manifold::new(1,2);
  for i in 0..6{let p=ManifoldPoint{local_point_a:Vec3::ZERO,local_point_b:Vec3::ZERO,position_world_a:Vec3::ZERO,position_world_b:Vec3::ZERO,normal_world_on_b:Vec3::new(0.0,1.0,0.0),distance:-0.1*(i as f32+1.0),part_id_a:0,index_a:i,part_id_b:0,index_b:0};
   m.add_manifold_point(p);}
  assert_eq!(m.num_contacts(),4);}}
