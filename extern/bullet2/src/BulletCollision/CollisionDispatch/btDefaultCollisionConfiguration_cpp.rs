//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btDefaultCollisionConfiguration.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btDefaultCollisionConfiguration.cpp";
pub const ORIGINAL_LINES: u32 = 362;
pub const STATUS: &str = "written-partial: pool allocator construction (btPoolAllocator/btStackAlloc) unported; full create-function dispatch matrix selection ported";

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

/// Which collision algorithm the default configuration creates for a pair,
/// mirroring the btCollisionCreateFunc table built in the constructor.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AlgorithmKind{
 Empty,SphereSphere,SphereBox,BoxBox,ConvexConvex,ConvexPlane,ConvexConcave,
 Compound,CompoundCompound,Convex2dConvex2d,Box2dBox2d,SphereTriangle,Activating,
}
/// Returns (kind, swapped): swapped means the create func exchanges A/B, as
/// upstream registers SwappedCreateFunc entries for asymmetric pairs.
pub fn create_function(a:ShapeType,b:ShapeType)->(AlgorithmKind,bool){
 use ShapeType as S;use AlgorithmKind as K;
 if a==S::Empty||b==S::Empty{return (K::Empty,false);}
 if a==S::Compound&&b==S::Compound{return (K::CompoundCompound,false);}
 if a==S::Compound{return (K::Compound,false);}
 if b==S::Compound{return (K::Compound,true);}
 if a==S::StaticPlane&&b.is_convex(){return (K::ConvexPlane,true);}
 if b==S::StaticPlane&&a.is_convex(){return (K::ConvexPlane,false);}
 if a==S::Sphere&&b==S::Sphere{return (K::SphereSphere,false);}
 if a==S::Sphere&&b==S::Box{return (K::SphereBox,false);}
 if a==S::Box&&b==S::Sphere{return (K::SphereBox,true);}
 if a==S::Box&&b==S::Box{return (K::BoxBox,false);}
 if a==S::Sphere&&b==S::Triangle{return (K::SphereTriangle,false);}
 if a==S::Triangle&&b==S::Sphere{return (K::SphereTriangle,true);}
 if a==S::Box2d&&b==S::Box2d{return (K::Box2dBox2d,false);}
 if a.is_convex_2d()&&b.is_convex_2d(){return (K::Convex2dConvex2d,false);}
 if a.is_convex()&&b.is_concave(){return (K::ConvexConcave,false);}
 if a.is_concave()&&b.is_convex(){return (K::ConvexConcave,true);}
 if a.is_convex()&&b.is_convex(){return (K::ConvexConvex,false);}
 (K::Empty,false)}
/// The whole MAX_BROADPHASE_COLLISION_TYPES x itself table, as constructed.
pub fn dispatch_table()->Vec<Vec<(AlgorithmKind,bool)>>{
 (0..36).map(|i|(0..36).map(|j|create_function(ShapeType::from_i32(i),ShapeType::from_i32(j))).collect()).collect()}
#[cfg(test)]mod tests{use super::*;
 #[test]fn matrix_entries(){
  assert_eq!(create_function(ShapeType::Sphere,ShapeType::Box),(AlgorithmKind::SphereBox,false));
  assert_eq!(create_function(ShapeType::Box,ShapeType::Sphere),(AlgorithmKind::SphereBox,true));
  assert_eq!(create_function(ShapeType::Capsule,ShapeType::TriangleMesh),(AlgorithmKind::ConvexConcave,false));
  assert_eq!(create_function(ShapeType::TriangleMesh,ShapeType::Capsule),(AlgorithmKind::ConvexConcave,true));
  assert_eq!(create_function(ShapeType::Compound,ShapeType::Sphere),(AlgorithmKind::Compound,false));
  assert_eq!(create_function(ShapeType::Sphere,ShapeType::Compound),(AlgorithmKind::Compound,true));
  assert_eq!(create_function(ShapeType::StaticPlane,ShapeType::Sphere),(AlgorithmKind::ConvexPlane,true));
  assert_eq!(dispatch_table().len(),36);}}
