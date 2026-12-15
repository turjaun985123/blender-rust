//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionObject.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionObject.h";
pub const ORIGINAL_LINES: u32 = 688;
pub const STATUS: &str = "written-partial: btCollisionObjectFloatData/DoubleData serialization struct layouts and custom debug color/material callback pointers reduced to fields; flags, activation, friction/restitution, anisotropic friction, CCD and transform API ported";

pub type Vec3=[f32;3];
pub const ACTIVE_TAG:i32=1;
pub const ISLAND_SLEEPING:i32=2;
pub const WANTS_DEACTIVATION:i32=3;
pub const DISABLE_DEACTIVATION:i32=4;
pub const DISABLE_SIMULATION:i32=5;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CollisionFlags{StaticObject=1,KinematicObject=2,NoContactResponse=4,
  CustomMaterialCallback=8,CharacterObject=16,DisableVisualizeObject=32,
  DisableSpuCollisionProcessing=64,HasContactStiffnessDamping=128,
  HasCustomDebugRenderingColor=256,HasFrictionAnchor=512,
  HasCollisionSoundTrigger=1024}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CollisionObjectTypes{CollisionObject=1,RigidBody=2,GhostObject=4,
  SoftBody=8,HfFluid=16,UserType=32,FeatherstoneLink=64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AnisotropicFrictionFlags{Disabled=0,AnisotropicFriction=1,
  AnisotropicRollingFriction=2}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BtTransform{pub origin:Vec3,pub basis:[[f32;3];3]}
impl BtTransform{
 pub fn identity()->Self{Self{origin:[0.0;3],
   basis:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]}}
 pub fn transform_direction(&self,d:Vec3)->Vec3{
   [self.basis[0][0]*d[0]+self.basis[0][1]*d[1]+self.basis[0][2]*d[2],
    self.basis[1][0]*d[0]+self.basis[1][1]*d[1]+self.basis[1][2]*d[2],
    self.basis[2][0]*d[0]+self.basis[2][1]*d[1]+self.basis[2][2]*d[2]]}
}

/// btCollisionObject: shape reference + world transform + material and
/// activation state shared by rigid/ghost/soft bodies.
#[derive(Clone,Debug)]
pub struct BtCollisionObject{
  pub world_transform:BtTransform,
  pub interpolation_world_transform:BtTransform,
  pub interpolation_linear_velocity:Vec3,
  pub interpolation_angular_velocity:Vec3,
  pub anisotropic_friction:Vec3,
  pub has_anisotropic_friction:i32,
  pub contact_processing_threshold:f32,
  pub broadphase_handle:Option<usize>,
  pub collision_shape:Option<i64>,
  pub root_collision_shape:Option<i64>,
  pub collision_flags:i32,
  pub island_tag1:i32,pub companion_id:i32,
  pub activation_state1:i32,
  pub deactivation_time:f32,
  pub friction:f32,pub rolling_friction:f32,pub spinning_friction:f32,
  pub restitution:f32,
  pub internal_type:i32,
  pub user_object_type:i32,pub user_index:i32,pub user_index2:i32,
  pub hit_fraction:f32,
  pub ccd_swept_sphere_radius:f32,pub ccd_motion_threshold:f32,
  pub check_collide_with:bool,
  pub objects_without_collision_check:Vec<i64>,
  pub custom_debug_color:Option<Vec3>}
impl Default for BtCollisionObject{fn default()->Self{Self::new()}}
impl BtCollisionObject{
 pub fn new()->Self{Self{
   world_transform:BtTransform::identity(),
   interpolation_world_transform:BtTransform::identity(),
   interpolation_linear_velocity:[0.0;3],
   interpolation_angular_velocity:[0.0;3],
   anisotropic_friction:[1.0;3],has_anisotropic_friction:0,
   contact_processing_threshold:f32::MAX,
   broadphase_handle:None,collision_shape:None,root_collision_shape:None,
   collision_flags:CollisionFlags::StaticObject as i32,
   island_tag1:-1,companion_id:-1,activation_state1:ACTIVE_TAG,
   deactivation_time:0.0,friction:0.5,rolling_friction:0.0,
   spinning_friction:0.0,restitution:0.0,
   internal_type:CollisionObjectTypes::CollisionObject as i32,
   user_object_type:0,user_index:-1,user_index2:-1,hit_fraction:1.0,
   ccd_swept_sphere_radius:0.0,ccd_motion_threshold:0.0,
   check_collide_with:false,objects_without_collision_check:Vec::new(),
   custom_debug_color:None}}
 pub fn set_world_transform(&mut self,t:BtTransform){self.world_transform=t;}
 pub fn get_world_transform(&self)->&BtTransform{&self.world_transform}
 pub fn set_collision_shape(&mut self,shape:Option<i64>){
   self.collision_shape=shape;self.root_collision_shape=shape;}
 pub fn get_collision_shape(&self)->Option<i64>{self.collision_shape}
 pub fn get_root_collision_shape(&self)->Option<i64>{self.root_collision_shape}
 pub fn has_contact_response(&self)->bool{
   self.collision_flags&(CollisionFlags::NoContactResponse as i32)==0}
 pub fn is_static_object(&self)->bool{
   self.collision_flags&(CollisionFlags::StaticObject as i32)!=0}
 pub fn is_kinematic_object(&self)->bool{
   self.collision_flags&(CollisionFlags::KinematicObject as i32)!=0}
 pub fn is_static_or_kinematic_object(&self)->bool{
   (self.collision_flags&((CollisionFlags::KinematicObject as i32)
     |(CollisionFlags::StaticObject as i32)))!=0}
 pub fn is_character_object(&self)->bool{
   self.collision_flags&(CollisionFlags::CharacterObject as i32)!=0}
 pub fn set_collision_flags(&mut self,f:i32){self.collision_flags=f;}
 pub fn get_collision_flags(&self)->i32{self.collision_flags}
 pub fn set_activation_state(&mut self,new_state:i32){
   if self.activation_state1!=DISABLE_DEACTIVATION
     &&self.activation_state1!=DISABLE_SIMULATION{
     self.activation_state1=new_state;}}
 pub fn force_activation_state(&mut self,new_state:i32){
   self.activation_state1=new_state;}
 pub fn get_activation_state(&self)->i32{self.activation_state1}
 pub fn activate(&mut self,force_activation:bool){
   if force_activation||self.collision_flags
       &((CollisionFlags::StaticObject as i32)
         |(CollisionFlags::KinematicObject as i32))==0{
     self.set_activation_state(ACTIVE_TAG);self.deactivation_time=0.0;}}
 pub fn is_active(&self)->bool{
   self.activation_state1!=ISLAND_SLEEPING
     &&self.activation_state1!=DISABLE_SIMULATION}
 pub fn set_deactivation_time(&mut self,t:f32){self.deactivation_time=t;}
 pub fn get_deactivation_time(&self)->f32{self.deactivation_time}
 pub fn set_restitution(&mut self,r:f32){self.restitution=r;}
 pub fn set_friction(&mut self,f:f32){self.friction=f;}
 pub fn set_rolling_friction(&mut self,f:f32){self.rolling_friction=f;}
 pub fn set_spinning_friction(&mut self,f:f32){self.spinning_friction=f;}
 pub fn set_anisotropic_friction(&mut self,f:Vec3,flags:i32){
   self.anisotropic_friction=f;self.has_anisotropic_friction=flags;}
 pub fn get_anisotropic_friction(&self)->Vec3{self.anisotropic_friction}
 pub fn has_anisotropic_friction(&self,flags:i32)->bool{
   self.has_anisotropic_friction&flags!=0}
 /// Friction direction scaled in world space (original transforms the
 /// anisotropic friction vector by the world basis).
 pub fn world_anisotropic_friction(&self)->Vec3{
   self.world_transform.transform_direction(self.anisotropic_friction)}
 pub fn set_contact_processing_threshold(&mut self,t:f32){
   self.contact_processing_threshold=t;}
 pub fn get_contact_processing_threshold(&self)->f32{
   self.contact_processing_threshold}
 pub fn set_ccd_motion_threshold(&mut self,t:f32){self.ccd_motion_threshold=t;}
 pub fn get_ccd_motion_threshold(&self)->f32{self.ccd_motion_threshold}
 pub fn set_ccd_swept_sphere_radius(&mut self,r:f32){
   self.ccd_swept_sphere_radius=r;}
 pub fn get_ccd_swept_sphere_radius(&self)->f32{self.ccd_swept_sphere_radius}
 pub fn set_user_index(&mut self,i:i32){self.user_index=i;}
 pub fn set_user_index2(&mut self,i:i32){self.user_index2=i;}
 pub fn set_custom_debug_color(&mut self,c:Vec3){
   self.custom_debug_color=Some(c);
   self.collision_flags|=CollisionFlags::HasCustomDebugRenderingColor as i32;}
 pub fn remove_custom_debug_color(&mut self){
   self.custom_debug_color=None;
   self.collision_flags&=!(CollisionFlags::HasCustomDebugRenderingColor as i32);}
 pub fn set_ignore_collision_check(&mut self,other:i64,ignore:bool){
   if ignore{if !self.objects_without_collision_check.contains(&other){
       self.objects_without_collision_check.push(other);}
     self.check_collide_with=true;}
   else{self.objects_without_collision_check.retain(|o|*o!=other);
     self.check_collide_with=!self.objects_without_collision_check.is_empty();}}
 pub fn check_collide_with_override(&self,other:i64)->bool{
   !self.objects_without_collision_check.contains(&other)}
 pub fn calculate_serialize_buffer_size(&self)->usize{256}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn activation_rules(){let mut o=BtCollisionObject::new();
   assert!(o.is_static_object());
   o.force_activation_state(DISABLE_DEACTIVATION);
   o.set_activation_state(ISLAND_SLEEPING);
   assert_eq!(o.get_activation_state(),DISABLE_DEACTIVATION);
   o.force_activation_state(ACTIVE_TAG);o.activate(false);
   assert!(o.is_active());}
 #[test]fn ignore_check(){let mut o=BtCollisionObject::new();
   o.set_ignore_collision_check(7,true);
   assert!(!o.check_collide_with_override(7));
   o.set_ignore_collision_check(7,false);
   assert!(o.check_collide_with_override(7));}}
