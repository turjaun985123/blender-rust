//! Rust conversion of upstream Blender `source/blender/gpu/opengl/gl_context.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_context.hh";
pub const ORIGINAL_LINES: u32 = 184;
pub const STATUS: &str = "written-partial: GHOST context handle and native GL object deletion recorded as actions";

use std::collections::HashSet;
#[derive(Clone,Debug,PartialEq)]
pub enum Action{DeleteTextures(Vec<u32>),DeleteBuffers(Vec<u32>),DeleteShaders(Vec<u32>),DeletePrograms(Vec<u32>),DeleteVertexArrays(Vec<u32>),DeleteFramebuffers(Vec<u32>),Activate,Deactivate,BeginFrame,EndFrame,Flush,Finish,DebugGroupBegin(String),DebugGroupEnd,UnbindAllUbo,UnbindAllSsbo}
#[derive(Clone,Debug,Default)]
pub struct OrphanList{pub handles:Vec<u32>}
impl OrphanList{
    pub fn append(&mut self,handle:u32){if handle!=0{self.handles.push(handle);}}
    pub fn clear(&mut self)->Vec<u32>{std::mem::take(&mut self.handles)}
    pub fn is_empty(&self)->bool{self.handles.is_empty()}
}
#[derive(Clone,Debug,Default)]
pub struct GlSharedOrphanLists{pub textures:OrphanList,pub buffers:OrphanList,pub shaders:OrphanList,pub programs:OrphanList}
impl GlSharedOrphanLists{
    pub fn orphans_clear(&mut self,actions:&mut Vec<Action>){
        let t=self.textures.clear();if !t.is_empty(){actions.push(Action::DeleteTextures(t));}
        let b=self.buffers.clear();if !b.is_empty(){actions.push(Action::DeleteBuffers(b));}
        let s=self.shaders.clear();if !s.is_empty(){actions.push(Action::DeleteShaders(s));}
        let p=self.programs.clear();if !p.is_empty(){actions.push(Action::DeletePrograms(p));}}
}
#[derive(Clone,Debug,Default)]
pub struct ExtensionSupport{
    pub debug_layer:bool,pub direct_state_access:bool,pub framebuffer_fetch:bool,pub layered_rendering:bool,
    pub vertex_shader_viewport_index:bool,pub vertex_shader_layer:bool,pub native_barycentric:bool,
    pub multi_bind:bool,pub multi_bind_image:bool,pub stencil_texturing:bool,pub texture_barrier:bool,
    pub texture_filter_anisotropic:bool,pub derivative_control:bool,
    pub debug_layer_workaround:bool,pub unused_fb_slot_workaround:bool,
}
#[derive(Clone,Debug)]
pub struct TimeQuery{pub name:String,pub handle_start:u32,pub handle_end:u32,pub finished:bool,pub cpu_start:i64,pub cpu_end:i64}
#[derive(Clone,Debug,Default)]pub struct FrameQueries{pub queries:Vec<TimeQuery>}
#[derive(Clone,Debug,Default)]
pub struct GlContext{
    pub max_cubemap_size:i32,pub max_ubo_binds:i32,pub max_ssbo_binds:i32,
    pub extensions:ExtensionSupport,pub default_attr_vbo:u32,
    pub bound_ubo_slots:u16,pub bound_ssbo_slots:u16,
    pub vao_caches:HashSet<u64>,pub framebuffers:HashSet<u64>,
    pub orphaned_vertarrays:Vec<u32>,pub orphaned_framebuffers:Vec<u32>,
    pub shared_orphans:GlSharedOrphanLists,pub frame_timings:Vec<FrameQueries>,
    pub active:bool,pub actions:Vec<Action>,
}
impl GlContext{
    pub fn new()->Self{Self::default()}
    pub fn activate(&mut self){self.active=true;self.actions.push(Action::Activate);}
    pub fn deactivate(&mut self){self.active=false;self.actions.push(Action::Deactivate);}
    pub fn begin_frame(&mut self){self.actions.push(Action::BeginFrame);self.orphans_clear();}
    pub fn end_frame(&mut self){self.actions.push(Action::EndFrame);}
    pub fn flush(&mut self){self.actions.push(Action::Flush);}
    pub fn finish(&mut self){self.actions.push(Action::Finish);}
    pub fn memory_statistics_get(&self,total_kb:i32,free_kb:i32)->(i32,i32){(total_kb.max(0),free_kb.max(0))}
    pub fn vao_free(&mut self,id:u32){if id!=0{self.orphaned_vertarrays.push(id);}}
    pub fn fbo_free(&mut self,id:u32){if id!=0{self.orphaned_framebuffers.push(id);}}
    pub fn buffer_free(&mut self,id:u32){self.shared_orphans.buffers.append(id);}
    pub fn texture_free(&mut self,id:u32){self.shared_orphans.textures.append(id);}
    pub fn shader_free(&mut self,id:u32){self.shared_orphans.shaders.append(id);}
    pub fn program_free(&mut self,id:u32){self.shared_orphans.programs.append(id);}
    pub fn vao_cache_register(&mut self,cache:u64){self.vao_caches.insert(cache);}
    pub fn vao_cache_unregister(&mut self,cache:u64){self.vao_caches.remove(&cache);}
    pub fn orphans_clear(&mut self){
        if !self.orphaned_vertarrays.is_empty(){self.actions.push(Action::DeleteVertexArrays(std::mem::take(&mut self.orphaned_vertarrays)));}
        if !self.orphaned_framebuffers.is_empty(){self.actions.push(Action::DeleteFramebuffers(std::mem::take(&mut self.orphaned_framebuffers)));}
        let mut acts=vec![];self.shared_orphans.orphans_clear(&mut acts);self.actions.extend(acts);}
    pub fn debug_group_begin(&mut self,name:&str,_index:i32){self.actions.push(Action::DebugGroupBegin(name.into()));}
    pub fn debug_group_end(&mut self){self.actions.push(Action::DebugGroupEnd);}
    pub fn debug_unbind_all_ubo(&mut self){self.bound_ubo_slots=0;self.actions.push(Action::UnbindAllUbo);}
    pub fn debug_unbind_all_ssbo(&mut self){self.bound_ssbo_slots=0;self.actions.push(Action::UnbindAllSsbo);}
    pub fn process_frame_timings(&mut self)->Vec<(String,i64)>{
        self.frame_timings.drain(..).flat_map(|f|f.queries.into_iter().filter(|q|q.finished).map(|q|(q.name,q.cpu_end-q.cpu_start)).collect::<Vec<_>>()).collect()}
}
#[cfg(test)]mod tests{use super::*;#[test]fn orphans_cleared_on_frame(){let mut c=GlContext::new();c.texture_free(5);c.vao_free(6);c.begin_frame();assert!(c.shared_orphans.textures.is_empty());assert!(c.orphaned_vertarrays.is_empty());}
#[test]fn zero_handles_ignored(){let mut c=GlContext::new();c.buffer_free(0);assert!(c.shared_orphans.buffers.is_empty());}}
