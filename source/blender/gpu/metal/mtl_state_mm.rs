//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_state.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_state.mm";
pub const ORIGINAL_LINES: u32 = 681;
pub const STATUS: &str = "written-partial: native MTLRenderCommandEncoder/depth-stencil state creation recorded as actions";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DepthTest{None,Less,Equal,LessEqual,Greater,GreaterEqual,Always}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CompareFunction{Never,Less,Equal,LessEqual,Greater,GreaterEqual,Always,NotEqual}
pub fn depth_compare(t:DepthTest)->CompareFunction{match t{DepthTest::None=>CompareFunction::Never,DepthTest::Less=>CompareFunction::Less,DepthTest::Equal=>CompareFunction::Equal,DepthTest::LessEqual=>CompareFunction::LessEqual,DepthTest::Greater=>CompareFunction::Greater,DepthTest::GreaterEqual=>CompareFunction::GreaterEqual,DepthTest::Always=>CompareFunction::Always}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum StencilTest{None,Equal,NotEqual,Always}
pub fn stencil_compare(t:StencilTest)->CompareFunction{match t{StencilTest::None|StencilTest::Always=>CompareFunction::Always,StencilTest::Equal=>CompareFunction::Equal,StencilTest::NotEqual=>CompareFunction::NotEqual}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum StencilOp{None,Replace,CountDepthPass,CountDepthFail}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BlendMode{None,Alpha,AlphaPremult,Additive,Min,Max,Subtract,AdditivePremult,Multiply,Invert,Oit,Background,AlphaUnderPremul,Custom,OverlayMaskFromAlpha,Transparency}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BlendFactor{Zero,One,SrcAlpha,OneMinusSrcAlpha,DstAlpha,OneMinusDstAlpha}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BlendOperation{Add,Subtract,ReverseSubtract,Min,Max}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct BlendState{pub enabled:bool,pub src_rgb:BlendFactor,pub dst_rgb:BlendFactor,pub rgb_op:BlendOperation,pub src_alpha:BlendFactor,pub dst_alpha:BlendFactor,pub alpha_op:BlendOperation}
pub fn blend_state(m:BlendMode)->BlendState{
    use BlendFactor::*;use BlendOperation::*;
    let b=|s,d,o,sa,da|BlendState{enabled:true,src_rgb:s,dst_rgb:d,rgb_op:o,src_alpha:sa,dst_alpha:da,alpha_op:Add};
    match m{
        BlendMode::None=>BlendState{enabled:false,src_rgb:One,dst_rgb:Zero,rgb_op:Add,src_alpha:One,dst_alpha:Zero,alpha_op:Add},
        BlendMode::Alpha|BlendMode::Transparency=>b(SrcAlpha,OneMinusSrcAlpha,Add,One,OneMinusSrcAlpha),
        BlendMode::AlphaPremult|BlendMode::AlphaUnderPremul=>b(One,OneMinusSrcAlpha,Add,One,OneMinusSrcAlpha),
        BlendMode::Additive=>b(SrcAlpha,One,Add,Zero,One),
        BlendMode::AdditivePremult=>b(One,One,Add,Zero,One),
        BlendMode::Min=>b(One,One,Min,One,One),BlendMode::Max=>b(One,One,Max,One,One),
        BlendMode::Subtract=>b(SrcAlpha,One,ReverseSubtract,Zero,One),
        BlendMode::Multiply=>b(DstAlpha,Zero,Add,Zero,One),
        BlendMode::Invert=>b(OneMinusDstAlpha,OneMinusSrcAlpha,Add,Zero,One),
        BlendMode::Oit|BlendMode::Background|BlendMode::Custom|BlendMode::OverlayMaskFromAlpha=>b(SrcAlpha,OneMinusSrcAlpha,Add,One,OneMinusSrcAlpha),
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum FaceCull{None,Front,Back}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum ProvokingVertex{First,Last}
#[derive(Clone,Debug,PartialEq)]
pub enum Action{SetDepthStencil{depth:CompareFunction,depth_write:bool,stencil:CompareFunction,stencil_ref:i32,stencil_mask:u32},SetBlend(BlendState),SetWriteMask(u32),SetCull(FaceCull),SetFrontFacingCcw(bool),SetClipDistances(i32),SetProvokingVertex(ProvokingVertex),Barrier(u32),TextureBind{unit:i32,tex:u64},TextureUnbindAll,ImageBind{unit:i32,tex:u64},ImageUnbindAll,Signal(u64),Wait(u64)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct State{pub write_mask:u32,pub depth:DepthTest,pub stencil:StencilTest,pub stencil_op:StencilOp,pub blend:BlendMode,pub cull:FaceCull,pub clip_distances:i32,pub provoking:ProvokingVertex}
impl Default for State{fn default()->Self{Self{write_mask:0xf,depth:DepthTest::LessEqual,stencil:StencilTest::None,stencil_op:StencilOp::None,blend:BlendMode::None,cull:FaceCull::None,clip_distances:0,provoking:ProvokingVertex::Last}}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct MutableState{pub stencil_ref:i32,pub stencil_mask:u32,pub invert_facing:bool}
#[derive(Clone,Debug,Default)]
pub struct MtlStateManager{pub current:State,pub mutable:MutableState,pub applied:Option<(State,MutableState)>,pub textures:Vec<(i32,u64)>,pub images:Vec<(i32,u64)>,pub actions:Vec<Action>}
impl MtlStateManager{
    pub fn new()->Self{let mut s=Self::default();s.mtl_state_init();s}
    pub fn mtl_state_init(&mut self){self.current=State::default();self.mutable=MutableState{stencil_ref:0,stencil_mask:0xff,invert_facing:false};self.applied=None;}
    pub fn set_state(&mut self,s:State){self.current=s;}
    pub fn set_mutable_state(&mut self,s:MutableState){self.mutable=s;}
    pub fn apply_state(&mut self){if self.applied!=Some((self.current,self.mutable)){self.emit();}}
    pub fn force_state(&mut self){self.applied=None;self.apply_state();}
    fn emit(&mut self){
        self.actions.push(Action::SetWriteMask(self.current.write_mask));
        self.actions.push(Action::SetDepthStencil{depth:depth_compare(self.current.depth),depth_write:self.current.depth!=DepthTest::None,stencil:stencil_compare(self.current.stencil),stencil_ref:self.mutable.stencil_ref,stencil_mask:self.mutable.stencil_mask});
        self.actions.push(Action::SetBlend(blend_state(self.current.blend)));
        self.actions.push(Action::SetCull(self.current.cull));
        self.actions.push(Action::SetFrontFacingCcw(!self.mutable.invert_facing));
        self.actions.push(Action::SetClipDistances(self.current.clip_distances));
        self.actions.push(Action::SetProvokingVertex(self.current.provoking));
        self.applied=Some((self.current,self.mutable));
    }
    pub fn set_write_mask(&mut self,v:u32){self.current.write_mask=v&0xf;}
    pub fn set_depth_test(&mut self,v:DepthTest){self.current.depth=v;}
    pub fn set_stencil_test(&mut self,t:StencilTest,op:StencilOp){self.current.stencil=t;self.current.stencil_op=op;}
    pub fn set_stencil_mask(&mut self,mask:u32){self.mutable.stencil_mask=mask&0xff;}
    pub fn mtl_stencil_mask(&mut self,mask:u32){self.set_stencil_mask(mask);}
    pub fn mtl_stencil_set_func(&mut self,t:StencilTest,reference:i32,mask:u32){self.current.stencil=t;self.mutable.stencil_ref=reference;self.set_stencil_mask(mask);}
    pub fn set_clip_distances(&mut self,new_len:i32,_old_len:i32){self.current.clip_distances=new_len.max(0);}
    pub fn mtl_clip_plane_enable(&mut self,i:u32){self.current.clip_distances=self.current.clip_distances.max(i as i32+1);}
    pub fn mtl_clip_plane_disable(&mut self,_i:u32){}
    pub fn set_facing(&mut self,invert:bool){self.mutable.invert_facing=invert;}
    pub fn set_backface_culling(&mut self,t:FaceCull){self.current.cull=t;}
    pub fn set_provoking_vert(&mut self,v:ProvokingVertex){self.current.provoking=v;}
    pub fn set_blend(&mut self,v:BlendMode){self.current.blend=v;}
    pub fn issue_barrier(&mut self,bits:u32){self.actions.push(Action::Barrier(bits));}
    pub fn texture_bind(&mut self,tex:u64,unit:i32){self.textures.retain(|(u,_)|*u!=unit);self.textures.push((unit,tex));self.actions.push(Action::TextureBind{unit,tex});}
    pub fn texture_unbind(&mut self,tex:u64){self.textures.retain(|(_,t)|*t!=tex);}
    pub fn texture_unbind_all(&mut self){self.textures.clear();self.actions.push(Action::TextureUnbindAll);}
    pub fn image_bind(&mut self,tex:u64,unit:i32){self.images.retain(|(u,_)|*u!=unit);self.images.push((unit,tex));self.actions.push(Action::ImageBind{unit,tex});}
    pub fn image_unbind(&mut self,tex:u64){self.images.retain(|(_,t)|*t!=tex);}
    pub fn image_unbind_all(&mut self){self.images.clear();self.actions.push(Action::ImageUnbindAll);}
}
#[derive(Clone,Debug,Default)]pub struct MtlFence{pub last_signalled_value:u64,pub actions:Vec<Action>}
impl MtlFence{pub fn signal(&mut self)->u64{self.last_signalled_value+=1;self.actions.push(Action::Signal(self.last_signalled_value));self.last_signalled_value}
pub fn wait(&mut self){self.actions.push(Action::Wait(self.last_signalled_value));}}
#[cfg(test)]mod tests{use super::*;
#[test]fn apply_is_cached(){let mut s=MtlStateManager::new();s.apply_state();let n=s.actions.len();s.apply_state();assert_eq!(s.actions.len(),n);s.set_blend(BlendMode::Alpha);s.apply_state();assert!(s.actions.len()>n);}
#[test]fn depth_mapping(){assert_eq!(depth_compare(DepthTest::None),CompareFunction::Never);assert_eq!(depth_compare(DepthTest::LessEqual),CompareFunction::LessEqual);}
#[test]fn masks_clamped(){let mut s=MtlStateManager::new();s.set_write_mask(0x111);assert_eq!(s.current.write_mask,1);s.set_stencil_mask(0x1ff);assert_eq!(s.mutable.stencil_mask,0xff);}}
