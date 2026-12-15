//! Rust mirror of `source/blender/gpu/metal/mtl_context.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_context.hh";
pub const ORIGINAL_LINES: u32 = 1017;
pub const STATUS: &str = "written-partial: Objective-C context, PSO cache objects and sampler/texture utils recorded as actions; bound-state, dirty-flag, command-buffer-manager and binding logic mirrored";

use std::collections::HashMap;
pub const MTL_MAX_UBO:usize=16;
pub const MTL_MAX_SSBO:usize=16;
pub const MTL_MAX_SAMPLER_SLOTS:usize=64;
pub const MTL_MAX_IMAGE_SLOTS:usize=8;
pub const GPU_MAX_VIEWPORTS:usize=16;
pub const MTL_FRAME_AVERAGE_COUNT:usize=15;
pub mod dirty{
    pub const NULL:u32=0;
    pub const VIEWPORT:u32=1<<0;
    pub const SCISSOR:u32=1<<1;
    pub const DEPTH_STENCIL:u32=1<<2;
    pub const PSO:u32=1<<3;
    pub const FRONT_FACING:u32=1<<4;
    pub const CULL_MODE:u32=1<<5;
    pub const ALL:u32=VIEWPORT|SCISSOR|DEPTH_STENCIL|PSO|FRONT_FACING|CULL_MODE;
}
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub enum EncoderType{
    #[default]None,Render,Blit,Compute,AccelerationStructure}
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    FramebufferBind(u64),FramebufferRestore,BeginRenderPass,TextureBind{
        unit:i32,tex:u64,sampler:u32},TextureUnbind(u64),SamplerBind{
        unit:i32,state:u32},BindPso(u64),SetViewport([f32;
    4]),SetScissor([i32;
    4]),SetDepthStencil(u32),SetCullMode(u32),SetFrontFacing(bool),BeginEncoder(EncoderType),EndEncoder,Submit,MemoryBarrier(u32),PushDebugGroup(String),PopDebugGroup,ClearBuffer(u64),Init,Cleanup}
#[derive(Clone,Debug,Default)] pub struct BoundShaderState{
    pub shader:Option<u64>,pub pso:Option<u64>,pub dirty_flags:u32}
#[derive(Clone,Debug)] pub struct RenderPassState{
    pub framebuffer:Option<u64>,pub viewports:Vec<[f32;
    4]>,pub scissors:Vec<[i32;
    4]>,pub depth_stencil_state:u32,pub cull_mode:u32,pub front_facing_clockwise:bool,pub vertex_textures:HashMap<i32,(u64,u32)>,pub fragment_textures:HashMap<i32,(u64,u32)>,pub vertex_buffers:HashMap<i32,(u64,usize)>,pub fragment_buffers:HashMap<i32,(u64,usize)>}
impl Default for RenderPassState{
    fn default()->Self{
        Self{
            framebuffer:None,viewports:vec![],scissors:vec![],depth_stencil_state:0,cull_mode:0,front_facing_clockwise:true,vertex_textures:HashMap::new(),fragment_textures:HashMap::new(),vertex_buffers:HashMap::new(),fragment_buffers:HashMap::new()}
    }
}
impl RenderPassState{
    pub fn reset_state(&mut self){
        *self=Self::default();
    }
    pub fn bind_vertex_texture(&mut self,unit:i32,tex:u64,sampler:u32){
        self.vertex_textures.insert(unit,(tex,sampler));
    }
    pub fn bind_fragment_texture(&mut self,unit:i32,tex:u64,sampler:u32){
        self.fragment_textures.insert(unit,(tex,sampler));
    }
    pub fn bind_vertex_buffer(&mut self,slot:i32,buf:u64,offset:usize){
        self.vertex_buffers.insert(slot,(buf,offset));
    }
    pub fn bind_fragment_buffer(&mut self,slot:i32,buf:u64,offset:usize){
        self.fragment_buffers.insert(slot,(buf,offset));
    }
}
#[derive(Clone,Debug,Default)] pub struct ComputeState{
    pub pso:Option<u64>,pub textures:HashMap<i32,(u64,u32)>,pub buffers:HashMap<i32,(u64,usize)>}
impl ComputeState{
    pub fn bind_pso(&mut self,pso:u64){
        self.pso=Some(pso);
    }
    pub fn bind_compute_texture(&mut self,unit:i32,tex:u64,sampler:u32){
        self.textures.insert(unit,(tex,sampler));
    }
    pub fn bind_compute_buffer(&mut self,slot:i32,buf:u64,offset:usize){
        self.buffers.insert(slot,(buf,offset));
    }
    pub fn reset(&mut self){
        *self=Self::default();
    }
}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct DepthStencilState{
    pub depth_test:u32,pub depth_write:bool,pub stencil_test:u32,pub stencil_op:u32,pub stencil_ref:u8,pub stencil_read_mask:u8,pub stencil_write_mask:u8}
impl DepthStencilState{
    pub fn hash(self)->u64{
        (self.depth_test as u64)|((self.depth_write as u64)<<3)|((self.stencil_test as u64)<<4)|((self.stencil_op as u64)<<7)|((self.stencil_ref as u64)<<10)|((self.stencil_read_mask as u64)<<18)|((self.stencil_write_mask as u64)<<26)}
}
#[derive(Clone,Debug,PartialEq,Eq,Hash)] pub struct PsoKey{
    pub shader:u64,pub vertex_descriptor_hash:u64,pub render_target_formats:Vec<u32>,pub depth_format:u32,pub blend_state:u32,pub primitive_type:u32}
#[derive(Default)] pub struct PsoCache{
    map:HashMap<PsoKey,u64>,next:u64}
impl PsoCache{
    pub fn get_or_create(&mut self,key:PsoKey)->u64{
        if let Some(&v)=self.map.get(&key){
            return v;
        }
        self.next+=1;
        let v=self.next;
        self.map.insert(key,v);
        v}
    pub fn free_cached_pso_map(&mut self){
        self.map.clear();
    }
    pub fn len(&self)->usize{
        self.map.len()}
}
#[derive(Clone,Copy,Debug,Default)] pub struct BufferBinding{
    pub buffer:Option<u64>,pub offset:usize,pub slot:i32}
#[derive(Clone,Copy,Debug,Default)] pub struct AccelerationStructureBinding{
    pub accel:Option<u64>,pub slot:i32}
#[derive(Clone,Copy,Debug,Default)] pub struct ScopeTimings{
    pub gpu_ms:f64,pub cpu_ms:f64,pub samples:u64}
impl ScopeTimings{
    pub fn record(&mut self,gpu:f64,cpu:f64){
        self.samples+=1;
        let n=self.samples.min(MTL_FRAME_AVERAGE_COUNT as u64)as f64;
        self.gpu_ms+=(gpu-self.gpu_ms)/n;
        self.cpu_ms+=(cpu-self.cpu_ms)/n;
    }
}
#[derive(Default)] pub struct CommandBufferManager{
    pub active:EncoderType,pub active_count:i32,pub draw_count:u64,pub encoder_count:u64,pub last_submission_failed:bool,pub debug_groups:Vec<String>}
impl CommandBufferManager{
    pub fn is_inside_render_pass(&self)->bool{
        self.active==EncoderType::Render}
    pub fn is_inside_blit(&self)->bool{
        self.active==EncoderType::Blit}
    pub fn is_inside_compute(&self)->bool{
        self.active==EncoderType::Compute}
    pub fn register_draw_counters(&mut self){
        self.draw_count+=1;
    }
    pub fn reset_counters(&mut self){
        self.draw_count=0;
        self.encoder_count=0;
    }
    pub fn inc_active(&mut self){
        self.active_count+=1;
    }
    pub fn dec_active(&mut self){
        self.active_count=(self.active_count-1).max(0);
    }
    pub fn wait_until_complete(&mut self){
        self.active_count=0;
    }
}
pub struct MtlContext{
    pub render_state:RenderPassState,pub compute_state:ComputeState,pub bound_shader:BoundShaderState,
    pub depth_stencil:DepthStencilState,pub pso_cache:PsoCache,pub command_buffer:CommandBufferManager,
    pub ubo_bindings:[BufferBinding;
    MTL_MAX_UBO],pub ssbo_bindings:[BufferBinding;
    MTL_MAX_SSBO],
    pub accel_bindings:Vec<AccelerationStructureBinding>,pub timings:ScopeTimings,
    pub active_framebuffer:Option<u64>,pub previous_framebuffer:Option<u64>,pub actions:Vec<Action>}
impl Default for MtlContext{
    fn default()->Self{
        Self{
            render_state:RenderPassState::default(),compute_state:ComputeState::default(),bound_shader:BoundShaderState{
                shader:None,pso:None,dirty_flags:dirty::ALL},depth_stencil:DepthStencilState::default(),pso_cache:PsoCache::default(),command_buffer:CommandBufferManager::default(),ubo_bindings:[BufferBinding::default();
            MTL_MAX_UBO],ssbo_bindings:[BufferBinding::default();
            MTL_MAX_SSBO],accel_bindings:vec![],timings:ScopeTimings::default(),active_framebuffer:None,previous_framebuffer:None,actions:vec![]}
    }
}
impl MtlContext{
    pub fn init(&mut self){
        self.actions.push(Action::Init);
    }
    pub fn cleanup(&mut self){
        self.pso_cache.free_cached_pso_map();
        self.actions.push(Action::Cleanup);
    }
    pub fn framebuffer_bind(&mut self,fb:u64){
        self.previous_framebuffer=self.active_framebuffer;
        self.active_framebuffer=Some(fb);
        self.render_state.framebuffer=Some(fb);
        self.bound_shader.dirty_flags|=dirty::PSO|dirty::VIEWPORT|dirty::SCISSOR;
        self.actions.push(Action::FramebufferBind(fb));
    }
    pub fn framebuffer_restore(&mut self){
        self.active_framebuffer=self.previous_framebuffer;
        self.actions.push(Action::FramebufferRestore);
    }
    pub fn ensure_begin_render_pass(&mut self){
        self.ensure_encoder(EncoderType::Render);
        self.actions.push(Action::BeginRenderPass);
    }
    pub fn ensure_encoder(&mut self,kind:EncoderType){
        if self.command_buffer.active!=kind{
            self.end_active_encoder();
            self.command_buffer.active=kind;
            self.command_buffer.encoder_count+=1;
            self.actions.push(Action::BeginEncoder(kind));
        }
    }
    pub fn ensure_begin_blit(&mut self){
        self.ensure_encoder(EncoderType::Blit);
    }
    pub fn ensure_begin_compute(&mut self){
        self.ensure_encoder(EncoderType::Compute);
    }
    pub fn ensure_begin_acceleration_structure(&mut self){
        self.ensure_encoder(EncoderType::AccelerationStructure);
    }
    pub fn end_active_encoder(&mut self){
        if self.command_buffer.active!=EncoderType::None{
            self.command_buffer.active=EncoderType::None;
            self.actions.push(Action::EndEncoder);
        }
    }
    pub fn texture_bind(&mut self,tex:u64,sampler:u32,unit:i32){
        self.render_state.bind_fragment_texture(unit,tex,sampler);
        self.actions.push(Action::TextureBind{
            unit,tex,sampler});
    }
    pub fn sampler_bind(&mut self,state:u32,unit:i32){
        self.actions.push(Action::SamplerBind{
            unit,state});
    }
    pub fn texture_unbind(&mut self,tex:u64){
        self.render_state.fragment_textures.retain(|_,v|v.0!=tex);
        self.render_state.vertex_textures.retain(|_,v|v.0!=tex);
        self.actions.push(Action::TextureUnbind(tex));
    }
    pub fn bind_ubo(&mut self,slot:usize,buf:u64,offset:usize){
        if slot<MTL_MAX_UBO{
            self.ubo_bindings[slot]=BufferBinding{
                buffer:Some(buf),offset,slot:slot as i32};
        }
    }
    pub fn bind_ssbo(&mut self,slot:usize,buf:u64,offset:usize){
        if slot<MTL_MAX_SSBO{
            self.ssbo_bindings[slot]=BufferBinding{
                buffer:Some(buf),offset,slot:slot as i32};
        }
    }
    pub fn set_viewport(&mut self,vp:[f32;
    4]){
        self.render_state.viewports=vec![vp];
        self.bound_shader.dirty_flags|=dirty::VIEWPORT;
        self.actions.push(Action::SetViewport(vp));
    }
    pub fn set_scissor(&mut self,s:[i32;
    4]){
        self.render_state.scissors=vec![s];
        self.bound_shader.dirty_flags|=dirty::SCISSOR;
        self.actions.push(Action::SetScissor(s));
    }
    pub fn set_cull_mode(&mut self,mode:u32){
        self.render_state.cull_mode=mode;
        self.bound_shader.dirty_flags|=dirty::CULL_MODE;
        self.actions.push(Action::SetCullMode(mode));
    }
    pub fn set_front_facing(&mut self,clockwise:bool){
        self.render_state.front_facing_clockwise=clockwise;
        self.bound_shader.dirty_flags|=dirty::FRONT_FACING;
        self.actions.push(Action::SetFrontFacing(clockwise));
    }
    pub fn apply_dirty_state(&mut self,pso:u64){
        let flags=self.bound_shader.dirty_flags;
        if flags&dirty::PSO!=0{
            self.bound_shader.pso=Some(pso);
            self.actions.push(Action::BindPso(pso));
        }
        if flags&dirty::DEPTH_STENCIL!=0{
            self.actions.push(Action::SetDepthStencil(self.depth_stencil.hash()as u32));
        }
        self.bound_shader.dirty_flags=dirty::NULL;
    }
    pub fn insert_memory_barrier(&mut self,bits:u32){
        self.actions.push(Action::MemoryBarrier(bits));
    }
    pub fn push_debug_group(&mut self,name:&str){
        self.command_buffer.debug_groups.push(name.into());
        self.actions.push(Action::PushDebugGroup(name.into()));
    }
    pub fn pop_debug_group(&mut self){
        self.command_buffer.debug_groups.pop();
        self.actions.push(Action::PopDebugGroup);
    }
    pub fn get_buffer_clear_pso(&mut self)->u64{
        self.pso_cache.get_or_create(PsoKey{
            shader:u64::MAX,vertex_descriptor_hash:0,render_target_formats:vec![],depth_format:0,blend_state:0,primitive_type:0})}
    pub fn submit(&mut self){
        self.end_active_encoder();
        self.actions.push(Action::Submit);
    }
    pub fn process_frame_timings(&mut self,gpu:f64,cpu:f64){
        self.timings.record(gpu,cpu);
    }
}
/// Texture utility helpers (blit/clear descriptors).
pub mod texture_utils{
    #[derive(Clone,Debug,PartialEq)] pub enum UtilAction{
        Blit{
            src:u64,dst:u64,mip:i32},Clear{
            tex:u64,color:[f32;
            4]},GenerateMipmaps(u64)}
    pub fn blit(src:u64,dst:u64,mip:i32)->UtilAction{
        UtilAction::Blit{
            src,dst,mip}
    }
    pub fn clear(tex:u64,color:[f32;
    4])->UtilAction{
        UtilAction::Clear{
            tex,color}
    }
    pub fn generate_mipmaps(tex:u64)->UtilAction{
        UtilAction::GenerateMipmaps(tex)}
}
/// Compute utility helpers.
pub mod compute_utils{
    #[derive(Clone,Debug,PartialEq)] pub enum UtilAction{
        Dispatch([i32;
        3]),DispatchIndirect(u64)}
    pub fn dispatch(x:i32,y:i32,z:i32)->UtilAction{
        UtilAction::Dispatch([x,y,z])}
    pub fn dispatch_indirect(buf:u64)->UtilAction{
        UtilAction::DispatchIndirect(buf)}
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn dirty_apply_clears(){
        let mut c=MtlContext::default();
        c.framebuffer_bind(3);
        c.apply_dirty_state(9);
        assert_eq!(c.bound_shader.dirty_flags,0);
        assert_eq!(c.bound_shader.pso,Some(9));
    }
    #[test]fn pso_cache_reuses(){
        let mut c=MtlContext::default();
        assert_eq!(c.get_buffer_clear_pso(),c.get_buffer_clear_pso());
    }
}
