//! Rust mirror of `source/blender/gpu/intern/gpu_vertex_buffer.cc`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_vertex_buffer.cc";
pub const ORIGINAL_LINES: u32 = 332;
pub const STATUS: &str = "written";

use std::collections::HashMap;
pub mod status{
    pub const INVALID:u32=0;
    pub const INIT:u32=1;
    pub const DATA_DIRTY:u32=2;
    pub const DATA_UPLOADED:u32=4;
}
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    Alloc{
        verts:usize,stride:usize},Free(u64),Upload(u64,usize),UpdateSub(u64,usize,usize),BindAsSsbo(u64,i32),BindAsTexture(u64,i32),Discard(u64)}
#[derive(Clone,Debug)] pub struct VertBuf{
    pub stride:usize,pub vertex_len:usize,pub vertex_alloc:usize,pub data:Vec<u8>,pub status:u32,pub usage:u32,pub ref_count:i32,pub build_on_device:bool,pub attr_offsets:HashMap<String,(usize,usize)>}
impl VertBuf{
    pub fn new(stride:usize)->Self{
        Self{
            stride,vertex_len:0,vertex_alloc:0,data:vec![],status:status::INIT,usage:0,ref_count:1,build_on_device:false,attr_offsets:HashMap::new()}
    }
    pub fn data_alloc(&mut self,verts:usize){
        self.vertex_alloc=verts;
        self.vertex_len=verts;
        self.data=vec![0;
        verts*self.stride];
        self.status=status::DATA_DIRTY;
    }
    pub fn data_resize(&mut self,verts:usize){
        self.data.resize(verts*self.stride,0);
        self.vertex_alloc=verts;
        self.vertex_len=self.vertex_len.min(verts);
        self.status|=status::DATA_DIRTY;
    }
    pub fn data_len_set(&mut self,verts:usize){
        self.vertex_len=verts.min(self.vertex_alloc);
    }
    pub fn clear(&mut self){
        self.data.iter_mut().for_each(|b|*b=0);
        self.status|=status::DATA_DIRTY;
    }
    pub fn discard(&mut self){
        self.data.clear();
        self.vertex_len=0;
        self.vertex_alloc=0;
        self.status=status::INIT;
    }
    pub fn attr_set(&mut self,vert:usize,offset:usize,bytes:&[u8]){
        let s=vert*self.stride+offset;
        if s+bytes.len()<=self.data.len(){
            self.data[s..s+bytes.len()].copy_from_slice(bytes);
            self.status|=status::DATA_DIRTY;
        }
    }
    pub fn attr_fill(&mut self,offset:usize,bytes:&[u8]){
        for v in 0..self.vertex_len{
            self.attr_set(v,offset,bytes);
        }
    }
    pub fn vert_set(&mut self,vert:usize,bytes:&[u8]){
        self.attr_set(vert,0,bytes);
    }
    pub fn attr_fill_stride(&mut self,offset:usize,src_stride:usize,src:&[u8]){
        for v in 0..self.vertex_len{
            let s=v*src_stride;
            let n=(self.stride-offset).min(src.len().saturating_sub(s));
            if n>0{
                let chunk=src[s..s+n].to_vec();
                self.attr_set(v,offset,&chunk);
            }
        }
    }
    pub fn attr_raw_data(&self,offset:usize)->Vec<u8>{
        (0..self.vertex_len).flat_map(|v|{
            let s=v*self.stride+offset;
            self.data[s..s+ (self.stride-offset)].iter().copied().collect::<Vec<_>>()}).collect()}
    pub fn memory_usage(&self)->usize{
        self.data.len()}
    pub fn tag_dirty(&mut self){
        self.status|=status::DATA_DIRTY;
        self.status&=!status::DATA_UPLOADED;
    }
    pub fn mark_uploaded(&mut self){
        self.status&=!status::DATA_DIRTY;
        self.status|=status::DATA_UPLOADED;
    }
}
pub struct Registry{
    next:u64,map:HashMap<u64,VertBuf>,pub actions:Vec<Action>}
impl Default for Registry{
    fn default()->Self{
        Self{
            next:1,map:HashMap::new(),actions:vec![]}
    }
}
impl Registry{
    pub fn init_with_format(&mut self,stride:usize,verts:usize,usage:u32)->u64{
        let id=self.next;
        self.next+=1;
        let mut b=VertBuf::new(stride);
        b.usage=usage;
        b.data_alloc(verts);
        self.map.insert(id,b);
        self.actions.push(Action::Alloc{
            verts,stride});
        id}
    pub fn init_build_on_device(&mut self,stride:usize,verts:usize)->u64{
        let id=self.init_with_format(stride,verts,0);
        if let Some(b)=self.map.get_mut(&id){
            b.build_on_device=true;
            b.data.clear();
        }
        id}
    pub fn get(&self,id:u64)->Option<&VertBuf>{
        self.map.get(&id)}
    pub fn get_mut(&mut self,id:u64)->Option<&mut VertBuf>{
        self.map.get_mut(&id)}
    pub fn read(&mut self,id:u64)->Vec<u8>{
        self.map.get(&id).map_or(vec![],|b|b.data.clone())}
    pub fn clear(&mut self,id:u64){
        if let Some(b)=self.map.get_mut(&id){
            b.clear();
        }
    }
    pub fn discard(&mut self,id:u64){
        if let Some(b)=self.map.get_mut(&id){
            b.discard();
        }
        self.actions.push(Action::Discard(id));
    }
    pub fn handle_ref_add(&mut self,id:u64){
        if let Some(b)=self.map.get_mut(&id){
            b.ref_count+=1;
        }
    }
    pub fn handle_ref_remove(&mut self,id:u64){
        let free=if let Some(b)=self.map.get_mut(&id){
            b.ref_count-=1;
            b.ref_count<=0}
        else{
            false};
        if free{
            self.map.remove(&id);
            self.actions.push(Action::Free(id));
        }
    }
    pub fn vertex_alloc(&self,id:u64)->usize{
        self.map.get(&id).map_or(0,|b|b.vertex_alloc)}
    pub fn vertex_len(&self,id:u64)->usize{
        self.map.get(&id).map_or(0,|b|b.vertex_len)}
    pub fn status(&self,id:u64)->u32{
        self.map.get(&id).map_or(status::INVALID,|b|b.status)}
    pub fn memory_usage(&self,id:u64)->usize{
        self.map.get(&id).map_or(0,|b|b.memory_usage())}
    pub fn use_buffer(&mut self,id:u64){
        if let Some(b)=self.map.get_mut(&id){
            if b.status&status::DATA_DIRTY!=0{
                b.mark_uploaded();
                self.actions.push(Action::Upload(id,b.data.len()));
            }
        }
    }
    pub fn wrap_handle(&self,id:u64)->u64{
        id}
    pub fn bind_as_ssbo(&mut self,id:u64,slot:i32){
        self.actions.push(Action::BindAsSsbo(id,slot));
    }
    pub fn bind_as_texture(&mut self,id:u64,slot:i32){
        self.actions.push(Action::BindAsTexture(id,slot));
    }
    pub fn update_sub(&mut self,id:u64,start_vert:usize,data:&[u8]){
        if let Some(b)=self.map.get_mut(&id){
            let s=start_vert*b.stride;
            let n=data.len().min(b.data.len().saturating_sub(s));
            b.data[s..s+n].copy_from_slice(&data[..n]);
            b.tag_dirty();
        }
        self.actions.push(Action::UpdateSub(id,start_vert,data.len()));
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn attr_fill_and_upload(){
        let mut r=Registry::default();
        let id=r.init_with_format(16,4,0);
        r.get_mut(id).unwrap().attr_fill(0,&[1,2,3,4]);
        assert_eq!(r.read(id)[16],1);
        r.use_buffer(id);
        assert_eq!(r.status(id)&status::DATA_DIRTY,0);
    }
}
