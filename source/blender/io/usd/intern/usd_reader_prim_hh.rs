//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_prim.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_prim.hh";
pub const ORIGINAL_LINES: u32 = 182;
pub const STATUS: &str = "written";


use std::collections::{HashMap,HashSet};
pub type Mat4=[[f32;4];4];
pub fn identity4()->Mat4{let mut m=[[0.0;4];4];for i in 0..4{m[i][i]=1.0;}m}
#[derive(Clone,Debug)] pub struct ImportSettings{
 pub blender_stage_version_prior_44:bool,pub do_convert_mat:bool,pub conversion_mat:Mat4,
 pub read_flag:i32,pub has_cache_file:bool,
 pub usd_path_to_mat:HashMap<String,String>,pub mat_name_to_mat:HashMap<String,String>,
 pub usd_path_to_mat_for_hook:HashMap<String,String>,pub mat_import_hook_sources:HashSet<String>,
 pub stage_meters_per_unit:f64,pub skip_prefix:String,pub scene_scale:f64}
impl Default for ImportSettings{fn default()->Self{Self{blender_stage_version_prior_44:false,do_convert_mat:false,conversion_mat:identity4(),read_flag:0,has_cache_file:false,usd_path_to_mat:HashMap::new(),mat_name_to_mat:HashMap::new(),usd_path_to_mat_for_hook:HashMap::new(),mat_import_hook_sources:HashSet::new(),stage_meters_per_unit:1.0,skip_prefix:String::new(),scene_scale:1.0}}}
#[derive(Clone,Debug,Default,PartialEq)] pub struct Prim{pub path:String,pub type_name:String,pub valid:bool,pub in_prototype:bool}
impl Prim{pub fn name(&self)->&str{self.path.rsplit('/').next().unwrap_or("")}
 pub fn parent_path(&self)->String{match self.path.rfind('/'){Some(0)|None=>"/".into(),Some(i)=>self.path[..i].to_string()}}}
#[derive(Clone,Debug,Default)] pub struct Object{pub name:String,pub has_data:bool}
/// Most generic reader: identity, parent link (by index), refcount, proto flag.
#[derive(Clone,Debug)] pub struct UsdPrimReader{pub name:String,pub object:Option<Object>,pub prim:Prim,pub parent:Option<usize>,pub refcount:i32,pub is_in_instancer_proto:bool}
impl UsdPrimReader{
 pub fn new(prim:Prim)->Self{let name=prim.name().to_string();Self{name,object:None,prim,parent:None,refcount:0,is_in_instancer_proto:false}}
 pub fn valid(&self)->bool{self.prim.valid}
 pub fn prim_path(&self)->&str{&self.prim.path}
 pub fn object_prim_path(&self)->&str{self.prim_path()}
 pub fn data_prim_path(&self)->&str{self.prim_path()}
 pub fn incref(&mut self){self.refcount+=1;}
 pub fn decref(&mut self){self.refcount-=1;debug_assert!(self.refcount>=0);}
 pub fn is_in_proto(&self)->bool{self.prim.valid&&(self.prim.in_prototype||self.is_in_instancer_proto)}
}
#[cfg(test)] mod tests{use super::*;#[test] fn paths(){let p=Prim{path:"/a/b".into(),valid:true,..Default::default()};assert_eq!(p.parent_path(),"/a");let mut r=UsdPrimReader::new(p);r.incref();r.decref();assert_eq!(r.refcount,0);}}
