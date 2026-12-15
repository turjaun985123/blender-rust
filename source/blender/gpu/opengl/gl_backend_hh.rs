// Rust conversion of upstream Blender `source/blender/gpu/opengl/gl_backend.hh` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_backend.hh";
pub const ORIGINAL_LINES: u32 = 238;
pub const STATUS: &str = "written-partial: RenderDoc capture and GHOST context creation recorded as actions";

use std::collections::HashSet;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum AllocKind{Context,Batch,Fence,WorkInFlight,FrameBuffer,IndexBuf,PixelBuffer,QueryPool,Shader,Texture,TexturePool,UniformBuf,StorageBuf,VertBuf}
#[derive(Clone,Debug,PartialEq)]
pub enum Action{PlatformInit,CapabilitiesInit,LogExtensions,LogWorkarounds,SamplersInit,PlatformExit,SamplersFree,Alloc{kind:AllocKind,name:String,size:usize},ApplyState,DispatchCompute([i32;3]),BindDispatchIndirect(u64),MemoryBarrierCommand,DispatchComputeIndirect,UnbindDispatchIndirect,ClearShaderCache,DebugCaptureBegin(String),DebugCaptureEnd,Unsupported(&'static str)}
#[derive(Clone,Debug,Default)]
pub struct GlBackend{pub valid_contexts:HashSet<i32>,pub use_subprocess_shader_compilations:bool,pub compiler:Option<String>,pub next_id:u64,pub actions:Vec<Action>}
impl GlBackend{
    pub fn new()->Self{let mut b=Self{next_id:1,..Self::default()};
        b.actions.extend([Action::PlatformInit,Action::CapabilitiesInit,Action::LogExtensions,Action::LogWorkarounds,Action::SamplersInit]);b}
    pub fn init_resources(&mut self){self.compiler=Some(if self.use_subprocess_shader_compilations{"GLSubprocessShaderCompiler".into()}else{"GLShaderCompiler".into()});}
    pub fn delete_resources(&mut self){self.actions.push(Action::SamplersFree);self.compiler=None;}
    fn alloc(&mut self,kind:AllocKind,name:&str,size:usize)->u64{let id=self.next_id;self.next_id+=1;self.actions.push(Action::Alloc{kind,name:name.into(),size});id}
    pub fn context_alloc(&mut self)->u64{self.alloc(AllocKind::Context,"",0)}
    pub fn add_context_id(&mut self,id:i32){self.valid_contexts.insert(id);}
    pub fn remove_context_id(&mut self,id:i32){self.valid_contexts.remove(&id);}
    pub fn is_valid_context_id(&self,id:i32)->bool{self.valid_contexts.contains(&id)}
    pub fn batch_alloc(&mut self)->u64{self.alloc(AllocKind::Batch,"",0)}
    pub fn fence_alloc(&mut self)->u64{self.alloc(AllocKind::Fence,"",0)}
    pub fn work_in_flight_alloc(&mut self,max_in_flight:usize)->u64{self.alloc(AllocKind::WorkInFlight,"",max_in_flight)}
    pub fn framebuffer_alloc(&mut self,name:&str)->u64{self.alloc(AllocKind::FrameBuffer,name,0)}
    pub fn indexbuf_alloc(&mut self)->u64{self.alloc(AllocKind::IndexBuf,"",0)}
    pub fn pixelbuf_alloc(&mut self,size:usize)->u64{self.alloc(AllocKind::PixelBuffer,"",size)}
    pub fn querypool_alloc(&mut self)->u64{self.alloc(AllocKind::QueryPool,"",0)}
    pub fn shader_alloc(&mut self,name:&str)->u64{self.alloc(AllocKind::Shader,name,0)}
    pub fn texture_alloc(&mut self,name:&str)->u64{self.alloc(AllocKind::Texture,name,0)}
    pub fn texturepool_alloc(&mut self)->u64{self.alloc(AllocKind::TexturePool,"",0)}
    pub fn uniformbuf_alloc(&mut self,size:usize,name:&str)->u64{self.alloc(AllocKind::UniformBuf,name,size)}
    pub fn storagebuf_alloc(&mut self,size:usize,name:&str)->u64{self.alloc(AllocKind::StorageBuf,name,size)}
    pub fn vertbuf_alloc(&mut self)->u64{self.alloc(AllocKind::VertBuf,"",0)}
    pub fn tlas_alloc(&mut self)->Option<u64>{self.actions.push(Action::Unsupported("OpenGL doesn't support Ray Queries"));None}
    pub fn blas_alloc(&mut self)->Option<u64>{self.actions.push(Action::Unsupported("OpenGL doesn't support Ray Queries"));None}
    pub fn compute_dispatch(&mut self,x:i32,y:i32,z:i32){self.actions.push(Action::ApplyState);if x!=0&&y!=0&&z!=0{self.actions.push(Action::DispatchCompute([x,y,z]));}}
    pub fn compute_dispatch_indirect(&mut self,indirect_buf:u64){self.actions.extend([Action::ApplyState,Action::BindDispatchIndirect(indirect_buf),Action::MemoryBarrierCommand,Action::DispatchComputeIndirect,Action::UnbindDispatchIndirect]);}
    pub fn shader_cache_dir_clear_old(&mut self){self.actions.push(Action::ClearShaderCache);}
    pub fn render_begin(&mut self){}pub fn render_end(&mut self){}pub fn render_step(&mut self,_force:bool){}
    pub fn debug_capture_begin(&mut self,title:&str)->bool{self.actions.push(Action::DebugCaptureBegin(title.into()));true}
    pub fn debug_capture_end(&mut self){self.actions.push(Action::DebugCaptureEnd);}
}
impl Drop for GlBackend{fn drop(&mut self){self.actions.push(Action::PlatformExit);}}
#[cfg(test)]mod tests{use super::*;#[test]fn allocs_and_contexts(){let mut b=GlBackend::new();b.add_context_id(3);assert!(b.is_valid_context_id(3));b.remove_context_id(3);assert!(!b.is_valid_context_id(3));assert!(b.tlas_alloc().is_none());}
#[test]fn zero_dispatch_skipped(){let mut b=GlBackend::new();b.compute_dispatch(0,1,1);assert!(!b.actions.iter().any(|a|matches!(a,Action::DispatchCompute(_))));}}
