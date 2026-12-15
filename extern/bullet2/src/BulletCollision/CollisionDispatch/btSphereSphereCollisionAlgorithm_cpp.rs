//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btSphereSphereCollisionAlgorithm.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btSphereSphereCollisionAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 105;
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
pub struct SphereSphereContact{pub point_on_a:Vec3,pub point_on_b:Vec3,pub normal_on_b:Vec3,pub distance:f32}
/// btSphereSphereCollisionAlgorithm core. Concentric spheres use +X normal,
/// avoiding the NaN upstream guards against.
pub fn sphere_sphere_contact(center_a:Vec3,radius_a:f32,center_b:Vec3,radius_b:f32)->Option<SphereSphereContact>{
 let delta=center_a-center_b;let dist=delta.length();let radii=radius_a+radius_b;
 if dist>radii{return None;}
 let normal=if dist>1e-9{delta/dist}else{Vec3::new(1.0,0.0,0.0)};
 Some(SphereSphereContact{point_on_a:center_a-normal*radius_a,point_on_b:center_b+normal*radius_b,normal_on_b:normal,distance:dist-radii})}

/// calculateTimeOfImpact: exact quadratic root for two linearly moving
/// spheres (upstream uses the same relative-motion solution via its detector).
pub fn calculate_time_of_impact(center_a:Vec3,vel_a:Vec3,radius_a:f32,center_b:Vec3,vel_b:Vec3,radius_b:f32)->f32{
 let rel=center_a-center_b;let vel=vel_a-vel_b;let radii=radius_a+radius_b;
 let c=rel.length2()-radii*radii;
 if c<=0.0{return 0.0;}
 let a=vel.length2();if a<1e-14{return 1.0;}
 let b=2.0*rel.dot(vel);let disc=b*b-4.0*a*c;
 if disc<0.0{return 1.0;}
 let t=(-b-disc.sqrt())/(2.0*a);
 if (0.0..=1.0).contains(&t){t}else{1.0}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn toi_head_on(){let t=calculate_time_of_impact(Vec3::ZERO,Vec3::new(4.0,0.0,0.0),1.0,Vec3::new(4.0,0.0,0.0),Vec3::ZERO,1.0);
  assert!((t-0.5).abs()<1e-6);}
 #[test]fn toi_miss(){assert_eq!(calculate_time_of_impact(Vec3::ZERO,Vec3::new(0.0,4.0,0.0),1.0,Vec3::new(4.0,0.0,0.0),Vec3::ZERO,1.0),1.0);}}
