//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_stage.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_stage.hh";
pub const ORIGINAL_LINES: u32 = 220;
pub const STATUS: &str = "written";


use std::collections::{HashMap,HashSet};
#[derive(Clone,Debug,Default)] pub struct ImportParams{
 pub support_scene_instancing:bool,pub import_shapes:bool,pub import_cameras:bool,
 pub import_curves:bool,pub import_meshes:bool,pub import_lights:bool,pub import_volumes:bool,
 pub import_skeletons:bool,pub import_points:bool,pub import_visible_only:bool,
 pub import_guide:bool,pub import_proxy:bool,pub import_render:bool,pub merge_parent_xform:bool,
 pub import_defined_only:bool,pub scale:f64,pub apply_unit_conversion_scale:bool}
#[derive(Clone,Debug,Default)] pub struct ImportSettings{pub blender_stage_version_prior_44:bool,pub do_convert_mat:bool,pub stage_meters_per_unit:f64,pub skip_prefix:String,pub scene_scale:f64,pub mat_import_hook_sources:HashSet<String>}
#[derive(Clone,Debug,Default,PartialEq)] pub struct Reader{pub path:String,pub kind:String,pub name:String,pub parent:Option<usize>,pub refcount:i32,pub object:Option<String>,pub use_parent_xform:bool,pub resets_xform_stack:bool,pub ancestor_time_varying:bool,pub skeleton_path:String,pub proto_path:String,pub is_in_instancer_proto:bool}
pub type ProtoReaderMap=HashMap<String,Vec<usize>>;
pub type UsdPathSet=HashSet<String>;
/// Stage reader state: reader lists, dome lights, material paths, proto maps.
#[derive(Clone,Debug,Default)] pub struct UsdStageReader{
 pub stage_valid:bool,pub params:ImportParams,pub settings:ImportSettings,
 pub readers:Vec<Reader>,pub dome_light_readers:Vec<Reader>,pub material_paths:Vec<String>,
 pub proto_readers:ProtoReaderMap,pub instancer_proto_readers:ProtoReaderMap,pub warnings:Vec<String>}
impl UsdStageReader{
 pub fn valid(&self)->bool{self.stage_valid}
 pub fn clear_readers(&mut self){self.readers.clear();self.proto_readers.clear();self.instancer_proto_readers.clear();self.dome_light_readers.clear();}
 pub fn sort_readers(&mut self){self.readers.sort_by(|a,b|a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.path.cmp(&b.path)));}
}
#[cfg(test)] mod tests{use super::*;#[test] fn sort_tiebreak(){let mut s=UsdStageReader::default();s.readers=vec![Reader{name:"b".into(),path:"/z".into(),..Default::default()},Reader{name:"A".into(),path:"/a".into(),..Default::default()}];s.sort_readers();assert_eq!(s.readers[0].name,"A");}}
