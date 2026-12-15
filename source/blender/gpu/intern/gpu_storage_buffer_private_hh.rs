//! Rust mirror of `source/blender/gpu/intern/gpu_storage_buffer_private.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_storage_buffer_private.hh";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";

pub const DEBUG_NAME_LEN:usize=if cfg!(debug_assertions){
    64}
else{
    8};
#[derive(Clone,Debug,PartialEq)] pub enum StorageBufAction{
    Update{
        bytes:usize},Bind(i32),Unbind,Clear(u32),CopySub{
        src:u64,dst_offset:u32,src_offset:u32,copy_size:u32},Read{
        bytes:usize},AsyncFlushToHost,SyncAsIndirectBuffer}
pub trait StorageBuf{
    fn size_in_bytes(&self)->usize;
    fn usage_size_get(&self)->usize;
    fn usage_size_set(&mut self,size:usize);
    fn name(&self)->&str;
    fn update(&mut self,data:&[u8])->StorageBufAction;
    fn bind(&mut self,slot:i32)->StorageBufAction;
    fn unbind(&mut self)->StorageBufAction;
    fn clear(&mut self,v:u32)->StorageBufAction;
    fn copy_sub(&mut self,src:u64,dst:u32,src_off:u32,n:u32)->StorageBufAction;
    fn read(&mut self,out:&mut[u8])->StorageBufAction;
    fn async_flush_to_host(&mut self)->StorageBufAction;
    fn sync_as_indirect_buffer(&mut self)->StorageBufAction;
}
pub struct StorageBufBase{
    size:usize,usage:usize,data:Vec<u8>,name:String,bound:Option<i32>,pub actions:Vec<StorageBufAction>}
impl StorageBufBase{
    pub fn new(size:usize,name:&str)->Self{
        Self{
            size,usage:size,data:vec![0;
            size],name:name.chars().take(DEBUG_NAME_LEN-1).collect(),bound:None,actions:vec![]}
    }
    fn rec(&mut self,a:StorageBufAction)->StorageBufAction{
        self.actions.push(a.clone());
        a}
}
impl StorageBuf for StorageBufBase{
    fn size_in_bytes(&self)->usize{
        self.size}
    fn usage_size_get(&self)->usize{
        self.usage}
    fn usage_size_set(&mut self,s:usize){
        self.usage=s.min(self.size);
    }
    fn name(&self)->&str{
        &self.name}
    fn update(&mut self,d:&[u8])->StorageBufAction{
        let n=d.len().min(self.data.len());
        self.data[..n].copy_from_slice(&d[..n]);
        self.rec(StorageBufAction::Update{
            bytes:n})}
    fn bind(&mut self,s:i32)->StorageBufAction{
        self.bound=Some(s);
        self.rec(StorageBufAction::Bind(s))}
    fn unbind(&mut self)->StorageBufAction{
        self.bound=None;
        self.rec(StorageBufAction::Unbind)}
    fn clear(&mut self,v:u32)->StorageBufAction{
        for c in self.data.chunks_exact_mut(4){
            c.copy_from_slice(&v.to_ne_bytes());
        }
        self.rec(StorageBufAction::Clear(v))}
    fn copy_sub(&mut self,src:u64,d:u32,s:u32,n:u32)->StorageBufAction{
        self.rec(StorageBufAction::CopySub{
            src,dst_offset:d,src_offset:s,copy_size:n})}
    fn read(&mut self,out:&mut[u8])->StorageBufAction{
        let n=out.len().min(self.data.len());
        out[..n].copy_from_slice(&self.data[..n]);
        self.rec(StorageBufAction::Read{
            bytes:n})}
    fn async_flush_to_host(&mut self)->StorageBufAction{
        self.rec(StorageBufAction::AsyncFlushToHost)}
    fn sync_as_indirect_buffer(&mut self)->StorageBufAction{
        self.rec(StorageBufAction::SyncAsIndirectBuffer)}
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn usage_clamped(){
        let mut b=StorageBufBase::new(16,"x");
        b.usage_size_set(99);
        assert_eq!(b.usage_size_get(),16);
    }
}
