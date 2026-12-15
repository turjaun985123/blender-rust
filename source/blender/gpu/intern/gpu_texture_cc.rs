//! Rust mirror of `source/blender/gpu/intern/gpu_texture.cc`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_texture.cc";
pub const ORIGINAL_LINES: u32 = 1101;
pub const STATUS: &str = "written-partial: backend texture creation/readback and Python reference lifetime omitted; registry, binding, sampler-state and query logic mirrored";

use std::collections::HashMap;
pub mod usage{
    pub const GENERAL:u32=1;
    pub const ATTACHMENT:u32=1<<1;
    pub const SHADER_READ:u32=1<<2;
    pub const SHADER_WRITE:u32=1<<3;
    pub const HOST_READ:u32=1<<4;
    pub const FORMAT_VIEW:u32=1<<5;
}
pub mod tex_type{
    pub const T1D:u32=1;
    pub const T2D:u32=2;
    pub const T3D:u32=4;
    pub const CUBE:u32=8;
    pub const ARRAY:u32=16;
    pub const BUFFER:u32=32;
    pub const T1D_ARRAY:u32=T1D|ARRAY;
    pub const T2D_ARRAY:u32=T2D|ARRAY;
    pub const CUBE_ARRAY:u32=CUBE|ARRAY;
}
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub enum SamplerFiltering{
    #[default]Linear,Mipmap,Anisotropic(u8)}
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub enum ExtendMode{
    #[default]Extend,Repeat,MirroredRepeat,ClampToBorder}
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum CompareMode{
    None,Less,LessEqual,Greater,GreaterEqual,Equal,NotEqual,Always,Never}
#[derive(Clone,Copy,PartialEq,Debug,Default)] pub struct SamplerState{
    pub filtering:SamplerFiltering,pub extend_x:ExtendMode,pub extend_y:ExtendMode,pub compare:Option<CompareMode>,pub custom:u32}
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    Create{
        kind:u32,w:i32,h:i32,d:i32,mips:i32,format:u32,name:String},Free(u64),Update(u64,i32,usize),UpdateSub(u64,[i32;
    3],[i32;
    3]),UpdateFromPixelBuffer(u64,u64),Read(u64,i32),Clear(u64,[f32;
    4]),Bind(u64,i32),Unbind(u64),UnbindAll,ImageBind(u64,i32),ImageUnbind(u64),ImageUnbindAll,Copy{
        src:u64,dst:u64},PixelBufferFree(u64),PixelBufferUnmap(u64)}
#[derive(Clone,Debug)] pub struct Texture{
    pub id:u64,pub kind:u32,pub w:i32,pub h:i32,pub d:i32,pub mips:i32,pub format:u32,pub format_flags:u32,pub usage:u32,pub name:String,pub ref_count:i32,pub is_view:bool,pub original:[i32;
    2],pub sampler:SamplerState,pub swizzle:[u8;
    4],pub py_ref:Option<u64>,pub data:Vec<u8>}
impl Texture{
    pub fn mip_size(&self,mip:i32)->[i32;
    3]{
        [(self.w>>mip.max(0)).max(1),(self.h>>mip.max(0)).max(1),if self.kind&tex_type::ARRAY!=0{
            self.d}
        else{
            (self.d>>mip.max(0)).max(1)}]}
    pub fn layer_count(&self)->i32{
        if self.kind&(tex_type::ARRAY|tex_type::CUBE)!=0{
            self.d}
        else{
            1}
    }
    pub fn bytes_per_texel(&self)->usize{
        4}
    pub fn read_size(&self,mip:i32)->usize{
        let s=self.mip_size(mip);
        (s[0]*s[1]*s[2])as usize*self.bytes_per_texel()}
    pub fn memory_usage(&self)->usize{
        (0..self.mips).map(|m|self.read_size(m)).sum()}
}
pub struct Registry{
    next:u64,map:HashMap<u64,Texture>,bound:HashMap<i32,u64>,images:HashMap<i32,u64>,pixel_buffers:HashMap<u64,Vec<u8>>,pub actions:Vec<Action>}
impl Default for Registry{
    fn default()->Self{
        Self{
            next:1,map:HashMap::new(),bound:HashMap::new(),images:HashMap::new(),pixel_buffers:HashMap::new(),actions:vec![]}
    }
}
impl Registry{
    fn create(&mut self,kind:u32,w:i32,h:i32,d:i32,mips:i32,format:u32,flags:u32,usage:u32,name:&str)->u64{
        let id=self.next;
        self.next+=1;
        let max_mips=32-(w.max(h).max(1)as u32).leading_zeros()as i32;
        let mips=if mips==0{
            max_mips}
        else{
            mips.min(max_mips).max(1)};
        self.map.insert(id,Texture{
            id,kind,w,h,d,mips,format,format_flags:flags,usage,name:name.into(),ref_count:1,is_view:false,original:[w,h],sampler:SamplerState::default(),swizzle:[0,1,2,3],py_ref:None,data:vec![]});
        self.actions.push(Action::Create{
            kind,w,h,d,mips,format,name:name.into()});
        id}
    pub fn create_1d(&mut self,w:i32,m:i32,f:u32,fl:u32,u:u32,n:&str)->u64{
        self.create(tex_type::T1D,w,1,1,m,f,fl,u,n)}
    pub fn create_1d_array(&mut self,w:i32,l:i32,m:i32,f:u32,fl:u32,u:u32,n:&str)->u64{
        self.create(tex_type::T1D_ARRAY,w,1,l,m,f,fl,u,n)}
    pub fn create_2d(&mut self,w:i32,h:i32,m:i32,f:u32,fl:u32,u:u32,n:&str)->u64{
        self.create(tex_type::T2D,w,h,1,m,f,fl,u,n)}
    pub fn create_2d_array(&mut self,w:i32,h:i32,l:i32,m:i32,f:u32,fl:u32,u:u32,n:&str)->u64{
        self.create(tex_type::T2D_ARRAY,w,h,l,m,f,fl,u,n)}
    pub fn create_3d(&mut self,w:i32,h:i32,d:i32,m:i32,f:u32,fl:u32,u:u32,n:&str)->u64{
        self.create(tex_type::T3D,w,h,d,m,f,fl,u,n)}
    pub fn create_cube(&mut self,s:i32,m:i32,f:u32,fl:u32,u:u32,n:&str)->u64{
        self.create(tex_type::CUBE,s,s,6,m,f,fl,u,n)}
    pub fn create_cube_array(&mut self,s:i32,l:i32,m:i32,f:u32,fl:u32,u:u32,n:&str)->u64{
        self.create(tex_type::CUBE_ARRAY,s,s,l*6,m,f,fl,u,n)}
    pub fn create_buffer(&mut self,w:i32,f:u32,fl:u32,n:&str)->u64{
        self.create(tex_type::BUFFER,w,1,1,1,f,fl,usage::GENERAL,n)}
    pub fn create_view(&mut self,src:u64,format:u32)->Option<u64>{
        let t=self.map.get(&src)?.clone();
        let id=self.create(t.kind,t.w,t.h,t.d,t.mips,format,t.format_flags,t.usage|usage::FORMAT_VIEW,&t.name);
        if let Some(v)=self.map.get_mut(&id){
            v.is_view=true;
        }
        Some(id)}
    pub fn get(&self,id:u64)->Option<&Texture>{
        self.map.get(&id)}
    pub fn memory_usage_get(&self)->usize{
        self.map.values().map(|t|t.memory_usage()).sum()}
    pub fn usage(&self,id:u64)->u32{
        self.map.get(&id).map_or(0,|t|t.usage)}
    pub fn update_mipmap(&mut self,id:u64){
        self.actions.push(Action::Update(id,0,0));
    }
    pub fn update(&mut self,id:u64,mip:i32,data:&[u8]){
        if let Some(t)=self.map.get_mut(&id){
            t.data=data.to_vec();
        }
        self.actions.push(Action::Update(id,mip,data.len()));
    }
    pub fn update_sub(&mut self,id:u64,off:[i32;
    3],size:[i32;
    3],data:&[u8]){
        let _=data;
        self.actions.push(Action::UpdateSub(id,off,size));
    }
    pub fn update_sub_from_pixel_buffer(&mut self,id:u64,pb:u64){
        self.actions.push(Action::UpdateFromPixelBuffer(id,pb));
    }
    pub fn read(&mut self,id:u64,mip:i32)->Vec<u8>{
        self.actions.push(Action::Read(id,mip));
        vec![0;
        self.map.get(&id).map_or(0,|t|t.read_size(mip))]}
    pub fn read_size_get(&self,id:u64,mip:i32)->usize{
        self.map.get(&id).map_or(0,|t|t.read_size(mip))}
    pub fn clear(&mut self,id:u64,color:[f32;
    4]){
        self.actions.push(Action::Clear(id,color));
    }
    pub fn bind_ex(&mut self,id:u64,unit:i32,sampler:SamplerState){
        if let Some(t)=self.map.get_mut(&id){
            t.sampler=sampler;
        }
        self.bound.insert(unit,id);
        self.actions.push(Action::Bind(id,unit));
    }
    pub fn bind(&mut self,id:u64,unit:i32){
        let s=self.map.get(&id).map_or_default(|t|t.sampler);
        self.bind_ex(id,unit,s);
    }
    pub fn unbind(&mut self,id:u64){
        self.bound.retain(|_,&mut v|v!=id);
        self.actions.push(Action::Unbind(id));
    }
    pub fn unbind_all(&mut self){
        self.bound.clear();
        self.actions.push(Action::UnbindAll);
    }
    pub fn image_bind(&mut self,id:u64,unit:i32){
        self.images.insert(unit,id);
        self.actions.push(Action::ImageBind(id,unit));
    }
    pub fn image_unbind(&mut self,id:u64){
        self.images.retain(|_,&mut v|v!=id);
        self.actions.push(Action::ImageUnbind(id));
    }
    pub fn image_unbind_all(&mut self){
        self.images.clear();
        self.actions.push(Action::ImageUnbindAll);
    }
    pub fn copy(&mut self,src:u64,dst:u64){
        self.actions.push(Action::Copy{
            src,dst});
    }
    pub fn compare_mode(&mut self,id:u64,m:Option<CompareMode>){
        if let Some(t)=self.map.get_mut(&id){
            t.sampler.compare=m;
        }
    }
    pub fn filter_mode(&mut self,id:u64,linear:bool,mipmap:bool){
        if let Some(t)=self.map.get_mut(&id){
            t.sampler.filtering=if mipmap{
                SamplerFiltering::Mipmap}
            else if linear{
                SamplerFiltering::Linear}
            else{
                SamplerFiltering::Linear};
        }
    }
    pub fn mipmap_mode(&mut self,id:u64,enable:bool,linear:bool){
        self.filter_mode(id,linear,enable);
    }
    pub fn anisotropic_filter(&mut self,id:u64,level:u8){
        if let Some(t)=self.map.get_mut(&id){
            t.sampler.filtering=SamplerFiltering::Anisotropic(level);
        }
    }
    pub fn extend_mode_x(&mut self,id:u64,m:ExtendMode){
        if let Some(t)=self.map.get_mut(&id){
            t.sampler.extend_x=m;
        }
    }
    pub fn extend_mode_y(&mut self,id:u64,m:ExtendMode){
        if let Some(t)=self.map.get_mut(&id){
            t.sampler.extend_y=m;
        }
    }
    pub fn extend_mode(&mut self,id:u64,m:ExtendMode){
        self.extend_mode_x(id,m);
        self.extend_mode_y(id,m);
    }
    pub fn swizzle_set(&mut self,id:u64,s:[u8;
    4]){
        if let Some(t)=self.map.get_mut(&id){
            t.swizzle=s;
        }
    }
    pub fn free(&mut self,id:u64){
        if let Some(t)=self.map.get_mut(&id){
            t.ref_count-=1;
            if t.ref_count>0{
                return;
            }
        }
        self.map.remove(&id);
        self.unbind(id);
        self.actions.push(Action::Free(id));
    }
    pub fn ref_add(&mut self,id:u64){
        if let Some(t)=self.map.get_mut(&id){
            t.ref_count+=1;
        }
    }
    pub fn dimensions(&self,id:u64)->[i32;
    3]{
        self.map.get(&id).map_or([0;
        3],|t|[t.w,t.h,t.d])}
    pub fn width(&self,id:u64)->i32{
        self.dimensions(id)[0]}
    pub fn height(&self,id:u64)->i32{
        self.dimensions(id)[1]}
    pub fn depth(&self,id:u64)->i32{
        self.dimensions(id)[2]}
    pub fn layer_count(&self,id:u64)->i32{
        self.map.get(&id).map_or(0,|t|t.layer_count())}
    pub fn mip_count(&self,id:u64)->i32{
        self.map.get(&id).map_or(0,|t|t.mips)}
    pub fn original_width(&self,id:u64)->i32{
        self.map.get(&id).map_or(0,|t|t.original[0])}
    pub fn original_height(&self,id:u64)->i32{
        self.map.get(&id).map_or(0,|t|t.original[1])}
    pub fn original_size_set(&mut self,id:u64,w:i32,h:i32){
        if let Some(t)=self.map.get_mut(&id){
            t.original=[w,h];
        }
    }
    pub fn format(&self,id:u64)->u32{
        self.map.get(&id).map_or(0,|t|t.format)}
    fn has_flag(&self,id:u64,flag:u32)->bool{
        self.map.get(&id).map_or(false,|t|t.format_flags&flag!=0)}
    pub fn has_depth_format(&self,id:u64)->bool{
        self.has_flag(id,1)}
    pub fn has_stencil_format(&self,id:u64)->bool{
        self.has_flag(id,2)}
    pub fn has_integer_format(&self,id:u64)->bool{
        self.has_flag(id,4)}
    pub fn has_float_format(&self,id:u64)->bool{
        self.has_flag(id,16)}
    pub fn has_normalized_format(&self,id:u64)->bool{
        self.has_flag(id,8)}
    pub fn has_signed_format(&self,id:u64)->bool{
        self.has_flag(id,128)}
    pub fn has_compressed_format(&self,id:u64)->bool{
        self.has_flag(id,32)}
    pub fn is_cube(&self,id:u64)->bool{
        self.map.get(&id).map_or(false,|t|t.kind&tex_type::CUBE!=0)}
    pub fn is_view(&self,id:u64)->bool{
        self.map.get(&id).map_or(false,|t|t.is_view)}
    pub fn is_array(&self,id:u64)->bool{
        self.map.get(&id).map_or(false,|t|t.kind&tex_type::ARRAY!=0)}
    pub fn py_reference_set(&mut self,id:u64,r:Option<u64>){
        if let Some(t)=self.map.get_mut(&id){
            t.py_ref=r;
        }
    }
    pub fn get_mipmap_size(&self,id:u64,mip:i32)->[i32;
    3]{
        self.map.get(&id).map_or([0;
        3],|t|t.mip_size(mip))}
    pub fn pixel_buffer_create(&mut self,size:usize)->u64{
        let id=self.next;
        self.next+=1;
        self.pixel_buffers.insert(id,vec![0;
        size]);
        id}
    pub fn pixel_buffer_free(&mut self,id:u64){
        self.pixel_buffers.remove(&id);
        self.actions.push(Action::PixelBufferFree(id));
    }
    pub fn pixel_buffer_map(&mut self,id:u64)->Option<&mut[u8]>{
        self.pixel_buffers.get_mut(&id).map(|v|v.as_mut_slice())}
    pub fn pixel_buffer_unmap(&mut self,id:u64){
        self.actions.push(Action::PixelBufferUnmap(id));
    }
    pub fn pixel_buffer_size(&self,id:u64)->usize{
        self.pixel_buffers.get(&id).map_or(0,|v|v.len())}
    pub fn pixel_buffer_native_handle(&self,_id:u64)->u64{
        0}
}
pub fn wrap(id:u64)->u64{
    id}
pub fn unwrap(id:u64)->u64{
    id}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn create_bind_free(){
        let mut r=Registry::default();
        let t=r.create_2d(64,64,0,1,8,usage::GENERAL,"t");
        assert_eq!(r.mip_count(t),7);
        r.bind(t,0);
        r.ref_add(t);
        r.free(t);
        assert!(r.get(t).is_some());
        r.free(t);
        assert!(r.get(t).is_none());
    }
}
