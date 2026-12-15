//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_skel_root_utils.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_skel_root_utils.hh";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";


#[derive(Clone,Debug,Default)] pub struct Prim{pub path:String,pub type_name:String,pub skeleton_path:Option<String>,pub has_skel_binding:bool}
#[derive(Clone,Copy,Debug,Default)] pub struct ExportParams{pub export_armatures:bool,pub export_shapekeys:bool}
/// Declaration: ensure skinned prims and skeletons share a SkelRoot by
/// converting a common Xform ancestor where possible.
pub fn common_prefix(a:&str,b:&str)->String{
 let pa:Vec<&str>=a.split('/').collect();let pb:Vec<&str>=b.split('/').collect();
 let mut out=Vec::new();
 for (x,y) in pa.iter().zip(pb.iter()){if x==y{out.push(*x);}else{break;}}
 out.join("/")}
#[cfg(test)] mod tests{use super::*;#[test] fn prefix(){assert_eq!(common_prefix("/a/b/c","/a/b/d"),"/a/b");assert_eq!(common_prefix("/a","/b"),"");}}
