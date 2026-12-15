//! Rust conversion of upstream Blender `source/blender/gpu/opengl/gl_context.cc` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_context.cc";
pub const ORIGINAL_LINES: u32 = 384;
pub const STATUS: &str = "written-partial: native GHOST activation, glFlush/glFinish, object deletion and vendor memory-info queries recorded as actions";

use std::collections::HashSet;
#[derive(Clone,Debug,PartialEq)]
pub enum Action{ActivateGhost,DeactivateGhost,InitDebugCallbacks,CreateDefaultAttrVbo,Flush,Finish,DeleteVertexArrays(Vec<u32>),DeleteFramebuffers(Vec<u32>),DeleteBuffers(Vec<u32>),DeleteTextures(Vec<u32>),DeleteShaders(Vec<u32>),DeletePrograms(Vec<u32>),QueryMemoryInfo(&'static str)}
#[derive(Clone,Debug,Default)]
pub struct OrphanList{pub handles:Vec<u32>}
impl OrphanList{pub fn append(&mut self,h:u32){if h!=0{self.handles.push(h);}}pub fn clear(&mut self)->Vec<u32>{std::mem::take(&mut self.handles)}}
#[derive(Clone,Debug,Default)]
pub struct GlSharedOrphanLists{pub textures:OrphanList,pub buffers:OrphanList,pub shaders:OrphanList,pub programs:OrphanList}
impl GlSharedOrphanLists{pub fn orphans_clear(&mut self,actions:&mut Vec<Action>){
    for (list,make) in [(&mut self.textures,Action::DeleteTextures as fn(Vec<u32>)->Action),(&mut self.buffers,Action::DeleteBuffers),(&mut self.shaders,Action::DeleteShaders),(&mut self.programs,Action::DeletePrograms)]{
        let h=list.clear();if !h.is_empty(){actions.push(make(h));}}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum StereoMode{Mono,Stereo}
pub fn default_framebuffer_attachments(stereo:bool)->Vec<&'static str>{
    if stereo{vec!["front_left","back_left","front_right","back_right"]}else{vec!["front_left","back_left"]}}
#[derive(Clone,Debug,Default)]
pub struct GlContext{
    pub ghost_context:Option<u64>,pub active:bool,pub default_attr_vbo:u32,
    pub bound_ubo_slots:u16,pub bound_ssbo_slots:u16,
    pub vao_caches:HashSet<u64>,pub orphaned_vertarrays:Vec<u32>,pub orphaned_framebuffers:Vec<u32>,
    pub shared:GlSharedOrphanLists,pub extensions:Vec<String>,pub frame_count:u64,pub actions:Vec<Action>,
}
impl GlContext{
    pub fn new(ghost_context:u64)->Self{let mut c=Self{ghost_context:Some(ghost_context),default_attr_vbo:1,..Self::default()};
        c.actions.push(Action::InitDebugCallbacks);c.actions.push(Action::CreateDefaultAttrVbo);c}
    pub fn activate(&mut self){self.active=true;self.actions.push(Action::ActivateGhost);}
    pub fn deactivate(&mut self){self.active=false;self.actions.push(Action::DeactivateGhost);}
    pub fn begin_frame(&mut self){self.frame_count+=1;self.orphans_clear();}
    pub fn end_frame(&mut self){self.flush();}
    pub fn flush(&mut self){self.actions.push(Action::Flush);}
    pub fn finish(&mut self){self.actions.push(Action::Finish);}
    pub fn orphans_add(list:&mut Vec<u32>,id:u32){if id!=0{list.push(id);}}
    pub fn orphans_clear(&mut self){
        if !self.orphaned_vertarrays.is_empty(){self.actions.push(Action::DeleteVertexArrays(std::mem::take(&mut self.orphaned_vertarrays)));}
        if !self.orphaned_framebuffers.is_empty(){self.actions.push(Action::DeleteFramebuffers(std::mem::take(&mut self.orphaned_framebuffers)));}
        let mut a=vec![];self.shared.orphans_clear(&mut a);self.actions.extend(a);}
    pub fn vao_free(&mut self,id:u32){Self::orphans_add(&mut self.orphaned_vertarrays,id);}
    pub fn fbo_free(&mut self,id:u32){Self::orphans_add(&mut self.orphaned_framebuffers,id);}
    pub fn buffer_free(&mut self,id:u32){self.shared.buffers.append(id);}
    pub fn texture_free(&mut self,id:u32){self.shared.textures.append(id);}
    pub fn shader_free(&mut self,id:u32){self.shared.shaders.append(id);}
    pub fn program_free(&mut self,id:u32){self.shared.programs.append(id);}
    pub fn vao_cache_register(&mut self,c:u64){self.vao_caches.insert(c);}
    pub fn vao_cache_unregister(&mut self,c:u64){self.vao_caches.remove(&c);}
    pub fn has_extension(&self,n:&str)->bool{self.extensions.iter().any(|e|e==n)}
    /// Vendor memory-info: NVX reports total/available KB, ATI free KB only.
    pub fn memory_statistics_get(&mut self,nvx:Option<(i32,i32)>,ati_free:Option<i32>)->(i32,i32){
        if self.has_extension("GL_NVX_gpu_memory_info"){self.actions.push(Action::QueryMemoryInfo("GL_NVX_gpu_memory_info"));if let Some((t,f))=nvx{return (t.max(0),f.max(0));}}
        if self.has_extension("GL_ATI_meminfo"){self.actions.push(Action::QueryMemoryInfo("GL_ATI_meminfo"));if let Some(f)=ati_free{return (0,f.max(0));}}
        (0,0)}
    pub fn process_frame_timings(&mut self,queries:&[(String,i64,i64,bool)])->Vec<(String,i64)>{
        queries.iter().filter(|q|q.3).map(|q|(q.0.clone(),q.2-q.1)).collect()}
}
#[cfg(test)]mod tests{use super::*;
#[test]fn stereo_attachments(){assert_eq!(default_framebuffer_attachments(true).len(),4);assert_eq!(default_framebuffer_attachments(false).len(),2);}
#[test]fn memory_stats_vendor(){let mut c=GlContext::new(1);c.extensions.push("GL_NVX_gpu_memory_info".into());assert_eq!(c.memory_statistics_get(Some((8192,4096)),None),(8192,4096));}
#[test]fn orphans_deferred(){let mut c=GlContext::new(1);c.texture_free(9);assert!(c.actions.iter().all(|a|!matches!(a,Action::DeleteTextures(_))));c.begin_frame();assert!(c.actions.iter().any(|a|matches!(a,Action::DeleteTextures(_))));}}
