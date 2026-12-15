//! Rust mirror of `source/blender/gpu/metal/mtl_backend.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_backend.hh";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written";

use std::sync::OnceLock;
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub struct MtlCapabilities{
    pub max_color_render_targets:i32,pub supports_ray_tracing:bool,pub gpu_family:u32}
#[derive(Clone,Debug,PartialEq)] pub enum AllocKind{
    Context,Batch,Fence,WorkInFlight(u32),FrameBuffer(String),IndexBuf,PixelBuffer(usize),QueryPool,Shader(String),Texture(String),TexturePool,UniformBuf(usize,String),StorageBuf(usize,u32,String),VertBuf,TopLevelAs(String),BottomLevelAs(String)}
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    InitResources,DeleteResources,ComputeDispatch([i32;
    3]),ComputeDispatchIndirect(u64),Alloc(AllocKind),RenderBegin,RenderEnd,RenderStep{
        force_release:bool},PlatformInit,PlatformExit,CapabilitiesInit,ShaderCacheDirClearOld}
pub struct MtlBackend{
    capabilities:MtlCapabilities,platform_ready:bool,inside_render_boundary:bool,next_id:u64,pub actions:Vec<Action>}
static CAPABILITIES:OnceLock<MtlCapabilities>=OnceLock::new();
impl Default for MtlBackend{
    fn default()->Self{
        Self{
            capabilities:MtlCapabilities{
                max_color_render_targets:4,supports_ray_tracing:false,gpu_family:0},platform_ready:false,inside_render_boundary:false,next_id:1,actions:vec![]}
    }
}
impl MtlBackend{
    pub fn capabilities()->&'static MtlCapabilities{
        CAPABILITIES.get_or_init(||MtlCapabilities{
            max_color_render_targets:4,supports_ray_tracing:false,gpu_family:0})}
    pub fn metal_is_supported(device_present:bool)->bool{
        device_present}
    pub fn init_resources(&mut self){
        self.actions.push(Action::InitResources);
    }
    pub fn delete_resources(&mut self){
        self.platform_exit();
        self.actions.push(Action::DeleteResources);
    }
    pub fn compute_dispatch(&mut self,x:i32,y:i32,z:i32){
        self.actions.push(Action::ComputeDispatch([x,y,z]));
    }
    pub fn compute_dispatch_indirect(&mut self,buf:u64){
        self.actions.push(Action::ComputeDispatchIndirect(buf));
    }
    fn alloc(&mut self,kind:AllocKind)->u64{
        let id=self.next_id;
        self.next_id+=1;
        self.actions.push(Action::Alloc(kind));
        id}
    pub fn context_alloc(&mut self)->u64{
        self.platform_and_capabilities_ensure();
        self.alloc(AllocKind::Context)}
    pub fn batch_alloc(&mut self)->u64{
        self.alloc(AllocKind::Batch)}
    pub fn fence_alloc(&mut self)->u64{
        self.alloc(AllocKind::Fence)}
    pub fn work_in_flight_alloc(&mut self,max:u32)->u64{
        self.alloc(AllocKind::WorkInFlight(max))}
    pub fn framebuffer_alloc(&mut self,name:&str)->u64{
        self.alloc(AllocKind::FrameBuffer(name.into()))}
    pub fn indexbuf_alloc(&mut self)->u64{
        self.alloc(AllocKind::IndexBuf)}
    pub fn pixelbuf_alloc(&mut self,size:usize)->u64{
        self.alloc(AllocKind::PixelBuffer(size))}
    pub fn querypool_alloc(&mut self)->u64{
        self.alloc(AllocKind::QueryPool)}
    pub fn shader_alloc(&mut self,name:&str)->u64{
        self.alloc(AllocKind::Shader(name.into()))}
    pub fn texture_alloc(&mut self,name:&str)->u64{
        self.alloc(AllocKind::Texture(name.into()))}
    pub fn texturepool_alloc(&mut self)->u64{
        self.alloc(AllocKind::TexturePool)}
    pub fn uniformbuf_alloc(&mut self,size:usize,name:&str)->u64{
        self.alloc(AllocKind::UniformBuf(size,name.into()))}
    pub fn storagebuf_alloc(&mut self,size:usize,usage:u32,name:&str)->u64{
        self.alloc(AllocKind::StorageBuf(size,usage,name.into()))}
    pub fn vertbuf_alloc(&mut self)->u64{
        self.alloc(AllocKind::VertBuf)}
    pub fn tlas_alloc(&mut self,name:&str)->u64{
        self.alloc(AllocKind::TopLevelAs(name.into()))}
    pub fn blas_alloc(&mut self,name:&str)->u64{
        self.alloc(AllocKind::BottomLevelAs(name.into()))}
    pub fn shader_cache_dir_clear_old(&mut self){
        self.actions.push(Action::ShaderCacheDirClearOld);
    }
    pub fn render_begin(&mut self){
        self.inside_render_boundary=true;
        self.actions.push(Action::RenderBegin);
    }
    pub fn render_end(&mut self){
        self.inside_render_boundary=false;
        self.actions.push(Action::RenderEnd);
    }
    pub fn render_step(&mut self,force_release:bool){
        self.actions.push(Action::RenderStep{
            force_release});
    }
    pub fn is_inside_render_boundary(&self)->bool{
        self.inside_render_boundary}
    fn platform_and_capabilities_ensure(&mut self){
        if !self.platform_ready{
            self.platform_ready=true;
            self.actions.push(Action::PlatformInit);
            self.actions.push(Action::CapabilitiesInit);
        }
    }
    fn platform_exit(&mut self){
        if self.platform_ready{
            self.platform_ready=false;
            self.actions.push(Action::PlatformExit);
        }
    }
}
impl Drop for MtlBackend{
    fn drop(&mut self){
        self.platform_exit();
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn alloc_ids_unique(){
        let mut b=MtlBackend::default();
        assert_ne!(b.batch_alloc(),b.shader_alloc("s"));
        b.render_begin();
        assert!(b.is_inside_render_boundary());
    }
}
