//! Rust mirror of `source/blender/nodes/NOD_composite.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_composite.hh";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written-partial: render tagging and Cryptomatte session internals omitted";

#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct Node{pub idname:String,pub outputs:Vec<String>,pub cryptomatte_layers:Vec<String>,pub render_tagged:bool}
#[derive(Clone,Debug,Default)] pub struct Scene{pub name:String,pub compositing_nodes:Vec<Node>}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct CryptomatteSession{pub layers:Vec<String>}
pub const NTREE_TYPE_COMPOSITE:&str="CompositorNodeTree";
pub fn register_node_tree_type_cmp()->&'static str{NTREE_TYPE_COMPOSITE}
pub fn register_node_type_cmp_custom_group()->&'static str{"CompositorNodeGroup"}
pub fn node_cmp_rlayers_outputs(node:&mut Node,view_layer_passes:&[&str]){
 node.outputs=view_layer_passes.iter().map(|s|s.to_string()).collect(); }
pub fn ntree_composit_tag_render(scene:&mut Scene){
 for n in &mut scene.compositing_nodes{ if n.idname.contains("RLayers")||n.idname.contains("Composite"){n.render_tagged=true;} } }
pub fn ntree_composit_cryptomatte_sync_from_add(node:&mut Node,layer:&str){
 if !node.cryptomatte_layers.iter().any(|l|l==layer){node.cryptomatte_layers.push(layer.into());} }
pub fn ntree_composit_cryptomatte_sync_from_remove(node:&mut Node,layer:&str){
 node.cryptomatte_layers.retain(|l|l!=layer); }
pub fn ntree_composit_cryptomatte_add_socket(node:&mut Node){
 let name=format!("Crypto{}",node.outputs.iter().filter(|o|o.starts_with("Crypto")).count());
 node.outputs.push(name); }
pub fn ntree_composit_cryptomatte_remove_socket(node:&mut Node)->bool{
 if let Some(i)=node.outputs.iter().rposition(|o|o.starts_with("Crypto")){node.outputs.remove(i);true}else{false} }
pub fn ntree_composit_cryptomatte_layer_prefix(node:&Node)->String{
 node.cryptomatte_layers.first().map(|l|format!("{l}.")).unwrap_or_default() }
pub fn ntree_composit_cryptomatte_update_layer_names(node:&mut Node,names:&[String]){node.cryptomatte_layers=names.to_vec();}
pub fn ntree_composit_cryptomatte_session(node:&Node)->CryptomatteSession{CryptomatteSession{layers:node.cryptomatte_layers.clone()}}
#[cfg(test)] mod tests{use super::*;#[test]fn crypto(){
 let mut n=Node::default();ntree_composit_cryptomatte_add_socket(&mut n);
 assert!(ntree_composit_cryptomatte_remove_socket(&mut n));assert!(!ntree_composit_cryptomatte_remove_socket(&mut n));}}
