//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_socket_usage_inference_fwd.hh`.
//!
//! Socket usage forward declarations modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_socket_usage_inference_fwd.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 20;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Inferred usage of one socket.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketUsage{pub is_used:bool,pub is_visible:bool}
impl Default for SocketUsage{
 /// Both default to true in the original.
 fn default()->Self{Self{is_used:true,is_visible:true}}}
impl SocketUsage{
 pub fn used_and_visible()->Self{Self::default()}
 pub fn unused()->Self{Self{is_used:false,is_visible:false}}
 pub fn merge(self,other:SocketUsage)->Self{Self{
  is_used:self.is_used||other.is_used,
  is_visible:self.is_visible||other.is_visible}}
}
/// Forward-declared parameters type; the full definition lives in
/// the usage inference header. Modelled by its identity fields.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SocketUsageParamsRef{pub tree_name:String,pub node_name:String,
 pub socket_identifier:String}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn defaults_true(){
  let u=SocketUsage::default();assert!(u.is_used&&u.is_visible);}
 #[test]fn merge_is_or(){
  let merged=SocketUsage::unused().merge(SocketUsage::default());
  assert!(merged.is_used&&merged.is_visible);
  assert_eq!(SocketUsage::unused().merge(SocketUsage::unused()),
             SocketUsage::unused());}
}
