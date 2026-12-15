// Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_points.hh` (USD io).
// Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_points.hh";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";


use std::collections::HashMap;
#[derive(Clone,Debug,Default,PartialEq)] pub struct Prim{pub path:String,pub type_name:String,pub valid:bool}
impl Prim{pub fn name(&self)->&str{self.path.rsplit('/').next().unwrap_or("")}}
#[derive(Clone,Debug,Default)] pub struct ImportParams{pub mesh_read_flag:i32,pub property_import_mode:i32}
#[derive(Clone,Debug,Default)] pub struct ImportSettings{pub scene_scale:f64,pub do_convert_mat:bool}
#[derive(Clone,Debug,Default)] pub struct PointCloud{pub name:String,pub positions:Vec<[f32;3]>,pub radii:Vec<f32>,pub ids:Vec<i32>,pub velocities:Vec<[f32;3]>,pub attrs:HashMap<String,Vec<f32>>}
#[derive(Clone,Debug,Default)] pub struct Object{pub name:String,pub kind:String,pub data_name:Option<String>}
#[derive(Clone,Copy,Debug,Default)] pub struct MeshReadParams{pub motion_sample_time:f64,pub read_flags:i32}
/// Declaration surface of the points reader: owns the prim, creates a
/// point-cloud object, fills it, and reports time variance.
#[derive(Clone,Debug)] pub struct UsdPointsReader{pub prim:Prim,pub params:ImportParams,pub settings:ImportSettings,pub object:Option<Object>,pub pointcloud:Option<PointCloud>}
impl UsdPointsReader{
 pub fn new(prim:Prim,params:ImportParams,settings:ImportSettings)->Self{Self{prim,params,settings,object:None,pointcloud:None}}
 pub fn valid(&self)->bool{self.prim.valid&&self.prim.type_name=="Points"}
 pub fn create_object(&mut self){let n=self.prim.name().to_string();self.pointcloud=Some(PointCloud{name:n.clone(),..Default::default()});self.object=Some(Object{name:n.clone(),kind:"POINTCLOUD".into(),data_name:Some(n)});}
 pub fn is_animated(&self,flags:&[bool])->bool{self.valid()&&flags.iter().any(|f|*f)}
}
#[cfg(test)] mod tests{use super::*;#[test] fn valid_type(){let mut r=UsdPointsReader::new(Prim{path:"/P".into(),type_name:"Points".into(),valid:true},Default::default(),Default::default());assert!(r.valid());r.create_object();assert_eq!(r.object.as_ref().unwrap().kind,"POINTCLOUD");assert!(r.is_animated(&[false,true]));}}
