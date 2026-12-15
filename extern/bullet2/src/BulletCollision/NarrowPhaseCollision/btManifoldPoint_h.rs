//! Manifold contact point and flags
//! Third-party origin: Bullet Physics / GImpact, zlib license (Bullet); GImpact portions LGPL/zlib dual as in upstream header.
//! Original code re-expressed in idiomatic Rust; no verbatim C/C++.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btManifoldPoint.h";
pub const ORIGINAL_LINES: u32 = 174;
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum BtContactPointFlags{None=0,LateralFrictionInitialized=1,HasContactCfm=2,HasContactErp=4,ContactStiffnessDamping=8,FrictionAnchor=16,HasCombinedRollingFriction=32,HasCombinedSpinningFriction=64,HasCombinedFriction=128}
#[derive(Clone,Copy,Debug)]
pub struct BtManifoldPoint{
 pub local_point_a:Vec3,pub local_point_b:Vec3,pub position_world_on_a:Vec3,pub position_world_on_b:Vec3,
 pub normal_world_on_b:Vec3,pub distance1:Scalar,pub combined_friction:Scalar,pub combined_restitution:Scalar,
 pub part_id0:i32,pub part_id1:i32,pub index0:i32,pub index1:i32,
 pub applied_impulse:Scalar,pub applied_impulse_lateral1:Scalar,pub applied_impulse_lateral2:Scalar,
 pub lateral_friction_dir1:Vec3,pub lateral_friction_dir2:Vec3,pub life_time:i32,
 pub contact_point_flags:i32,pub prev_rhs:Scalar,pub contact_cfm:Scalar,pub contact_erp:Scalar,
 pub combined_rolling_friction:Scalar,pub combined_spinning_friction:Scalar,pub user_persistent_data:Option<u64>}
impl Default for BtManifoldPoint{fn default()->Self{Self{local_point_a:Vec3::ZERO,local_point_b:Vec3::ZERO,position_world_on_a:Vec3::ZERO,position_world_on_b:Vec3::ZERO,normal_world_on_b:Vec3::ZERO,distance1:0.0,combined_friction:0.0,combined_restitution:0.0,part_id0:0,part_id1:0,index0:0,index1:0,applied_impulse:0.0,applied_impulse_lateral1:0.0,applied_impulse_lateral2:0.0,lateral_friction_dir1:Vec3::ZERO,lateral_friction_dir2:Vec3::ZERO,life_time:0,contact_point_flags:0,prev_rhs:0.0,contact_cfm:0.0,contact_erp:0.0,combined_rolling_friction:0.0,combined_spinning_friction:0.0,user_persistent_data:None}}}
impl BtManifoldPoint{
 pub fn new(point_a:Vec3,point_b:Vec3,normal:Vec3,distance:Scalar)->Self{Self{local_point_a:point_a,local_point_b:point_b,position_world_on_a:point_a,position_world_on_b:point_b,normal_world_on_b:normal,distance1:distance,..Default::default()}}
 pub fn get_distance(&self)->Scalar{self.distance1}
 pub fn get_life_time(&self)->i32{self.life_time}
 pub fn get_position_world_on_a(&self)->Vec3{self.position_world_on_a}
 pub fn get_position_world_on_b(&self)->Vec3{self.position_world_on_b}
 pub fn set_distance(&mut self,d:Scalar){self.distance1=d;}
 pub fn set_position_worlds(&mut self,a:Vec3,b:Vec3,normal:Vec3){self.position_world_on_a=a;self.position_world_on_b=b;self.normal_world_on_b=normal;}
 pub fn has_contact_cfm(&self)->bool{self.contact_point_flags&BtContactPointFlags::HasContactCfm as i32!=0}
 pub fn has_contact_erp(&self)->bool{self.contact_point_flags&BtContactPointFlags::HasContactErp as i32!=0}
 pub fn set_contact_cfm(&mut self,v:Scalar){self.contact_cfm=v;self.contact_point_flags|=BtContactPointFlags::HasContactCfm as i32;}
 pub fn set_contact_erp(&mut self,v:Scalar){self.contact_erp=v;self.contact_point_flags|=BtContactPointFlags::HasContactErp as i32;}
 /// Recompute world positions/distance from local points and transforms (refresh).
 pub fn refresh(&mut self,tr_a:&Transform,tr_b:&Transform){
   self.position_world_on_a=tr_a.apply(self.local_point_a);
   self.position_world_on_b=tr_b.apply(self.local_point_b);
   self.distance1=(self.position_world_on_a-self.position_world_on_b).dot(self.normal_world_on_b);}
}

#[cfg(test)] mod tests{use super::*;#[test]fn point(){let mut p=BtManifoldPoint::new(Vec3::ZERO,Vec3::new(0.0,-0.1,0.0),Vec3::new(0.0,1.0,0.0),-0.1);
 p.set_contact_cfm(0.01);assert!(p.has_contact_cfm());assert_eq!(p.get_distance(),-0.1);}}
