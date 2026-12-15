// Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_texture_pool.mm` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_texture_pool.mm";
pub const ORIGINAL_LINES: u32 = 297;
pub const STATUS: &str = "written-partial: native MTLTexture creation/release in pool recorded as actions";

pub const MAX_UNUSED_CYCLES:i32=8;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]pub enum TexType{Tex1D,Tex1DArray,Tex2D,Tex2DArray,Tex3D,Cube,CubeArray}
impl TexType{pub fn normalized_extent(self,e:[i32;3])->[i32;3]{match self{Self::Tex1D=>[e[0],1,1],Self::Tex1DArray=>[e[0],1,e[2]],Self::Tex2D|Self::Cube=>[e[0],e[1],1],_=>e}}}
#[derive(Clone,Debug,PartialEq,Eq,Hash)]
pub struct Key{pub extent:[i32;3],pub mip_len:i32,pub tex_type:TexType,pub format:String,pub usage:u32}
#[derive(Clone,Debug,PartialEq)]
pub enum Action{Alloc{tex:u64,name:String},Reuse{tex:u64},Release{tex:u64},Free{tex:u64},Log(String)}
#[derive(Clone,Debug)]struct Pooled{tex:u64,key:Key,unused:i32}
#[derive(Clone,Debug)]struct Acquired{tex:u64,users:i32}
#[derive(Clone,Debug,Default)]
pub struct MtlTexturePool{pool:Vec<Pooled>,acquired:Vec<Acquired>,next:u64,usage:i64,usage_max:i64,prev:(i64,i64),pub actions:Vec<Action>,counter:u64}
impl MtlTexturePool{
    pub fn new()->Self{Self{next:1,..Self::default()}}
    pub fn acquire_texture_impl(&mut self,extent:[i32;3],mip_len:i32,tex_type:TexType,format:&str,usage:u32,name:Option<&str>)->u64{
        let key=Key{extent:tex_type.normalized_extent(extent),mip_len:mip_len.max(1),tex_type,format:format.into(),usage};
        self.usage+=1;self.usage_max=self.usage_max.max(self.usage);
        if let Some(i)=self.pool.iter().position(|p|p.key==key){let p=self.pool.remove(i);self.acquired.push(Acquired{tex:p.tex,users:1});self.actions.push(Action::Reuse{tex:p.tex});return p.tex;}
        let tex=self.next;self.next+=1;self.counter+=1;
        let label=name.map(|s|s.to_string()).unwrap_or_else(||format!("TexFromPool_{}",self.counter));
        self.acquired.push(Acquired{tex,users:1});self.actions.push(Action::Alloc{tex,name:label});tex}
    pub fn release_texture(&mut self,tex:u64,key:Key)->Result<(),String>{
        let i=self.acquired.iter().position(|a|a.tex==tex).ok_or("Unacquired texture passed to TexturePool::release_texture()")?;
        self.acquired.remove(i);self.usage-=1;self.pool.push(Pooled{tex,key,unused:0});self.actions.push(Action::Release{tex});Ok(())}
    pub fn offset_users_count(&mut self,tex:u64,offset:i32){if let Some(a)=self.acquired.iter_mut().find(|a|a.tex==tex){a.users+=offset;if a.users<=0{/* caller releases explicitly upstream */}}}
    pub fn users_count(&self,tex:u64)->Option<i32>{self.acquired.iter().find(|a|a.tex==tex).map(|a|a.users)}
    pub fn reset(&mut self,force_free:bool){
        let mut freed=vec![];
        self.pool.retain_mut(|p|{p.unused+=1;if force_free||p.unused>MAX_UNUSED_CYCLES{freed.push(p.tex);false}else{true}});
        for t in freed{self.actions.push(Action::Free{tex:t});}
        self.log_usage_data();self.prev=(self.usage,self.usage_max);}
    pub fn log_usage_data(&mut self){if self.prev!=(self.usage,self.usage_max){self.actions.push(Action::Log(format!("MTLTexturePool uses {} textures ({} consecutively)",self.usage,self.usage_max)));}}
    pub fn pooled_len(&self)->usize{self.pool.len()}
}
#[derive(Clone,Debug)]pub struct TextureFromPool{pub tex:u64,pub users:i32}
impl TextureFromPool{pub fn retain(&mut self){self.users+=1;}pub fn release(&mut self)->bool{self.users-=1;self.users<=0}}
#[cfg(test)]mod tests{use super::*;
#[test]fn acquire_release_reuse(){let mut p=MtlTexturePool::new();let t=p.acquire_texture_impl([64,64,9],1,TexType::Tex2D,"RGBA8",0,None);let k=Key{extent:[64,64,1],mip_len:1,tex_type:TexType::Tex2D,format:"RGBA8".into(),usage:0};p.release_texture(t,k).unwrap();assert_eq!(p.acquire_texture_impl([64,64,1],1,TexType::Tex2D,"RGBA8",0,None),t);}
#[test]fn unacquired_release_errors(){let mut p=MtlTexturePool::new();let k=Key{extent:[1,1,1],mip_len:1,tex_type:TexType::Tex2D,format:"R8".into(),usage:0};assert!(p.release_texture(99,k).is_err());}}
