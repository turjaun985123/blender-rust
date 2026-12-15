//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionObject.cpp` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionObject.cpp";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written-partial: serialize/serializeSingleObject binary chunk writing reduced to a data record; constructor defaults and activation bodies ported";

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

/// Serialization record (btCollisionObjectFloatData analogue).
#[derive(Clone,Debug)]
pub struct BtCollisionObjectData{
  pub world_transform:BtTransform,pub interpolation_world_transform:BtTransform,
  pub interpolation_linear_velocity:Vec3,
  pub interpolation_angular_velocity:Vec3,
  pub anisotropic_friction:Vec3,pub has_anisotropic_friction:i32,
  pub contact_processing_threshold:f32,
  pub collision_flags:i32,pub island_tag1:i32,pub companion_id:i32,
  pub activation_state1:i32,pub deactivation_time:f32,
  pub friction:f32,pub rolling_friction:f32,pub spinning_friction:f32,
  pub restitution:f32,pub internal_type:i32,
  pub user_object_type:i32,pub user_index:i32,pub user_index2:i32,
  pub hit_fraction:f32,pub ccd_swept_sphere_radius:f32,
  pub ccd_motion_threshold:f32,pub check_collide_with:bool}
pub struct BtCollisionObjectImpl{
  pub activation_state1:i32,pub deactivation_time:f32,
  pub collision_flags:i32,pub data:BtCollisionObjectData}
impl BtCollisionObjectImpl{
 pub fn new()->Self{
   let data=BtCollisionObjectData{
     world_transform:BtTransform::identity(),
     interpolation_world_transform:BtTransform::identity(),
     interpolation_linear_velocity:[0.0;3],
     interpolation_angular_velocity:[0.0;3],
     anisotropic_friction:[1.0;3],has_anisotropic_friction:0,
     contact_processing_threshold:f32::MAX,
     collision_flags:CollisionFlags::StaticObject as i32,
     island_tag1:-1,companion_id:-1,activation_state1:ACTIVE_TAG,
     deactivation_time:0.0,friction:0.5,rolling_friction:0.0,
     spinning_friction:0.0,restitution:0.0,
     internal_type:CollisionObjectTypes::CollisionObject as i32,
     user_object_type:0,user_index:-1,user_index2:-1,hit_fraction:1.0,
     ccd_swept_sphere_radius:0.0,ccd_motion_threshold:0.0,
     check_collide_with:false};
   Self{activation_state1:ACTIVE_TAG,deactivation_time:0.0,
     collision_flags:data.collision_flags,data}}
 pub fn set_activation_state(&mut self,new_state:i32){
   if self.activation_state1!=DISABLE_DEACTIVATION
     &&self.activation_state1!=DISABLE_SIMULATION{
     self.activation_state1=new_state;}}
 pub fn force_activation_state(&mut self,new_state:i32){
   self.activation_state1=new_state;}
 pub fn activate(&mut self,force_activation:bool){
   if force_activation||self.collision_flags
       &((CollisionFlags::StaticObject as i32)
         |(CollisionFlags::KinematicObject as i32))==0{
     self.set_activation_state(ACTIVE_TAG);self.deactivation_time=0.0;}}
 pub fn serialize(&self)->BtCollisionObjectData{
   let mut d=self.data.clone();
   d.activation_state1=self.activation_state1;
   d.deactivation_time=self.deactivation_time;
   d.collision_flags=self.collision_flags;d}
 pub fn serialize_single_object(&self)->BtCollisionObjectData{self.serialize()}
}
impl Default for BtCollisionObjectImpl{fn default()->Self{Self::new()}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn ctor_defaults(){let o=BtCollisionObjectImpl::new();
   assert_eq!(o.activation_state1,ACTIVE_TAG);
   assert_eq!(o.serialize().friction,0.5);}}
