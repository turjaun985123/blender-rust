//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_mesh.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_mesh.hh";
pub const ORIGINAL_LINES: u32 = 87;
pub const STATUS: &str = "written";


use std::collections::HashMap;
pub type MaterialFaceGroups=HashMap<i16,Vec<i32>>;
#[derive(Clone,Debug,Default)] pub struct Mesh{
 pub name:String,pub positions:Vec<[f32;3]>,pub face_offsets:Vec<usize>,
 pub corner_verts:Vec<i32>,pub material_indices:Vec<i32>}
impl Mesh{pub fn faces_num(&self)->usize{self.face_offsets.len().saturating_sub(1)}}
#[derive(Clone,Copy,Debug,Default)] pub struct Subsurf{pub subdiv_type:i32,pub uv_smooth:i32,pub boundary_smooth:i32}
pub fn face_groups(mesh:&Mesh)->MaterialFaceGroups{
 let mut groups:MaterialFaceGroups=HashMap::new();
 for (face,&slot) in mesh.material_indices.iter().enumerate(){
  groups.entry(slot as i16).or_default().push(face as i32);
 }groups}
/// Generic mesh writer declaration (any object type) and the mesh writer
/// with skinned-mesh / blend-shape flags.
#[derive(Clone,Debug,Default)] pub struct UsdGenericMeshWriter{pub usd_path:String,pub frame_has_been_written:bool}
#[derive(Clone,Debug,Default)] pub struct UsdMeshWriter{
 pub usd_path:String,pub write_skinned_mesh:bool,pub write_blend_shapes:bool}
impl UsdMeshWriter{
 pub fn new(usd_path:String)->Self{Self{usd_path,..Default::default()}}
 pub fn set_skel_export_flags(&mut self,export_shapekeys:bool,has_shape_keys:bool,
  export_armatures:bool,has_armature_modifier:bool){
  self.write_blend_shapes=export_shapekeys&&has_shape_keys;
  self.write_skinned_mesh=export_armatures&&has_armature_modifier;}
}
#[cfg(test)] mod tests{use super::*;#[test] fn groups(){let m=Mesh{material_indices:vec![0,1,0],..Default::default()};
 assert_eq!(face_groups(&m)[&0],vec![0,2]);}}
