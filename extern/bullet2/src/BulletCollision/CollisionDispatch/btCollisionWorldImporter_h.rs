//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionWorldImporter.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionWorldImporter.h";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written-partial: btBulletSerializedArrays/btStridingMeshInterface data structs and constraint class forward declarations reduced to records; importer API and registries ported";

pub type Vec3=[f32;3];
#[derive(Clone,Debug,PartialEq)]
pub enum ShapeKind{Plane{normal:Vec3,constant:f32},Box{half:Vec3},
  Sphere{radius:f32},CapsuleX{radius:f32,height:f32},
  CapsuleY{radius:f32,height:f32},CapsuleZ{radius:f32,height:f32},
  CylinderX{half:Vec3},CylinderY{half:Vec3},CylinderZ{half:Vec3},
  ConeX{radius:f32,height:f32},ConeY{radius:f32,height:f32},
  ConeZ{radius:f32,height:f32},ConvexHull{points:Vec<Vec3>},
  TriangleMesh{vertices:Vec<Vec3>,indices:Vec<[i32;3]>},
  Gimpact{vertices:Vec<Vec3>,indices:Vec<[i32;3]>},
  Compound{children:Vec<(usize,Vec3)>},Empty}
#[derive(Clone,Debug)]
pub struct ShapeRecord{pub name:String,pub kind:ShapeKind,pub margin:f32}
#[derive(Clone,Debug)]
pub struct ObjectRecord{pub name:String,pub shape:usize,pub origin:Vec3,
  pub mass:f32,pub friction:f32,pub restitution:f32,
  pub linear_velocity:Vec3,pub angular_velocity:Vec3}
#[derive(Clone,Debug)]
pub struct ConstraintInput{pub name:String,pub constraint_type:i32,
  pub body_a:usize,pub body_b:usize,pub pivot_a:Vec3,pub pivot_b:Vec3,
  pub axis_a:Vec3,pub axis_b:Vec3,pub limits:[f32;2]}
#[derive(Clone,Debug,Default)]
pub struct BtTriangleInfoMap{pub triangle_count:usize,
  pub edge_flags:Vec<i32>,pub convex_edge_threshold:f32}

/// btCollisionWorldImporter declaration: registries of converted data.
#[derive(Default)]
pub struct BtCollisionWorldImporter{
  pub shapes:Vec<ShapeRecord>,pub objects:Vec<ObjectRecord>,
  pub constraints:Vec<ConstraintInput>,
  pub triangle_info_maps:Vec<BtTriangleInfoMap>,
  pub verbose_mode:bool}
impl BtCollisionWorldImporter{
 pub fn new()->Self{Self::default()}
 pub fn set_verbose_mode(&mut self,v:bool){self.verbose_mode=v;}
 pub fn get_collision_shape_by_name(&self,name:&str)->Option<usize>{
   self.shapes.iter().position(|s|s.name==name)}
 pub fn get_collision_object_by_name(&self,name:&str)->Option<usize>{
   self.objects.iter().position(|o|o.name==name)}
 pub fn get_rigid_body_by_name(&self,name:&str)->Option<usize>{
   self.objects.iter().position(|o|o.name==name&&o.mass>0.0)}
 pub fn duplicate_name(&self,name:&str)->String{
   if self.get_collision_object_by_name(name).is_none()
     &&self.get_collision_shape_by_name(name).is_none(){
     return name.to_string();}
   for i in 1..{let cand=format!("{name}.{i:03}");
     if self.get_collision_object_by_name(&cand).is_none(){return cand;}}
   unreachable!()}
 pub fn delete_all_data(&mut self){
   self.shapes.clear();self.objects.clear();
   self.constraints.clear();self.triangle_info_maps.clear();}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn registries(){let mut imp=BtCollisionWorldImporter::new();
   imp.shapes.push(ShapeRecord{name:"box".into(),
     kind:ShapeKind::Box{half:[1.0;3]},margin:0.04});
   assert_eq!(imp.get_collision_shape_by_name("box"),Some(0));
   assert_eq!(imp.duplicate_name("box"),"box.001");}}
