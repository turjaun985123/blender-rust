//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_list_fwd.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_list_fwd.hh";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

use std::sync::Arc;
#[derive(Clone,Debug,PartialEq,Eq)] pub struct List<T>{pub values:Vec<T>}
pub type ListPtr<T>=Arc<List<T>>;
#[derive(Clone,Debug,PartialEq,Eq)] pub struct GList{pub type_name:String,pub size:usize}
pub type GListPtr=Arc<GList>;
pub fn is_list_type_name(name:&str)->bool{name.starts_with("List<")&&name.ends_with('>')}
#[cfg(test)] mod tests{use super::*;#[test]fn list(){
 let l:ListPtr<i32>=Arc::new(List{values:vec![1,2]});assert_eq!(l.values.len(),2);
 assert!(is_list_type_name("List<Float>"));}}
