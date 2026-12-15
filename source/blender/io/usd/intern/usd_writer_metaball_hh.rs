//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_metaball.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_metaball.hh";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";


#[derive(Clone,Debug,Default)] pub struct MetaObject{pub name:String,pub family:String}
/// Metaball writer declaration: only the basis ball of a family exports,
/// as a generic mesh; always considered animated.
#[derive(Clone,Debug,Default)] pub struct UsdMetaballWriter{pub usd_path:String}
impl UsdMetaballWriter{
 pub fn new(usd_path:String)->Self{Self{usd_path}}
 pub fn is_basis_ball(object:&MetaObject,basis:Option<&MetaObject>)->bool{
  basis.map_or(false,|b|b.name==object.name)}
 pub fn is_supported(object:&MetaObject,basis:Option<&MetaObject>,generic_supported:bool)->bool{
  Self::is_basis_ball(object,basis)&&generic_supported}
 pub fn check_is_animated()->bool{true}
}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=MetaObject{name:"Meta".into(),family:"Meta".into()};
 assert!(UsdMetaballWriter::is_supported(&a,Some(&a),true));
 assert!(!UsdMetaballWriter::is_supported(&a,None,true));}}
