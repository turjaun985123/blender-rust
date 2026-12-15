//! Rust port of upstream `source/blender/blenkernel/intern/bake_data_block_map.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/bake_data_block_map.cc";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written";

use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash,Hasher};
/// Identity of a data-block for bake maps: type code + name + library name.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct BakeDataBlockId { pub id_type:u16, pub id_name:String, pub lib_name:String }
impl BakeDataBlockId{
    pub fn new(id_type:u16,id_name:impl Into<String>,lib_name:impl Into<String>)->Self{
        Self{id_type,id_name:id_name.into(),lib_name:lib_name.into()}
    }
    /// From a DNA-style ID: two-char type prefix in `name`, library name likewise.
    pub fn from_id(name:&str,library_name:Option<&str>)->Self{
        let (ty,rest)=split_id_name(name);
        Self{id_type:ty,id_name:rest.into(),
             lib_name:library_name.map(|n|split_id_name(n).1.to_string()).unwrap_or_default()}
    }
    pub fn from_modifier_data_block(id_type:u16,id_name:&str,lib_name:&str)->Self{
        Self::new(id_type,id_name,lib_name)
    }
    pub fn hash64(&self)->u64{ let mut h=DefaultHasher::new(); self.hash(&mut h); h.finish() }
}
fn split_id_name(name:&str)->(u16,&str){
    let b=name.as_bytes();
    if b.len()>=2 { (((b[0] as u16)<<8)|(b[1] as u16), &name[2..]) } else { (0,name) }
}
impl fmt::Display for BakeDataBlockId{
    fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{ write!(f,"({}, Lib: {})",self.id_name,self.lib_name) }
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn id_identity(){
   let a=BakeDataBlockId::from_id("OBCube",Some("LIlibrary.blend"));
   assert_eq!(a.id_name,"Cube"); assert_eq!(a.lib_name,"library.blend");
   assert_eq!(format!("{a}"),"(Cube, Lib: library.blend)");
   assert_eq!(a.hash64(),BakeDataBlockId::new(a.id_type,"Cube","library.blend").hash64());
   assert_ne!(a,BakeDataBlockId::from_id("OBCube",None));
 }
}
