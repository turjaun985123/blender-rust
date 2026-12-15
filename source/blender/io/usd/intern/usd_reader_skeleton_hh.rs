//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_skeleton.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_skeleton.hh";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";


#[derive(Clone,Debug,Default,PartialEq)] pub struct Prim{pub path:String,pub type_name:String,pub valid:bool}
impl Prim{pub fn name(&self)->&str{self.path.rsplit('/').next().unwrap_or("")}}
/// Skeleton reader: an xform reader whose data is an armature.
#[derive(Clone,Debug)] pub struct UsdSkeletonReader{pub prim:Prim,pub object_kind:Option<String>,pub armature_name:Option<String>}
impl UsdSkeletonReader{
 pub fn new(prim:Prim)->Self{Self{prim,object_kind:None,armature_name:None}}
 pub fn valid(&self)->bool{self.prim.valid&&self.prim.type_name=="Skeleton"}
 pub fn create_object(&mut self){let n=self.prim.name().to_string();self.armature_name=Some(n);self.object_kind=Some("ARMATURE".into());}
}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let mut r=UsdSkeletonReader::new(Prim{path:"/Skel".into(),type_name:"Skeleton".into(),valid:true});assert!(r.valid());r.create_object();assert_eq!(r.object_kind.as_deref(),Some("ARMATURE"));}}
