//! Draw/submission mutexes and shared GPU context lifecycle.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_gpu_context.cc` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_gpu_context.cc";
pub const ORIGINAL_LINES: u32 = 455;
pub const STATUS: &str = "written-partial: GHOST/GPU context calls recorded as plan";


use std::sync::Mutex;
/// Ticket mutex stand-in: recursive lock counting per holder token.
#[derive(Debug,Default)]
pub struct TicketMutex{ state:Mutex<(Option<u64>,u32)> }
impl TicketMutex{
    pub fn new()->Self{Self::default()}
    /// Returns true if locked (recursive re-entry by same holder allowed).
    pub fn lock_check_recursive(&self,holder:u64)->bool{
        if let Ok(mut s)=self.state.lock(){
            match s.0{ None=>{s.0=Some(holder);s.1=1;true}
                Some(h) if h==holder=>{s.1+=1;true}
                Some(_)=>false }
        } else { false }
    }
    pub fn lock(&self,holder:u64)->bool{ self.lock_check_recursive(holder) }
    pub fn unlock(&self){
        if let Ok(mut s)=self.state.lock(){
            if s.1>0{ s.1-=1; if s.1==0{ s.0=None; } }
        }
    }
    pub fn is_locked(&self)->bool{ self.state.lock().map(|s|s.0.is_some()).unwrap_or(false) }
}
#[derive(Debug,Default)]
pub struct Mutexes{ pub draw:Option<TicketMutex>, pub submission:Option<TicketMutex> }
impl Mutexes{
    pub fn init(&mut self){ self.draw=Some(TicketMutex::new()); self.submission=Some(TicketMutex::new()); }
    pub fn exit(&mut self){ self.draw=None; self.submission=None; }
    pub fn lock_start(&self,holder:u64){ if let Some(m)=&self.draw{ debug_assert!(m.lock_check_recursive(holder)); } }
    pub fn lock_end(&self){ if let Some(m)=&self.draw{ m.unlock(); } }
    pub fn submission_start(&self,holder:u64,plan:&mut Vec<String>){
        if let Some(m)=&self.submission{ debug_assert!(m.lock_check_recursive(holder)); }
        plan.push("gpu_render_begin".into());
    }
    pub fn submission_end(&self,plan:&mut Vec<String>){
        plan.push("gpu_render_end".into());
        if let Some(m)=&self.submission{ m.unlock(); }
    }
}
/// Context shared across threads, guarded by its own ticket mutex.
#[derive(Debug)]
pub struct ContextShared{
    pub mutex:TicketMutex,
    pub system_gpu_context:u64,
    pub blender_gpu_context:u64,
    pub enabled:bool,
}
impl ContextShared{
    pub fn new(id:u64,plan:&mut Vec<String>)->Self{
        plan.push(format!("system_gpu_context_create:{id}"));
        plan.push(format!("system_gpu_context_activate:{id}"));
        plan.push(format!("gpu_context_create:{id}"));
        Self{mutex:TicketMutex::new(),system_gpu_context:id,blender_gpu_context:id+1000,enabled:false}
    }
    pub fn enable(&mut self,mutexes:&Mutexes,holder:u64,plan:&mut Vec<String>){
        mutexes.lock_start(holder);
        self.mutex.lock(holder);
        plan.push("gpu_render_begin".into());
        plan.push(format!("system_gpu_context_activate:{}",self.system_gpu_context));
        plan.push(format!("gpu_context_active_set:{}",self.blender_gpu_context));
        plan.push(format!("gpu_context_begin_frame:{}",self.blender_gpu_context));
        self.enabled=true;
    }
    pub fn is_enabled(&self,active_context:Option<u64>)->bool{ active_context==Some(self.blender_gpu_context) }
    pub fn disable(&mut self,mutexes:&Mutexes,restore:bool,is_main_thread:bool,plan:&mut Vec<String>){
        plan.push(format!("gpu_context_end_frame:{}",self.blender_gpu_context));
        if is_main_thread && restore{
            plan.push("window_reset_drawable".into());
        } else {
            plan.push(format!("system_gpu_context_release:{}",self.system_gpu_context));
            plan.push("gpu_context_active_set:none".into());
        }
        plan.push("gpu_render_end".into());
        self.mutex.unlock();
        mutexes.lock_end();
        self.enabled=false;
    }
    pub fn discard(&mut self,plan:&mut Vec<String>){
        plan.push(format!("system_gpu_context_activate:{}",self.system_gpu_context));
        plan.push(format!("gpu_context_active_set:{}",self.blender_gpu_context));
        plan.push(format!("gpu_context_discard:{}",self.blender_gpu_context));
        plan.push(format!("system_gpu_context_dispose:{}",self.system_gpu_context));
    }
}
#[derive(Debug,Default)]
pub struct GpuContexts{
    pub mutexes:Mutexes,
    pub viewport_context:Option<ContextShared>,
    pub preview_context:Option<ContextShared>,
    pub active_context:Option<u64>,
    pub background:bool,
    pub use_main_context_workaround:bool,
}
impl GpuContexts{
    pub fn create(&mut self,holder:u64,plan:&mut Vec<String>){
        debug_assert!(self.viewport_context.is_none());
        self.mutexes.init();
        self.viewport_context=Some(ContextShared::new(1,plan));
        self.preview_context=Some(ContextShared::new(2,plan));
        self.enable_ex(holder,plan);
    }
    pub fn destroy(&mut self,is_main_thread:bool,plan:&mut Vec<String>){
        debug_assert!(is_main_thread);
        if self.viewport_context.is_none(){ return; }
        self.mutexes.exit();
        if let Some(mut c)=self.viewport_context.take(){ c.discard(plan); }
        if let Some(mut c)=self.preview_context.take(){ c.discard(plan); }
        self.active_context=None;
    }
    pub fn enable_ex(&mut self,holder:u64,plan:&mut Vec<String>){
        // Split borrow: take context out, enable, put back.
        if let Some(mut ctx)=self.viewport_context.take(){
            ctx.enable(&self.mutexes,holder,plan);
            self.active_context=Some(ctx.blender_gpu_context);
            self.viewport_context=Some(ctx);
        }
    }
    pub fn disable_ex(&mut self,restore:bool,is_main_thread:bool,plan:&mut Vec<String>){
        if let Some(mut ctx)=self.viewport_context.take(){
            ctx.disable(&self.mutexes,restore,is_main_thread,plan);
            self.active_context=None;
            self.viewport_context=Some(ctx);
        }
    }
    fn preview_enable(&mut self,holder:u64,plan:&mut Vec<String>){
        if let Some(mut ctx)=self.preview_context.take(){
            ctx.enable(&self.mutexes,holder,plan);
            self.active_context=Some(ctx.blender_gpu_context);
            self.preview_context=Some(ctx);
        }
    }
    fn preview_disable(&mut self,is_main_thread:bool,plan:&mut Vec<String>){
        if let Some(mut ctx)=self.preview_context.take(){
            ctx.disable(&self.mutexes,false,is_main_thread,plan);
            self.active_context=None;
            self.preview_context=Some(ctx);
        }
    }
    pub fn enable(&mut self,holder:u64,plan:&mut Vec<String>){
        if self.background && self.viewport_context.is_none(){
            plan.push("init_gpu_offscreen".into());
        }
        self.enable_ex(holder,plan);
    }
    pub fn try_enable(&mut self,holder:u64,plan:&mut Vec<String>)->bool{
        if self.viewport_context.is_none(){ return false; }
        self.enable_ex(holder,plan); true
    }
    pub fn is_enabled(&self)->bool{
        self.viewport_context.as_ref().map(|c|c.is_enabled(self.active_context)).unwrap_or(false)
    }
    pub fn disable(&mut self,is_main_thread:bool,plan:&mut Vec<String>){ self.disable_ex(true,is_main_thread,plan); }
    pub fn system_gpu_render_context_enable(&self,ctx:u64,holder:u64,is_main_thread:bool,plan:&mut Vec<String>){
        debug_assert!(!is_main_thread);
        self.mutexes.lock_start(holder);
        plan.push(format!("system_gpu_context_activate:{ctx}"));
    }
    pub fn system_gpu_render_context_disable(&self,ctx:u64,plan:&mut Vec<String>){
        plan.push(format!("system_gpu_context_release:{ctx}"));
        self.mutexes.lock_end();
    }
    pub fn blender_gpu_render_context_enable(&mut self,ctx:u64,is_main_thread:bool,plan:&mut Vec<String>){
        debug_assert!(!is_main_thread);
        self.active_context=Some(ctx);
        plan.push(format!("gpu_context_active_set:{ctx}"));
    }
    pub fn blender_gpu_render_context_disable(&mut self,plan:&mut Vec<String>){
        plan.push("gpu_flush".into());
        self.active_context=None;
        plan.push("gpu_context_active_set:none".into());
    }
    pub fn render_context_enable(&mut self,holder:u64,render_system_ctx:Option<u64>,render_blender_ctx:u64,plan:&mut Vec<String>){
        if self.background && self.viewport_context.is_none(){ plan.push("init_gpu_offscreen".into()); }
        plan.push("gpu_render_begin".into());
        if self.use_main_context_workaround{
            plan.push("gpu_context_main_lock".into());
            self.enable(holder,plan);
            return;
        }
        if let Some(sys)=render_system_ctx{
            self.system_gpu_render_context_enable(sys,holder,false,plan);
            self.blender_gpu_render_context_enable(render_blender_ctx,false,plan);
        } else {
            self.preview_enable(holder,plan);
        }
    }
    pub fn render_context_disable(&mut self,render_system_ctx:Option<u64>,is_main_thread:bool,plan:&mut Vec<String>){
        if self.use_main_context_workaround{
            self.disable(is_main_thread,plan);
            plan.push("gpu_render_end".into());
            plan.push("gpu_context_main_unlock".into());
            return;
        }
        if let Some(sys)=render_system_ctx{
            self.blender_gpu_render_context_disable(plan);
            plan.push("gpu_render_end".into());
            self.system_gpu_render_context_disable(sys,plan);
        } else {
            self.preview_disable(is_main_thread,plan);
            plan.push("gpu_render_end".into());
        }
    }
    // XR accessors.
    pub fn system_gpu_context_get(&self)->Option<u64>{ self.viewport_context.as_ref().map(|c|c.system_gpu_context) }
    pub fn xr_blender_gpu_context_get(&self)->Option<u64>{ self.viewport_context.as_ref().map(|c|c.blender_gpu_context) }
    pub fn xr_drawing_begin(&self,holder:u64){
        self.mutexes.lock_start(holder);
        if let Some(c)=&self.viewport_context{ c.mutex.lock(holder); }
    }
    pub fn xr_drawing_end(&self){
        if let Some(c)=&self.viewport_context{ c.mutex.unlock(); }
        self.mutexes.lock_end();
    }
    pub fn release(&mut self,is_main_thread:bool,plan:&mut Vec<String>)->bool{
        if !is_main_thread{ return false; }
        let Some(ctx)=&self.viewport_context else{return false};
        if self.active_context!=Some(ctx.blender_gpu_context){ return false; }
        let sys=ctx.system_gpu_context;
        self.active_context=None;
        plan.push("gpu_context_active_set:none".into());
        plan.push(format!("system_gpu_context_release:{sys}"));
        true
    }
    pub fn activate(&mut self,drw_state:bool,is_main_thread:bool,plan:&mut Vec<String>){
        if !is_main_thread{ return; }
        if drw_state{
            if let Some(ctx)=&self.viewport_context{
                plan.push(format!("system_gpu_context_activate:{}",ctx.system_gpu_context));
                plan.push(format!("gpu_context_active_set:{}",ctx.blender_gpu_context));
                self.active_context=Some(ctx.blender_gpu_context);
            }
        } else {
            plan.push("window_reset_drawable".into());
        }
    }
}
#[cfg(test)] mod tests{ use super::*; #[test] fn context_lifecycle(){
 let mut ctx=GpuContexts::default(); let mut plan=Vec::new();
 assert!(!ctx.try_enable(1,&mut plan));
 ctx.create(1,&mut plan);
 assert!(ctx.is_enabled());
 let state=ctx.release(true,&mut plan); assert!(state);
 ctx.activate(state,true,&mut plan); assert!(ctx.is_enabled());
 ctx.disable(true,&mut plan);
 ctx.destroy(true,&mut plan);
 assert!(ctx.viewport_context.is_none());
 // Recursive ticket mutex.
 let m=TicketMutex::new(); assert!(m.lock_check_recursive(7)); assert!(m.lock_check_recursive(7));
 assert!(!m.lock_check_recursive(8)); m.unlock(); m.unlock(); assert!(!m.is_locked());} }

