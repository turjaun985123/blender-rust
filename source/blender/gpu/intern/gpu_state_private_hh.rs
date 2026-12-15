//! Rust mirror of `source/blender/gpu/intern/gpu_state_private.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_state_private.hh";
pub const ORIGINAL_LINES: u32 = 190;
pub const STATUS: &str = "written";

pub const GPU_IMAGE_SLOT_MAX: usize = 8;
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub struct GpuState{
    pub write_mask:u32,pub blend:u32,pub culling_test:u32,pub depth_test:u32,pub stencil_test:u32,pub stencil_op:u32,pub provoking_vert:bool,pub invert_facing:bool,pub clip_control:bool,pub clip_distances:u32,pub polygon_smooth:bool,pub line_smooth:bool}
impl GpuState{
    pub fn pack(self)->u64{
        (self.write_mask as u64&0x1fff)|((self.blend as u64&0xf)<<13)|((self.culling_test as u64&3)<<17)|((self.depth_test as u64&7)<<19)|((self.stencil_test as u64&7)<<22)|((self.stencil_op as u64&7)<<25)|((self.provoking_vert as u64)<<28)|((self.invert_facing as u64)<<29)|((self.clip_control as u64)<<30)|((self.clip_distances as u64&7)<<31)|((self.polygon_smooth as u64)<<34)|((self.line_smooth as u64)<<35)}
    pub fn unpack(d:u64)->Self{
        Self{
            write_mask:(d&0x1fff)as u32,blend:((d>>13)&0xf)as u32,culling_test:((d>>17)&3)as u32,depth_test:((d>>19)&7)as u32,stencil_test:((d>>22)&7)as u32,stencil_op:((d>>25)&7)as u32,provoking_vert:d>>28&1!=0,invert_facing:d>>29&1!=0,clip_control:d>>30&1!=0,clip_distances:((d>>31)&7)as u32,polygon_smooth:d>>34&1!=0,line_smooth:d>>35&1!=0}
    }
    pub fn xor(self,o:Self)->Self{
        Self::unpack(self.pack()^o.pack())}
    pub fn changed_fields(self,o:Self)->u64{
        self.pack()^o.pack()}
}
impl std::ops::Not for GpuState{
    type Output=Self;
    fn not(self)->Self{
        Self::unpack(!self.pack())}
}
#[derive(Clone,Copy,PartialEq,Debug)] pub struct GpuStateMutable{
    pub point_size:f32,pub line_width:f32,pub stencil_write_mask:u8,pub stencil_compare_mask:u8,pub stencil_reference:u8}
impl Default for GpuStateMutable{
    fn default()->Self{
        Self{
            point_size:1.0,line_width:1.0,stencil_write_mask:0xff,stencil_compare_mask:0xff,stencil_reference:0}
    }
}
impl GpuStateMutable{
    pub fn pack(self)->[u64;
    2]{
        [ (self.point_size.to_bits() as u64)|((self.line_width.to_bits() as u64)<<32), self.stencil_write_mask as u64|((self.stencil_compare_mask as u64)<<8)|((self.stencil_reference as u64)<<16)]}
    pub fn unpack(d:[u64;
    2])->Self{
        Self{
            point_size:f32::from_bits(d[0]as u32),line_width:f32::from_bits((d[0]>>32)as u32),stencil_write_mask:d[1]as u8,stencil_compare_mask:(d[1]>>8)as u8,stencil_reference:(d[1]>>16)as u8}
    }
    pub fn xor(self,o:Self)->Self{
        let a=self.pack();
        let b=o.pack();
        Self::unpack([a[0]^b[0],a[1]^b[1]])}
}
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub enum TextureWriteFormat{
    #[default]Invalid,Float,Int,Uint,Depth}
#[derive(Clone,Debug,PartialEq)] pub enum StateAction{
    ApplyState{
        state:u64,mutable:[u64;
        2]},ForceState,Barrier(u32),TextureBind{
        tex:u64,sampler:u32,unit:i32},TextureUnbind(u64),TextureUnbindAll,ImageBind{
        tex:u64,unit:i32},ImageUnbind(u64),ImageUnbindAll}
pub trait StateManager{
    fn state(&self)->GpuState;
    fn mutable_state(&self)->GpuStateMutable;
    fn image_formats(&self)->&[TextureWriteFormat;
    GPU_IMAGE_SLOT_MAX];
    fn apply_state(&mut self)->StateAction;
    fn force_state(&mut self)->StateAction;
    fn issue_barrier(&mut self,bits:u32)->StateAction;
    fn texture_bind(&mut self,tex:u64,sampler:u32,unit:i32)->StateAction;
    fn texture_unbind(&mut self,tex:u64)->StateAction;
    fn texture_unbind_all(&mut self)->StateAction;
    fn image_bind(&mut self,tex:u64,unit:i32)->StateAction;
    fn image_unbind(&mut self,tex:u64)->StateAction;
    fn image_unbind_all(&mut self)->StateAction;
}
#[derive(Default)] pub struct RecordingStateManager{
    pub state:GpuState,pub mutable_state:GpuStateMutable,pub image_formats:[TextureWriteFormat;
    GPU_IMAGE_SLOT_MAX],pub bound_textures:Vec<(u64,i32)>,pub bound_images:Vec<(u64,i32)>,pub actions:Vec<StateAction>}
impl RecordingStateManager{
    fn rec(&mut self,a:StateAction)->StateAction{
        self.actions.push(a.clone());
        a}
}
impl StateManager for RecordingStateManager{
    fn state(&self)->GpuState{
        self.state}
    fn mutable_state(&self)->GpuStateMutable{
        self.mutable_state}
    fn image_formats(&self)->&[TextureWriteFormat;
    GPU_IMAGE_SLOT_MAX]{
        &self.image_formats}
    fn apply_state(&mut self)->StateAction{
        let a=StateAction::ApplyState{
            state:self.state.pack(),mutable:self.mutable_state.pack()};
        self.rec(a)}
    fn force_state(&mut self)->StateAction{
        self.rec(StateAction::ForceState)}
    fn issue_barrier(&mut self,b:u32)->StateAction{
        self.rec(StateAction::Barrier(b))}
    fn texture_bind(&mut self,t:u64,s:u32,u:i32)->StateAction{
        self.bound_textures.retain(|&(_,x)|x!=u);
        self.bound_textures.push((t,u));
        self.rec(StateAction::TextureBind{
            tex:t,sampler:s,unit:u})}
    fn texture_unbind(&mut self,t:u64)->StateAction{
        self.bound_textures.retain(|&(x,_)|x!=t);
        self.rec(StateAction::TextureUnbind(t))}
    fn texture_unbind_all(&mut self)->StateAction{
        self.bound_textures.clear();
        self.rec(StateAction::TextureUnbindAll)}
    fn image_bind(&mut self,t:u64,u:i32)->StateAction{
        if (0..GPU_IMAGE_SLOT_MAX as i32).contains(&u){
            self.image_formats[u as usize]=TextureWriteFormat::Float;
        }
        self.bound_images.retain(|&(_,x)|x!=u);
        self.bound_images.push((t,u));
        self.rec(StateAction::ImageBind{
            tex:t,unit:u})}
    fn image_unbind(&mut self,t:u64)->StateAction{
        self.bound_images.retain(|&(x,_)|x!=t);
        self.rec(StateAction::ImageUnbind(t))}
    fn image_unbind_all(&mut self)->StateAction{
        self.bound_images.clear();
        self.image_formats=[TextureWriteFormat::Invalid;
        GPU_IMAGE_SLOT_MAX];
        self.rec(StateAction::ImageUnbindAll)}
}
#[derive(Clone,Debug,PartialEq)] pub enum FenceAction{
    Signal,Wait}
pub trait Fence{
    fn signalled(&self)->bool;
    fn signal(&mut self)->FenceAction;
    fn wait(&mut self)->FenceAction;
}
#[derive(Default)] pub struct RecordingFence{
    signalled:bool,pub actions:Vec<FenceAction>}
impl Fence for RecordingFence{
    fn signalled(&self)->bool{
        self.signalled}
    fn signal(&mut self)->FenceAction{
        self.signalled=true;
        self.actions.push(FenceAction::Signal);
        FenceAction::Signal}
    fn wait(&mut self)->FenceAction{
        self.actions.push(FenceAction::Wait);
        FenceAction::Wait}
}
pub type GpuFenceHandle=u64;
pub fn wrap(id:u64)->GpuFenceHandle{
    id}
pub fn unwrap(h:GpuFenceHandle)->u64{
    h}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn pack_roundtrip(){
        let s=GpuState{
            write_mask:0x1fff,blend:9,depth_test:5,clip_distances:3,..Default::default()};
        assert_eq!(GpuState::unpack(s.pack()),s);
    }
    #[test]fn mutable_roundtrip(){
        let m=GpuStateMutable{
            point_size:2.5,line_width:0.5,stencil_reference:7,..Default::default()};
        assert_eq!(GpuStateMutable::unpack(m.pack()),m);
    }
}
