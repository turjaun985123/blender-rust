// ImBuf module init/exit and secondary GPU context lifecycle.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/module.cc";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written-partial: GPU secondary context behind GpuContextProvider trait; main-thread assert is a flag";
use std::sync::{Mutex,MutexGuard,OnceLock};
// Upstream mutex is a file-static (g_gpu_context_mutex); a 'static guard
// lets activate/deactivate bracket calls like upstream lock()/unlock().
fn gpu_context_mutex()->&'static Mutex<()>{
    static GPU_CONTEXT_MUTEX:OnceLock<Mutex<()>>=OnceLock::new();
    GPU_CONTEXT_MUTEX.get_or_init(||Mutex::new(())) }
pub trait GpuContextProvider{
    type Context;
    fn create_secondary_context(&mut self)->Self::Context;
    fn destroy_secondary_context(&mut self,ctx:Self::Context);
    fn activate_secondary_context(&mut self,ctx:&Self::Context);
    fn deactivate_secondary_context(&mut self,ctx:&Self::Context);
}
pub trait ModuleHooks{
    fn filetypes_init(&mut self); fn colormanagement_init(&mut self);
    fn svg_init(&mut self);
    fn pixel_pool_set_limit(&mut self,limit:usize);
    fn filetypes_exit(&mut self); fn colormanagement_exit(&mut self);
    fn svg_exit(&mut self);
}
pub fn imb_init(hooks:&mut dyn ModuleHooks){
    hooks.filetypes_init(); hooks.colormanagement_init(); hooks.svg_init(); }
pub struct Module<P:GpuContextProvider>{
    gpu_context:Option<P::Context>,
    provider:P,
}
impl<P:GpuContextProvider> Module<P>{
    pub fn new(provider:P)->Self{
        Self{gpu_context:None,provider} }
    pub fn exit(&mut self,hooks:&mut dyn ModuleHooks){
        // Free unused pooled storage; in-use buffers stop returning to pool.
        hooks.pixel_pool_set_limit(0);
        hooks.filetypes_exit(); hooks.colormanagement_exit(); hooks.svg_exit();
        if let Some(ctx)=self.gpu_context.take(){
            self.provider.destroy_secondary_context(ctx); } }
    pub fn ensure_gpu_context(&mut self,is_main_thread:bool){
        assert!(is_main_thread);
        if self.gpu_context.is_some(){return;}
        self.gpu_context=Some(self.provider.create_secondary_context()); }
    /// Returns the lock guard; upstream holds the mutex between
    /// activate/deactivate calls.
    pub fn activate_gpu_context(&mut self)
        ->MutexGuard<'static,()>{
        let ctx=self.gpu_context.as_ref().expect("gpu context ensured");
        let guard=gpu_context_mutex().lock().unwrap();
        self.provider.activate_secondary_context(ctx);
        guard }
    pub fn deactivate_gpu_context(&mut self,
        guard:MutexGuard<'static,()>){
        let ctx=self.gpu_context.as_ref().expect("gpu context ensured");
        self.provider.deactivate_secondary_context(ctx);
        drop(guard); }
    pub fn has_gpu_context(&self)->bool{self.gpu_context.is_some()}
}
#[cfg(test)] mod tests { use super::*;
    #[derive(Default)] struct P{log:Vec<&'static str>}
    impl GpuContextProvider for P{ type Context=u32;
        fn create_secondary_context(&mut self)->u32{self.log.push("create");1}
        fn destroy_secondary_context(&mut self,_:u32){self.log.push("destroy");}
        fn activate_secondary_context(&mut self,_:&u32){self.log.push("on");}
        fn deactivate_secondary_context(&mut self,_:&u32){self.log.push("off");} }
    #[derive(Default)] struct H{log:Vec<&'static str>}
    impl ModuleHooks for H{
        fn filetypes_init(&mut self){self.log.push("ft");}
        fn colormanagement_init(&mut self){self.log.push("cm");}
        fn svg_init(&mut self){self.log.push("svg");}
        fn pixel_pool_set_limit(&mut self,l:usize){assert_eq!(l,0);self.log.push("pool");}
        fn filetypes_exit(&mut self){self.log.push("ftx");}
        fn colormanagement_exit(&mut self){self.log.push("cmx");}
        fn svg_exit(&mut self){self.log.push("svgx");} }
    #[test] fn lifecycle(){
        let mut h=H::default(); imb_init(&mut h);
        assert_eq!(h.log,vec!["ft","cm","svg"]);
        let mut m=Module::new(P::default());
        m.ensure_gpu_context(true); m.ensure_gpu_context(true);
        let g=m.activate_gpu_context(); m.deactivate_gpu_context(g);
        m.exit(&mut h);
        assert_eq!(m.provider.log,vec!["create","on","off","destroy"]);
        assert_eq!(h.log,vec!["ft","cm","svg","pool","ftx","cmx","svgx"]); } }
