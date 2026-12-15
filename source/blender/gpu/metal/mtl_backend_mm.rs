//! Rust mirror of `source/blender/gpu/metal/mtl_backend.mm`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_backend.mm";
pub const ORIGINAL_LINES: u32 = 663;
pub const STATUS: &str = "written-partial: Objective-C device/context creation and sysctl probing recorded as actions; support classification, allocators and render-boundary logic mirrored";

#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum DeviceKind{
    Unknown,Ati,Nvidia,Intel,Apple,Software}
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum SupportLevel{
    Supported,Limited,Unsupported}
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum Architecture{
    Tbdr,Imr}
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    PlatformInit,PlatformExit,CapabilitiesInit{
        device:DeviceKind},Alloc(&'static str,u64),ComputeDispatch([i32;
    3]),ComputeDispatchIndirect(u64),RenderBegin,RenderEnd,RenderStep(bool),InitResources,DeleteResources}
pub fn classify_support(device:DeviceKind,is_apple_silicon:bool)->(SupportLevel,Architecture){
    match device{
        DeviceKind::Apple=>(SupportLevel::Supported,Architecture::Tbdr),
        DeviceKind::Ati|DeviceKind::Intel if !is_apple_silicon=>(SupportLevel::Limited,Architecture::Imr),
        DeviceKind::Nvidia=>(SupportLevel::Unsupported,Architecture::Imr),
        _=>(SupportLevel::Unsupported,Architecture::Imr)}
}
pub fn supports_barycentric_whitelist(device_name:&str)->bool{
    // Known-good discrete GPUs for barycentric-coordinate dependent features.
    let n=device_name.to_ascii_lowercase();
    n.contains("radeon pro")||n.contains("apple")}
pub fn is_apple_silicon(device_name:&str,arch:&str)->bool{
    arch=="arm64"||device_name.to_ascii_lowercase().starts_with("apple m")}
#[derive(Clone,Copy,Debug,Default)] pub struct CpuCores{
    pub performance:i32,pub efficiency:i32}
pub fn parse_core_counts(perf:Option<i32>,eff:Option<i32>,total:Option<i32>)->CpuCores{
    match(perf,eff,total){
        (Some(p),Some(e),_)=>CpuCores{
            performance:p,efficiency:e},
        (Some(p),None,Some(t))=>CpuCores{
            performance:p,efficiency:(t-p).max(0)},
        (None,None,Some(t))=>CpuCores{
            performance:t,efficiency:0},
        _=>CpuCores{
            performance:-1,efficiency:-1}
    }
}
pub struct MtlBackend{
    next:u64,inside:bool,platform_ready:bool,pub device:DeviceKind,pub support:SupportLevel,pub arch:Architecture,pub cores:CpuCores,pub actions:Vec<Action>}
impl Default for MtlBackend{
    fn default()->Self{
        Self{
            next:1,inside:false,platform_ready:false,device:DeviceKind::Unknown,support:SupportLevel::Unsupported,arch:Architecture::Imr,cores:CpuCores::default(),actions:vec![]}
    }
}
impl MtlBackend{
    pub fn platform_init(&mut self,device:DeviceKind,apple_silicon:bool){
        if self.platform_ready{
            return;
        }
        self.platform_ready=true;
        self.device=device;
        let(s,a)=classify_support(device,apple_silicon);
        self.support=s;
        self.arch=a;
        self.actions.push(Action::PlatformInit);
        self.actions.push(Action::CapabilitiesInit{
            device});
    }
    pub fn platform_exit(&mut self){
        if self.platform_ready{
            self.platform_ready=false;
            self.actions.push(Action::PlatformExit);
        }
    }
    pub fn init_resources(&mut self){
        self.actions.push(Action::InitResources);
    }
    pub fn delete_resources(&mut self){
        self.actions.push(Action::DeleteResources);
    }
    fn alloc(&mut self,kind:&'static str)->u64{
        let id=self.next;
        self.next+=1;
        self.actions.push(Action::Alloc(kind,id));
        id}
    pub fn context_alloc(&mut self)->u64{
        self.alloc("MTLContext")}
    pub fn batch_alloc(&mut self)->u64{
        self.alloc("MTLBatch")}
    pub fn fence_alloc(&mut self)->u64{
        self.alloc("MTLFence")}
    pub fn work_in_flight_alloc(&mut self)->u64{
        self.alloc("MTLWorkInFlight")}
    pub fn framebuffer_alloc(&mut self)->u64{
        self.alloc("MTLFrameBuffer")}
    pub fn indexbuf_alloc(&mut self)->u64{
        self.alloc("MTLIndexBuf")}
    pub fn pixelbuf_alloc(&mut self)->u64{
        self.alloc("MTLPixelBuffer")}
    pub fn querypool_alloc(&mut self)->u64{
        self.alloc("MTLQueryPool")}
    pub fn shader_alloc(&mut self)->u64{
        self.alloc("MTLShader")}
    pub fn texture_alloc(&mut self)->u64{
        self.alloc("MTLTexture")}
    pub fn texturepool_alloc(&mut self)->u64{
        self.alloc("TexturePoolImpl")}
    pub fn uniformbuf_alloc(&mut self)->u64{
        self.alloc("MTLUniformBuf")}
    pub fn storagebuf_alloc(&mut self)->u64{
        self.alloc("MTLStorageBuf")}
    pub fn vertbuf_alloc(&mut self)->u64{
        self.alloc("MTLVertBuf")}
    pub fn tlas_alloc(&mut self)->u64{
        self.alloc("MTLTopLevelAS")}
    pub fn blas_alloc(&mut self)->u64{
        self.alloc("MTLBottomLevelAS")}
    pub fn compute_dispatch(&mut self,x:i32,y:i32,z:i32){
        self.actions.push(Action::ComputeDispatch([x,y,z]));
    }
    pub fn compute_dispatch_indirect(&mut self,buf:u64){
        self.actions.push(Action::ComputeDispatchIndirect(buf));
    }
    pub fn render_begin(&mut self){
        self.inside=true;
        self.actions.push(Action::RenderBegin);
    }
    pub fn render_end(&mut self){
        self.inside=false;
        self.actions.push(Action::RenderEnd);
    }
    pub fn render_step(&mut self,force:bool){
        self.actions.push(Action::RenderStep(force));
    }
    pub fn is_inside_render_boundary(&self)->bool{
        self.inside}
    pub fn metal_is_supported(&self)->bool{
        self.support!=SupportLevel::Unsupported}
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn classify(){
        assert_eq!(classify_support(DeviceKind::Apple,true).0,SupportLevel::Supported);
        assert_eq!(classify_support(DeviceKind::Nvidia,false).0,SupportLevel::Unsupported);
    }
    #[test]fn cores(){
        assert_eq!(parse_core_counts(Some(4),None,Some(10)).efficiency,6);
    }
}
