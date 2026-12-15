//! Rust port of `extern/bullet2/src/BulletDynamics/Vehicle/btRaycastVehicle.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans and contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Vehicle/btRaycastVehicle.h";
pub const ORIGINAL_LINES: u32 = 218;
pub const STATUS: &str = "written";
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
 pub fn component_mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)}
 pub fn axis(i:usize)->Self{match i%3{0=>Self::new(1.0,0.0,0.0),1=>Self::new(0.0,1.0,0.0),_=>Self::new(0.0,0.0,1.0)}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Default for Quat{fn default()->Self{Self{x:0.0,y:0.0,z:0.0,w:1.0}}}
impl Quat{
 pub fn axis_angle(axis:Vec3,angle:Scalar)->Self{let a=axis.normalized();let s=(angle*0.5).sin();
  Self{x:a.x*s,y:a.y*s,z:a.z*s,w:(angle*0.5).cos()}}
 pub fn normalized(self)->Self{let l=(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w).sqrt();
  if l>1e-12{Self{x:self.x/l,y:self.y/l,z:self.z/l,w:self.w/l}}else{Self::default()}}
 pub fn conjugate(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z,w:self.w}}
 pub fn mul(self,o:Self)->Self{Self{
  x:self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
  y:self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
  z:self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
  w:self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z}.normalized()}
 pub fn rotate(self,v:Vec3)->Vec3{let q=Vec3::new(self.x,self.y,self.z);
  v+q.cross(v)* (2.0*self.w)+q.cross(q.cross(v))*2.0}
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct WheelInfoConstructionInfo{
 pub chassis_connection_cs:Vec3,pub wheel_direction_cs:Vec3,pub wheel_axle_cs:Vec3,
 pub suspension_rest_length:Scalar,pub max_suspension_travel_cm:Scalar,
 pub wheel_radius:Scalar,pub suspension_stiffness:Scalar,
 pub wheels_damping_compression:Scalar,pub wheels_damping_relaxation:Scalar,
 pub friction_slip:Scalar,pub max_suspension_force:Scalar,pub is_front_wheel:bool}
impl Default for WheelInfoConstructionInfo{fn default()->Self{Self{
 chassis_connection_cs:Vec3::ZERO,wheel_direction_cs:Vec3::new(0.0,-1.0,0.0),
 wheel_axle_cs:Vec3::new(-1.0,0.0,0.0),suspension_rest_length:0.6,
 max_suspension_travel_cm:500.0,wheel_radius:0.5,suspension_stiffness:5.88,
 wheels_damping_compression:0.83,wheels_damping_relaxation:0.88,
 friction_slip:10.5,max_suspension_force:6000.0,is_front_wheel:false}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct RaycastInfo{
 pub contact_normal_ws:Vec3,pub contact_point_ws:Vec3,
 pub suspension_length:Scalar,pub hard_point_ws:Vec3,
 pub wheel_direction_ws:Vec3,pub wheel_axle_ws:Vec3,
 pub is_in_contact:bool,pub ground_object:Option<u64>}
#[derive(Clone,Debug)]
pub struct WheelInfo{
 pub raycast_info:RaycastInfo,pub world_transform_pos:Vec3,pub world_transform_rot:Quat,
 pub chassis_connection_point_cs:Vec3,pub wheel_direction_cs:Vec3,pub wheel_axle_cs:Vec3,
 pub suspension_rest_length1:Scalar,pub max_suspension_travel_cm:Scalar,
 pub wheels_radius:Scalar,pub suspension_stiffness:Scalar,
 pub wheels_damping_compression:Scalar,pub wheels_damping_relaxation:Scalar,
 pub friction_slip:Scalar,pub max_suspension_force:Scalar,
 pub engine_force:Scalar,pub brake:Scalar,pub steering:Scalar,
 pub rotation:Scalar,pub delta_rotation:Scalar,pub roll_influence:Scalar,
 pub suspension_force:Scalar,pub skid_info:Scalar,
 pub wheels_suspension_force:Scalar,pub clipped_inv_contact_dot_suspension:Scalar,
 pub suspension_relative_velocity:Scalar,pub is_front_wheel:bool,
 pub user_info:u64}
impl WheelInfo{
 pub fn new(ci:WheelInfoConstructionInfo)->Self{Self{
  raycast_info:RaycastInfo::default(),world_transform_pos:Vec3::ZERO,
  world_transform_rot:Quat::default(),
  chassis_connection_point_cs:ci.chassis_connection_cs,
  wheel_direction_cs:ci.wheel_direction_cs.normalized(),
  wheel_axle_cs:ci.wheel_axle_cs.normalized(),
  suspension_rest_length1:ci.suspension_rest_length,
  max_suspension_travel_cm:ci.max_suspension_travel_cm,
  wheels_radius:ci.wheel_radius,suspension_stiffness:ci.suspension_stiffness,
  wheels_damping_compression:ci.wheels_damping_compression,
  wheels_damping_relaxation:ci.wheels_damping_relaxation,
  friction_slip:ci.friction_slip,max_suspension_force:ci.max_suspension_force,
  engine_force:0.0,brake:0.0,steering:0.0,rotation:0.0,delta_rotation:0.0,
  roll_influence:0.1,suspension_force:0.0,skid_info:1.0,wheels_suspension_force:0.0,
  clipped_inv_contact_dot_suspension:1.0,suspension_relative_velocity:0.0,
  is_front_wheel:ci.is_front_wheel,user_info:0}}
 pub fn suspension_rest_length(&self)->Scalar{self.suspension_rest_length1}
 pub fn max_suspension_travel(&self)->Scalar{self.max_suspension_travel_cm*0.01}
 /// btWheelInfo::updateWheel: integrate spin from chassis forward speed,
 /// applying brake/engine influence through delta_rotation.
 pub fn update_wheel(&mut self,chassis_forward_speed:Scalar,dt:Scalar){
  if dt<=0.0||self.wheels_radius<=0.0{return;}
  let rolling=chassis_forward_speed/self.wheels_radius;
  let target=if self.brake>0.0{0.0}else{rolling};
  let blend=(dt*10.0).clamp(0.0,1.0);
  self.delta_rotation=(self.delta_rotation*(1.0-blend)+target*blend)*dt;
  self.rotation+=self.delta_rotation;
  // Wrap to keep float precision over long drives.
  let two_pi=std::f64::consts::TAU;
  self.rotation%=two_pi;if self.rotation<0.0{self.rotation+=two_pi;}}
 /// Suspension force for current compression (spring + damper, clamped).
 pub fn compute_suspension_force(&mut self,chassis_mass:Scalar)->Scalar{
  if !self.raycast_info.is_in_contact{self.suspension_force=0.0;
   self.wheels_suspension_force=0.0;return 0.0;}
  let compression=self.suspension_rest_length1-self.raycast_info.suspension_length;
  let damping=if self.suspension_relative_velocity<0.0{
    self.wheels_damping_compression}else{self.wheels_damping_relaxation};
  let mut force=self.suspension_stiffness*compression
    -damping*self.suspension_relative_velocity;
  force*=chassis_mass;
  force=force.clamp(0.0,self.max_suspension_force);
  self.suspension_force=force;self.wheels_suspension_force=force;force}
 pub fn suspension_travel_used(&self)->Scalar{
  (self.suspension_rest_length1-self.raycast_info.suspension_length)
   .clamp(-self.max_suspension_travel(),self.max_suspension_travel())}
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct VehicleTuning{
 pub suspension_stiffness:Scalar,pub suspension_compression:Scalar,
 pub suspension_damping:Scalar,pub max_suspension_travel_cm:Scalar,
 pub friction_slip:Scalar,pub max_suspension_force:Scalar}
impl Default for VehicleTuning{fn default()->Self{Self{
 suspension_stiffness:5.88,suspension_compression:0.83,suspension_damping:0.88,
 max_suspension_travel_cm:500.0,friction_slip:10.5,max_suspension_force:6000.0}}}
impl VehicleTuning{
 pub fn default_init(&mut self){*self=Self::default();}
 pub fn wheel_construction(&self,connection:Vec3,direction:Vec3,axle:Vec3,
   rest_length:Scalar,radius:Scalar,is_front:bool)->WheelInfoConstructionInfo{
  WheelInfoConstructionInfo{chassis_connection_cs:connection,
   wheel_direction_cs:direction,wheel_axle_cs:axle,
   suspension_rest_length:rest_length,
   max_suspension_travel_cm:self.max_suspension_travel_cm,wheel_radius:radius,
   suspension_stiffness:self.suspension_stiffness,
   wheels_damping_compression:self.suspension_compression,
   wheels_damping_relaxation:self.suspension_damping,
   friction_slip:self.friction_slip,
   max_suspension_force:self.max_suspension_force,is_front_wheel:is_front}}
}
/// btRaycastVehicle state (dynamics step lives in the .cpp port).
#[derive(Clone,Debug)]
pub struct RaycastVehicle{
 pub tuning:VehicleTuning,pub wheels:Vec<WheelInfo>,
 pub chassis_pos:Vec3,pub chassis_rot:Quat,
 pub chassis_linear_velocity:Vec3,pub chassis_angular_velocity:Vec3,
 pub chassis_mass:Scalar,pub pitch_control:Scalar,
 pub right_axis:usize,pub up_axis:usize,pub forward_axis:usize,
 pub user_constraint_type:i32,pub user_constraint_id:i32,
 pub current_speed_km_hour:Scalar}
impl RaycastVehicle{
 pub fn new(tuning:VehicleTuning,chassis_mass:Scalar)->Self{Self{
  tuning,wheels:Vec::new(),chassis_pos:Vec3::ZERO,chassis_rot:Quat::default(),
  chassis_linear_velocity:Vec3::ZERO,chassis_angular_velocity:Vec3::ZERO,
  chassis_mass,pitch_control:0.0,right_axis:0,up_axis:1,forward_axis:2,
  user_constraint_type:0,user_constraint_id:0,current_speed_km_hour:0.0}}
 pub fn set_coordinate_system(&mut self,right:usize,up:usize,forward:usize){
  self.right_axis=right%3;self.up_axis=up%3;self.forward_axis=forward%3;}
 pub fn add_wheel(&mut self,connection:Vec3,direction:Vec3,axle:Vec3,
   rest_length:Scalar,radius:Scalar,is_front:bool)->usize{
  let ci=self.tuning.wheel_construction(connection,direction,axle,
   rest_length,radius,is_front);
  self.wheels.push(WheelInfo::new(ci));self.wheels.len()-1}
 pub fn num_wheels(&self)->usize{self.wheels.len()}
 pub fn wheel_info(&self,i:usize)->Option<&WheelInfo>{self.wheels.get(i)}
 pub fn wheel_info_mut(&mut self,i:usize)->Option<&mut WheelInfo>{self.wheels.get_mut(i)}
 pub fn set_steering_value(&mut self,steering:Scalar,wheel:usize){
  if let Some(w)=self.wheels.get_mut(wheel){w.steering=steering;}}
 pub fn get_steering_value(&self,wheel:usize)->Scalar{
  self.wheels.get(wheel).map(|w|w.steering).unwrap_or(0.0)}
 pub fn apply_engine_force(&mut self,force:Scalar,wheel:usize){
  if let Some(w)=self.wheels.get_mut(wheel){w.engine_force=force;}}
 pub fn set_brake(&mut self,brake:Scalar,wheel:usize){
  if let Some(w)=self.wheels.get_mut(wheel){w.brake=brake;}}
 pub fn set_pitch_control(&mut self,pitch:Scalar){self.pitch_control=pitch;}
 pub fn forward_vector(&self)->Vec3{
  self.chassis_rot.rotate(Vec3::axis(self.forward_axis))}
 pub fn right_vector(&self)->Vec3{
  self.chassis_rot.rotate(Vec3::axis(self.right_axis))}
 pub fn up_vector(&self)->Vec3{self.chassis_rot.rotate(Vec3::axis(self.up_axis))}
 pub fn update_current_speed(&mut self){
  self.current_speed_km_hour=
   self.chassis_linear_velocity.dot(self.forward_vector())*3.6;}
 pub fn reset_suspension(&mut self){for w in &mut self.wheels{
  w.raycast_info.suspension_length=w.suspension_rest_length1;
  w.suspension_force=0.0;w.wheels_suspension_force=0.0;w.skid_info=1.0;}}
 /// Wheel world transform from chassis pose, suspension and steering/spin.
 pub fn update_wheel_transform(&mut self,wheel:usize){
  let (pos,rot)={
   let w=&self.wheels[wheel];
   let hard=self.chassis_pos+self.chassis_rot.rotate(w.chassis_connection_point_cs);
   let dir=self.chassis_rot.rotate(w.wheel_direction_cs);
   let center=hard+dir*w.raycast_info.suspension_length;
   let steer=Quat::axis_angle(Vec3::axis(self.up_axis),w.steering);
   let spin=Quat::axis_angle(w.wheel_axle_cs,w.rotation);
   (center,self.chassis_rot.mul(steer).mul(spin))};
  self.wheels[wheel].world_transform_pos=pos;
  self.wheels[wheel].world_transform_rot=rot;}
 pub fn update_wheel_transforms_ws(&mut self){
  for i in 0..self.wheels.len(){self.update_wheel_transform(i);}}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn vehicle_wheels_and_steering(){
  let mut v=RaycastVehicle::new(VehicleTuning::default(),800.0);
  v.add_wheel(Vec3::new(0.8,0.0,1.2),Vec3::new(0.0,-1.0,0.0),
   Vec3::new(-1.0,0.0,0.0),0.6,0.35,true);
  v.set_steering_value(0.3,0);v.apply_engine_force(1000.0,0);v.set_brake(10.0,0);
  assert_eq!(v.num_wheels(),1);assert_eq!(v.get_steering_value(0),0.3);
  v.chassis_linear_velocity=Vec3::new(0.0,0.0,10.0);v.update_current_speed();
  assert!((v.current_speed_km_hour-36.0).abs()<1e-9);}
}
