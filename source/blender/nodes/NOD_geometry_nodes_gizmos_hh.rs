// Rust mirror of `source/blender/nodes/NOD_geometry_nodes_gizmos.hh` (upstream 7d892b4e).
// Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_gizmos.hh";
pub const ORIGINAL_LINES: u32 = 146;
pub const STATUS: &str = "written-partial: editor scanning, compute contexts and back-propagation omitted, propagation tables kept";

use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct TreeGizmoPropagation{
 pub gizmo_nodes:Vec<i32>,pub gizmo_endpoint_sockets:BTreeSet<(i32,i32)>,
 pub gizmo_inputs_by_value_nodes:BTreeMap<i32,Vec<(i32,i32)>>,
 pub gizmo_inputs_by_node_inputs:BTreeMap<(i32,i32),Vec<(i32,i32)>>,
 pub gizmo_inputs_by_group_inputs:BTreeMap<String,Vec<(i32,i32)>>}
pub fn update_tree_gizmo_propagation(cached:&mut TreeGizmoPropagation,new:TreeGizmoPropagation)->bool{
 if *cached==new{true}else{*cached=new;false}}
pub fn is_builtin_gizmo_node(idname:&str)->bool{
 idname.contains("Gizmo")||matches!(idname,"GeometryNodeTransformGizmo"|"GeometryNodeDialGizmo")}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct ActiveGizmo{pub object:String,pub modifier:String,pub context_hash:u64,pub node_id:i32,pub socket_index:i32}
pub fn foreach_active_gizmo(gizmos:&[ActiveGizmo],mut f:impl FnMut(&ActiveGizmo)){for g in gizmos{f(g);}}
pub fn foreach_active_gizmo_in_modifier(gizmos:&[ActiveGizmo],object:&str,modifier:&str,mut f:impl FnMut(&ActiveGizmo)){
 for g in gizmos.iter().filter(|g|g.object==object&&g.modifier==modifier){f(g);}}
pub fn foreach_compute_context_on_gizmo_path(path:&[u64],mut f:impl FnMut(u64)){for h in path{f(*h);}}
pub fn foreach_socket_on_gizmo_path(path:&[(u64,i32,i32)],mut f:impl FnMut(u64,i32,i32)){
 for(h,n,s)in path{f(*h,*n,*s);}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum GizmoElem{Whole,Component(usize)}
pub fn get_editable_gizmo_elem(idname:&str)->GizmoElem{
 if idname.contains("Rotation"){GizmoElem::Component(1)}else{GizmoElem::Whole}}
pub fn apply_gizmo_change<F>(value:&mut f32,apply:F)where F:FnOnce(&mut f32){apply(value);}
pub fn value_node_has_gizmo(prop:&TreeGizmoPropagation,node_id:i32)->bool{
 prop.gizmo_inputs_by_value_nodes.contains_key(&node_id)}
#[cfg(test)] mod tests{use super::*;#[test]fn propagation(){
 let mut c=TreeGizmoPropagation::default();
 assert!(!update_tree_gizmo_propagation(&mut c,TreeGizmoPropagation{gizmo_nodes:vec![1],..Default::default()}));
 let same=c.clone();assert!(update_tree_gizmo_propagation(&mut c,same));
 let mut v=1.0;apply_gizmo_change(&mut v,|x|*x+=2.0);assert_eq!(v,3.0);}}
