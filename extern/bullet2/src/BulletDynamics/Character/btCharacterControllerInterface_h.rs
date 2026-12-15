//! Rust port of `extern/bullet2/src/BulletDynamics/Character/btCharacterControllerInterface.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Character/btCharacterControllerInterface.h";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";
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

/// btCharacterControllerInterface: an action that moves a kinematic
/// character through the world each step.
pub trait CharacterController{
 fn update_action(&mut self,dt:Scalar);
 fn debug_draw(&self)->Vec<(Vec3,Vec3)>{Vec::new()}
 fn set_walk_direction(&mut self,dir:Vec3);
 fn set_velocity_for_time_interval(&mut self,velocity:Vec3,time_interval:Scalar);
 fn reset(&mut self);
 fn warp(&mut self,origin:Vec3);
 fn pre_step(&mut self,dt:Scalar);
 fn player_step(&mut self,dt:Scalar);
 fn can_jump(&self)->bool;
 fn jump(&mut self);
 fn on_ground(&self)->bool;
 fn set_up_axis(&mut self,axis:i32);
 fn set_use_ghost_sweep_test(&mut self,use_ghost:bool);
 fn set_fall_speed(&mut self,speed:Scalar);
 fn set_jump_speed(&mut self,speed:Scalar);
 fn set_max_jump_height(&mut self,height:Scalar);
 fn set_max_slope(&mut self,slope_radians:Scalar);}
/// Shared up-axis helpers: Bullet characters step along one world axis
/// (default Y=1); forward/strafe are the other two.
pub fn up_vector(axis:i32)->Vec3{match axis{0=>Vec3::new(1.0,0.0,0.0),
 2=>Vec3::new(0.0,0.0,1.0),_=>Vec3::new(0.0,1.0,0.0)}}
pub fn is_valid_up_axis(axis:i32)->bool{(0..=2).contains(&axis)}
/// Component of `v` perpendicular to the up axis (ground-plane motion).
pub fn ground_component(v:Vec3,axis:i32)->Vec3{
 let up=up_vector(axis);v-up*v.dot(up)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn up_axes(){assert_eq!(up_vector(1).y,1.0);assert!(is_valid_up_axis(2));
  assert!(!is_valid_up_axis(3));
  assert_eq!(ground_component(Vec3::new(1.0,5.0,2.0),1),Vec3::new(1.0,0.0,2.0));}}
