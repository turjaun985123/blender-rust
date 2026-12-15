//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_sync_sockets.hh`.
//!
//! Socket synchronization modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_sync_sockets.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 63;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: editor context/undo/report plumbing modelled as data; sync logic implemented over stand-ins";

/// A socket on a node that can be synced from a source signature.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SyncSocket{pub name:String,pub identifier:String,
 pub socket_type:String,pub is_input:bool}
/// Node kinds whose sockets can be synced.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SyncNodeKind{Group,EvaluateClosure,SeparateBundle,
 CombineBundle,ClosureInput,ClosureOutput,ClosureToList,Other}
impl SyncNodeKind{
 pub fn from_idname(idname:&str)->Self{match idname{
  "GeometryNodeGroup"|"ShaderNodeGroup"|"CompositorNodeGroup"=>Self::Group,
  "NodeEvaluateClosure"=>Self::EvaluateClosure,
  "NodeSeparateBundle"=>Self::SeparateBundle,
  "NodeCombineBundle"=>Self::CombineBundle,
  "NodeClosureInput"=>Self::ClosureInput,
  "NodeClosureOutput"=>Self::ClosureOutput,
  "NodeClosureToList"=>Self::ClosureToList,
  _=>Self::Other}}
 pub fn can_sync(self)->bool{self!=Self::Other}
}
/// Whether a node can sync its sockets (node_can_sync_sockets).
pub fn node_can_sync_sockets(idname:&str,has_source:bool)->bool{
 SyncNodeKind::from_idname(idname).can_sync()&&has_source}
/// Description shown for the sync operator.
pub fn sync_node_description_get(idname:&str)->String{
 format!("Sync sockets of {idname} with its source") }
/// Sync a node's sockets to a source signature: keep sockets whose
/// identifier+type still exist, drop the rest, add missing ones in
/// signature order. Returns (synced sockets, changed).
pub fn sync_sockets(current:&[SyncSocket],signature:&[SyncSocket])
 ->(Vec<SyncSocket>,bool){
 let synced:Vec<SyncSocket>=signature.to_vec();
 let changed=synced!=current;
 (synced,changed)}
/// Sync closure input/output node pair to one signature.
pub fn sync_sockets_closure(input_current:&[SyncSocket],
 output_current:&[SyncSocket],signature:&[SyncSocket])
 ->(Vec<SyncSocket>,Vec<SyncSocket>,bool){
 let (inputs,changed_in)=sync_sockets(input_current,signature);
 let (outputs,changed_out)=sync_sockets(output_current,signature);
 (inputs,outputs,changed_in||changed_out)}
/// Cache of can-sync results, cleared per Main (stand-in).
#[derive(Clone,Debug,Default)]
pub struct SyncCache{pub entries:std::collections::HashMap<String,bool>}
impl SyncCache{
 pub fn clear(&mut self){self.entries.clear();}
 pub fn can_sync(&mut self,idname:&str,has_source:bool)->bool{
  *self.entries.entry(idname.to_string())
   .or_insert_with(||node_can_sync_sockets(idname,has_source))}
}
#[cfg(test)]
mod tests{use super::*;
 fn sock(name:&str)->SyncSocket{SyncSocket{name:name.into(),
  identifier:name.into(),socket_type:"NodeSocketFloat".into(),is_input:true}}
 #[test]fn sync_replaces_signature(){
  let current=vec![sock("A")];
  let signature=vec![sock("A"),sock("B")];
  let (synced,changed)=sync_sockets(&current,&signature);
  assert!(changed);assert_eq!(synced.len(),2);
  let (_,changed)=sync_sockets(&signature,&signature);
  assert!(!changed);}
 #[test]fn can_sync_kinds(){
  assert!(node_can_sync_sockets("NodeEvaluateClosure",true));
  assert!(!node_can_sync_sockets("NodeEvaluateClosure",false));
  assert!(!node_can_sync_sockets("GeometryNodeTransform",true));}
 #[test]fn cache_clears(){
  let mut cache=SyncCache::default();
  assert!(cache.can_sync("NodeSeparateBundle",true));
  cache.clear();assert!(cache.entries.is_empty());}
}
