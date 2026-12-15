//! Rust port of upstream `source/blender/blenkernel/intern/bake_geometry_nodes_modifier.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/bake_geometry_nodes_modifier.cc";
pub const ORIGINAL_LINES: u32 = 279;
pub const STATUS: &str = "written-partial: path-template variables modelled as map substitution; scene/object/modifier as records";

use std::collections::HashMap;
use std::path::{Path,PathBuf};
#[derive(Clone, Debug, Default)]
pub struct FrameCache{pub frames:HashMap<i32,String>,pub current_frame:Option<i32>}
impl FrameCache{ pub fn reset(&mut self){self.frames.clear();self.current_frame=None;} }
pub type SimulationNodeCache=FrameCache;
pub type BakeNodeCache=FrameCache;
#[derive(Clone, Debug, Default)]
pub struct NodeBakeCache{pub cache:FrameCache,pub frame_start:i32,pub frame_end:i32}
impl NodeBakeCache{
    pub fn reset(&mut self){self.cache.reset();}
    pub fn frame_range(&self)->(i32,i32){fix_frame_range(self.frame_start,self.frame_end)}
}
#[derive(Clone, Debug, Default)]
pub struct ModifierCache{
    pub simulation:HashMap<i32,SimulationNodeCache>,
    pub bake:HashMap<i32,BakeNodeCache>,
    pub node_bake:HashMap<i32,NodeBakeCache>,
}
impl ModifierCache{
    pub fn get_simulation_node_cache(&mut self,id:i32)->&mut SimulationNodeCache{self.simulation.entry(id).or_default()}
    pub fn get_bake_node_cache(&mut self,id:i32)->&mut BakeNodeCache{self.bake.entry(id).or_default()}
    pub fn get_node_bake_cache(&mut self,id:i32)->&mut NodeBakeCache{self.node_bake.entry(id).or_default()}
    pub fn reset_cache(&mut self,id:i32){
        if let Some(c)=self.simulation.get_mut(&id){c.reset();}
        if let Some(c)=self.bake.get_mut(&id){c.reset();}
        if let Some(c)=self.node_bake.get_mut(&id){c.reset();}
    }
    pub fn reset_all(&mut self){
        for c in self.simulation.values_mut(){c.reset();}
        for c in self.bake.values_mut(){c.reset();}
        for c in self.node_bake.values_mut(){c.reset();}
    }
}
#[derive(Clone, Debug, Default)]
pub struct SceneSim{pub frame_start:i32,pub frame_end:i32,pub custom_simulation_range:bool,pub sim_frame_start:i32,pub sim_frame_end:i32,pub modifier_caches:Vec<ModifierCache>}
pub fn scene_simulation_states_reset(scene:&mut SceneSim){
    for c in &mut scene.modifier_caches{ for s in c.simulation.values_mut(){s.reset();} }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeTarget{Inherit,Packed,Disk}
#[derive(Clone, Debug)]
pub struct NodeBake{pub node_id:i32,pub bake_target:BakeTarget,pub custom_path:bool,pub directory:String,
    pub custom_frame_range:bool,pub frame_start:i32,pub frame_end:i32}
#[derive(Clone, Debug)]
pub struct NodesModifier{pub name:String,pub bake_directory:String,pub bake_target:BakeTarget,pub bakes:Vec<NodeBake>}
impl NodesModifier{ pub fn find_bake(&self,node_id:i32)->Option<&NodeBake>{self.bakes.iter().find(|b|b.node_id==node_id)} }
pub const FILE_MAX:usize=1024;
pub fn resolve_bake_directory(directory:&str,blend_path:&str,variables:&HashMap<String,String>)->Option<PathBuf>{
    if directory.is_empty()||directory.len()>=FILE_MAX{return None;}
    let mut dir=directory.to_string();
    // Template variables `{name}`; unknown variable fails resolution.
    while let Some(start)=dir.find('{'){
        let end=dir[start..].find('}')?+start;
        let key=&dir[start+1..end];
        let value=variables.get(key)?;
        dir.replace_range(start..=end,value);
    }
    if dir.is_empty(){return None;}
    if let Some(rel)=dir.strip_prefix("//"){
        if blend_path.is_empty(){return None;}
        let base=Path::new(blend_path).parent().unwrap_or(Path::new(""));
        return Some(base.join(rel));
    }
    let p=PathBuf::from(&dir);
    if p.is_absolute(){return Some(p);}
    if blend_path.is_empty(){return None;}
    Some(Path::new(blend_path).parent().unwrap_or(Path::new("")).join(p))
}
pub fn get_modifier_bake_path(nmd:&NodesModifier,blend_path:&str,vars:&HashMap<String,String>)->Option<PathBuf>{
    resolve_bake_directory(&nmd.bake_directory,blend_path,vars)
}
pub fn get_node_bake_target(nmd:&NodesModifier,node_id:i32)->Option<BakeTarget>{
    let bake=nmd.find_bake(node_id)?;
    if bake.bake_target!=BakeTarget::Inherit{return Some(bake.bake_target);}
    if nmd.bake_target!=BakeTarget::Inherit{return Some(nmd.bake_target);}
    Some(BakeTarget::Packed)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BakePath{pub bake_dir:PathBuf,pub meta_dir:PathBuf,pub blobs_dir:PathBuf}
impl BakePath{pub fn from_single_root(root:PathBuf)->Self{Self{meta_dir:root.join("meta"),blobs_dir:root.join("blobs"),bake_dir:root}}}
pub fn get_node_bake_path(nmd:&NodesModifier,node_id:i32,blend_path:&str,vars:&HashMap<String,String>)->Option<BakePath>{
    let bake=nmd.find_bake(node_id)?;
    if bake.custom_path{
        return resolve_bake_directory(&bake.directory,blend_path,vars).map(BakePath::from_single_root);
    }
    let modifier_path=get_modifier_bake_path(nmd,blend_path,vars)?;
    Some(BakePath::from_single_root(modifier_path.join(node_id.to_string())))
}
pub fn fix_frame_range(start:i32,end:i32)->(i32,i32){(start,start+(end-start+1).max(1)-1)}
pub fn get_node_bake_frame_range(scene:&SceneSim,nmd:&NodesModifier,node_id:i32)->Option<(i32,i32)>{
    let bake=nmd.find_bake(node_id)?;
    if bake.custom_frame_range{return Some(fix_frame_range(bake.frame_start,bake.frame_end));}
    if scene.custom_simulation_range{return Some(fix_frame_range(scene.sim_frame_start,scene.sim_frame_end));}
    Some(fix_frame_range(scene.frame_start,scene.frame_end))
}
/// Letters kept, everything else becomes its decimal code (avoids collisions).
pub fn escape_name(name:&str)->String{
    let mut out=String::new();
    for c in name.chars(){ if c.is_ascii_alphabetic(){out.push(c);}else{out.push_str(&(c as u32).to_string());} }
    out
}
pub fn blend_file_name(blend_path:&str)->String{
    let file=Path::new(blend_path).file_name().map(|n|n.to_string_lossy().into_owned()).unwrap_or_default();
    match file.rfind('.'){ Some(i)=>format!("blendcache_{}",&file[..i]), None=>String::new() }
}
pub fn modifier_directory_name(object_name:&str,modifier_name:&str)->String{
    format!("{}_{}",escape_name(object_name),escape_name(modifier_name))
}
pub fn default_modifier_bake_directory(blend_path:&str,object_name:&str,nmd:&NodesModifier)->String{
    format!("//{}/{}",blend_file_name(blend_path),modifier_directory_name(object_name,&nmd.name))
}
pub fn default_node_bake_directory(blend_path:&str,object_name:&str,nmd:&NodesModifier,node_id:i32)->String{
    format!("{}/{}",default_modifier_bake_directory(blend_path,object_name,nmd),node_id)
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn paths_and_ranges(){
   let nmd=NodesModifier{name:"Geo Nodes".into(),bake_directory:"//bake".into(),bake_target:BakeTarget::Inherit,
     bakes:vec![NodeBake{node_id:7,bake_target:BakeTarget::Inherit,custom_path:false,directory:String::new(),custom_frame_range:false,frame_start:1,frame_end:10}]};
   assert_eq!(get_node_bake_target(&nmd,7),Some(BakeTarget::Packed));
   let p=get_node_bake_path(&nmd,7,"/proj/scene.blend",&HashMap::new()).unwrap();
   assert_eq!(p.bake_dir,Path::new("/proj/bake/7"));
   assert_eq!(fix_frame_range(10,5),(10,10));
   assert_eq!(escape_name("Cube.001"),"Cube46484849");
   assert_eq!(default_node_bake_directory("/p/scene.blend","Cube",&nmd,7),"//blendcache_scene/Cube_Geo32Nodes/7");
 }
}
