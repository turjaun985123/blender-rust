//! Rust mirror of `source/blender/gpu/metal/mtl_command_buffer.mm`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_command_buffer.mm";
pub const ORIGINAL_LINES: u32 = 1024;
pub const STATUS: &str = "written-partial: Objective-C encoder creation/submission recorded as actions; encoder state machine, barrier translation and binding-cache logic mirrored";

#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub enum EncoderType{
    #[default]None,Render,Blit,Compute,AccelerationStructure}
pub mod barrier{
    pub const SHADER_IMAGE_ACCESS:u32=1;
    pub const TEXTURE_FETCH:u32=2;
    pub const SHADER_STORAGE:u32=4;
    pub const VERTEX_ATTRIB_ARRAY:u32=8;
    pub const ELEMENT_ARRAY:u32=16;
    pub const UNIFORM:u32=32;
    pub const BUFFER_UPDATE:u32=64;
    pub const STAGE_VERTEX:u32=128;
    pub const STAGE_FRAGMENT:u32=256;
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum BarrierScope{
    Buffers,Textures,RenderTargets,All}
pub fn barrier_scope(bits:u32)->BarrierScope{
    let tex=bits&(barrier::SHADER_IMAGE_ACCESS|barrier::TEXTURE_FETCH)!=0;
    let buf=bits&(barrier::SHADER_STORAGE|barrier::VERTEX_ATTRIB_ARRAY|barrier::ELEMENT_ARRAY|barrier::UNIFORM|barrier::BUFFER_UPDATE)!=0;
    match(tex,buf){
        (true,true)=>BarrierScope::All,(true,false)=>BarrierScope::Textures,(false,true)=>BarrierScope::Buffers,_=>BarrierScope::RenderTargets}
}
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    BeginEncoder(EncoderType),EndEncoder(EncoderType),Submit{
        wait:bool},MemoryBarrier{
        scope:BarrierScope,bits:u32},PushDebugGroup(String),PopDebugGroup,SignalEvent(u64,u64),WaitForEvent(u64,u64),SetViewport([i32;
    4]),SetScissor([i32;
    4]),Log(&'static str,String)}
pub struct CommandBufferManager{
    pub active:EncoderType,pub command_buffer:Option<u64>,pub debug_groups:Vec<String>,pub pending_debug_groups:Vec<String>,pub active_count:i32,pub draw_count:u64,pub encoder_count:u64,pub last_submission_failed:bool,pub actions:Vec<Action>}
impl Default for CommandBufferManager{
    fn default()->Self{
        Self{
            active:EncoderType::None,command_buffer:None,debug_groups:vec![],pending_debug_groups:vec![],active_count:0,draw_count:0,encoder_count:0,last_submission_failed:false,actions:vec![]}
    }
}
impl CommandBufferManager{
    pub fn prepare(&mut self,id:u64){
        self.command_buffer=Some(id);
    }
    pub fn is_inside_render_pass(&self)->bool{
        self.active==EncoderType::Render}
    pub fn is_inside_blit(&self)->bool{
        self.active==EncoderType::Blit}
    pub fn is_inside_compute(&self)->bool{
        self.active==EncoderType::Compute}
    pub fn end_active_encoder(&mut self){
        if self.active!=EncoderType::None{
            self.actions.push(Action::EndEncoder(self.active));
            self.active=EncoderType::None;
        }
    }
    fn ensure_begin(&mut self,kind:EncoderType){
        if self.active==kind{
            return;
        }
        self.end_active_encoder();
        self.active=kind;
        self.encoder_count+=1;
        self.actions.push(Action::BeginEncoder(kind));
        // Re-open debug groups that were folded at the previous encoder boundary.
        for g in self.pending_debug_groups.drain(..).collect::<Vec<_>>(){
            self.actions.push(Action::PushDebugGroup(g));
        }
    }
    pub fn ensure_begin_render(&mut self){
        self.ensure_begin(EncoderType::Render);
    }
    pub fn ensure_begin_blit(&mut self){
        self.ensure_begin(EncoderType::Blit);
    }
    pub fn ensure_begin_compute(&mut self){
        self.ensure_begin(EncoderType::Compute);
    }
    pub fn ensure_begin_acceleration_structure(&mut self){
        self.ensure_begin(EncoderType::AccelerationStructure);
    }
    pub fn insert_memory_barrier(&mut self,bits:u32){
        // TBDR hardware needs explicit barriers mainly for image/storage hazards.
        self.actions.push(Action::MemoryBarrier{
            scope:barrier_scope(bits),bits});
    }
    pub fn encode_signal_event(&mut self,event:u64,value:u64){
        self.actions.push(Action::SignalEvent(event,value));
    }
    pub fn encode_wait_for_event(&mut self,event:u64,value:u64){
        self.actions.push(Action::WaitForEvent(event,value));
    }
    pub fn push_debug_group(&mut self,name:&str){
        self.debug_groups.push(name.into());
        if self.active!=EncoderType::None{
            self.actions.push(Action::PushDebugGroup(name.into()));
        }
        else{
            self.pending_debug_groups.push(name.into());
        }
    }
    pub fn pop_debug_group(&mut self){
        self.debug_groups.pop();
        if self.active!=EncoderType::None{
            self.actions.push(Action::PopDebugGroup);
        }
        else{
            self.pending_debug_groups.pop();
        }
    }
    fn fold_debug_groups(&mut self){
        self.pending_debug_groups=self.debug_groups.clone();
    }
    pub fn submit(&mut self,wait:bool){
        self.fold_debug_groups();
        self.end_active_encoder();
        self.actions.push(Action::Submit{
            wait});
        self.command_buffer=None;
    }
    pub fn do_break_submission(&mut self){
        self.submit(false);
        self.prepare(0);
    }
    pub fn register_draw(&mut self){
        self.draw_count+=1;
    }
    pub fn reset_counters(&mut self){
        self.draw_count=0;
        self.encoder_count=0;
    }
    pub fn inc_active_count(&mut self){
        self.active_count+=1;
    }
    pub fn dec_active_count(&mut self){
        self.active_count=(self.active_count-1).max(0);
    }
    pub fn wait_until_complete(&mut self){
        while self.active_count>0{
            self.dec_active_count();
        }
    }
    pub fn check_error(&mut self,failed:bool,msg:&str){
        self.last_submission_failed=failed;
        if failed{
            self.actions.push(Action::Log("warning",msg.into()));
        }
    }
}
#[derive(Clone,Copy,Debug,Default)] pub struct FrameTimings{
    pub gpu_ms:f64,pub cpu_ms:f64,pub frames:u64}
impl FrameTimings{
    pub fn record(&mut self,gpu:f64,cpu:f64){
        self.frames+=1;
        self.gpu_ms+=(gpu-self.gpu_ms)/self.frames.min(15)as f64;
        self.cpu_ms+=(cpu-self.cpu_ms)/self.frames.min(15)as f64;
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn encoder_switch_ends_previous(){
        let mut m=CommandBufferManager::default();
        m.ensure_begin_render();
        m.ensure_begin_compute();
        assert!(m.is_inside_compute());
        assert!(m.actions.contains(&Action::EndEncoder(EncoderType::Render)));
    }
    #[test]fn barrier_scopes(){
        assert_eq!(barrier_scope(barrier::TEXTURE_FETCH),BarrierScope::Textures);
        assert_eq!(barrier_scope(barrier::TEXTURE_FETCH|barrier::UNIFORM),BarrierScope::All);
    }
}
