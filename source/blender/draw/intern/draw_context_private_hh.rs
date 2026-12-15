//! Private DRWData pools and batch-cache generation declarations.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_context_private.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_context_private.hh";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written";


#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)] pub struct ObjectId(pub u64);
#[derive(Clone,Debug,Default)] pub struct ViewData{ pub view_index:usize, pub engine_data:Vec<String>, pub has_default_framebuffer:bool }
#[derive(Clone,Debug,Default)] pub struct ModuleState{ pub initialized:bool, pub sync_count:u64, pub exit_count:u64 }
/// Memory pools / per-viewport module storage.
#[derive(Clone,Debug,Default)] pub struct DrwData{
    pub instance_data_list: Vec<u64>,
    pub smoke_textures: Vec<u64>, // freed after drawing
    pub view_data: [Option<ViewData>;2], // per stereo view
    pub curves_module: Option<ModuleState>,
    pub volume_module: Option<ModuleState>,
    pub pointcloud_module: Option<ModuleState>,
    pub gsplat_module: Option<ModuleState>,
    pub default_view: Option<u64>,
}
impl DrwData{
    pub fn modules_init(&mut self){
        for slot in [&mut self.curves_module,&mut self.volume_module,&mut self.pointcloud_module,&mut self.gsplat_module]{
            if slot.is_none(){ *slot=Some(ModuleState{initialized:true,..Default::default()}); }
        }
        if self.default_view.is_none(){ self.default_view=Some(1); }
    }
    pub fn modules_begin_sync(&mut self){
        for slot in [&mut self.curves_module,&mut self.volume_module,&mut self.pointcloud_module,&mut self.gsplat_module]{
            if let Some(m)=slot{ m.sync_count+=1; }
        }
    }
    pub fn modules_exit(&mut self){
        for slot in [&mut self.curves_module,&mut self.volume_module,&mut self.pointcloud_module,&mut self.gsplat_module]{
            if let Some(m)=slot{ m.exit_count+=1; }
        }
        self.smoke_textures.clear();
    }
    pub fn view_data_ensure(&mut self,index:usize)->&mut ViewData{
        let i=index.min(1);
        self.view_data[i].get_or_insert_with(||ViewData{view_index:i,has_default_framebuffer:true,..Default::default()})
    }
}
#[derive(Clone,Debug,Default)] pub struct TaskGraph{ pub tasks:Vec<String> }
impl TaskGraph{ pub fn add(&mut self,name:&str){ self.tasks.push(name.to_string()); } }
#[derive(Clone,Debug,Default)] pub struct MeshCdMask{ pub needed:Vec<String> }
pub fn drw_batch_cache_validate(_ob:ObjectId, cache_valid:&mut bool){ *cache_valid=true; }
pub fn drw_batch_cache_generate_requested(ob:ObjectId, graph:&mut TaskGraph){ graph.add(&format!("batch_cache:{}",ob.0)); }
pub fn drw_batch_cache_generate_requested_delayed(ob:ObjectId, generated:&mut Vec<ObjectId>){ generated.push(ob); }
pub fn drw_batch_cache_generate_requested_evaluated_mesh_or_curve(ob:ObjectId, graph:&mut TaskGraph){ graph.add(&format!("batch_cache_eval:{}",ob.0)); }
pub fn drw_mesh_get_attributes(material_attrs:&[&str], r_attrs:&mut Vec<String>, r_cd_needed:&mut MeshCdMask){
    for a in material_attrs{ if !r_attrs.iter().any(|x|x==a){ r_attrs.push(a.to_string()); r_cd_needed.needed.push(a.to_string()); } }
}
#[cfg(test)] mod tests{ use super::*; #[test] fn modules(){ let mut d=DrwData::default(); d.modules_init(); d.modules_begin_sync(); d.modules_exit();
 assert_eq!(d.curves_module.as_ref().unwrap().sync_count,1); assert!(d.view_data_ensure(1).has_default_framebuffer);} }

