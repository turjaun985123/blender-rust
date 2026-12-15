//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_xform.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_xform.hh";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written";


pub type Mat4=[[f32;4];4];
pub fn identity4()->Mat4{let mut m=[[0.0;4];4];for i in 0..4{m[i][i]=1.0;}m}
pub type XformResult=(Mat4,bool);
#[derive(Clone,Debug,Default,PartialEq)] pub struct Prim{pub path:String,pub type_name:String,pub valid:bool,pub xformable:bool,pub resets_xform_stack:bool,pub has_xform_ops:bool}
impl Prim{pub fn name(&self)->&str{self.path.rsplit('/').next().unwrap_or("")}
 pub fn parent_path(&self)->String{match self.path.rfind('/'){Some(0)|None=>"/".into(),Some(i)=>self.path[..i].to_string()}}}
/// Xform reader declaration: merged-parent flag plus matrix queries.
#[derive(Clone,Debug)] pub struct UsdXformReader{pub prim:Prim,pub parent:Option<Prim>,pub use_parent_xform:bool,pub object_kind:Option<String>,pub empty_drawsize:f32}
impl UsdXformReader{
 pub fn new(prim:Prim,parent:Option<Prim>)->Self{Self{prim,parent,use_parent_xform:false,object_kind:None,empty_drawsize:0.0}}
 pub fn create_object(&mut self){self.object_kind=Some("EMPTY".into());self.empty_drawsize=0.1;}
 pub fn xformable_prim(&self)->Option<&Prim>{if self.use_parent_xform{self.parent.as_ref()}else{Some(&self.prim)}}
 pub fn object_prim_path(&self)->String{self.xformable_prim().map_or(String::new(),|p|p.path.clone())}
 pub fn prim_has_xform_ops(&self)->bool{self.prim.xformable&&self.prim.has_xform_ops}
 pub fn resets_xform_stack(&self)->bool{self.xformable_prim().map_or(false,|p|p.xformable&&p.resets_xform_stack)}
}
#[cfg(test)] mod tests{use super::*;#[test] fn merged_path(){let p=Prim{path:"/a/b".into(),xformable:true,..Default::default()};let par=Prim{path:"/a".into(),xformable:true,resets_xform_stack:true,..Default::default()};let mut r=UsdXformReader::new(p,Some(par));r.use_parent_xform=true;assert_eq!(r.object_prim_path(),"/a");assert!(r.resets_xform_stack());}}
