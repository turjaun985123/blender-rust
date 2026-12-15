//! Point collector result sink
//! Third-party origin: Bullet Physics / GImpact, zlib license (Bullet); GImpact portions LGPL/zlib dual as in upstream header.
//! Original code re-expressed in idiomatic Rust; no verbatim C/C++.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btPointCollector.h";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";
pub type Scalar = f32;

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn splat(v:Scalar)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn abs(self)->Self{Self::new(self.x.abs(),self.y.abs(),self.z.abs())}
 pub fn min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn lerp(self,o:Self,t:Scalar)->Self{self+(o-self)*t}
 pub fn reflect(self,n:Self)->Self{self-n*(2.0*self.dot(n))}
 pub fn project_on(self,n:Self)->Self{let d=n.length2();if d>1e-12{n*(self.dot(n)/d)}else{Self::ZERO}}
 pub fn perpendicular(self,n:Self)->Self{self-self.project_on(n)}
 pub fn max_axis(self)->usize{let a=self.abs();if a.x>=a.y&&a.x>=a.z{0}else if a.y>=a.z{1}else{2}}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn any_perpendicular(self)->Self{let a=if self.x.abs()<0.9{Self::new(1.0,0.0,0.0)}else{Self::new(0.0,1.0,0.0)};self.cross(a).normalized()}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Transform{pub basis:[Vec3;3],pub origin:Vec3} // basis rows
impl Transform{
 pub fn identity()->Self{Self{basis:[Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)],origin:Vec3::ZERO}}
 pub fn from_origin(o:Vec3)->Self{Self{origin:o,..Self::identity()}}
 pub fn apply(&self,p:Vec3)->Vec3{Vec3::new(self.basis[0].dot(p),self.basis[1].dot(p),self.basis[2].dot(p))+self.origin}
 pub fn apply_dir(&self,p:Vec3)->Vec3{Vec3::new(self.basis[0].dot(p),self.basis[1].dot(p),self.basis[2].dot(p))}
 pub fn inverse_apply(&self,p:Vec3)->Vec3{let d=p-self.origin;Vec3::new(self.basis[0].x*d.x+self.basis[1].x*d.y+self.basis[2].x*d.z,self.basis[0].y*d.x+self.basis[1].y*d.y+self.basis[2].y*d.z,self.basis[0].z*d.x+self.basis[1].z*d.y+self.basis[2].z*d.z)}
 pub fn inverse_dir(&self,p:Vec3)->Vec3{Vec3::new(self.basis[0].x*p.x+self.basis[1].x*p.y+self.basis[2].x*p.z,self.basis[0].y*p.x+self.basis[1].y*p.y+self.basis[2].y*p.z,self.basis[0].z*p.x+self.basis[1].z*p.y+self.basis[2].z*p.z)}
}

#[derive(Clone,Debug,Default)] pub struct BtPointCollector{
 pub normal_on_b_in_world:Vec3,pub point_in_world:Vec3,pub distance:Scalar,pub has_result:bool,
 pub part_id0:i32,pub part_id1:i32,pub index0:i32,pub index1:i32}
impl BtPointCollector{
 pub fn new()->Self{Self{distance:f32::MAX,..Default::default()}}
 pub fn set_shape_identifiers(&mut self,p0:i32,i0:i32,p1:i32,i1:i32){self.part_id0=p0;self.index0=i0;self.part_id1=p1;self.index1=i1;}
 /// Keep only the closest (smallest distance) contact, as upstream.
 pub fn add_contact_point(&mut self,normal_on_b:Vec3,point_in_world:Vec3,distance:Scalar){
   if distance<self.distance{self.distance=distance;self.normal_on_b_in_world=normal_on_b;self.point_in_world=point_in_world;self.has_result=true;}}
 pub fn reset(&mut self){*self=Self::new();}}
#[cfg(test)] mod tests{use super::*;#[test]fn closest_kept(){let mut c=BtPointCollector::new();
 c.add_contact_point(Vec3::new(0.0,1.0,0.0),Vec3::ZERO,0.5);c.add_contact_point(Vec3::new(0.0,1.0,0.0),Vec3::ZERO,0.2);
 c.add_contact_point(Vec3::new(0.0,1.0,0.0),Vec3::ZERO,0.9);assert_eq!(c.distance,0.2);assert!(c.has_result);}}
