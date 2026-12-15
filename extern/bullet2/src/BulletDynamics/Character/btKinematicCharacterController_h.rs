//! Rust port of `extern/bullet2/src/BulletDynamics/Character/btKinematicCharacterController.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Character/btKinematicCharacterController.h";
pub const ORIGINAL_LINES: u32 = 200;
pub const STATUS: &str = "written-partial: ghost-object/manifold member types represented by collision_object id; step algorithm in _cpp module";
pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)} pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn with_axis(mut self,i:usize,v:Scalar)->Self{match i{0=>self.x=v,1=>self.y=v,_=>self.z=v}self}}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
pub fn clamp(v:Scalar,lo:Scalar,hi:Scalar)->Scalar{v.max(lo).min(hi)}

#[derive(Clone,Debug,PartialEq)]
pub struct KinematicCharacterController{
 pub up_axis:i32,pub walk_direction:Vec3,pub velocity_for_time_interval:Vec3,
 pub velocity_time_interval:Scalar,pub vertical_velocity:Scalar,
 pub vertical_offset:Scalar,pub fall_speed:Scalar,pub jump_speed:Scalar,
 pub max_jump_height:Scalar,pub max_slope_radians:Scalar,
 pub max_slope_cosine:Scalar,pub gravity:Scalar,pub turn_angle:Scalar,
 pub step_height:Scalar,pub added_margin:Scalar,pub current_position:Vec3,
 pub target_position:Vec3,pub touching_contact:bool,pub on_ground_flag:bool,
 pub was_on_ground:bool,pub use_ghost_sweep_test:bool,
 pub use_walk_direction:bool,pub interpolate_up:bool,
 pub max_penetration_recovery_iterations:u32,pub collision_object:u64,
 pub jump_axis:Vec3,pub normalized_direction:Vec3}
impl Default for KinematicCharacterController{fn default()->Self{Self::new(0,0.35,1)}}
impl KinematicCharacterController{
 pub fn new(collision_object:u64,step_height:Scalar,up_axis:i32)->Self{Self{
  up_axis,walk_direction:Vec3::ZERO,velocity_for_time_interval:Vec3::ZERO,
  velocity_time_interval:0.0,vertical_velocity:0.0,vertical_offset:0.0,
  fall_speed:55.0,jump_speed:10.0,max_jump_height:0.0,
  max_slope_radians:std::f64::consts::FRAC_PI_4,
  max_slope_cosine:std::f64::consts::FRAC_PI_4.cos(),gravity:29.4,
  turn_angle:0.0,step_height,added_margin:0.02,
  current_position:Vec3::ZERO,target_position:Vec3::ZERO,
  touching_contact:false,on_ground_flag:false,was_on_ground:false,
  use_ghost_sweep_test:true,use_walk_direction:false,interpolate_up:true,
  max_penetration_recovery_iterations:4,collision_object,
  jump_axis:Vec3::ZERO,normalized_direction:Vec3::ZERO}}
 pub fn up(&self)->Vec3{match self.up_axis{0=>Vec3::new(1.0,0.0,0.0),
  2=>Vec3::new(0.0,0.0,1.0),_=>Vec3::new(0.0,1.0,0.0)}}
 pub fn set_up_axis(&mut self,axis:i32){if (0..=2).contains(&axis){self.up_axis=axis;}}
 pub fn set_walk_direction(&mut self,dir:Vec3){self.walk_direction=dir;
  self.use_walk_direction=true;
  self.normalized_direction=dir.normalized();}
 pub fn set_velocity_for_time_interval(&mut self,v:Vec3,t:Scalar){
  self.velocity_for_time_interval=v;self.velocity_time_interval=t.max(0.0);
  self.use_walk_direction=false;}
 pub fn set_fall_speed(&mut self,s:Scalar){self.fall_speed=s.max(0.0);}
 pub fn set_jump_speed(&mut self,s:Scalar){self.jump_speed=s.max(0.0);}
 pub fn set_max_jump_height(&mut self,h:Scalar){self.max_jump_height=h.max(0.0);}
 pub fn set_max_slope(&mut self,radians:Scalar){
  self.max_slope_radians=radians;self.max_slope_cosine=radians.cos();}
 pub fn set_gravity(&mut self,g:Scalar){self.gravity=g;}
 pub fn set_step_height(&mut self,h:Scalar){self.step_height=h.max(0.0);}
 pub fn set_use_ghost_sweep_test(&mut self,u:bool){self.use_ghost_sweep_test=u;}
 pub fn on_ground(&self)->bool{self.on_ground_flag}
 pub fn can_jump(&self)->bool{self.on_ground_flag}
 pub fn warp(&mut self,origin:Vec3){self.current_position=origin;
  self.target_position=origin;self.vertical_velocity=0.0;}
 pub fn reset(&mut self){self.vertical_velocity=0.0;self.vertical_offset=0.0;
  self.touching_contact=false;self.on_ground_flag=false;
  self.was_on_ground=false;}
 /// A contact normal is walkable when within max slope of up.
 pub fn is_walkable(&self,normal:Vec3)->bool{
  normal.normalized().dot(self.up())>=self.max_slope_cosine}}

#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults_and_slope(){let c=KinematicCharacterController::default();
  assert_eq!(c.up_axis,1);assert!(c.is_walkable(Vec3::new(0.0,1.0,0.0)));
  assert!(!c.is_walkable(Vec3::new(1.0,0.0,0.0)));}
 #[test]fn warp_and_reset(){let mut c=KinematicCharacterController::default();
  c.warp(Vec3::new(1.0,2.0,3.0));assert_eq!(c.current_position.y,2.0);
  c.vertical_velocity=5.0;c.reset();assert_eq!(c.vertical_velocity,0.0);}}
