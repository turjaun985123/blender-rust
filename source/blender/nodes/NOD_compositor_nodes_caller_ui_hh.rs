//! Rust mirror of `source/blender/nodes/NOD_compositor_nodes_caller_ui.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_compositor_nodes_caller_ui.hh";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written-partial: UI layout drawing omitted, draw-plan kept";

#[derive(Clone,Debug,PartialEq,Eq)] pub struct InterfaceSocket{pub identifier:String,pub name:String}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum DrawCmd{Header(String),Property(String)}
fn plan(kind:&str,sockets:&[InterfaceSocket])->Vec<DrawCmd>{
 let mut v=vec![DrawCmd::Header(kind.into())];
 v.extend(sockets.iter().map(|s|DrawCmd::Property(s.identifier.clone())));v }
pub fn draw_compositor_nodes_modifier_ui(sockets:&[InterfaceSocket])->Vec<DrawCmd>{plan("Compositor Nodes Modifier",sockets)}
pub fn draw_compositor_nodes_effect_ui(sockets:&[InterfaceSocket])->Vec<DrawCmd>{plan("Compositor Nodes Effect",sockets)}
#[cfg(test)] mod tests{use super::*;#[test]fn plans(){
 let s=vec![InterfaceSocket{identifier:"a".into(),name:"A".into()}];
 assert_eq!(draw_compositor_nodes_modifier_ui(&s).len(),2);assert_eq!(draw_compositor_nodes_effect_ui(&s).len(),2);}}
