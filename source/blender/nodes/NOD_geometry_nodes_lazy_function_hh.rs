// Rust mirror of `source/blender/nodes/NOD_geometry_nodes_lazy_function.hh` (upstream 7d892b4e).
// Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_lazy_function.hh";
pub const ORIGINAL_LINES: u32 = 691;
pub const STATUS: &str = "written-partial: graph building, zone/closure lazy functions, timers logging and bake/simulation internals omitted";

use std::collections::{BTreeMap,BTreeSet}; use std::time::Duration;
pub type ReferenceSetIndex=i32;
pub mod sim_input{#[derive(Clone,Debug,PartialEq)] pub enum Behavior{PassThrough,UseCache{delta_time:f32,values:Vec<String>}}}
pub mod sim_output{#[derive(Clone,Debug,PartialEq)] pub enum Behavior{PassThrough,StoreNewState,ReadSingle{values:Vec<String>},
 ReadInterpolated{mix_factor:f32,prev_values:Vec<String>,next_values:Vec<String>},ReadError{message:String}}}
#[derive(Clone,Debug,PartialEq)] pub struct SimulationZoneBehavior{pub input:sim_input::Behavior,pub output:sim_output::Behavior,pub has_data_block_map:bool}
pub trait GeoNodesSimulationParams{fn get(&self,zone_id:i32)->Option<&SimulationZoneBehavior>;}
#[derive(Clone,Debug,PartialEq)] pub struct BakeNodeBehavior{pub behavior:sim_output::Behavior,pub has_data_block_map:bool}
pub trait GeoNodesBakeParams{fn get(&self,id:i32)->Option<&BakeNodeBehavior>;}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct GeoNodesSideEffectNodes{
 pub nodes_by_context:BTreeMap<u64,Vec<i32>>,pub iterations_by_iteration_zone:BTreeMap<(u64,i32),Vec<i32>>}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct GeoNodesModifierData{pub self_object:Option<String>,pub depsgraph:Option<String>}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct GeoNodesOperatorDepsgraphs{pub active:Option<String>,pub extra:Option<String>,
 pub evaluated_ids:BTreeMap<String,String>}
impl GeoNodesOperatorDepsgraphs{pub fn get_evaluated_id(&self,id_orig:&str)->Option<&str>{
 self.evaluated_ids.get(id_orig).map(String::as_str)}}
#[derive(Clone,Debug,PartialEq)] pub struct GeoNodesOperatorData{
 pub mode:String,pub self_object_orig:Option<String>,pub has_depsgraphs:bool,
 pub input_ids:BTreeMap<String,String>,pub scene_orig:Option<String>,
 pub mouse_position:[i32;2],pub region_size:[i32;2],pub cursor_position:[f32;3],
 pub cursor_rotation:[f32;4],pub viewport_winmat:[[f32;4];4],pub viewport_viewmat:[[f32;4];4],
 pub viewport_is_perspective:bool,pub active_point_index:i32,pub active_edge_index:i32,
 pub active_face_index:i32,pub active_layer_index:i32}
impl Default for GeoNodesOperatorData{fn default()->Self{Self{mode:String::new(),self_object_orig:None,
 has_depsgraphs:false,input_ids:BTreeMap::new(),scene_orig:None,mouse_position:[0;2],region_size:[0;2],
 cursor_position:[0.0;3],cursor_rotation:[1.0,0.0,0.0,0.0],viewport_winmat:[[0.0;4];4],
 viewport_viewmat:[[0.0;4];4],viewport_is_perspective:true,active_point_index:-1,active_edge_index:-1,
 active_face_index:-1,active_layer_index:-1}}}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct GeoNodesCallData{
 pub root_ntree:Option<String>,pub has_eval_log:bool,pub has_simulation_params:bool,pub has_bake_params:bool,
 pub has_side_effect_nodes:bool,pub verbose_log_contexts:BTreeSet<u64>,
 pub modifier_data:Option<GeoNodesModifierData>,pub operator_self_object:Option<String>,pub call_depth_limit:i32}
impl Default for GeoNodesCallData{fn default()->Self{Self{root_ntree:None,has_eval_log:false,
 has_simulation_params:false,has_bake_params:false,has_side_effect_nodes:false,verbose_log_contexts:BTreeSet::new(),
 modifier_data:None,operator_self_object:None,call_depth_limit:100}}}
impl GeoNodesCallData{pub fn self_object(&self)->Option<&str>{
 self.modifier_data.as_ref().and_then(|m|m.self_object.as_deref()).or(self.operator_self_object.as_deref())}}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct GeoNodesUserData{pub call_depth_limit:i32,pub parents_num:i32,pub verbose_log:bool}
impl GeoNodesUserData{pub fn is_stack_limit_reached(&self)->bool{self.parents_num>=self.call_depth_limit}}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct GeoNodesLocalUserData{tree_logger:Option<Option<u64>>}
impl GeoNodesLocalUserData{pub fn try_get_tree_logger(&mut self,hash:Option<u64>)->Option<u64>{
 if self.tree_logger.is_none(){self.tree_logger=Some(hash);}self.tree_logger.unwrap()}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum InputUsageHintType{Never,DependsOnOutput,DynamicSocket}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct InputUsageHint{pub kind:InputUsageHintType,pub output_dependencies:Vec<i32>}
impl Default for InputUsageHint{fn default()->Self{Self{kind:InputUsageHintType::DependsOnOutput,output_dependencies:vec![]}}}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct GeometryNodeLazyFunctionGraphMapping{
 pub group_input_usage_hints:Vec<InputUsageHint>,pub bsockets_by_lf_socket:BTreeMap<i32,Vec<(i32,i32)>>,
 pub group_node_map:BTreeMap<i32,i32>,pub possible_side_effect_node_map:BTreeMap<i32,i32>,
 pub zone_node_map:BTreeMap<i32,i32>,pub lf_input_index_for_output_bsocket_usage:Vec<i32>,
 pub lf_input_index_for_reference_set_for_output:Vec<i32>,pub lf_index_by_bsocket:Vec<i32>}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct IndexRange{pub start:i32,pub size:i32}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct GeometryNodesGroupFunction{
 pub function_name:Option<String>,pub input_main:IndexRange,pub input_output_usages:IndexRange,
 pub references_range:IndexRange,pub reference_geometry_outputs:Vec<i32>,
 pub output_main:IndexRange,pub output_input_usages:IndexRange}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct GeometryNodesLazyFunctionGraphInfo{
 pub debug_name:String,pub original_tree_session_uid:u32,pub function:GeometryNodesGroupFunction,
 pub debug_zone_body_graphs:BTreeMap<i32,String>,pub mapping:GeometryNodeLazyFunctionGraphMapping,
 pub num_inline_nodes_approximate:i32}
impl GeometryNodesLazyFunctionGraphInfo{pub fn new(debug_name:&str)->Self{Self{debug_name:debug_name.into(),..Default::default()}}}
pub const NODE_TIMER_LOG_THRESHOLD:Duration=Duration::from_micros(100);
pub fn should_log_verbose_in_context(verbose:bool,contexts:&BTreeSet<u64>,hash:u64)->bool{verbose||contexts.contains(&hash)}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct LazyFunctionForLogicalOr{pub inputs_num:i32}
impl LazyFunctionForLogicalOr{pub fn new(inputs_num:i32)->Self{Self{inputs_num}}
 pub fn execute(&self,inputs:&[bool])->bool{inputs.iter().take(self.inputs_num.max(0) as usize).any(|v|*v)}}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct ZoneFunctionIndices{
 pub input_main:Vec<i32>,pub input_border_links:Vec<i32>,pub input_output_usages:Vec<i32>,
 pub input_reference_sets:BTreeMap<ReferenceSetIndex,i32>,pub output_main:Vec<i32>,
 pub output_border_link_usages:Vec<i32>,pub output_input_usages:Vec<i32>}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct ZoneBuildInfo{pub lazy_function:Option<String>,pub indices:ZoneFunctionIndices}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct ZoneBodyFunction{pub function:Option<String>,pub indices:ZoneFunctionIndices}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct EvaluateClosureFunctionIndices{
 pub input_main:Vec<i32>,pub input_output_usages:Vec<i32>,pub reference_set_by_output:BTreeMap<i32,i32>,
 pub output_main:Vec<i32>,pub output_input_usages:Vec<i32>}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct EvaluateClosureFunction{
 pub lazy_function:Option<String>,pub indices:EvaluateClosureFunctionIndices}
pub fn make_anonymous_attribute_socket_inspection_string(node_name:&str,socket_name:&str)->String{
 format!("{node_name}: {socket_name}")}
pub fn zone_wrapper_input_name(zone:&str,index:i32)->String{format!("{zone} Input {index}")}
pub fn zone_wrapper_output_name(zone:&str,index:i32)->String{format!("{zone} Output {index}")}
pub fn default_value_for_socket_type(socket_type:&str)->String{match socket_type{
 "Float"=>"0.0","Int"=>"0","Bool"=>"false","String"=>"","Vector"=>"(0, 0, 0)",_=>"None"}.into()}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct FoundNestedNodeID{pub id:i32,pub is_in_simulation:bool,pub is_in_loop:bool,pub is_in_closure:bool}
pub fn find_nested_node_id(nodes:&[FoundNestedNodeID],id:i32)->Option<FoundNestedNodeID>{
 nodes.iter().find(|n|n.id==id).copied()}
#[cfg(test)] mod tests{use super::*;#[test]fn lazy(){
 assert!(LazyFunctionForLogicalOr::new(2).execute(&[false,true,true]));
 assert!(!GeoNodesUserData{call_depth_limit:100,parents_num:3,verbose_log:true}.is_stack_limit_reached());
 assert_eq!(default_value_for_socket_type("Float"),"0.0");}}
