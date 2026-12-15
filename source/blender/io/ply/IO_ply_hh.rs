//! Rust equivalent of upstream Blender file `source/blender/io/ply/IO_ply.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/ply/IO_ply.hh";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written";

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

pub const GAUSSIAN_SPLAT_TYPE:&str="3D Gaussian Splat";
#[cfg(test)] mod tests{use super::*;#[test] fn defaults(){
 let e=PlyExportParams::default();assert!(!e.ascii_format&&e.export_uv&&!e.export_normals);
 assert_eq!(e.vertex_colors,PlyVertexColorMode::SRgb);
 assert_eq!(PlyVertexColorMode::Linear as i32,2);}}
