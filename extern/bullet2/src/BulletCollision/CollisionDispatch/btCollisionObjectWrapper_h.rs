//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionObjectWrapper.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionObjectWrapper.h";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

pub type Vec3=[f32;3];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BtTransform{pub origin:Vec3,pub basis:[[f32;3];3]}
impl BtTransform{
 pub fn identity()->Self{Self{origin:[0.0;3],
   basis:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]}}
 pub fn from_origin(origin:Vec3)->Self{Self{origin,..Self::identity()}}
 pub fn transform_point(&self,p:Vec3)->Vec3{
   [self.origin[0]+self.basis[0][0]*p[0]+self.basis[0][1]*p[1]+self.basis[0][2]*p[2],
    self.origin[1]+self.basis[1][0]*p[0]+self.basis[1][1]*p[1]+self.basis[1][2]*p[2],
    self.origin[2]+self.basis[2][0]*p[0]+self.basis[2][1]*p[1]+self.basis[2][2]*p[2]]}
 pub fn inverse_transform_point(&self,p:Vec3)->Vec3{
   let d=[p[0]-self.origin[0],p[1]-self.origin[1],p[2]-self.origin[2]];
   [self.basis[0][0]*d[0]+self.basis[1][0]*d[1]+self.basis[2][0]*d[2],
    self.basis[0][1]*d[0]+self.basis[1][1]*d[1]+self.basis[2][1]*d[2],
    self.basis[0][2]*d[0]+self.basis[1][2]*d[1]+self.basis[2][2]*d[2]]}
}
/// btCollisionObjectWrapper: stack-only view of (sub)shape + object +
/// world transform, with parent chain for compound shapes.
#[derive(Clone,Debug)]
pub struct BtCollisionObjectWrapper{
  pub parent:Option<Box<BtCollisionObjectWrapper>>,
  pub shape:i64,pub collision_object:i64,
  pub world_transform:BtTransform,
  pub pre_transform:Option<BtTransform>,
  pub part_id:i32,pub index:i32}
impl BtCollisionObjectWrapper{
 pub fn new(parent:Option<Box<Self>>,shape:i64,object:i64,
     world:BtTransform,part_id:i32,index:i32)->Self{
   Self{parent,shape,collision_object:object,world_transform:world,
     pre_transform:None,part_id,index}}
 pub fn with_pre_transform(parent:Option<Box<Self>>,shape:i64,object:i64,
     world:BtTransform,pre:BtTransform,part_id:i32,index:i32)->Self{
   Self{parent,shape,collision_object:object,world_transform:world,
     pre_transform:Some(pre),part_id,index}}
 pub fn get_world_transform(&self)->&BtTransform{&self.world_transform}
 pub fn get_collision_object(&self)->i64{self.collision_object}
 pub fn get_collision_shape(&self)->i64{self.shape}
 pub fn depth(&self)->usize{
   1+self.parent.as_ref().map(|p|p.depth()).unwrap_or(0)}
 pub fn root_object(&self)->i64{
   match &self.parent{Some(p)=>p.root_object(),None=>self.collision_object}}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn wrapper_chain(){
   let parent=BtCollisionObjectWrapper::new(None,10,100,
     BtTransform::from_origin([1.0,0.0,0.0]),-1,-1);
   let child=BtCollisionObjectWrapper::new(Some(Box::new(parent)),11,100,
     BtTransform::identity(),0,3);
   assert_eq!(child.depth(),2);assert_eq!(child.root_object(),100);
   assert_eq!(child.get_world_transform().transform_point([1.0,2.0,3.0]),
     [1.0,2.0,3.0]);}}
