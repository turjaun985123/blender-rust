//! Rust mirror of `source/blender/gpu/metal/mtl_command_buffer.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_command_buffer.hh";
pub const ORIGINAL_LINES: u32 = 271;
pub const STATUS: &str = "written";

pub const MTL_ENABLE_REDUNDANT_BINDING_OPTIMIZATION:bool=true;
pub const MTL_FORCE_BUFFER_REBIND:bool=false;
pub const MTL_MAX_TEXTURE_SLOTS:usize=72;
pub const MTL_MAX_BUFFER_BINDINGS:usize=31;
pub const MTL_MAX_SET_BYTES_SIZE:usize=4096;
pub const DEFAULT_SAMPLER_STATE:u32=0;
#[derive(Clone,Debug)] pub struct MtlSamplerArray{
    pub num_samplers:usize,pub flags:Vec<u32>,pub samplers:Vec<Option<u64>>}
impl MtlSamplerArray{
    pub fn new(flags:Vec<u32>)->Self{
        let n=flags.len().min(MTL_MAX_TEXTURE_SLOTS);
        Self{
            num_samplers:n,samplers:vec![None;
            n],flags}
    }
    pub fn hash(&self)->u32{
        let mut h=self.num_samplers as u32;
        for(i,&f)in self.flags.iter().take(self.num_samplers).enumerate(){
            h^=f<<(i%3);
        }
        h}
}
impl PartialEq for MtlSamplerArray{
    fn eq(&self,o:&Self)->bool{
        self.num_samplers==o.num_samplers&&self.flags[..self.num_samplers]==o.flags[..o.num_samplers]}
}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct MtlTextureBinding{
    pub texture_resource:Option<u64>}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct MtlSamplerBinding{
    pub state:u32}
impl Default for MtlSamplerBinding{
    fn default()->Self{
        Self{
            state:DEFAULT_SAMPLER_STATE}
    }
}
impl MtlSamplerBinding{
    pub fn get_mtl_sampler(&self,resolve:impl Fn(u32)->u64)->u64{
        resolve(self.state)}
}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct BufferBindingCached{
    pub metal_buffer:Option<u64>,pub offset:u64}
impl Default for BufferBindingCached{
    fn default()->Self{
        Self{
            metal_buffer:None,offset:u64::MAX}
    }
}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct TextureBindingCached{
    pub metal_texture:Option<u64>}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct SamplerStateBindingCached{
    pub binding_state:u32,pub sampler_state:Option<u64>,pub is_arg_buffer_binding:bool}
impl Default for SamplerStateBindingCached{
    fn default()->Self{
        Self{
            binding_state:DEFAULT_SAMPLER_STATE,sampler_state:None,is_arg_buffer_binding:false}
    }
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum EncoderKind{
    Compute,Vertex,Fragment}
#[derive(Clone,Debug,PartialEq)] pub enum EncoderAction{
    SetBufferOffset{
        kind:EncoderKind,offset:usize,index:i32},SetBuffer{
        kind:EncoderKind,buf:u64,offset:usize,index:i32},SetBytes{
        kind:EncoderKind,len:usize,index:i32},SetTexture{
        kind:EncoderKind,tex:u64,index:i32},SetSampler{
        kind:EncoderKind,sampler:u64,index:i32},SetAccelerationStructure{
        kind:EncoderKind,accel:u64,index:i32},UseResource{
        kind:EncoderKind,resource:u64,usage:u32}
}
pub struct CommandEncoder{
    pub kind:EncoderKind,pub handle:u64,pub actions:Vec<EncoderAction>}
impl CommandEncoder{
    pub fn new(kind:EncoderKind,handle:u64)->Self{
        Self{
            kind,handle,actions:vec![]}
    }
    pub fn compute(h:u64)->Self{
        Self::new(EncoderKind::Compute,h)}
    pub fn vertex(h:u64)->Self{
        Self::new(EncoderKind::Vertex,h)}
    pub fn fragment(h:u64)->Self{
        Self::new(EncoderKind::Fragment,h)}
    pub fn set_buffer_offset(&mut self,offset:usize,index:i32){
        self.actions.push(EncoderAction::SetBufferOffset{
            kind:self.kind,offset,index});
    }
    pub fn set_buffer(&mut self,buf:u64,offset:usize,index:i32){
        self.actions.push(EncoderAction::SetBuffer{
            kind:self.kind,buf,offset,index});
    }
    pub fn set_bytes(&mut self,bytes:&[u8],index:i32){
        assert!(bytes.len()<=MTL_MAX_SET_BYTES_SIZE);
        self.actions.push(EncoderAction::SetBytes{
            kind:self.kind,len:bytes.len(),index});
    }
    pub fn set_texture(&mut self,tex:u64,index:i32){
        self.actions.push(EncoderAction::SetTexture{
            kind:self.kind,tex,index});
    }
    pub fn set_sampler(&mut self,sampler:u64,index:i32){
        self.actions.push(EncoderAction::SetSampler{
            kind:self.kind,sampler,index});
    }
    pub fn set_acceleration_structure(&mut self,accel:u64,index:i32){
        self.actions.push(EncoderAction::SetAccelerationStructure{
            kind:self.kind,accel,index});
    }
    pub fn use_resource(&mut self,resource:u64,usage:u32){
        self.actions.push(EncoderAction::UseResource{
            kind:self.kind,resource,usage});
    }
}
pub struct BindingCache{
    pub buffer_bindings:[BufferBindingCached;
    MTL_MAX_BUFFER_BINDINGS],pub texture_bindings:[TextureBindingCached;
    MTL_MAX_TEXTURE_SLOTS],pub sampler_bindings:[SamplerStateBindingCached;
    MTL_MAX_TEXTURE_SLOTS]}
impl Default for BindingCache{
    fn default()->Self{
        Self{
            buffer_bindings:[BufferBindingCached::default();
            MTL_MAX_BUFFER_BINDINGS],texture_bindings:[TextureBindingCached::default();
            MTL_MAX_TEXTURE_SLOTS],sampler_bindings:[SamplerStateBindingCached::default();
            MTL_MAX_TEXTURE_SLOTS]}
    }
}
impl BindingCache{
    pub fn bind_buffer(&mut self,enc:&mut CommandEncoder,buf:u64,offset:usize,index:usize){
        assert!(index<MTL_MAX_BUFFER_BINDINGS);
        let binding=&mut self.buffer_bindings[index];
        if MTL_ENABLE_REDUNDANT_BINDING_OPTIMIZATION&&binding.metal_buffer==Some(buf)&&binding.offset==offset as u64{
            return;
        }
        if binding.metal_buffer==Some(buf)&&!MTL_FORCE_BUFFER_REBIND{
            enc.set_buffer_offset(offset,index as i32);
        }
        else{
            enc.set_buffer(buf,offset,index as i32);
        }
        binding.metal_buffer=Some(buf);
        binding.offset=offset as u64;
    }
    pub fn bind_bytes(&mut self,enc:&mut CommandEncoder,scratch:(u64,usize),bytes:&[u8],index:usize){
        if bytes.len()<=MTL_MAX_SET_BYTES_SIZE{
            enc.set_bytes(bytes,index as i32);
            self.buffer_bindings[index]=BufferBindingCached{
                metal_buffer:None,offset:u64::MAX};
        }
        else{
            self.bind_buffer(enc,scratch.0,scratch.1,index);
        }
    }
    pub fn bind_texture(&mut self,enc:&mut CommandEncoder,tex:u64,index:usize){
        assert!(index<MTL_MAX_TEXTURE_SLOTS);
        if MTL_ENABLE_REDUNDANT_BINDING_OPTIMIZATION&&self.texture_bindings[index].metal_texture==Some(tex){
            return;
        }
        enc.set_texture(tex,index as i32);
        self.texture_bindings[index].metal_texture=Some(tex);
    }
    pub fn bind_sampler(&mut self,enc:&mut CommandEncoder,sampler:u64,state:u32,use_arg_buffer:bool,index:usize){
        assert!(index<MTL_MAX_TEXTURE_SLOTS);
        let b=&mut self.sampler_bindings[index];
        if MTL_ENABLE_REDUNDANT_BINDING_OPTIMIZATION&&b.sampler_state==Some(sampler)&&b.binding_state==state&&b.is_arg_buffer_binding==use_arg_buffer{
            return;
        }
        enc.set_sampler(sampler,index as i32);
        b.sampler_state=Some(sampler);
        b.binding_state=state;
        b.is_arg_buffer_binding=use_arg_buffer;
    }
    pub fn reset(&mut self){
        *self=Self::default();
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn redundant_bind_skipped(){
        let mut c=BindingCache::default();
        let mut e=CommandEncoder::vertex(1);
        c.bind_buffer(&mut e,7,0,0);
        c.bind_buffer(&mut e,7,0,0);
        assert_eq!(e.actions.len(),1);
        c.bind_buffer(&mut e,7,16,0);
        assert!(matches!(e.actions[1],EncoderAction::SetBufferOffset{
            ..}));
    }
}
