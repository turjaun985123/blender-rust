//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_socket.hh`.
//!
//! Socket creation/verification helpers modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_socket.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 40;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: socket verification against Main/ID users modelled as data";

/// Socket template used to create a socket on a node.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SocketTemplate{pub name:String,pub identifier:String,
 pub socket_idname:String,pub is_input:bool}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct NodeSocket{pub name:String,pub identifier:String,
 pub socket_idname:String,pub is_input:bool,pub is_linked:bool}
/// Create a socket from a template (node_add_socket_from_template).
pub fn node_add_socket_from_template(template:&SocketTemplate)->NodeSocket{
 NodeSocket{name:template.name.clone(),identifier:template.identifier.clone(),
  socket_idname:template.socket_idname.clone(),is_input:template.is_input,
  is_linked:false}}
/// Standard socket type idnames registered by
/// register_standard_node_socket_types (subset relevant here).
pub const STANDARD_SOCKET_IDNAMES:&[&str]=&[
 "NodeSocketFloat","NodeSocketInt","NodeSocketBool","NodeSocketVector",
 "NodeSocketColor","NodeSocketString","NodeSocketMenu","NodeSocketGeometry",
 "NodeSocketRotation","NodeSocketMatrix","NodeSocketIntVector",
 "NodeSocketBundle","NodeSocketClosure","NodeSocketObject",
 "NodeSocketMaterial","NodeSocketCollection","NodeSocketImage",
 "NodeSocketTexture","NodeSocketFont","NodeSocketExtend"];
pub fn is_standard_socket_type(idname:&str)->bool{
 STANDARD_SOCKET_IDNAMES.contains(&idname)}
/// Whether sockets of this type can carry fields.
pub fn socket_type_supports_fields(socket_idname:&str)->bool{
 matches!(socket_idname,
  "NodeSocketFloat"|"NodeSocketInt"|"NodeSocketBool"|"NodeSocketVector"|
  "NodeSocketColor"|"NodeSocketRotation"|"NodeSocketMatrix"|"NodeSocketIntVector")}
/// Whether sockets of this type can be stored as attributes.
pub fn socket_type_supports_attributes(socket_idname:&str)->bool{
 matches!(socket_idname,
  "NodeSocketFloat"|"NodeSocketInt"|"NodeSocketBool"|"NodeSocketVector"|
  "NodeSocketColor"|"NodeSocketRotation"|"NodeSocketIntVector")}
/// Whether sockets of this type can carry grids (volumes).
pub fn socket_type_supports_grids(socket_idname:&str)->bool{
 matches!(socket_idname,
  "NodeSocketFloat"|"NodeSocketVector"|"NodeSocketBool")}
/// Verify a node's sockets against its declaration identifiers:
/// returns identifiers that are missing or unexpected.
pub fn verify_sockets(sockets:&[NodeSocket],declared:&[&str])
 ->(Vec<String>,Vec<String>){
 let missing:Vec<String>=declared.iter()
  .filter(|d|!sockets.iter().any(|s|s.identifier==**d))
  .map(|d|d.to_string()).collect();
 let unexpected:Vec<String>=sockets.iter()
  .filter(|s|!declared.contains(&s.identifier.as_str()))
  .map(|s|s.identifier.clone()).collect();
 (missing,unexpected)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn template_creates_socket(){
  let t=SocketTemplate{name:"Value".into(),identifier:"Value".into(),
   socket_idname:"NodeSocketFloat".into(),is_input:true};
  let s=node_add_socket_from_template(&t);
  assert_eq!(s.socket_idname,"NodeSocketFloat");assert!(!s.is_linked);}
 #[test]fn capability_tables(){
  assert!(socket_type_supports_fields("NodeSocketFloat"));
  assert!(!socket_type_supports_fields("NodeSocketGeometry"));
  assert!(socket_type_supports_grids("NodeSocketVector"));
  assert!(!socket_type_supports_attributes("NodeSocketString"));
  assert!(is_standard_socket_type("NodeSocketMenu"));}
 #[test]fn verify_reports_drift(){
  let sockets=vec![NodeSocket{name:"A".into(),identifier:"A".into(),
   socket_idname:"NodeSocketFloat".into(),is_input:true,is_linked:false}];
  let (missing,unexpected)=verify_sockets(&sockets,&["A","B"]);
  assert_eq!(missing,vec!["B".to_string()]);assert!(unexpected.is_empty());}
}
