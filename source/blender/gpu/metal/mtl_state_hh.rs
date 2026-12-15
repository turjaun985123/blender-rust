//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_state.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_state.hh";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct GpuState{pub write_mask:u32,pub depth_test:u32,pub stencil_test:u32,pub stencil_op:u32,pub blend:u32,pub face_culling:u32,pub clip_distances:i32,pub provoking_vertex:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct GpuStateMutable{pub stencil_ref:i32,pub stencil_mask:u32,pub stencil_write_mask:u32,pub invert_facing:bool}
#[derive(Clone,Debug,PartialEq)]
pub enum MtlStateAction{ApplyState,ForceState,Barrier(u32),TextureBind{unit:i32,tex:u64},TextureUnbind{tex:u64},TextureUnbindAll,ImageBind{unit:i32,tex:u64},ImageUnbind{tex:u64},ImageUnbindAll,SignalEvent{value:u64},WaitEvent{value:u64}}
#[derive(Clone,Debug,Default)]
pub struct MtlRenderPipelineStateDescriptor{pub blend:u32,pub write_mask:u32,pub depth_format:u32,pub color_formats:Vec<u32>}
#[derive(Clone,Debug)]
pub struct MtlStateManager{
    pub current:GpuState,pub current_mutable:GpuStateMutable,pub context_id:u64,
    pub pipeline_descriptor:MtlRenderPipelineStateDescriptor,
    pub bound_textures:Vec<(i32,u64)>,pub bound_images:Vec<(i32,u64)>,pub actions:Vec<MtlStateAction>,
}
impl MtlStateManager{
    pub fn new(context_id:u64)->Self{Self{current:GpuState::default(),current_mutable:GpuStateMutable::default(),context_id,pipeline_descriptor:MtlRenderPipelineStateDescriptor::default(),bound_textures:vec![],bound_images:vec![],actions:vec![]}}
    pub fn get_pipeline_descriptor(&mut self)->&mut MtlRenderPipelineStateDescriptor{&mut self.pipeline_descriptor}
    pub fn apply_state(&mut self){self.actions.push(MtlStateAction::ApplyState);}
    pub fn force_state(&mut self){self.actions.push(MtlStateAction::ForceState);self.apply_state();}
    pub fn issue_barrier(&mut self,bits:u32){self.actions.push(MtlStateAction::Barrier(bits));}
    pub fn texture_bind(&mut self,tex:u64,unit:i32){self.bound_textures.retain(|(u,_)|*u!=unit);self.bound_textures.push((unit,tex));self.actions.push(MtlStateAction::TextureBind{unit,tex});}
    pub fn texture_unbind(&mut self,tex:u64){self.bound_textures.retain(|(_,t)|*t!=tex);self.actions.push(MtlStateAction::TextureUnbind{tex});}
    pub fn texture_unbind_all(&mut self){self.bound_textures.clear();self.actions.push(MtlStateAction::TextureUnbindAll);}
    pub fn image_bind(&mut self,tex:u64,unit:i32){self.bound_images.retain(|(u,_)|*u!=unit);self.bound_images.push((unit,tex));self.actions.push(MtlStateAction::ImageBind{unit,tex});}
    pub fn image_unbind(&mut self,tex:u64){self.bound_images.retain(|(_,t)|*t!=tex);self.actions.push(MtlStateAction::ImageUnbind{tex});}
    pub fn image_unbind_all(&mut self){self.bound_images.clear();self.actions.push(MtlStateAction::ImageUnbindAll);}
}
#[derive(Clone,Debug,Default)]
pub struct MtlFence{pub event:Option<u64>,pub last_signalled_value:u64,pub actions:Vec<MtlStateAction>}
impl MtlFence{
    pub fn new()->Self{Self::default()}
    pub fn signal(&mut self)->u64{self.last_signalled_value+=1;if self.event.is_none(){self.event=Some(1);}self.actions.push(MtlStateAction::SignalEvent{value:self.last_signalled_value});self.last_signalled_value}
    pub fn wait(&mut self){self.actions.push(MtlStateAction::WaitEvent{value:self.last_signalled_value});}
}
#[cfg(test)]mod tests{use super::*;#[test]fn fence_values_increase(){let mut f=MtlFence::new();assert_eq!(f.signal(),1);assert_eq!(f.signal(),2);f.wait();}
#[test]fn bind_replaces_unit(){let mut s=MtlStateManager::new(1);s.texture_bind(10,0);s.texture_bind(11,0);assert_eq!(s.bound_textures,vec![(0,11)]);}}
