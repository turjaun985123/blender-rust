//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_list.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_list.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";

use std::sync::Arc;
#[derive(Clone,Debug,PartialEq,Eq)] pub struct List<T>{pub values:Vec<T>}
impl<T> List<T>{pub fn new(values:Vec<T>)->Self{Self{values}} pub fn len(&self)->usize{self.values.len()}
 pub fn is_empty(&self)->bool{self.values.is_empty()}}
pub type ListPtr<T>=Arc<List<T>>;
#[derive(Clone,Debug,PartialEq,Eq)] pub struct GList{pub type_name:String,pub size:usize}
pub type GListPtr=Arc<GList>;
#[cfg(test)] mod tests{use super::*;#[test]fn list(){assert_eq!(List::new(vec![1]).len(),1);}}
