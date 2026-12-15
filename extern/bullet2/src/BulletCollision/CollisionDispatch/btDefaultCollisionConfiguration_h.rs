//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btDefaultCollisionConfiguration.h` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btDefaultCollisionConfiguration.h";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written";

/// btBroadphaseProxy::ShapeTypes (values match upstream exactly).
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
#[repr(i32)]
pub enum ShapeType{
 Box=0,Triangle=1,Tetrahedral=2,ConvexTriangleMesh=3,ConvexHull=4,ConvexPointCloud=5,
 CustomPolyhedral=6,ImplicitConvexStart=7,Sphere=8,MultiSphere=9,Capsule=10,Cone=11,Convex=12,
 Cylinder=13,UniformScaling=14,MinkowskiSum=15,MinkowskiDifference=16,Box2d=17,Convex2d=18,
 CustomConvex=19,ConcaveStart=20,TriangleMesh=21,ScaledTriangleMesh=22,FastConcaveMesh=23,
 Terrain=24,GImpact=25,MultimaterialTriangleMesh=26,Empty=27,StaticPlane=28,CustomConcave=29,
 ConcaveEnd=30,Compound=31,SoftBody=32,HfFluid=33,HfFluidBuoyantConvex=34,Invalid=35,MaxBroadphase=36,
}
impl ShapeType{
 pub fn from_i32(v:i32)->Self{match v{0=>Self::Box,1=>Self::Triangle,2=>Self::Tetrahedral,3=>Self::ConvexTriangleMesh,
  4=>Self::ConvexHull,5=>Self::ConvexPointCloud,6=>Self::CustomPolyhedral,7=>Self::ImplicitConvexStart,8=>Self::Sphere,
  9=>Self::MultiSphere,10=>Self::Capsule,11=>Self::Cone,12=>Self::Convex,13=>Self::Cylinder,14=>Self::UniformScaling,
  15=>Self::MinkowskiSum,16=>Self::MinkowskiDifference,17=>Self::Box2d,18=>Self::Convex2d,19=>Self::CustomConvex,
  20=>Self::ConcaveStart,21=>Self::TriangleMesh,22=>Self::ScaledTriangleMesh,23=>Self::FastConcaveMesh,24=>Self::Terrain,
  25=>Self::GImpact,26=>Self::MultimaterialTriangleMesh,27=>Self::Empty,28=>Self::StaticPlane,29=>Self::CustomConcave,
  30=>Self::ConcaveEnd,31=>Self::Compound,32=>Self::SoftBody,33=>Self::HfFluid,34=>Self::HfFluidBuoyantConvex,
  35=>Self::Invalid,_=>Self::MaxBroadphase}}
 pub fn is_convex(self)->bool{(self as i32)<(ShapeType::ConcaveStart as i32)}
 pub fn is_concave(self)->bool{let v=self as i32;v>(ShapeType::ConcaveStart as i32)&&v<(ShapeType::ConcaveEnd as i32)}
 pub fn is_compound(self)->bool{self==ShapeType::Compound}
 pub fn is_soft_body(self)->bool{self==ShapeType::SoftBody}
 pub fn is_infinite(self)->bool{self==ShapeType::StaticPlane}
 pub fn is_convex_2d(self)->bool{matches!(self,ShapeType::Box2d|ShapeType::Convex2d)}
}

/// btDefaultCollisionConstructionInfo.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct DefaultCollisionConstructionInfo{
 pub default_max_persistent_manifold_pool_size:usize,
 pub default_max_collision_algorithm_pool_size:usize,
 pub default_stack_allocator_size:usize,
 pub use_spu:bool,
}
impl Default for DefaultCollisionConstructionInfo{
 fn default()->Self{Self{default_max_persistent_manifold_pool_size:4096,default_max_collision_algorithm_pool_size:4096,default_stack_allocator_size:0,use_spu:false}}}
/// btDefaultCollisionConfiguration: owns the create-function table shape.
#[derive(Clone,Debug)]
pub struct DefaultCollisionConfiguration{pub info:DefaultCollisionConstructionInfo,pub convex_convex_create_algo:bool}
impl DefaultCollisionConfiguration{
 pub fn new(info:DefaultCollisionConstructionInfo)->Self{Self{info,convex_convex_create_algo:true}}
 pub fn set_convex_convex_multipoint_iterations(&mut self,_num:usize,_minimum_points:usize){}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn shape_classes(){assert!(ShapeType::Sphere.is_convex());assert!(ShapeType::TriangleMesh.is_concave());
  assert!(ShapeType::StaticPlane.is_infinite());assert!(ShapeType::Compound.is_compound());
  assert_eq!(ShapeType::from_i32(8),ShapeType::Sphere);}}
