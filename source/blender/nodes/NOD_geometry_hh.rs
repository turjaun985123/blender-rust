//! Rust mirror of `source/blender/nodes/NOD_geometry.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry.hh";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written-partial: layer-selection field detection reduced to name/type stand-in";

pub const NTREE_TYPE_GEOMETRY:&str="GeometryNodeTree";
pub fn register_node_tree_type_geo()->&'static str{NTREE_TYPE_GEOMETRY}
pub fn register_node_type_geo_custom_group()->&'static str{"GeometryNodeGroup"}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct InterfaceSocket{pub name:String,pub socket_type:String,pub structure_type:String}
pub fn is_layer_selection_field(socket:&InterfaceSocket)->bool{
 socket.socket_type=="NodeSocketBool"&&socket.structure_type=="Field"&&socket.name.to_lowercase().contains("layer")}
#[cfg(test)] mod tests{use super::*;#[test]fn layer(){
 assert!(is_layer_selection_field(&InterfaceSocket{name:"Layer Selection".into(),socket_type:"NodeSocketBool".into(),structure_type:"Field".into()}));
 assert!(!is_layer_selection_field(&InterfaceSocket{name:"Selection".into(),socket_type:"NodeSocketBool".into(),structure_type:"Field".into()}));}}
