//! Rust equivalent of upstream `source/blender/io/wavefront_obj/IO_wavefront_obj.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/IO_wavefront_obj.hh";
pub const ORIGINAL_LINES: u32 = 125;
pub const STATUS: &str = "written-partial: OBJ_import/OBJ_export entry points declared only; params/enums/defaults complete";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum IoAxis{X=0,Y=1,Z=2,NegativeX=3,NegativeY=4,NegativeZ=5}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum PathReferenceMode{Auto=0,Absolute=1,Relative=2,Match=3,Strip=4,Copy=5}
pub const DAG_EVAL_VIEWPORT:i32=0; pub const DAG_EVAL_RENDER:i32=1;
#[derive(Clone,Debug,PartialEq)]
pub struct ObjExportParams{
 pub filepath:String,pub file_base_for_tests:String,pub collection:String,pub blen_filepath:Option<String>,
 pub export_animation:bool,pub start_frame:i32,pub end_frame:i32,
 pub forward_axis:IoAxis,pub up_axis:IoAxis,pub global_scale:f32,
 pub export_selected_objects:bool,pub apply_modifiers:bool,pub apply_transform:bool,
 pub export_eval_mode:i32,pub export_uv:bool,pub export_normals:bool,pub export_colors:bool,
 pub export_materials:bool,pub export_triangulated_mesh:bool,pub export_curves_as_nurbs:bool,
 pub path_mode:PathReferenceMode,pub export_pbr_extensions:bool,
 pub export_object_groups:bool,pub export_material_groups:bool,pub export_vertex_groups:bool,
 pub export_smooth_groups:bool,pub smooth_groups_bitflags:bool}
impl Default for ObjExportParams{fn default()->Self{Self{
 filepath:String::new(),file_base_for_tests:String::new(),collection:String::new(),blen_filepath:None,
 export_animation:false,start_frame:i32::MIN,end_frame:i32::MAX,
 forward_axis:IoAxis::NegativeZ,up_axis:IoAxis::Y,global_scale:1.0,
 export_selected_objects:false,apply_modifiers:true,apply_transform:true,
 export_eval_mode:DAG_EVAL_VIEWPORT,export_uv:true,export_normals:true,export_colors:false,
 export_materials:true,export_triangulated_mesh:false,export_curves_as_nurbs:false,
 path_mode:PathReferenceMode::Auto,export_pbr_extensions:false,
 export_object_groups:false,export_material_groups:false,export_vertex_groups:false,
 export_smooth_groups:false,smooth_groups_bitflags:false}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]
pub enum ObjMtlNameCollisionMode{MakeUnique=0,ReferenceExisting=1}
#[derive(Clone,Debug,PartialEq)]
pub struct ObjImportParams{
 pub filepath:String,pub clamp_size:f32,pub global_scale:f32,
 pub forward_axis:IoAxis,pub up_axis:IoAxis,pub collection_separator:char,
 pub use_split_objects:bool,pub use_split_groups:bool,pub import_vertex_groups:bool,
 pub validate_meshes:bool,pub close_spline_loops:bool,pub relative_paths:bool,
 pub clear_selection:bool,pub mtl_name_collision_mode:ObjMtlNameCollisionMode}
impl Default for ObjImportParams{fn default()->Self{Self{
 filepath:String::new(),clamp_size:0.0,global_scale:1.0,
 forward_axis:IoAxis::NegativeZ,up_axis:IoAxis::Y,collection_separator:'\0',
 use_split_objects:true,use_split_groups:false,import_vertex_groups:false,
 validate_meshes:true,close_spline_loops:true,relative_paths:true,
 clear_selection:true,mtl_name_collision_mode:ObjMtlNameCollisionMode::MakeUnique}}}

#[cfg(test)]mod tests{use super::*;
#[test]fn export_defaults(){let p=ObjExportParams::default();assert_eq!(p.forward_axis,IoAxis::NegativeZ);assert!(p.export_uv&&p.export_normals&&!p.export_colors);}
#[test]fn import_defaults(){let p=ObjImportParams::default();assert!(p.use_split_objects);assert_eq!(p.mtl_name_collision_mode as i32,0);}
}
