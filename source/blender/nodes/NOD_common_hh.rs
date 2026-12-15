//! Rust mirror of `source/blender/nodes/NOD_common.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_common.hh";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum InOut{In,Out}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct NodeSocket{pub identifier:String,pub in_out:InOut,pub available:bool}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct Node{pub idname:String,pub inputs:Vec<NodeSocket>,pub outputs:Vec<NodeSocket>,pub ui_class:i32}
fn find<'a>(s:&'a [NodeSocket],id:&str,dir:InOut)->Option<&'a NodeSocket>{
 s.iter().find(|x|x.available&&x.in_out==dir&&x.identifier==id)}
pub fn node_group_find_input_socket<'a>(n:&'a Node,id:&str)->Option<&'a NodeSocket>{find(&n.inputs,id,InOut::In)}
pub fn node_group_find_output_socket<'a>(n:&'a Node,id:&str)->Option<&'a NodeSocket>{find(&n.outputs,id,InOut::Out)}
pub fn node_group_input_find_socket<'a>(n:&'a Node,id:&str)->Option<&'a NodeSocket>{node_group_find_output_socket(n,id)}
pub fn node_group_output_find_socket<'a>(n:&'a Node,id:&str)->Option<&'a NodeSocket>{node_group_find_input_socket(n,id)}
pub fn node_group_ui_class(n:&Node)->i32{n.ui_class}
#[derive(Default)] pub struct NodeDeclarationBuilder{pub sockets:Vec<NodeSocket>}
pub fn node_group_declare(b:&mut NodeDeclarationBuilder,inputs:&[&str],outputs:&[&str]){
 for id in inputs{b.sockets.push(NodeSocket{identifier:(*id).into(),in_out:InOut::In,available:true});}
 for id in outputs{b.sockets.push(NodeSocket{identifier:(*id).into(),in_out:InOut::Out,available:true});} }
#[cfg(test)] mod tests{use super::*;#[test]fn find_sockets(){
 let n=Node{idname:"Group".into(),ui_class:3,inputs:vec![NodeSocket{identifier:"a".into(),in_out:InOut::In,available:true}],outputs:vec![]};
 assert!(node_group_find_input_socket(&n,"a").is_some());assert_eq!(node_group_ui_class(&n),3);
 let mut b=NodeDeclarationBuilder::default();node_group_declare(&mut b,&["x"],&["y"]);assert_eq!(b.sockets.len(),2);}}
