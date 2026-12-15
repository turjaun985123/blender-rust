//! Rust mirror of `source/blender/gpu/intern/gpu_storage_buffer.cc`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_storage_buffer.cc";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written";

use std::collections::HashMap;
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    Alloc{
        size:usize,usage:u32,name:String},Free(u64),UsageSizeSet(u64,usize),Update(u64,usize),Bind(u64,i32),Unbind(u64),DebugUnbindAll,ClearToZero(u64),Clear(u64,u32),CopySubFromVertBuf{
        ssbo:u64,vert:u64,dst:u32,src:u32,n:u32},SyncToHost(u64),Read(u64),SyncAsIndirect(u64)}
#[derive(Clone)] pub struct StorageBuffer{
    pub size:usize,pub usage_size:usize,pub data:Vec<u8>,pub name:String,pub bound:Option<i32>}
pub struct Registry{
    next:u64,map:HashMap<u64,StorageBuffer>,pub actions:Vec<Action>}
impl Default for Registry{
    fn default()->Self{
        Self{
            next:1,map:HashMap::new(),actions:vec![]}
    }
}
impl Registry{
    pub fn create(&mut self,size:usize,usage:u32,name:&str,data:Option<&[u8]>)->u64{
        let id=self.next;
        self.next+=1;
        let mut buf=vec![0u8;
        size];
        if let Some(d)=data{
            let n=d.len().min(size);
            buf[..n].copy_from_slice(&d[..n]);
        }
        self.map.insert(id,StorageBuffer{
            size,usage_size:size,data:buf,name:name.into(),bound:None});
        self.actions.push(Action::Alloc{
            size,usage,name:name.into()});
        id}
    pub fn free(&mut self,id:u64){
        self.map.remove(&id);
        self.actions.push(Action::Free(id));
    }
    pub fn get(&self,id:u64)->Option<&StorageBuffer>{
        self.map.get(&id)}
    pub fn usage_size_set(&mut self,id:u64,s:usize){
        if let Some(b)=self.map.get_mut(&id){
            b.usage_size=s.min(b.size);
        }
        self.actions.push(Action::UsageSizeSet(id,s));
    }
    pub fn usage_size_get(&self,id:u64)->usize{
        self.map.get(&id).map_or(0,|b|b.usage_size)}
    pub fn update(&mut self,id:u64,data:&[u8]){
        if let Some(b)=self.map.get_mut(&id){
            let n=data.len().min(b.data.len());
            b.data[..n].copy_from_slice(&data[..n]);
        }
        self.actions.push(Action::Update(id,data.len()));
    }
    pub fn bind(&mut self,id:u64,slot:i32){
        if let Some(b)=self.map.get_mut(&id){
            b.bound=Some(slot);
        }
        self.actions.push(Action::Bind(id,slot));
    }
    pub fn unbind(&mut self,id:u64){
        if let Some(b)=self.map.get_mut(&id){
            b.bound=None;
        }
        self.actions.push(Action::Unbind(id));
    }
    pub fn debug_unbind_all(&mut self){
        for b in self.map.values_mut(){
            b.bound=None;
        }
        self.actions.push(Action::DebugUnbindAll);
    }
    pub fn clear_to_zero(&mut self,id:u64){
        self.clear(id,0);
        self.actions.push(Action::ClearToZero(id));
    }
    pub fn clear(&mut self,id:u64,v:u32){
        if let Some(b)=self.map.get_mut(&id){
            for c in b.data.chunks_exact_mut(4){
                c.copy_from_slice(&v.to_ne_bytes());
            }
        }
        self.actions.push(Action::Clear(id,v));
    }
    pub fn copy_sub_from_vertbuf(&mut self,id:u64,vert:&[u8],vert_id:u64,dst:u32,src:u32,n:u32){
        if let Some(b)=self.map.get_mut(&id){
            let (d,s,n)=(dst as usize,src as usize,n as usize);
            if d+n<=b.data.len()&&s+n<=vert.len(){
                b.data[d..d+n].copy_from_slice(&vert[s..s+n]);
            }
        }
        self.actions.push(Action::CopySubFromVertBuf{
            ssbo:id,vert:vert_id,dst,src,n});
    }
    pub fn sync_to_host(&mut self,id:u64){
        self.actions.push(Action::SyncToHost(id));
    }
    pub fn read(&mut self,id:u64,out:&mut[u8]){
        if let Some(b)=self.map.get(&id){
            let n=out.len().min(b.data.len());
            out[..n].copy_from_slice(&b.data[..n]);
        }
        self.actions.push(Action::Read(id));
    }
    pub fn sync_as_indirect_buffer(&mut self,id:u64){
        self.actions.push(Action::SyncAsIndirect(id));
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn lifecycle(){
        let mut r=Registry::default();
        let id=r.create(8,0,"s",Some(&[1,2]));
        r.bind(id,3);
        assert_eq!(r.get(id).unwrap().bound,Some(3));
        r.clear(id,0x01020304);
        let mut o=[0u8;
        4];
        r.read(id,&mut o);
        assert_eq!(o,0x01020304u32.to_ne_bytes());
    }
}
