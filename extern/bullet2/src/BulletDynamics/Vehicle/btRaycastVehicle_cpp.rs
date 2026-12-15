//! Rust port of `extern/bullet2/src/BulletDynamics/Vehicle/btRaycastVehicle.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans and contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Vehicle/btRaycastVehicle.cpp";
pub const ORIGINAL_LINES: u32 = 708;
pub const STATUS: &str = "written-partial: btRigidBody impulse plumbing, debug draw and closest-ray callback against collision world omitted (raycaster trait + plane raycaster provided); suspension, rolling/lateral friction, steering and vehicle integration implemented";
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

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct RaycastHit{pub point:Vec3,pub normal:Vec3,pub fraction:Scalar,
 pub object:Option<u64>}
pub trait VehicleRaycaster{
 fn cast_ray(&self,from:Vec3,to:Vec3)->Option<RaycastHit>;}
#[derive(Clone,Debug,Default)]
pub struct PlaneRaycaster{pub planes:Vec<(Vec3,Scalar,u64)>}
impl VehicleRaycaster for PlaneRaycaster{
 fn cast_ray(&self,from:Vec3,to:Vec3)->Option<RaycastHit>{
  let dir=to-from;let len=dir.length();if len<1e-12{return None;}
  let d=dir*(1.0/len);let mut best:Option<RaycastHit>=None;
  for &(n,dist,id) in &self.planes{let denom=n.dot(d);
   if denom.abs()<1e-12{continue;}
   let t=(dist-n.dot(from))/denom;
   if t>=0.0&&t<=len&&(best.is_none()||t/len<best.unwrap().fraction){
    best=Some(RaycastHit{point:from+d*t,normal:n,fraction:t/len,
     object:Some(id)});}}
  best}}
#[derive(Clone,Debug)]
pub struct RaycastVehicleDynamics{
 pub wheels:Vec<WheelInfo>,pub chassis_pos:Vec3,pub chassis_rot:Quat,
 pub linear_velocity:Vec3,pub angular_velocity:Vec3,pub mass:Scalar,
 pub inertia:Vec3,pub gravity:Vec3,pub pitch_control:Scalar,
 pub forward_axis:usize,pub up_axis:usize,pub right_axis:usize}
impl RaycastVehicleDynamics{
 pub fn new(mass:Scalar,inertia:Vec3)->Self{Self{wheels:Vec::new(),
  chassis_pos:Vec3::ZERO,chassis_rot:Quat::default(),
  linear_velocity:Vec3::ZERO,angular_velocity:Vec3::ZERO,mass,inertia,
  gravity:Vec3::new(0.0,-9.81,0.0),pitch_control:0.0,
  forward_axis:2,up_axis:1,right_axis:0}}
 pub fn forward(&self)->Vec3{self.chassis_rot.rotate(Vec3::axis(self.forward_axis))}
 pub fn velocity_at_point(&self,p:Vec3)->Vec3{
  self.linear_velocity+self.angular_velocity.cross(p-self.chassis_pos)}
 fn apply_impulse(&mut self,impulse:Vec3,rel_pos:Vec3){
  if self.mass<=0.0{return;}
  self.linear_velocity+=impulse*(1.0/self.mass);
  let torque=rel_pos.cross(impulse);
  let local=self.chassis_rot.conjugate().rotate(torque);
  let dw=Vec3::new(local.x/self.inertia.x.max(1e-6),
    local.y/self.inertia.y.max(1e-6),local.z/self.inertia.z.max(1e-6));
  self.angular_velocity+=self.chassis_rot.rotate(dw);}
 /// rayCast per wheel: suspension ray from hard point along wheel direction.
 pub fn ray_cast_wheels(&mut self,raycaster:&dyn VehicleRaycaster){
  for i in 0..self.wheels.len(){
   let (hard,dir,rest,radius,travel)={
    let w=&self.wheels[i];
    (self.chassis_pos+self.chassis_rot.rotate(w.chassis_connection_point_cs),
     self.chassis_rot.rotate(w.wheel_direction_cs),
     w.suspension_rest_length1,w.wheels_radius,w.max_suspension_travel())};
   let max_len=rest+travel+radius;
   let hit=raycaster.cast_ray(hard,hard+dir*max_len);
   let w=&mut self.wheels[i];
   w.raycast_info.hard_point_ws=hard;
   w.raycast_info.wheel_direction_ws=dir;
   match hit{Some(h)=>{
     let dist=h.fraction*max_len;
     w.raycast_info.is_in_contact=true;
     w.raycast_info.contact_point_ws=h.point;
     w.raycast_info.contact_normal_ws=h.normal;
     w.raycast_info.ground_object=h.object;
     w.raycast_info.suspension_length=(dist-radius).clamp(0.0,rest+travel);
     let denom=dir.dot(h.normal);
     w.clipped_inv_contact_dot_suspension=
      if denom.abs()>1e-6{(1.0/denom).clamp(-10.0,10.0)}else{10.0};}
    None=>{w.raycast_info.is_in_contact=false;
     w.raycast_info.suspension_length=rest+travel;
     w.raycast_info.ground_object=None;}}}}
 /// updateSuspension: spring/damper forces along contact normal.
 pub fn update_suspension(&mut self,dt:Scalar){
  let mut impulses:Vec<(Vec3,Vec3)>=Vec::new();
  for i in 0..self.wheels.len(){
   let (rel_vel,contact)={
    let w=&self.wheels[i];
    let v=self.velocity_at_point(w.raycast_info.hard_point_ws);
    (v.dot(w.raycast_info.wheel_direction_ws),w.raycast_info.contact_point_ws)};
   let w=&mut self.wheels[i];
   w.suspension_relative_velocity=rel_vel;
   let force=w.compute_suspension_force(self.mass);
   if force>0.0{
    let normal=w.raycast_info.contact_normal_ws;
    let rel=contact-self.chassis_pos;
    // Roll influence damps lateral torque from suspension.
    let rel_damped=Vec3::new(rel.x,rel.y*w.roll_influence.max(0.0),rel.z);
    impulses.push((normal*(force*dt),rel_damped));}}
  for (imp,rel) in impulses{self.apply_impulse(imp,rel);}}
 /// calcRollingFriction: engine/brake/rolling resistance along wheel forward.
 pub fn calc_rolling_friction(&self,wheel:&WheelInfo,dt:Scalar)->Scalar{
  if !wheel.raycast_info.is_in_contact{return 0.0;}
  let contact_vel=self.velocity_at_point(wheel.raycast_info.contact_point_ws);
  let fwd=self.wheel_forward(wheel);
  let forward_speed=contact_vel.dot(fwd);
  let mut impulse=wheel.engine_force*dt;
  if wheel.brake>0.0{
   let brake_impulse=wheel.brake*dt;
   impulse-=forward_speed.signum()*brake_impulse.min(
     forward_speed.abs()*self.mass/self.wheels.len().max(1) as Scalar);}
  // Rolling resistance proportional to suspension load.
  impulse-=forward_speed.signum()*0.01*wheel.suspension_force*dt;
  impulse}
 pub fn wheel_forward(&self,wheel:&WheelInfo)->Vec3{
  let steer=Quat::axis_angle(Vec3::axis(self.up_axis),wheel.steering);
  self.chassis_rot.mul(steer).rotate(Vec3::axis(self.forward_axis))}
 pub fn wheel_side(&self,wheel:&WheelInfo)->Vec3{
  let steer=Quat::axis_angle(Vec3::axis(self.up_axis),wheel.steering);
  self.chassis_rot.mul(steer).rotate(Vec3::axis(self.right_axis))}
 /// updateFriction: lateral grip impulse with skid factor, plus rolling.
 pub fn update_friction(&mut self,dt:Scalar){
  let mut impulses:Vec<(Vec3,Vec3)>=Vec::new();
  for i in 0..self.wheels.len(){
   if !self.wheels[i].raycast_info.is_in_contact{
    self.wheels[i].skid_info=1.0;continue;}
   let (side,fwd,contact,slip,load)={
    let w=&self.wheels[i];
    (self.wheel_side(w),self.wheel_forward(w),
     w.raycast_info.contact_point_ws,w.friction_slip,w.suspension_force)};
   let vel=self.velocity_at_point(contact);
   let lateral_speed=vel.dot(side);
   let max_impulse=slip*load*dt;
   let lateral=(-lateral_speed*self.mass/self.wheels.len().max(1) as Scalar)
     .clamp(-max_impulse,max_impulse);
   self.wheels[i].skid_info=if max_impulse>1e-9{
     (1.0-(lateral.abs()/max_impulse)).clamp(0.0,1.0)}else{1.0};
   let rolling=self.calc_rolling_friction(&self.wheels[i].clone(),dt);
   impulses.push((side*lateral+fwd*rolling,contact-self.chassis_pos));}
  for (imp,rel) in impulses{self.apply_impulse(imp,rel);}}
 /// updateVehicle: full step (raycast, suspension, friction, integrate).
 pub fn update_vehicle(&mut self,dt:Scalar,raycaster:&dyn VehicleRaycaster){
  if dt<=0.0{return;}
  self.linear_velocity+=self.gravity*dt;
  if self.pitch_control!=0.0{
   let side=self.chassis_rot.rotate(Vec3::axis(self.right_axis));
   self.angular_velocity+=side*(self.pitch_control*dt);}
  self.ray_cast_wheels(raycaster);
  self.update_suspension(dt);
  self.update_friction(dt);
  self.chassis_pos+=self.linear_velocity*dt;
  let w=self.angular_velocity;let ang=w.length()*dt;
  if ang>1e-12{self.chassis_rot=Quat::axis_angle(w,ang).mul(self.chassis_rot);}
  let speed=self.linear_velocity.dot(self.forward());
  for wheel in &mut self.wheels{wheel.update_wheel(speed,dt);}}
 pub fn current_speed_km_hour(&self)->Scalar{
  self.linear_velocity.dot(self.forward())*3.6}
 pub fn reset_suspension(&mut self){for w in &mut self.wheels{
  w.raycast_info.suspension_length=w.suspension_rest_length1;
  w.suspension_force=0.0;w.skid_info=1.0;}}
}
#[cfg(test)]
mod tests{use super::*;
 fn vehicle_on_ground()->(RaycastVehicleDynamics,PlaneRaycaster){
  let mut v=RaycastVehicleDynamics::new(800.0,Vec3::new(500.0,800.0,300.0));
  v.chassis_pos=Vec3::new(0.0,0.9,0.0);
  for (x,z,front) in [(-0.8,1.2,true),(0.8,1.2,true),(-0.8,-1.2,false),(0.8,-1.2,false)]{
   let mut ci=WheelInfoConstructionInfo::default();
   ci.chassis_connection_cs=Vec3::new(x,0.0,z);ci.wheel_radius=0.35;
   ci.is_front_wheel=front;v.wheels.push(WheelInfo::new(ci));}
  let mut r=PlaneRaycaster::default();r.planes.push((Vec3::axis(1),0.0,1));
  (v,r)}
 #[test]fn vehicle_rests_on_suspension(){let (mut v,r)=vehicle_on_ground();
  for _ in 0..120{v.update_vehicle(1.0/60.0,&r);}
  assert!(v.wheels.iter().all(|w|w.raycast_info.is_in_contact));
  assert!(v.chassis_pos.y>0.3&&v.chassis_pos.y<1.2);}
 #[test]fn engine_force_moves_vehicle(){let (mut v,r)=vehicle_on_ground();
  for w in &mut v.wheels{w.engine_force=2000.0;}
  for _ in 0..120{v.update_vehicle(1.0/60.0,&r);}
  assert!(v.current_speed_km_hour()>1.0);}
}
