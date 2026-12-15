//! Rust equivalent of upstream `source/blender/io/usd/usd.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/usd.hh";
pub const ORIGINAL_LINES: u32 = 278;
pub const STATUS: &str = "written-partial: USD_export/USD_import job execution and asset-resolver path handling omitted; all enums/params/defaults and meters-per-unit implemented";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum MtlNameCollisionMode{MakeUnique=0,ReferenceExisting=1}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum MtlPurpose{All=0,Preview=1,Full=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum PropertyImportMode{None=0,User=1,All=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum TexImportMode{None=0,Pack=1,Copy=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum TexNameCollisionMode{UseExisting=0,Overwrite=1}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum SubdivExportMode{Ignore=0,Tessellate=1,Match=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum XformOpMode{Trs=0,Tos=1,Mat=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum TextureDownscaleSize{Custom=-1,Keep=0,Size256=256,Size512=512,Size1024=1024,Size2048=2048,Size4096=4096}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum TexExportMode{Keep=0,Preserve=1,NewPath=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum SceneUnits{Custom=-1,Meters=0,Kilometers=1,Centimeters=2,Millimeters=3,Inches=4,Feet=5,Yards=6}
/// eIOAxis values verified against IO_orientation.hh.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum IoAxis{X=0,Y=1,Z=2,NegativeX=3,NegativeY=4,NegativeZ=5}
pub const MOD_TRIANGULATE_QUAD_SHORTEDGE:i32=3;
pub const MOD_TRIANGULATE_NGON_BEAUTY:i32=0;
pub const DAG_EVAL_VIEWPORT:i32=0;
#[derive(Clone,Debug,PartialEq)]
pub struct UsdExportParams{
 pub selected_objects_only:bool,pub export_meshes:bool,pub export_lights:bool,pub export_cameras:bool,
 pub export_curves:bool,pub export_points:bool,pub export_volumes:bool,pub export_hair:bool,
 pub export_uvmaps:bool,pub rename_uvmaps:bool,pub export_normals:bool,pub export_mesh_colors:bool,
 pub export_materials:bool,pub export_armatures:bool,pub export_shapekeys:bool,pub only_deform_bones:bool,
 pub convert_world_material:bool,pub merge_parent_xform:bool,pub use_instancing:bool,
 pub export_custom_properties:bool,pub author_blender_name:bool,pub allow_unicode:bool,
 pub export_animation:bool,pub incremental_frames:i32,pub export_subdiv:SubdivExportMode,
 pub evaluation_mode:i32,pub generate_preview_surface:bool,pub generate_materialx_network:bool,
 pub export_textures:bool,pub overwrite_textures:bool,pub relative_paths:bool,pub use_original_paths:bool,
 pub triangulate_meshes:bool,pub quad_method:i32,pub ngon_method:i32,pub convert_orientation:bool,
 pub forward_axis:IoAxis,pub up_axis:IoAxis,pub xform_op_mode:XformOpMode,
 pub usdz_downscale_size:TextureDownscaleSize,pub usdz_downscale_custom_size:i32,
 pub root_prim_path:String,pub collection:String,pub custom_properties_namespace:String,
 pub accessibility_label:String,pub accessibility_description:String,
 pub convert_scene_units:SceneUnits,pub custom_meters_per_unit:f32}
impl Default for UsdExportParams{fn default()->Self{Self{
 selected_objects_only:false,export_meshes:true,export_lights:true,export_cameras:true,export_curves:true,
 export_points:true,export_volumes:true,export_hair:true,export_uvmaps:true,rename_uvmaps:true,
 export_normals:true,export_mesh_colors:true,export_materials:true,export_armatures:true,
 export_shapekeys:true,only_deform_bones:false,convert_world_material:true,merge_parent_xform:false,
 use_instancing:false,export_custom_properties:true,author_blender_name:true,allow_unicode:true,
 export_animation:false,incremental_frames:0,export_subdiv:SubdivExportMode::Match,
 evaluation_mode:DAG_EVAL_VIEWPORT,generate_preview_surface:true,generate_materialx_network:true,
 export_textures:false,overwrite_textures:true,relative_paths:true,use_original_paths:false,
 triangulate_meshes:false,quad_method:MOD_TRIANGULATE_QUAD_SHORTEDGE,ngon_method:MOD_TRIANGULATE_NGON_BEAUTY,
 convert_orientation:false,forward_axis:IoAxis::NegativeZ,up_axis:IoAxis::Y,xform_op_mode:XformOpMode::Trs,
 usdz_downscale_size:TextureDownscaleSize::Keep,usdz_downscale_custom_size:128,
 root_prim_path:String::new(),collection:String::new(),custom_properties_namespace:String::new(),
 accessibility_label:String::new(),accessibility_description:String::new(),
 convert_scene_units:SceneUnits::Meters,custom_meters_per_unit:1.0}}}
#[derive(Clone,Debug,PartialEq)]
pub struct UsdImportParams{
 pub scale:f32,pub light_intensity_scale:f32,pub apply_unit_conversion_scale:bool,
 pub mesh_read_flag:i32,pub set_frame_range:bool,pub is_sequence:bool,pub sequence_len:i32,
 pub offset:i32,pub relative_path:bool,pub import_defined_only:bool,pub import_visible_only:bool,
 pub import_cameras:bool,pub import_curves:bool,pub import_lights:bool,pub import_materials:bool,
 pub import_all_materials:bool,pub import_meshes:bool,pub import_points:bool,pub import_subdivision:bool,
 pub import_volumes:bool,pub import_shapes:bool,pub import_skeletons:bool,pub import_blendshapes:bool,
 pub create_collection:bool,pub create_world_material:bool,pub support_scene_instancing:bool,
 pub import_guide:bool,pub import_proxy:bool,pub import_render:bool,pub import_usd_preview:bool,
 pub set_material_blend:bool,pub validate_meshes:bool,pub merge_parent_xform:bool,
 pub mtl_purpose:MtlPurpose,pub mtl_name_collision_mode:MtlNameCollisionMode,
 pub import_textures_mode:TexImportMode,pub prim_path_mask:String,pub import_textures_dir:String,
 pub tex_name_collision_mode:TexNameCollisionMode,pub property_import_mode:PropertyImportMode}
impl Default for UsdImportParams{fn default()->Self{Self{
 scale:1.0,light_intensity_scale:1.0,apply_unit_conversion_scale:true,mesh_read_flag:0,
 set_frame_range:true,is_sequence:false,sequence_len:0,offset:0,relative_path:true,
 import_defined_only:true,import_visible_only:false,import_cameras:true,import_curves:true,
 import_lights:true,import_materials:true,import_all_materials:false,import_meshes:true,
 import_points:true,import_subdivision:false,import_volumes:true,import_shapes:true,
 import_skeletons:true,import_blendshapes:true,create_collection:false,create_world_material:false,
 support_scene_instancing:true,import_guide:true,import_proxy:true,import_render:true,
 import_usd_preview:true,set_material_blend:false,validate_meshes:true,merge_parent_xform:false,
 mtl_purpose:MtlPurpose::All,mtl_name_collision_mode:MtlNameCollisionMode::MakeUnique,
 import_textures_mode:TexImportMode::Pack,prim_path_mask:String::new(),import_textures_dir:String::new(),
 tex_name_collision_mode:TexNameCollisionMode::UseExisting,property_import_mode:PropertyImportMode::User}}}
pub fn get_meters_per_unit(p:&UsdExportParams)->f64{match p.convert_scene_units{
 SceneUnits::Centimeters=>0.01,SceneUnits::Millimeters=>0.001,SceneUnits::Kilometers=>1000.0,
 SceneUnits::Inches=>0.0254,SceneUnits::Feet=>0.3048,SceneUnits::Yards=>0.9144,
 SceneUnits::Custom=>p.custom_meters_per_unit as f64,SceneUnits::Meters=>1.0}}
/// Resolve `path` against `basepath` unless it carries a URI scheme
/// (asset-resolver paths must not be normalized away).
pub fn usd_path_abs(path:&str,basepath:&str,_for_import:bool)->String{
 if path.contains("://")||path.starts_with('/')||basepath.is_empty(){return path.to_string();}
 let dir=basepath.rsplit_once('/').map(|(d,_)|d).unwrap_or("");
 if dir.is_empty(){path.to_string()}else{format!("{}/{}",dir,path.trim_start_matches("//"))}}
#[cfg(test)]mod tests{use super::*;
#[test]fn defaults(){let p=UsdExportParams::default();assert!(p.export_meshes);assert_eq!(p.forward_axis,IoAxis::NegativeZ);assert_eq!(p.up_axis,IoAxis::Y);assert_eq!(get_meters_per_unit(&p),1.0);}
#[test]fn units(){let mut p=UsdExportParams::default();p.convert_scene_units=SceneUnits::Centimeters;assert_eq!(get_meters_per_unit(&p),0.01);p.convert_scene_units=SceneUnits::Feet;assert_eq!(get_meters_per_unit(&p),0.3048);}
#[test]fn enum_values(){assert_eq!(TextureDownscaleSize::Custom as i32,-1);assert_eq!(SceneUnits::Yards as i32,6);assert_eq!(TexImportMode::Copy as i32,2);}
}
