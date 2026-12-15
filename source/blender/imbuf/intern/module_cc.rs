//! ImBuf module init/exit and secondary GPU context lifecycle.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/module.cc";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written-partial: GPU secondary context behind GpuContextProvider trait; main-thread assert is a flag";
use std::sync::{Arc,Mutex,OwnedMutexGuard};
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
    gpu_context_mutex:Arc<Mutex<()>>,
    provider:P,
}
impl<P:GpuContextProvider> Module<P>{
    pub fn new(provider:P)->Self{
        Self{gpu_context:None,gpu_context_mutex:Arc::new(Mutex::new(())),provider} }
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
        ->OwnedMutexGuard<()>{
        let ctx=self.gpu_context.as_ref().expect("gpu context ensured");
        let guard=self.gpu_context_mutex.clone().lock_owned().unwrap();
        self.provider.activate_secondary_context(ctx);
        guard }
    pub fn deactivate_gpu_context(&mut self,
        guard:OwnedMutexGuard<()>){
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
