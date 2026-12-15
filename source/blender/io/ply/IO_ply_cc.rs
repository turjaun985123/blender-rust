//! Rust equivalent of upstream Blender file `source/blender/io/ply/IO_ply.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/ply/IO_ply.cc";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written-partial: dispatch/timing with stand-in backend";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PlyVertexColorMode{None=0,SRgb=1,Linear=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum IoAxis{X,Y,Z,NegX,NegY,NegZ}
#[derive(Clone,Debug)] pub struct PlyExportParams{pub filepath:String,pub file_base_for_tests:String,
 pub blen_filepath:Option<String>,pub ascii_format:bool,pub forward_axis:IoAxis,pub up_axis:IoAxis,
 pub global_scale:f32,pub export_selected_objects:bool,pub apply_modifiers:bool,
 pub export_uv:bool,pub export_normals:bool,pub vertex_colors:PlyVertexColorMode,
 pub export_attributes:bool,pub export_triangulated_mesh:bool,pub collection:String,pub reports:Vec<String>}
impl Default for PlyExportParams{fn default()->Self{Self{filepath:String::new(),file_base_for_tests:String::new(),
 blen_filepath:None,ascii_format:false,forward_axis:IoAxis::Y,up_axis:IoAxis::Z,global_scale:1.0,
 export_selected_objects:false,apply_modifiers:true,export_uv:true,export_normals:false,
 vertex_colors:PlyVertexColorMode::SRgb,export_attributes:true,export_triangulated_mesh:false,
 collection:String::new(),reports:Vec::new()}}}
#[derive(Clone,Debug)] pub struct PlyImportParams{pub filepath:String,pub forward_axis:IoAxis,pub up_axis:IoAxis,
 pub use_scene_unit:bool,pub global_scale:f32,pub vertex_colors:PlyVertexColorMode,
 pub import_attributes:bool,pub merge_verts:bool,pub reports:Vec<String>}
impl Default for PlyImportParams{fn default()->Self{Self{filepath:String::new(),forward_axis:IoAxis::Y,
 up_axis:IoAxis::Z,use_scene_unit:false,global_scale:1.0,vertex_colors:PlyVertexColorMode::SRgb,
 import_attributes:true,merge_verts:false,reports:Vec::new()}}}

pub fn report_duration(operation:&str,filepath:&str,seconds:f64)->String{
 format!("PLY {} of '{}' took {:.3}s\n",operation,filepath,seconds)}
pub trait PlyBackend{
 fn exporter_main(&mut self,params:&PlyExportParams)->Result<(),String>;
 fn importer_main(&mut self,params:&PlyImportParams)->Result<String,String>;}
pub fn ply_export<B:PlyBackend>(b:&mut B,params:&PlyExportParams)->Result<String,String>{
 let start=std::time::Instant::now();b.exporter_main(params)?;
 Ok(report_duration("export",&params.filepath,start.elapsed().as_secs_f64()))}
pub fn ply_import<B:PlyBackend>(b:&mut B,params:&PlyImportParams)->Result<String,String>{
 let start=std::time::Instant::now();let name=b.importer_main(params)?;
 let _=report_duration("import",&params.filepath,start.elapsed().as_secs_f64());Ok(name)}
pub fn ply_import_mesh<B:PlyBackend>(b:&mut B,params:&PlyImportParams)->Result<String,String>{b.importer_main(params)}
pub fn ply_import_point_cloud<B:PlyBackend>(b:&mut B,params:&PlyImportParams)->Result<String,String>{b.importer_main(params)}
/// Gaussian-splat files yield a point cloud typed "3D Gaussian Splat"; others a mesh.
pub fn ply_import_geometry_set(is_gsplat:bool)->&'static str{
 if is_gsplat{"3D Gaussian Splat"}else{"Mesh"}}
#[cfg(test)] mod tests{use super::*;
 struct Fake;impl PlyBackend for Fake{
  fn exporter_main(&mut self,_:&PlyExportParams)->Result<(),String>{Ok(())}
  fn importer_main(&mut self,_:&PlyImportParams)->Result<String,String>{Ok("Cube".into())}}
 #[test] fn dispatch(){assert!(ply_export(&mut Fake,&PlyExportParams::default()).unwrap().contains("PLY export"));
  assert_eq!(ply_import_geometry_set(true),"3D Gaussian Splat");}}
