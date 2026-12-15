//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_volume.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_volume.hh";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";


#[derive(Clone,Debug,Default,PartialEq)] pub struct Prim{pub path:String,pub type_name:String,pub valid:bool}
impl Prim{pub fn name(&self)->&str{self.path.rsplit('/').next().unwrap_or("")}}
#[derive(Clone,Debug,Default)] pub struct Volume{pub name:String,pub filepath:String,pub is_sequence:bool,pub frame_start:i32,pub frame_duration:i32,pub frame_offset:i32}
/// Volume reader: xform reader whose data is an OpenVDB volume.
#[derive(Clone,Debug)] pub struct UsdVolumeReader{pub prim:Prim,pub object_kind:Option<String>,pub volume:Option<Volume>}
impl UsdVolumeReader{
 pub fn new(prim:Prim)->Self{Self{prim,object_kind:None,volume:None}}
 pub fn valid(&self)->bool{self.prim.valid&&self.prim.type_name=="Volume"}
 pub fn create_object(&mut self){let n=self.prim.name().to_string();self.volume=Some(Volume{name:n,..Default::default()});self.object_kind=Some("VOLUME".into());}
}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let mut r=UsdVolumeReader::new(Prim{path:"/V".into(),type_name:"Volume".into(),valid:true});r.create_object();assert_eq!(r.object_kind.as_deref(),Some("VOLUME"));}}
