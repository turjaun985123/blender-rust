//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_texture_pool.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_texture_pool.hh";
pub const ORIGINAL_LINES: u32 = 85;
pub const STATUS: &str = "written";

pub const MAX_UNUSED_CYCLES:i32=8;
#[derive(Clone,Debug,PartialEq,Eq,Hash)]
pub struct TextureKey{pub extent:[i32;3],pub mip_len:i32,pub tex_type:u32,pub format:u32,pub usage:u32}
#[derive(Clone,Debug)]
pub struct AllocationHandle{pub texture:Option<u64>,pub key:Option<TextureKey>,pub unused_cycles_count:i32}
impl AllocationHandle{pub fn new(texture:u64,key:TextureKey)->Self{Self{texture:Some(texture),key:Some(key),unused_cycles_count:0}}}
#[derive(Clone,Debug)]
pub struct TextureHandle{pub view:u64,pub texture:u64,pub users_count:i32}
impl TextureHandle{pub fn new(view:u64,texture:u64)->Self{Self{view,texture,users_count:1}}
pub fn hash(&self)->u64{self.view}}
impl PartialEq for TextureHandle{fn eq(&self,o:&Self)->bool{self.view==o.view}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct LogUsageData{pub usage_count:i64,pub usage_count_max:i64}
#[derive(Clone,Debug,Default)]
pub struct MtlTexturePool{pub pool:Vec<AllocationHandle>,pub acquired:Vec<TextureHandle>,pub previous_usage_data:LogUsageData,pub current_usage_data:LogUsageData,pub next_id:u64}
impl MtlTexturePool{
    pub fn new()->Self{Self{next_id:1,..Self::default()}}
    pub fn acquire_texture_impl(&mut self,key:TextureKey)->u64{
        if let Some(i)=self.pool.iter().position(|a|a.key.as_ref()==Some(&key)){
            let a=self.pool.remove(i);let tex=a.texture.unwrap_or(0);
            self.acquired.push(TextureHandle::new(tex,tex));self.note_use();return tex;}
        let tex=self.next_id;self.next_id+=1;self.acquired.push(TextureHandle::new(tex,tex));self.note_use();tex}
    fn note_use(&mut self){self.current_usage_data.usage_count+=1;self.current_usage_data.usage_count_max=self.current_usage_data.usage_count_max.max(self.current_usage_data.usage_count);}
    pub fn release_texture(&mut self,tex:u64,key:TextureKey)->bool{
        if let Some(i)=self.acquired.iter().position(|h|h.view==tex){self.acquired.remove(i);self.pool.push(AllocationHandle::new(tex,key));self.current_usage_data.usage_count-=1;true}else{false}}
    pub fn offset_users_count(&mut self,tex:u64,offset:i32){if let Some(h)=self.acquired.iter_mut().find(|h|h.view==tex){h.users_count+=offset;}}
    pub fn reset(&mut self,force_free:bool)->Vec<u64>{
        let mut freed=vec![];
        self.pool.retain_mut(|a|{a.unused_cycles_count+=1;if force_free||a.unused_cycles_count>MAX_UNUSED_CYCLES{if let Some(t)=a.texture{freed.push(t);}false}else{true}});
        freed}
    pub fn log_usage_data(&self)->Option<String>{
        if self.previous_usage_data==self.current_usage_data{None}
        else{Some(format!("MTLTexturePool uses {} textures ({} consecutively)",self.current_usage_data.usage_count,self.current_usage_data.usage_count_max))}}
}
#[cfg(test)]mod tests{use super::*;
fn key()->TextureKey{TextureKey{extent:[64,64,1],mip_len:1,tex_type:2,format:1,usage:0}}
#[test]fn reuse_after_release(){let mut p=MtlTexturePool::new();let a=p.acquire_texture_impl(key());assert!(p.release_texture(a,key()));assert_eq!(p.acquire_texture_impl(key()),a);}
#[test]fn expiry_after_cycles(){let mut p=MtlTexturePool::new();let a=p.acquire_texture_impl(key());p.release_texture(a,key());for _ in 0..MAX_UNUSED_CYCLES{assert!(p.reset(false).is_empty());}assert_eq!(p.reset(false),vec![a]);}}
