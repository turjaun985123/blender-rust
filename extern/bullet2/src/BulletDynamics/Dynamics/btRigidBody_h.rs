//! Rust port of `extern/bullet2/src/BulletDynamics/Dynamics/btRigidBody.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Dynamics/btRigidBody.h";
pub const ORIGINAL_LINES: u32 = 687;
pub const STATUS: &str = "written-partial: motion-state/shape are id handles; serialization structs reduced to capture/apply; CCD and debug-draw declarations only";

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

/// Activation states (btCollisionObject).
pub const ACTIVE_TAG:i32=1;pub const ISLAND_SLEEPING:i32=2;pub const WANTS_DEACTIVATION:i32=3;
pub const DISABLE_DEACTIVATION:i32=4;pub const DISABLE_SIMULATION:i32=5;
/// btRigidBodyFlags.
pub const BT_RIGIDBODY_DISABLE_WORLD_GRAVITY:i32=1;
pub const BT_RIGIDBODY_ENABLE_GYROSCOPIC_FORCE_EXPLICIT:i32=2;
pub const BT_RIGIDBODY_ENABLE_GYROSCOPIC_FORCE_IMPLICIT_BODY:i32=4;
pub const BT_RIGIDBODY_ENABLE_GYROSCOPIC_FORCE_IMPLICIT_WORLD:i32=8;
pub const BT_RIGIDBODY_USE_GYROSCOPIC_FORCE:i32=2|4|8;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Transform{pub origin:Vec3,pub rotation:Quat}
impl Transform{
 pub const IDENTITY:Self=Self{origin:Vec3::ZERO,rotation:Quat::IDENTITY};
 pub fn new(origin:Vec3,rotation:Quat)->Self{Self{origin,rotation}}
 pub fn apply(&self,p:Vec3)->Vec3{self.rotation.rotate(p)+self.origin}
 pub fn inverse(&self)->Self{let r=self.rotation.conjugate();
  Self{origin:r.rotate(-self.origin),rotation:r}}
 pub fn mul(&self,o:&Self)->Self{Self{origin:self.apply(o.origin),
  rotation:self.rotation.mul(o.rotation)}}
 /// btTransformUtil::integrateTransform (linear + angular, optional COM offset).
 pub fn integrate(&self,lin_vel:Vec3,ang_vel:Vec3,dt:Scalar)->Self{
  Self{origin:self.origin+lin_vel*dt,rotation:self.rotation.integrate(ang_vel,dt)}}
}
/// Diagonal-inertia rigid body (btRigidBody core state).
#[derive(Clone,Debug)]
pub struct RigidBody{
 pub world_transform:Transform,pub interpolation_transform:Transform,
 pub linear_velocity:Vec3,pub angular_velocity:Vec3,
 pub linear_factor:Vec3,pub angular_factor:Vec3,
 pub total_force:Vec3,pub total_torque:Vec3,
 pub inv_mass:Scalar,pub inv_inertia_local:Vec3,pub inv_inertia_world_diag:Vec3,
 pub gravity:Vec3,pub gravity_acceleration:Vec3,
 pub linear_damping:Scalar,pub angular_damping:Scalar,
 pub linear_sleeping_threshold:Scalar,pub angular_sleeping_threshold:Scalar,
 pub additional_damping:bool,pub additional_damping_factor:Scalar,
 pub additional_linear_damping_threshold_sqr:Scalar,
 pub additional_angular_damping_threshold_sqr:Scalar,
 pub additional_angular_damping_factor:Scalar,
 pub friction:Scalar,pub rolling_friction:Scalar,pub spinning_friction:Scalar,
 pub restitution:Scalar,pub contact_stiffness:Scalar,pub contact_damping:Scalar,
 pub ccd_motion_threshold:Scalar,pub ccd_swept_sphere_radius:Scalar,
 pub activation_state:i32,pub deactivation_time:Scalar,pub flags:i32,
 pub island_tag:i32,pub companion_id:i32,pub constraint_refs:Vec<u64>,
 pub shape_id:Option<u64>,pub motion_state_id:Option<u64>,pub user_index:i32}
impl RigidBody{
 pub fn new(mass:Scalar,transform:Transform,local_inertia:Vec3)->Self{
  let mut b=Self{world_transform:transform,interpolation_transform:transform,
   linear_velocity:Vec3::ZERO,angular_velocity:Vec3::ZERO,
   linear_factor:Vec3::new(1.0,1.0,1.0),angular_factor:Vec3::new(1.0,1.0,1.0),
   total_force:Vec3::ZERO,total_torque:Vec3::ZERO,inv_mass:0.0,
   inv_inertia_local:Vec3::ZERO,inv_inertia_world_diag:Vec3::ZERO,
   gravity:Vec3::ZERO,gravity_acceleration:Vec3::ZERO,
   linear_damping:0.0,angular_damping:0.0,
   linear_sleeping_threshold:0.8,angular_sleeping_threshold:1.0,
   additional_damping:false,additional_damping_factor:0.005,
   additional_linear_damping_threshold_sqr:0.01,
   additional_angular_damping_threshold_sqr:0.01,additional_angular_damping_factor:0.01,
   friction:0.5,rolling_friction:0.0,spinning_friction:0.0,restitution:0.0,
   contact_stiffness:1.0e18,contact_damping:0.1,
   ccd_motion_threshold:0.0,ccd_swept_sphere_radius:0.0,
   activation_state:ACTIVE_TAG,deactivation_time:0.0,flags:0,
   island_tag:-1,companion_id:-1,constraint_refs:Vec::new(),
   shape_id:None,motion_state_id:None,user_index:-1};
  b.set_mass_props(mass,local_inertia);b}
 pub fn mass(&self)->Scalar{if self.inv_mass>0.0{1.0/self.inv_mass}else{0.0}}
 pub fn is_static(&self)->bool{self.inv_mass==0.0}
 pub fn is_kinematic(&self)->bool{self.activation_state==DISABLE_SIMULATION}
 pub fn set_mass_props(&mut self,mass:Scalar,inertia:Vec3){
  self.inv_mass=if mass>0.0{1.0/mass}else{0.0};
  self.inv_inertia_local=Vec3::new(
   if inertia.x>0.0{1.0/inertia.x}else{0.0},
   if inertia.y>0.0{1.0/inertia.y}else{0.0},
   if inertia.z>0.0{1.0/inertia.z}else{0.0});
  self.update_inertia_tensor();}
 pub fn local_inertia(&self)->Vec3{Vec3::new(
  if self.inv_inertia_local.x>0.0{1.0/self.inv_inertia_local.x}else{0.0},
  if self.inv_inertia_local.y>0.0{1.0/self.inv_inertia_local.y}else{0.0},
  if self.inv_inertia_local.z>0.0{1.0/self.inv_inertia_local.z}else{0.0})}
 /// Diagonal of R * I^-1 * R^T (full tensor kept implicitly via rotation).
 pub fn update_inertia_tensor(&mut self){
  let r=self.world_transform.rotation;let d=self.inv_inertia_local;
  let cols=[r.rotate(Vec3::new(1.0,0.0,0.0)),r.rotate(Vec3::new(0.0,1.0,0.0)),
            r.rotate(Vec3::new(0.0,0.0,1.0))];
  let diag=|i:usize|{let c=[cols[0],cols[1],cols[2]];
   let v=[c[0].x,c[0].y,c[0].z];let _=v;
   [cols[0],cols[1],cols[2]].iter().zip([d.x,d.y,d.z]).map(|(col,di)|{
     let comp=if i==0{col.x}else if i==1{col.y}else{col.z};comp*comp*di}).sum::<Scalar>()};
  self.inv_inertia_world_diag=Vec3::new(diag(0),diag(1),diag(2));}
 /// Apply inverse inertia tensor (world) to a torque/impulse vector.
 pub fn apply_inv_inertia(&self,v:Vec3)->Vec3{
  let local=self.world_transform.rotation.conjugate().rotate(v);
  let scaled=Vec3::new(local.x*self.inv_inertia_local.x,
   local.y*self.inv_inertia_local.y,local.z*self.inv_inertia_local.z);
  self.world_transform.rotation.rotate(scaled)}
 pub fn set_gravity(&mut self,g:Vec3){
  if self.inv_mass>0.0{self.gravity=g*self.inv_mass;}
  self.gravity_acceleration=g;}
 pub fn apply_gravity(&mut self){
  if self.is_static()||self.flags&BT_RIGIDBODY_DISABLE_WORLD_GRAVITY!=0{return;}
  self.total_force+=self.gravity;}
 pub fn clear_gravity(&mut self){self.total_force-=self.gravity;}
 pub fn set_damping(&mut self,lin:Scalar,ang:Scalar){
  self.linear_damping=lin.clamp(0.0,1.0);self.angular_damping=ang.clamp(0.0,1.0);}
 pub fn apply_damping(&mut self,dt:Scalar){
  let mut lv=self.linear_velocity*(1.0-self.linear_damping).powf(dt*60.0);
  let mut av=self.angular_velocity*(1.0-self.angular_damping).powf(dt);
  if self.additional_damping{
   if lv.length2()<self.additional_linear_damping_threshold_sqr{
    lv=lv*(1.0-self.additional_damping_factor);}
   if av.length2()<self.additional_angular_damping_threshold_sqr{
    av=av*(1.0-self.additional_angular_damping_factor);}}
  self.linear_velocity=lv;self.angular_velocity=av;}
 pub fn apply_central_force(&mut self,f:Vec3){self.total_force+=f;}
 pub fn apply_torque(&mut self,t:Vec3){self.total_torque+=t;}
 pub fn apply_force(&mut self,f:Vec3,rel_pos:Vec3){
  self.total_force+=f;self.total_torque+=rel_pos.cross(f);}
 pub fn apply_central_impulse(&mut self,i:Vec3){
  let d=i*self.inv_mass;
  self.linear_velocity+=Vec3::new(d.x*self.linear_factor.x,
   d.y*self.linear_factor.y,d.z*self.linear_factor.z);}
 pub fn apply_torque_impulse(&mut self,t:Vec3){
  let d=self.apply_inv_inertia(t);
  self.angular_velocity+=Vec3::new(d.x*self.angular_factor.x,
   d.y*self.angular_factor.y,d.z*self.angular_factor.z);}
 pub fn apply_impulse(&mut self,i:Vec3,rel_pos:Vec3){
  self.apply_central_impulse(i);self.apply_torque_impulse(rel_pos.cross(i));}
 pub fn clear_forces(&mut self){self.total_force=Vec3::ZERO;self.total_torque=Vec3::ZERO;}
 pub fn velocity_in_local_point(&self,rel_pos:Vec3)->Vec3{
  self.linear_velocity+self.angular_velocity.cross(rel_pos)}
 pub fn integrate_velocities(&mut self,dt:Scalar){
  if self.is_static()||self.is_kinematic(){return;}
  self.linear_velocity+=self.total_force*(self.inv_mass*dt);
  let dw=self.apply_inv_inertia(self.total_torque*dt);
  self.angular_velocity+=dw;
  // Clamp runaway angular velocity as the original does (MAX_ANGVEL = 2pi*... ).
  let max_angvel=std::f64::consts::TAU*30.0;
  let a2=self.angular_velocity.length2();
  if a2>max_angvel*max_angvel{self.angular_velocity=self.angular_velocity*(max_angvel/a2.sqrt());}}
 pub fn predict_integrated_transform(&self,dt:Scalar)->Transform{
  self.world_transform.integrate(self.linear_velocity,self.angular_velocity,dt)}
 pub fn proceed_to_transform(&mut self,t:Transform){
  self.interpolation_transform=self.world_transform;self.world_transform=t;
  self.update_inertia_tensor();}
 pub fn set_center_of_mass_transform(&mut self,t:Transform){
  self.world_transform=t;self.interpolation_transform=t;self.update_inertia_tensor();}
 pub fn orientation(&self)->Quat{self.world_transform.rotation}
 /// Explicit gyroscopic torque: -w x (I w) in world frame.
 pub fn gyroscopic_force_explicit(&self,dt:Scalar)->Vec3{
  let _=dt;let local_w=self.world_transform.rotation.conjugate().rotate(self.angular_velocity);
  let inertia=self.local_inertia();
  let iw=Vec3::new(local_w.x*inertia.x,local_w.y*inertia.y,local_w.z*inertia.z);
  let torque_local=-local_w.cross(iw);
  self.world_transform.rotation.rotate(torque_local)}
 pub fn wants_sleeping(&self)->bool{
  self.linear_velocity.length2()<self.linear_sleeping_threshold.powi(2)
   &&self.angular_velocity.length2()<self.angular_sleeping_threshold.powi(2)}
 pub fn update_deactivation(&mut self,dt:Scalar){
  if self.activation_state==DISABLE_DEACTIVATION||self.activation_state==DISABLE_SIMULATION{return;}
  if self.wants_sleeping(){self.deactivation_time+=dt;
   if self.deactivation_time>2.0{self.activation_state=ISLAND_SLEEPING;}
   else{self.activation_state=WANTS_DEACTIVATION;}}
  else{self.deactivation_time=0.0;self.activation_state=ACTIVE_TAG;}}
 pub fn activate(&mut self,force:bool){
  if force||self.activation_state!=DISABLE_DEACTIVATION{self.activation_state=ACTIVE_TAG;
   self.deactivation_time=0.0;}}
 pub fn add_constraint_ref(&mut self,id:u64){if !self.constraint_refs.contains(&id){self.constraint_refs.push(id);}}
 pub fn remove_constraint_ref(&mut self,id:u64){self.constraint_refs.retain(|c|*c!=id);}
 pub fn kinetic_energy(&self)->Scalar{
  let lin=0.5*self.mass()*self.linear_velocity.length2();
  let lw=self.world_transform.rotation.conjugate().rotate(self.angular_velocity);
  let i=self.local_inertia();
  lin+0.5*(i.x*lw.x*lw.x+i.y*lw.y*lw.y+i.z*lw.z*lw.z)}
}

/// btRigidBodyConstructionInfo.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RigidBodyConstructionInfo{
 pub mass:Scalar,pub start_transform:Transform,pub local_inertia:Vec3,
 pub linear_damping:Scalar,pub angular_damping:Scalar,
 pub friction:Scalar,pub rolling_friction:Scalar,pub spinning_friction:Scalar,
 pub restitution:Scalar,pub linear_sleeping_threshold:Scalar,
 pub angular_sleeping_threshold:Scalar,pub additional_damping:bool,
 pub additional_damping_factor:Scalar,pub additional_linear_damping_threshold_sqr:Scalar,
 pub additional_angular_damping_threshold_sqr:Scalar,
 pub additional_angular_damping_factor:Scalar,pub shape_id:Option<u64>,
 pub motion_state_id:Option<u64>}
impl Default for RigidBodyConstructionInfo{fn default()->Self{Self{mass:0.0,
 start_transform:Transform::IDENTITY,local_inertia:Vec3::ZERO,linear_damping:0.0,
 angular_damping:0.0,friction:0.5,rolling_friction:0.0,spinning_friction:0.0,
 restitution:0.0,linear_sleeping_threshold:0.8,angular_sleeping_threshold:1.0,
 additional_damping:false,additional_damping_factor:0.005,
 additional_linear_damping_threshold_sqr:0.01,
 additional_angular_damping_threshold_sqr:0.01,additional_angular_damping_factor:0.01,
 shape_id:None,motion_state_id:None}}}
impl RigidBodyConstructionInfo{
 pub fn build(&self)->RigidBody{let mut b=RigidBody::new(self.mass,self.start_transform,self.local_inertia);
  b.linear_damping=self.linear_damping;b.angular_damping=self.angular_damping;
  b.friction=self.friction;b.rolling_friction=self.rolling_friction;
  b.spinning_friction=self.spinning_friction;b.restitution=self.restitution;
  b.linear_sleeping_threshold=self.linear_sleeping_threshold;
  b.angular_sleeping_threshold=self.angular_sleeping_threshold;
  b.additional_damping=self.additional_damping;
  b.additional_damping_factor=self.additional_damping_factor;
  b.additional_linear_damping_threshold_sqr=self.additional_linear_damping_threshold_sqr;
  b.additional_angular_damping_threshold_sqr=self.additional_angular_damping_threshold_sqr;
  b.additional_angular_damping_factor=self.additional_angular_damping_factor;
  b.shape_id=self.shape_id;b.motion_state_id=self.motion_state_id;b}}
/// btRigidBodyFloatData/DoubleData (shared layout).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RigidBodyData{pub transform:Transform,pub linear_velocity:Vec3,
 pub angular_velocity:Vec3,pub inv_mass:Scalar,pub linear_factor:Vec3,
 pub angular_factor:Vec3,pub gravity:Vec3,pub linear_damping:Scalar,
 pub angular_damping:Scalar,pub friction:Scalar,pub restitution:Scalar}
impl RigidBodyData{
 pub fn capture(b:&RigidBody)->Self{Self{transform:b.world_transform,
  linear_velocity:b.linear_velocity,angular_velocity:b.angular_velocity,
  inv_mass:b.inv_mass,linear_factor:b.linear_factor,angular_factor:b.angular_factor,
  gravity:b.gravity_acceleration,linear_damping:b.linear_damping,
  angular_damping:b.angular_damping,friction:b.friction,restitution:b.restitution}}
 pub fn apply(&self,b:&mut RigidBody){b.set_center_of_mass_transform(self.transform);
  b.linear_velocity=self.linear_velocity;b.angular_velocity=self.angular_velocity;
  b.linear_factor=self.linear_factor;b.angular_factor=self.angular_factor;
  b.set_gravity(self.gravity);b.set_damping(self.linear_damping,self.angular_damping);
  b.friction=self.friction;b.restitution=self.restitution;}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn construction(){let ci=RigidBodyConstructionInfo{mass:2.0,
   local_inertia:Vec3::new(1.0,1.0,1.0),..Default::default()};
  let b=ci.build();assert_eq!(b.mass(),2.0);assert_eq!(b.inv_inertia_local.x,1.0);}
 #[test] fn impulse(){let mut b=RigidBody::new(2.0,Transform::IDENTITY,Vec3::new(1.0,2.0,3.0));
  b.apply_central_impulse(Vec3::new(2.0,0.0,0.0));assert_eq!(b.linear_velocity.x,1.0);
  b.apply_torque_impulse(Vec3::new(0.0,2.0,0.0));assert!((b.angular_velocity.y-1.0).abs()<1e-12);}}
