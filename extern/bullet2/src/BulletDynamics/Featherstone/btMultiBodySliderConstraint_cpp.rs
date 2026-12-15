//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodySliderConstraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodySliderConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 234;
pub const STATUS: &str = "written-partial: spatial Jacobian assembly reduced to frame-basis rows; 2 linear + 3 angular row creation implemented";

pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Quat{
 pub const IDENTITY:Self=Self{x:0.0,y:0.0,z:0.0,w:1.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar,w:Scalar)->Self{Self{x,y,z,w}}
 pub fn from_axis_angle(axis:Vec3,angle:Scalar)->Self{let h=angle*0.5;let a=axis.normalized();
  Self::new(a.x*h.sin(),a.y*h.sin(),a.z*h.sin(),h.cos())}
 pub fn length2(self)->Scalar{self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w}
 pub fn normalized(self)->Self{let l=self.length2().sqrt();if l>1e-12{Self::new(self.x/l,self.y/l,self.z/l,self.w/l)}else{Self::IDENTITY}}
 pub fn conjugate(self)->Self{Self::new(-self.x,-self.y,-self.z,self.w)}
 pub fn mul(self,o:Self)->Self{Self::new(
  self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
  self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
  self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
  self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z)}
 pub fn rotate(self,v:Vec3)->Vec3{let qv=Vec3::new(self.x,self.y,self.z);
  v+qv.cross(qv.cross(v)+v*self.w)*2.0}
 /// Integrate angular velocity (world frame) over dt, as btTransformUtil does.
 pub fn integrate(self,ang_vel:Vec3,dt:Scalar)->Self{
  let dq=Self::new(ang_vel.x,ang_vel.y,ang_vel.z,0.0).mul(self);
  Self::new(self.x+dq.x*0.5*dt,self.y+dq.y*0.5*dt,self.z+dq.z*0.5*dt,self.w+dq.w*0.5*dt).normalized()}
 pub fn angle_to(self,o:Self)->Scalar{let d=(self.x*o.x+self.y*o.y+self.z*o.z+self.w*o.w).abs().min(1.0);2.0*d.acos()}
}

/// Constraint identity: bodies are ids, link -1 = base.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ConstraintBase{pub body_a:Option<u64>,pub body_b:Option<u64>,
 pub link_a:i32,pub link_b:i32,pub num_rows:usize,pub is_unilateral:bool,
 pub constraint_type:i32,pub max_applied_impulse:Scalar,pub applied_impulse:Scalar}
impl ConstraintBase{
 pub fn new(body_a:Option<u64>,body_b:Option<u64>,link_a:i32,link_b:i32,
   num_rows:usize,is_unilateral:bool,constraint_type:i32)->Self{
  Self{body_a,body_b,link_a,link_b,num_rows,is_unilateral,constraint_type,
   max_applied_impulse:Scalar::INFINITY,applied_impulse:0.0}}
 pub fn island_id_a(&self,island_of:&dyn Fn(Option<u64>,i32)->i32)->i32{
  island_of(self.body_a,self.link_a)}
 pub fn island_id_b(&self,island_of:&dyn Fn(Option<u64>,i32)->i32)->i32{
  island_of(self.body_b,self.link_b)}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Row{pub normal:Vec3,pub rhs:Scalar,pub lower:Scalar,pub upper:Scalar,
 pub cfm:Scalar,pub angular:bool}
pub fn erp_rhs(pos_error:Scalar,erp:Scalar,dt:Scalar,max_err:Scalar)->Scalar{
 if dt<=0.0{return 0.0;}
 (-pos_error*erp/dt).clamp(-max_err,max_err)}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Side{pub pos:Vec3,pub quat:Quat}
impl Side{pub fn pivot_world(&self,pivot:Vec3)->Vec3{self.quat.rotate(pivot)+self.pos}}
pub fn orthonormal_basis(axis:Vec3)->(Vec3,Vec3,Vec3){
 let a=axis.normalized();
 let helper=if a.x.abs()<0.9{Vec3::new(1.0,0.0,0.0)}else{Vec3::new(0.0,1.0,0.0)};
 let u=a.cross(helper).normalized();let v=a.cross(u);(a,u,v)}
/// createConstraintRows: linear rows along the two directions perpendicular
/// to the slider axis (axial gap is free), plus 3 angular rows aligning the
/// frames. Slide distance along the axis is reported separately.
pub fn create_constraint_rows(pivot_a:Vec3,pivot_b:Vec3,frame_a:Quat,frame_b:Quat,
  joint_axis:Vec3,a:Side,b:Side,erp:Scalar,dt:Scalar,max_impulse:Scalar)->(Vec<Row>,Scalar){
 let gap=b.pivot_world(pivot_b)-a.pivot_world(pivot_a);
 let axis_world=a.quat.rotate(joint_axis).normalized();
 let (_,u,v)=orthonormal_basis(axis_world);
 let slide=gap.dot(axis_world);
 let mut rows=Vec::new();
 for dir in[u,v]{rows.push(Row{normal:dir,rhs:erp_rhs(gap.dot(dir),erp,dt,20.0),
  lower:-max_impulse,upper:max_impulse,cfm:0.0,angular:false});}
 let qa=a.quat.mul(frame_a);let qb=b.quat.mul(frame_b);
 let dq=qb.mul(qa.conjugate());
 let angle=2.0*dq.w.clamp(-1.0,1.0).acos();
 let s=(1.0-dq.w*dq.w).max(0.0).sqrt();
 let err=if s>1e-9{Vec3::new(dq.x/s,dq.y/s,dq.z/s)*angle}else{Vec3::ZERO};
 for axis in[Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)]{
  rows.push(Row{normal:axis,rhs:erp_rhs(err.dot(axis),erp,dt,20.0),
   lower:-max_impulse,upper:max_impulse,cfm:0.0,angular:true});}
 (rows,slide)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn axial_gap_free(){let a=Side{pos:Vec3::ZERO,quat:Quat::IDENTITY};
  let b=Side{pos:Vec3::new(0.5,0.1,0.0),quat:Quat::IDENTITY};
  let (rows,slide)=create_constraint_rows(Vec3::ZERO,Vec3::ZERO,Quat::IDENTITY,
   Quat::IDENTITY,Vec3::new(1.0,0.0,0.0),a,b,0.2,0.01,10.0);
  assert_eq!(rows.len(),5);assert!((slide-0.5).abs()<1e-12);
  assert!(rows.iter().take(2).any(|r|r.rhs.abs()>0.0));}}
