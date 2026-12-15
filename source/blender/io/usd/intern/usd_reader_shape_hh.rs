//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_shape.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_shape.hh";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written";


use std::collections::HashMap;
#[derive(Clone,Debug,Default,PartialEq)] pub struct Prim{pub path:String,pub type_name:String,pub valid:bool}
#[derive(Clone,Debug,Default)] pub struct Mesh{pub name:String,pub positions:Vec<[f32;3]>,pub face_counts:Vec<i32>,pub face_indices:Vec<i32>,pub smooth:bool,pub active_color:String}
#[derive(Clone,Copy,Debug,Default)] pub struct MeshReadParams{pub motion_sample_time:f64,pub read_flags:i32}
pub const MOD_MESHSEQ_READ_COLOR:i32=1<<3;
pub const SHAPE_TYPES:[&str;8]=["Capsule","Capsule_1","Cylinder","Cylinder_1","Cone","Cube","Sphere","Plane"];
/// Procedural-shape reader declaration: primvar time-variance cache plus
/// mesh production; topology never changes for shapes.
#[derive(Clone,Debug)] pub struct UsdShapeReader{pub prim:Prim,pub primvar_time_varying:HashMap<String,bool>,pub object_kind:Option<String>}
impl UsdShapeReader{
 pub fn new(prim:Prim)->Self{Self{prim,primvar_time_varying:HashMap::new(),object_kind:None}}
 pub fn is_shape_type(t:&str)->bool{SHAPE_TYPES.contains(&t)}
 pub fn topology_changed(&self)->bool{false}
 pub fn cached_primvar_static(&self,name:&str)->bool{self.primvar_time_varying.get(name)==Some(&false)}
}
#[cfg(test)] mod tests{use super::*;#[test] fn types(){assert!(UsdShapeReader::is_shape_type("Cube"));assert!(!UsdShapeReader::is_shape_type("Mesh"));}}
