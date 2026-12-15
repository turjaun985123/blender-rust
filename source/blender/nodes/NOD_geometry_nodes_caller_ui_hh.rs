//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_caller_ui.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_caller_ui.hh";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written-partial: UI layout drawing omitted, draw-plan kept";

#[derive(Clone,Debug,PartialEq,Eq)] pub struct InterfaceSocket{pub identifier:String,pub name:String}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum DrawCmd{Header(String),Property(String),OperatorRedo{tree:String,has_log:bool}}
pub fn draw_geometry_nodes_modifier_ui(sockets:&[InterfaceSocket])->Vec<DrawCmd>{
 let mut v=vec![DrawCmd::Header("Geometry Nodes".into())];
 v.extend(sockets.iter().map(|s|DrawCmd::Property(s.identifier.clone())));v }
pub fn draw_geometry_nodes_operator_redo_ui(tree:&str,has_tree_log:bool,sockets:&[InterfaceSocket])->Vec<DrawCmd>{
 let mut v=vec![DrawCmd::OperatorRedo{tree:tree.into(),has_log:has_tree_log}];
 v.extend(sockets.iter().map(|s|DrawCmd::Property(s.identifier.clone())));v }
#[cfg(test)] mod tests{use super::*;#[test]fn plans(){
 assert_eq!(draw_geometry_nodes_modifier_ui(&[]).len(),1);
 assert_eq!(draw_geometry_nodes_operator_redo_ui("T",true,&[]).len(),1);}}
