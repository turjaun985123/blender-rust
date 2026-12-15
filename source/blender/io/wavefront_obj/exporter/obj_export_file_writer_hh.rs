//! Rust equivalent of upstream `source/blender/io/wavefront_obj/exporter/obj_export_file_writer.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/exporter/obj_export_file_writer.hh";
pub const ORIGINAL_LINES: u32 = 207;
pub const STATUS: &str = "written-partial: FILE* ownership replaced by in-memory buffer";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2];
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct IndexOffsets{pub vertex_offset:i32,pub uv_vertex_offset:i32,pub normal_offset:i32}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MeshData{pub object_name:String,pub mesh_name:String,pub vertices:Vec<Vec3>,pub colors:Vec<Vec3>,
 pub faces:Vec<Vec<i32>>,pub face_uv:Vec<Vec<i32>>,pub face_normals:Vec<Vec<i32>>,pub uv_coords:Vec<Vec2>,
 pub normal_coords:Vec<Vec3>,pub edges:Vec<[i32;2]>,pub loose_edges:Vec<usize>,pub materials:Vec<Option<String>>,
 pub face_material:Vec<i32>,pub face_smooth_group:Vec<i32>,pub mirrored:bool}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct CurvesData{pub name:String,pub points:Vec<Vec3>,pub degree:i32,pub knots:Vec<f32>,pub cyclic:bool}
pub fn spaces_to_underscores(name:&str)->String{name.replace(' ',"_")}
pub fn basename(path:&str)->&str{path.rsplit(['/', '\\']).next().unwrap_or(path)}

pub struct ObjWriter{pub outfile_path:String,pub export_object_groups:bool,pub buffer:String}
impl ObjWriter{pub fn new(path:&str)->Self{Self{outfile_path:path.into(),export_object_groups:false,buffer:String::new()}}}
pub struct MtlWriter{pub mtl_filepath:String,pub materials:Vec<String>}
impl MtlWriter{pub fn new(obj_filepath:&str)->Self{Self{mtl_filepath:obj_filepath.rsplit_once('.').map(|(b,_)|format!("{}.mtl",b)).unwrap_or_else(||format!("{}.mtl",obj_filepath)),materials:Vec::new()}}
 pub fn mtl_file_path(&self)->&str{&self.mtl_filepath}}
#[cfg(test)]mod tests{use super::*;#[test]fn mtl_path(){assert_eq!(MtlWriter::new("/tmp/a.obj").mtl_file_path(),"/tmp/a.mtl");}}
