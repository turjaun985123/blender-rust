//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_text.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_text.cc";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial: evaluated-mesh retrieval from depsgraph omitted; ownership/free semantics modelled";

#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub name:String,pub vertices:Vec<[f32;3]>,pub faces:Vec<Vec<u32>>}
#[derive(Clone,Debug,Default)]
pub struct TextObject{pub name:String,pub body:String,pub evaluated_mesh:Option<Mesh>}
/// Text objects export through the generic mesh writer using their
/// evaluated (tessellated) mesh; the caller owns the returned copy and
/// must release it via `free_export_mesh` when `needs_free` is set.
pub fn get_export_mesh(object:&TextObject)->(Option<Mesh>,bool){
 match &object.evaluated_mesh{Some(m)=>(Some(m.clone()),true),None=>(None,false)}
}
pub fn free_export_mesh(mesh:Option<Mesh>)->bool{mesh.is_some()}
#[cfg(test)]mod tests{use super::*;
#[test]fn owned_copy(){let o=TextObject{evaluated_mesh:Some(Mesh{name:"t".into(),..Default::default()}),..Default::default()};let(m,free)=get_export_mesh(&o);assert!(free);assert!(free_export_mesh(m));}
#[test]fn none(){let(m,free)=get_export_mesh(&TextObject::default());assert!(m.is_none()&&!free);}
}
