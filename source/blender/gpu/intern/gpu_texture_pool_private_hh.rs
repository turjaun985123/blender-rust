// Rust mirror of `source/blender/gpu/intern/gpu_texture_pool_private.hh`.
// Backend logic over stand-in handles; native calls are recorded as Action enums.
// Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_texture_pool_private.hh";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum TextureKind{
    T1d,T1dArray,T2d,T2dArray,T3d,Cube,CubeArray}
#[derive(Clone,Debug,PartialEq)] pub struct AcquireRequest{
    pub extent:[i32;
    3],pub mip_len:i32,pub kind:TextureKind,pub format:u32,pub usage:u32,pub name:Option<String>}
pub trait TexturePoolBase{
    fn acquire_texture_impl(&mut self,req:AcquireRequest)->u64;
    fn acquire_texture_1d(&mut self,extent:i32,mips:i32,format:u32,usage:u32,name:Option<&str>)->u64{
        self.acquire_texture_impl(AcquireRequest{
            extent:[extent,0,0],mip_len:mips,kind:TextureKind::T1d,format,usage,name:name.map(|s|s.into())})}
    fn acquire_texture_1d_array(&mut self,extent:i32,layers:i32,mips:i32,format:u32,usage:u32,name:Option<&str>)->u64{
        self.acquire_texture_impl(AcquireRequest{
            extent:[extent,layers,0],mip_len:mips,kind:TextureKind::T1dArray,format,usage,name:name.map(|s|s.into())})}
    fn acquire_texture_2d(&mut self,extent:[i32;
    2],mips:i32,format:u32,usage:u32,name:Option<&str>)->u64{
        self.acquire_texture_impl(AcquireRequest{
            extent:[extent[0],extent[1],0],mip_len:mips,kind:TextureKind::T2d,format,usage,name:name.map(|s|s.into())})}
    fn acquire_texture_2d_array(&mut self,extent:[i32;
    2],layers:i32,mips:i32,format:u32,usage:u32,name:Option<&str>)->u64{
        self.acquire_texture_impl(AcquireRequest{
            extent:[extent[0],extent[1],layers],mip_len:mips,kind:TextureKind::T2dArray,format,usage,name:name.map(|s|s.into())})}
    fn acquire_texture_3d(&mut self,extent:[i32;
    3],mips:i32,format:u32,usage:u32,name:Option<&str>)->u64{
        self.acquire_texture_impl(AcquireRequest{
            extent,mip_len:mips,kind:TextureKind::T3d,format,usage,name:name.map(|s|s.into())})}
    fn acquire_texture_cube(&mut self,extent:i32,mips:i32,format:u32,usage:u32,name:Option<&str>)->u64{
        self.acquire_texture_impl(AcquireRequest{
            extent:[extent,extent,0],mip_len:mips,kind:TextureKind::Cube,format,usage,name:name.map(|s|s.into())})}
    fn acquire_texture_cube_array(&mut self,extent:i32,layers:i32,mips:i32,format:u32,usage:u32,name:Option<&str>)->u64{
        self.acquire_texture_impl(AcquireRequest{
            extent:[extent,extent,layers],mip_len:mips,kind:TextureKind::CubeArray,format,usage,name:name.map(|s|s.into())})}
}
pub const MAX_UNUSED_CYCLES:i32=8;
#[derive(Clone,Debug)] pub struct TextureHandle{
    pub texture:u64,pub users_count:i32,pub unused_cycles_count:i32,pub request:AcquireRequest}
impl TextureHandle{
    pub fn hash(&self)->u64{
        self.texture.wrapping_mul(0x9e3779b97f4a7c15)}
}
impl PartialEq for TextureHandle{
    fn eq(&self,o:&Self)->bool{
        self.texture==o.texture}
}
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    Alloc(u64),Reuse(u64),Free(u64),Release(u64)}
#[derive(Default)] pub struct TexturePoolImpl{
    pool:Vec<TextureHandle>,acquired:Vec<TextureHandle>,next:u64,pub actions:Vec<Action>}
impl TexturePoolImpl{
    pub fn new()->Self{
        Self{
            pool:Vec::new(),acquired:Vec::new(),next:1,actions:Vec::new()}
    }
    pub fn release_texture(&mut self,tex:u64){
        if let Some(pos)=self.acquired.iter().position(|h|h.texture==tex){
            let mut h=self.acquired.remove(pos);
            h.users_count-=1;
            if h.users_count<=0{
                h.unused_cycles_count=0;
                self.pool.push(h);
            }
            else{
                self.acquired.push(h);
            }
        }
        self.actions.push(Action::Release(tex));
    }
    pub fn reset(&mut self,force_free:bool){
        let mut keep=vec![];
        for mut h in self.pool.drain(..){
            h.unused_cycles_count+=1;
            if force_free||h.unused_cycles_count>MAX_UNUSED_CYCLES{
                self.actions.push(Action::Free(h.texture));
            }
            else{
                keep.push(h);
            }
        }
        self.pool=keep;
    }
    pub fn offset_users_count(&mut self,tex:u64,offset:i32){
        if let Some(h)=self.acquired.iter_mut().find(|h|h.texture==tex){
            h.users_count+=offset;
        }
    }
    pub fn pool_len(&self)->usize{
        self.pool.len()}
    pub fn acquired_len(&self)->usize{
        self.acquired.len()}
}
impl TexturePoolBase for TexturePoolImpl{
    fn acquire_texture_impl(&mut self,req:AcquireRequest)->u64{
        if let Some(pos)=self.pool.iter().position(|h|h.request.extent==req.extent&&h.request.kind==req.kind&&h.request.format==req.format&&h.request.mip_len==req.mip_len&&(h.request.usage&req.usage)==req.usage){
            let mut h=self.pool.remove(pos);
            h.users_count=1;
            h.unused_cycles_count=0;
            let id=h.texture;
            self.acquired.push(h);
            self.actions.push(Action::Reuse(id));
            return id;
        }
        let id=self.next;
        self.next+=1;
        self.acquired.push(TextureHandle{
            texture:id,users_count:1,unused_cycles_count:0,request:req});
        self.actions.push(Action::Alloc(id));
        id}
}
impl Drop for TexturePoolImpl{
    fn drop(&mut self){
        for h in self.pool.drain(..){
            self.actions.push(Action::Free(h.texture));
        }
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn reuse_after_release(){
        let mut p=TexturePoolImpl::new();
        let a=p.acquire_texture_2d([64,64],1,1,1,None);
        p.release_texture(a);
        let b=p.acquire_texture_2d([64,64],1,1,1,None);
        assert_eq!(a,b);
    }
    #[test]fn expiry(){
        let mut p=TexturePoolImpl::new();
        let a=p.acquire_texture_2d([8,8],1,1,1,None);
        p.release_texture(a);
        for _ in 0..9{
            p.reset(false);
        }
        assert_eq!(p.pool_len(),0);
    }
}
