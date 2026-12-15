//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_metaball.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_metaball.cc";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written-partial: BKE metaball basis lookup and evaluated-mesh generation, mesh freeing";


#[derive(Clone,Debug,Default)] pub struct Mesh{pub name:String,pub positions:Vec<[f32;3]>,pub face_offsets:Vec<usize>,pub corner_verts:Vec<i32>}
#[derive(Clone,Debug,Default)] pub struct MetaObject{
 pub name:String,pub family:String,pub evaluated_mesh:Option<Mesh>,pub generated_mesh:Option<Mesh>}
/// Basis ball: first object of the family in scene order.
pub fn find_basis<'a>(scene_objects:&'a [MetaObject],object:&MetaObject)->Option<&'a MetaObject>{
 scene_objects.iter().find(|o|o.family==object.family)}
#[derive(Clone,Debug,Default)] pub struct UsdMetaballWriter{pub usd_path:String,pub freed_meshes:Vec<String>}
impl UsdMetaballWriter{
 pub fn new(usd_path:String)->Self{Self{usd_path,..Default::default()}}
 pub fn is_basis_ball(&self,scene_objects:&[MetaObject],object:&MetaObject)->bool{
  find_basis(scene_objects,object).map_or(false,|b|b.name==object.name)}
 pub fn is_supported(&self,scene_objects:&[MetaObject],object:&MetaObject,generic_supported:bool)->bool{
  self.is_basis_ball(scene_objects,object)&&generic_supported}
 /// Another ball in the family may move even when this one does not.
 pub fn check_is_animated()->bool{true}
 /// Evaluated mesh (generative modifiers) is borrowed; otherwise a fresh
 /// mesh is generated and must be freed by the caller.
 pub fn get_export_mesh(&self,object:&MetaObject)->(Option<Mesh>,bool){
  if let Some(mesh)=&object.evaluated_mesh{return (Some(mesh.clone()),false);}
  (object.generated_mesh.clone(),true)}
 pub fn free_export_mesh(&mut self,mesh:&Mesh){self.freed_meshes.push(mesh.name.clone());}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn basis_and_mesh(){let scene=vec![
   MetaObject{name:"Meta".into(),family:"Meta".into(),
    generated_mesh:Some(Mesh{name:"MetaMesh".into(),..Default::default()}),..Default::default()},
   MetaObject{name:"Meta.001".into(),family:"Meta".into(),..Default::default()}];
  let mut w=UsdMetaballWriter::new("/Meta".into());
  assert!(w.is_supported(&scene,&scene[0],true));
  assert!(!w.is_supported(&scene,&scene[1],true));
  let (mesh,needs_free)=w.get_export_mesh(&scene[0]);
  assert!(needs_free);w.free_export_mesh(&mesh.unwrap());
  assert_eq!(w.freed_meshes,vec!["MetaMesh"]);}
 #[test] fn evaluated_borrowed(){let obj=MetaObject{name:"Meta".into(),family:"Meta".into(),
   evaluated_mesh:Some(Mesh::default()),..Default::default()};
  let w=UsdMetaballWriter::new("/Meta".into());
  assert!(!w.get_export_mesh(&obj).1);}}
