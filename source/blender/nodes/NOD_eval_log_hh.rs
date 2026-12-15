//! Rust mirror of `source/blender/nodes/NOD_eval_log.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_eval_log.hh";
pub const ORIGINAL_LINES: u32 = 547;
pub const STATUS: &str = "written-partial: allocator/thread-local storage, geometry/image log construction and warning propagation omitted";

use std::collections::{BTreeMap,BTreeSet}; use std::time::Duration;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct NamedAttributeUsage(pub u8);
impl NamedAttributeUsage{pub const NONE:Self=Self(0);pub const READ:Self=Self(1);pub const WRITE:Self=Self(2);pub const REMOVE:Self=Self(4);
 pub fn union(self,o:Self)->Self{Self(self.0|o.0)} pub fn contains(self,o:Self)->bool{self.0&o.0==o.0}}
#[derive(Clone,Debug,PartialEq)] pub enum ValueLog{
 Generic{type_name:String,repr:String},Field{type_name:String,input_tooltips:Vec<String>},
 String{value:String,truncated:bool},Geometry(Box<GeometryInfoLog>),Grid{is_empty:bool},
 Bundle(Vec<BundleItemLog>),Closure(Box<ClosureValueLog>),List{size:i64},Image(Box<ImageInfoLog>)}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct GeometryAttributeInfo{pub name:String,pub domain:Option<String>,pub data_type:Option<String>}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct VolumeGridInfo{pub name:String,pub grid_type:String}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct MeshInfo{pub verts_num:i32,pub edges_num:i32,pub faces_num:i32}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct CurveInfo{pub points_num:i32,pub splines_num:i32}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct PointCloudInfo{pub points_num:i32}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct GreasePencilInfo{pub layers_num:i32,pub layer_names:Vec<String>}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct InstancesInfo{pub instances_num:i32}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct EditDataInfo{pub has_deformed_positions:bool,pub has_deform_matrices:bool,pub gizmo_transforms_num:i32}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct VolumeInfo{pub grids:Vec<VolumeGridInfo>}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct GeometryInfoLog{pub name:String,pub attributes:Vec<GeometryAttributeInfo>,
 pub component_types:Vec<String>,pub mesh_info:Option<MeshInfo>,pub curve_info:Option<CurveInfo>,
 pub pointcloud_info:Option<PointCloudInfo>,pub grease_pencil_info:Option<GreasePencilInfo>,
 pub instances_info:Option<InstancesInfo>,pub edit_data_info:Option<EditDataInfo>,pub volume_info:Option<VolumeInfo>}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct BundleItemLog{pub key:String,pub type_name:String}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct ClosureItemLog{pub key:String,pub type_name:String}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct ClosureSource{pub orig_node_tree_session_uid:u32,pub closure_output_node_id:i32,pub compute_context_hash:u64}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct ClosureValueLog{pub inputs:Vec<ClosureItemLog>,pub outputs:Vec<ClosureItemLog>,
 pub source:Option<ClosureSource>,pub evaluations:Vec<(u32,i32,u64)>}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct ViewerItem{pub identifier:i32,pub name:String,pub value_repr:String}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct ViewerNodeLog{pub items:Vec<ViewerItem>}
impl ViewerNodeLog{pub fn main_geometry(&self)->Option<&ViewerItem>{self.items.iter().find(|i|i.name=="Geometry")}}
#[derive(Clone,Debug,PartialEq)] pub struct ImageInfoLog{pub data_size:[i32;2],pub display_size:[i32;2],pub data_offset:[i32;2],
 pub pixel_size:[f32;2],pub transformation:[[f32;3];3],pub interpolation:String,pub extension_x:String,pub extension_y:String,pub precision:String}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct NodeWarning{pub kind:String,pub message:String}
#[derive(Clone,Debug,Default)] pub struct NodeTreeLogger{
 pub parent_hash:Option<u64>,pub parent_node_id:Option<i32>,pub children_hashes:Vec<u64>,
 pub tree_orig_session_uid:Option<u32>,pub execution_time:Duration,
 pub node_warnings:Vec<(i32,NodeWarning)>,pub input_socket_values:Vec<(i32,i32,ValueLog)>,
 pub output_socket_values:Vec<(i32,i32,ValueLog)>,pub node_execution_times:Vec<(i32,Duration)>,
 pub viewer_node_logs:Vec<(i32,ViewerNodeLog)>,pub used_named_attributes:Vec<(i32,String,NamedAttributeUsage)>,
 pub debug_messages:Vec<(i32,String)>,pub evaluated_gizmo_nodes:Vec<i32>,pub node_image_previews:Vec<i32>}
impl NodeTreeLogger{pub fn log_value(&mut self,node_id:i32,socket_index:i32,is_input:bool,value:ValueLog){
  if is_input{self.input_socket_values.push((node_id,socket_index,value));}
  else{self.output_socket_values.push((node_id,socket_index,value));}}}
#[derive(Clone,Debug,Default)] pub struct NodeLog{pub warnings:BTreeSet<String>,pub execution_time:Duration,
 pub input_values:BTreeMap<i32,ValueLog>,pub output_values:BTreeMap<i32,ValueLog>,
 pub used_named_attributes:BTreeMap<String,NamedAttributeUsage>,pub debug_messages:Vec<String>,pub has_image_preview:bool}
#[derive(Clone,Debug,Default)] pub struct NodeTreeLog{
 pub nodes:BTreeMap<i32,NodeLog>,pub viewer_node_logs:BTreeMap<i32,ViewerNodeLog>,
 pub all_warnings:BTreeSet<String>,pub execution_time:Duration,
 pub existing_attributes:Vec<GeometryAttributeInfo>,pub used_named_attributes:BTreeMap<String,NamedAttributeUsage>,
 pub evaluated_gizmo_nodes:BTreeSet<i32>,pub all_layer_names:Vec<String>,
 reduced:ReducedFlags,loggers:Vec<NodeTreeLogger>}
#[derive(Clone,Copy,Debug,Default)] struct ReducedFlags{warnings:bool,times:bool,values:bool,viewer:bool,attrs:bool,used:bool,debug:bool,gizmos:bool,layers:bool,previews:bool}
impl NodeTreeLog{
 pub fn new(loggers:Vec<NodeTreeLogger>)->Self{Self{loggers,..Default::default()}}
 pub fn ensure_execution_times(&mut self){if self.reduced.times{return;}self.reduced.times=true;
  for l in&self.loggers{self.execution_time+=l.execution_time;
   for(id,d)in&l.node_execution_times{self.nodes.entry(*id).or_default().execution_time+=*d;}}}
 pub fn ensure_socket_values(&mut self){if self.reduced.values{return;}self.reduced.values=true;
  for l in self.loggers.clone(){for(id,s,v)in l.input_socket_values{self.nodes.entry(id).or_default().input_values.insert(s,v);}
   for(id,s,v)in l.output_socket_values{self.nodes.entry(id).or_default().output_values.insert(s,v);}}}
 pub fn ensure_viewer_node_logs(&mut self){if self.reduced.viewer{return;}self.reduced.viewer=true;
  for l in self.loggers.clone(){for(id,v)in l.viewer_node_logs{self.viewer_node_logs.insert(id,v);}}}
 pub fn ensure_used_named_attributes(&mut self){if self.reduced.used{return;}self.reduced.used=true;
  for l in&self.loggers{for(id,name,u)in&l.used_named_attributes{
   let e=self.used_named_attributes.entry(name.clone()).or_default();*e=e.union(*u);
   let e2=self.nodes.entry(*id).or_default().used_named_attributes.entry(name.clone()).or_default();*e2=e2.union(*u);}}}
 pub fn ensure_debug_messages(&mut self){if self.reduced.debug{return;}self.reduced.debug=true;
  for l in self.loggers.clone(){for(id,m)in l.debug_messages{self.nodes.entry(id).or_default().debug_messages.push(m);}}}
 pub fn ensure_evaluated_gizmo_nodes(&mut self){if self.reduced.gizmos{return;}self.reduced.gizmos=true;
  for l in&self.loggers{self.evaluated_gizmo_nodes.extend(l.evaluated_gizmo_nodes.iter().copied());}}
 pub fn ensure_node_image_previews(&mut self){if self.reduced.previews{return;}self.reduced.previews=true;
  for l in&self.loggers{for id in&l.node_image_previews{self.nodes.entry(*id).or_default().has_image_preview=true;}}}
 pub fn ensure_node_warnings(&mut self){if self.reduced.warnings{return;}self.reduced.warnings=true;
  for l in&self.loggers{for(id,w)in&l.node_warnings{
   self.nodes.entry(*id).or_default().warnings.insert(w.message.clone());
   self.all_warnings.insert(w.message.clone());}}}
 pub fn ensure_existing_attributes(&mut self){self.reduced.attrs=true;}
 pub fn ensure_layer_names(&mut self){if self.reduced.layers{return;}self.reduced.layers=true;
  let mut names=BTreeSet::new();
  for n in self.nodes.values(){for v in n.output_values.values(){
   if let ValueLog::Geometry(g)=v{if let Some(gp)=&g.grease_pencil_info{names.extend(gp.layer_names.iter().cloned());}}}}
  self.all_layer_names=names.into_iter().collect();}
 pub fn find_node_log(&self,id:i32)->Option<&NodeLog>{self.nodes.get(&id)}
 pub fn lookup_or_add_node_log(&mut self,id:i32)->&mut NodeLog{self.nodes.entry(id).or_default()}
 pub fn find_socket_value_log(&mut self,node_id:i32,socket_index:i32,is_input:bool)->Option<&ValueLog>{
  self.ensure_socket_values();let n=self.nodes.get(&node_id)?;
  if is_input{n.input_values.get(&socket_index)}else{n.output_values.get(&socket_index)}}
}
#[derive(Clone,Debug,Default)] pub struct ContextualNodeTreeLogs{pub tree_logs_by_zone:BTreeMap<u64,u64>}
impl ContextualNodeTreeLogs{
 pub fn get_main_tree_log(&self,zone_id:u64)->Option<u64>{self.tree_logs_by_zone.get(&zone_id).copied()}
 pub fn foreach_tree_log(&self,mut f:impl FnMut(u64)){for v in self.tree_logs_by_zone.values(){f(*v);}}}
#[derive(Default)] pub struct NodesEvalLog{loggers:BTreeMap<u64,NodeTreeLogger>,tree_logs:BTreeMap<u64,NodeTreeLog>}
impl NodesEvalLog{
 pub fn get_local_tree_logger(&mut self,hash:u64)->&mut NodeTreeLogger{self.loggers.entry(hash).or_default()}
 pub fn get_tree_log(&mut self,hash:u64)->&mut NodeTreeLog{
  if !self.tree_logs.contains_key(&hash){let l=self.loggers.get(&hash).cloned().into_iter().collect();
   self.tree_logs.insert(hash,NodeTreeLog::new(l));}
  self.tree_logs.get_mut(&hash).unwrap()}
}
pub fn string_log(s:&str,max:usize)->ValueLog{
 if s.chars().count()<=max{ValueLog::String{value:s.into(),truncated:false}}
 else{ValueLog::String{value:s.chars().take(max).collect(),truncated:true}}}
#[cfg(test)] mod tests{use super::*;#[test]fn reduce(){
 let mut l=NodeTreeLogger::default();l.execution_time=Duration::from_millis(5);
 l.log_value(1,0,false,ValueLog::List{size:3});
 l.used_named_attributes.push((1,"pos".into(),NamedAttributeUsage::READ));
 let mut t=NodeTreeLog::new(vec![l]);t.ensure_execution_times();t.ensure_execution_times();
 assert_eq!(t.execution_time,Duration::from_millis(5));
 assert!(matches!(t.find_socket_value_log(1,0,false),Some(ValueLog::List{size:3})));
 t.ensure_used_named_attributes();assert!(t.used_named_attributes["pos"].contains(NamedAttributeUsage::READ));}}
