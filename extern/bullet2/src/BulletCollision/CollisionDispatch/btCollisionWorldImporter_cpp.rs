//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionWorldImporter.cpp` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionWorldImporter.cpp";
pub const ORIGINAL_LINES: u32 = 1087;
pub const STATUS: &str = "written-partial: .bullet binary array walking (btBulletSerializedArrays), btAdjustInternalEdgeContactsCallback and constraint construction (point2point/hinge/cone-twist/6dof/slider/gear) not ported; shape factories, mesh containers, object conversion and name registries ported";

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

/// btCollisionWorldImporter implementation over shape/object records.
#[derive(Default)]
pub struct BtCollisionWorldImporterImpl{
  pub shapes:Vec<ShapeRecord>,pub objects:Vec<ObjectRecord>,
  pub constraints:Vec<ConstraintInput>,
  pub triangle_info_maps:Vec<BtTriangleInfoMap>,
  pub verbose_mode:bool}
impl BtCollisionWorldImporterImpl{
 pub fn new()->Self{Self::default()}
 fn add_shape(&mut self,name:&str,kind:ShapeKind)->usize{
   let name=self.duplicate_name(name);
   self.shapes.push(ShapeRecord{name,kind,margin:0.04});
   self.shapes.len()-1}
 pub fn duplicate_name(&self,name:&str)->String{
   let taken=|n:&str|self.shapes.iter().any(|s|s.name==n)
     ||self.objects.iter().any(|o|o.name==n);
   if !taken(name){return name.to_string();}
   for i in 1..{let cand=format!("{name}.{i:03}");
     if !taken(&cand){return cand;}}unreachable!()}
 pub fn create_plane_shape(&mut self,name:&str,normal:Vec3,constant:f32)->usize{
   self.add_shape(name,ShapeKind::Plane{normal,constant})}
 pub fn create_box_shape(&mut self,name:&str,half:Vec3)->usize{
   self.add_shape(name,ShapeKind::Box{half})}
 pub fn create_sphere_shape(&mut self,name:&str,radius:f32)->usize{
   self.add_shape(name,ShapeKind::Sphere{radius})}
 pub fn create_capsule_shape_x(&mut self,name:&str,r:f32,h:f32)->usize{
   self.add_shape(name,ShapeKind::CapsuleX{radius:r,height:h})}
 pub fn create_capsule_shape_y(&mut self,name:&str,r:f32,h:f32)->usize{
   self.add_shape(name,ShapeKind::CapsuleY{radius:r,height:h})}
 pub fn create_capsule_shape_z(&mut self,name:&str,r:f32,h:f32)->usize{
   self.add_shape(name,ShapeKind::CapsuleZ{radius:r,height:h})}
 pub fn create_cylinder_shape_x(&mut self,name:&str,half:Vec3)->usize{
   self.add_shape(name,ShapeKind::CylinderX{half})}
 pub fn create_cylinder_shape_y(&mut self,name:&str,half:Vec3)->usize{
   self.add_shape(name,ShapeKind::CylinderY{half})}
 pub fn create_cylinder_shape_z(&mut self,name:&str,half:Vec3)->usize{
   self.add_shape(name,ShapeKind::CylinderZ{half})}
 pub fn create_cone_shape_x(&mut self,name:&str,r:f32,h:f32)->usize{
   self.add_shape(name,ShapeKind::ConeX{radius:r,height:h})}
 pub fn create_cone_shape_y(&mut self,name:&str,r:f32,h:f32)->usize{
   self.add_shape(name,ShapeKind::ConeY{radius:r,height:h})}
 pub fn create_cone_shape_z(&mut self,name:&str,r:f32,h:f32)->usize{
   self.add_shape(name,ShapeKind::ConeZ{radius:r,height:h})}
 pub fn create_convex_hull_shape(&mut self,name:&str,points:Vec<Vec3>)->usize{
   self.add_shape(name,ShapeKind::ConvexHull{points})}
 pub fn create_triangle_mesh_container(&mut self,name:&str,
     vertices:Vec<Vec3>,indices:Vec<[i32;3]>)->usize{
   self.add_shape(name,ShapeKind::TriangleMesh{vertices,indices})}
 pub fn create_bvh_triangle_mesh_shape(&mut self,name:&str,
     vertices:Vec<Vec3>,indices:Vec<[i32;3]>)->usize{
   self.create_triangle_mesh_container(name,vertices,indices)}
 pub fn create_convex_triangle_mesh_shape(&mut self,name:&str,
     vertices:Vec<Vec3>)->usize{self.create_convex_hull_shape(name,vertices)}
 pub fn create_gimpact_shape(&mut self,name:&str,
     vertices:Vec<Vec3>,indices:Vec<[i32;3]>)->usize{
   self.add_shape(name,ShapeKind::Gimpact{vertices,indices})}
 /// createOptimizedBvh: returns triangle AABB list for BVH building.
 pub fn create_optimized_bvh(&self,shape:usize)->Vec<(Vec3,Vec3)>{
   match &self.shapes[shape].kind{
     ShapeKind::TriangleMesh{vertices,indices}
     |ShapeKind::Gimpact{vertices,indices}=>{
       indices.iter().map(|tri|{
         let mut mn=[f32::MAX;3];let mut mx=[f32::MIN;3];
         for &vi in tri{let v=vertices[vi as usize];
           for k in 0..3{mn[k]=mn[k].min(v[k]);mx[k]=mx[k].max(v[k]);}}
         (mn,mx)}).collect()}
     _=>Vec::new()}}
 /// createTriangleInfoMap: edge flags from shared-edge adjacency.
 pub fn create_triangle_info_map(&mut self,shape:usize)->usize{
   let mut map=BtTriangleInfoMap{triangle_count:0,edge_flags:Vec::new(),
     convex_edge_threshold:0.0};
   if let ShapeKind::TriangleMesh{indices,..}
       |ShapeKind::Gimpact{indices,..}=&self.shapes[shape].kind{
     map.triangle_count=indices.len();
     map.edge_flags=vec![0;indices.len()*3];
     // Edge shared by two triangles gets flag 1 (internal edge).
     let mut seen:std::collections::HashMap<(i32,i32),usize>=Default::default();
     for (ti,tri) in indices.iter().enumerate(){
       for e in 0..3{let a=tri[e];let b=tri[(e+1)%3];
         let key=(a.min(b),a.max(b));
         if let Some(&prev)=seen.get(&key){
           map.edge_flags[prev]=1;map.edge_flags[ti*3+e]=1;}
         else{seen.insert(key,ti*3+e);}}}}
   self.triangle_info_maps.push(map);self.triangle_info_maps.len()-1}
 pub fn convert_collision_shape(&mut self,kind:ShapeKind)->usize{
   self.add_shape("shape",kind)}
 pub fn create_collision_object(&mut self,name:&str,shape:usize,
     origin:Vec3)->usize{
   let name=self.duplicate_name(name);
   self.objects.push(ObjectRecord{name,shape,origin,mass:0.0,
     friction:0.5,restitution:0.0,linear_velocity:[0.0;3],
     angular_velocity:[0.0;3]});
   self.objects.len()-1}
 pub fn create_rigid_body(&mut self,name:&str,shape:usize,origin:Vec3,
     mass:f32,linear_velocity:Vec3,angular_velocity:Vec3)->usize{
   let idx=self.create_collision_object(name,shape,origin);
   self.objects[idx].mass=mass;
   self.objects[idx].linear_velocity=linear_velocity;
   self.objects[idx].angular_velocity=angular_velocity;idx}
 pub fn get_collision_object_by_name(&self,name:&str)->Option<usize>{
   self.objects.iter().position(|o|o.name==name)}
 /// convertAllObjects: validate shape references, drop broken objects.
 pub fn convert_all_objects(&mut self)->usize{
   let n_shapes=self.shapes.len();
   self.objects.retain(|o|o.shape<n_shapes);self.objects.len()}
 pub fn delete_all_data(&mut self){
   self.shapes.clear();self.objects.clear();
   self.constraints.clear();self.triangle_info_maps.clear();}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn factories_and_mesh(){let mut imp=BtCollisionWorldImporterImpl::new();
   let box_shape=imp.create_box_shape("box",[1.0;3]);
   let body=imp.create_rigid_body("body",box_shape,[0.0;3],1.0,[0.0;3],[0.0;3]);
   assert_eq!(imp.get_collision_object_by_name("body"),Some(body));
   let mesh=imp.create_triangle_mesh_container("mesh",
     vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0],[1.0,1.0,0.0]],
     vec![[0,1,2],[1,3,2]]);
   assert_eq!(imp.create_optimized_bvh(mesh).len(),2);
   let map=imp.create_triangle_info_map(mesh);
   assert!(imp.triangle_info_maps[map].edge_flags.contains(&1));
   assert_eq!(imp.convert_all_objects(),1);}}
