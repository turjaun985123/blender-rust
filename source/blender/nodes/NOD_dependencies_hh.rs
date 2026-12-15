//! Rust mirror of `source/blender/nodes/NOD_dependencies.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_dependencies.hh";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written-partial: recursive tree gathering in .cc omitted, merge/add logic kept";

use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct ObjectDependencyInfo{pub transform:bool,pub geometry:bool,pub camera_parameters:bool,pub pose:bool}
impl ObjectDependencyInfo{pub const ALL:Self=Self{transform:true,geometry:true,camera_parameters:true,pose:true};
 pub fn merge(&mut self,o:Self){self.transform|=o.transform;self.geometry|=o.geometry;self.camera_parameters|=o.camera_parameters;self.pose|=o.pose;}}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct EvalDependencies{
 pub ids:BTreeMap<u32,String>,pub objects_info:BTreeMap<u32,ObjectDependencyInfo>,
 pub needs_own_transform:bool,pub needs_active_camera:bool,pub needs_scene_render_params:bool,pub time_dependent:bool}
impl EvalDependencies{
 pub fn add_generic_id(&mut self,uid:u32,name:&str){self.ids.entry(uid).or_insert_with(||name.into());}
 pub fn add_generic_id_full(&mut self,uid:u32,name:&str,is_object:bool){self.add_generic_id(uid,name);
  if is_object{self.objects_info.entry(uid).or_default().merge(ObjectDependencyInfo{transform:true,geometry:true,..Default::default()});}}
 pub fn add_object(&mut self,uid:u32,name:&str,info:ObjectDependencyInfo){self.add_generic_id(uid,name);
  self.objects_info.entry(uid).or_default().merge(info);}
 pub fn merge(&mut self,other:&Self){for(k,v)in&other.ids{self.add_generic_id(*k,v);}
  for(k,v)in&other.objects_info{self.objects_info.entry(*k).or_default().merge(*v);}
  self.needs_own_transform|=other.needs_own_transform;self.needs_active_camera|=other.needs_active_camera;
  self.needs_scene_render_params|=other.needs_scene_render_params;self.time_dependent|=other.time_dependent;}}
#[derive(Clone,Debug,Default)] pub struct NodeTreeDeps{pub own:EvalDependencies,pub groups:Vec<EvalDependencies>,pub cached:Option<EvalDependencies>}
pub fn gather_eval_dependencies_recursive(tree:&NodeTreeDeps)->EvalDependencies{
 let mut d=tree.own.clone();for g in&tree.groups{d.merge(g);}d}
pub fn gather_eval_dependencies_with_cache(tree:&NodeTreeDeps)->EvalDependencies{
 tree.cached.clone().unwrap_or_else(||gather_eval_dependencies_recursive(tree))}
#[cfg(test)] mod tests{use super::*;#[test]fn merge_deps(){
 let mut a=EvalDependencies::default();a.add_object(1,"Cube",ObjectDependencyInfo::ALL);
 let mut b=EvalDependencies::default();b.time_dependent=true;a.merge(&b);
 assert!(a.time_dependent&&a.objects_info[&1].pose);}}
