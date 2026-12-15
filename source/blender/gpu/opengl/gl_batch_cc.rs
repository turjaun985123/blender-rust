// Rust conversion of upstream Blender `source/blender/gpu/opengl/gl_batch.cc` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_batch.cc";
pub const ORIGINAL_LINES: u32 = 322;
pub const STATUS: &str = "written-partial: native VAO generation, vertex-array binding updates and glDraw* calls recorded as actions";

pub const GPU_VAO_STATIC_LEN:usize=3;
#[derive(Clone,Debug,PartialEq)]
pub enum Action{GenVertexArrays(Vec<u32>),DeleteVertexArrays(Vec<u32>),BindVertexArray(u32),UpdateBindings{interface:u64},DrawArrays{prim:u32,first:i32,count:i32},DrawElements{prim:u32,count:i32,index_type:u32,offset:usize,base_vertex:i32},DrawElementsInstanced{prim:u32,count:i32,instances:i32},DrawArraysInstanced{prim:u32,first:i32,count:i32,instances:i32},BindDrawIndirectBuffer(u64),DrawIndirect{offset:i64},MultiDrawIndirect{count:i32,offset:i64,stride:i64}}
#[derive(Clone,Debug,Default)]
pub struct GlVaoCache{pub context:Option<u64>,pub last_interface:Option<u64>,pub last_vao:u32,pub base_instance:i32,pub dynamic:bool,
    pub static_ifaces:[Option<u64>;3],pub static_ids:[u32;3],pub dyn_ifaces:Vec<u64>,pub dyn_ids:Vec<u32>,pub actions:Vec<Action>,next:u32}
impl GlVaoCache{
    pub fn new()->Self{Self{next:1,..Self::default()}}
    fn init(&mut self){self.static_ifaces=[None;3];self.static_ids=[0;3];self.dyn_ifaces.clear();self.dyn_ids.clear();self.dynamic=false;self.last_interface=None;self.last_vao=0;}
    pub fn interfaces_get(&self)->Vec<Option<u64>>{if self.dynamic{self.dyn_ifaces.iter().map(|i|Some(*i)).collect()}else{self.static_ifaces.to_vec()}}
    pub fn vao_ids_get(&self)->Vec<u32>{if self.dynamic{self.dyn_ids.clone()}else{self.static_ids.to_vec()}}
    pub fn lookup(&self,iface:u64)->u32{if self.last_interface==Some(iface){return self.last_vao;}
        if self.dynamic{self.dyn_ifaces.iter().position(|i|*i==iface).map(|i|self.dyn_ids[i]).unwrap_or(0)}
        else{self.static_ifaces.iter().position(|i|*i==Some(iface)).map(|i|self.static_ids[i]).unwrap_or(0)}}
    pub fn insert(&mut self,iface:u64,id:u32){
        if !self.dynamic{if let Some(i)=self.static_ifaces.iter().position(|x|x.is_none()){self.static_ifaces[i]=Some(iface);self.static_ids[i]=id;return;}
            self.dynamic=true;for i in 0..3{if let Some(f)=self.static_ifaces[i]{self.dyn_ifaces.push(f);self.dyn_ids.push(self.static_ids[i]);}}}
        self.dyn_ifaces.push(iface);self.dyn_ids.push(id);}
    pub fn remove(&mut self,iface:u64){
        if self.dynamic{if let Some(i)=self.dyn_ifaces.iter().position(|x|*x==iface){self.dyn_ifaces.remove(i);self.dyn_ids.remove(i);}}
        else if let Some(i)=self.static_ifaces.iter().position(|x|*x==Some(iface)){self.static_ifaces[i]=None;self.static_ids[i]=0;}
        if self.last_interface==Some(iface){self.last_interface=None;self.last_vao=0;}}
    pub fn clear(&mut self){let ids:Vec<u32>=self.vao_ids_get().into_iter().filter(|i|*i!=0).collect();if !ids.is_empty(){self.actions.push(Action::DeleteVertexArrays(ids));}self.init();}
    pub fn context_check(&mut self,ctx:u64){if self.context!=Some(ctx){self.clear();self.context=Some(ctx);}}
    pub fn vao_get(&mut self,ctx:u64,iface:u64)->u32{self.context_check(ctx);let f=self.lookup(iface);
        if f!=0{self.last_interface=Some(iface);self.last_vao=f;return f;}
        let id=self.next;self.next+=1;self.actions.push(Action::GenVertexArrays(vec![id]));self.actions.push(Action::UpdateBindings{interface:iface});
        self.insert(iface,id);self.last_interface=Some(iface);self.last_vao=id;id}
}
#[derive(Clone,Debug,Default)]
pub struct GlBatch{pub vao_cache:GlVaoCache,pub elem:Option<u64>,pub index_type:u32,pub index_size:usize,pub prim_type:u32,pub instance_count:i32,pub actions:Vec<Action>}
impl GlBatch{
    pub fn bind(&mut self,ctx:u64,iface:u64)->u32{let v=self.vao_cache.vao_get(ctx,iface);self.actions.push(Action::BindVertexArray(v));v}
    pub fn draw(&mut self,v_first:i32,v_count:i32,i_first:i32,i_count:i32){
        if self.elem.is_some(){
            let count=if i_count>0{i_count}else{v_count};if count<=0{return;}
            let offset=(i_first.max(0)as usize)*self.index_size.max(1);
            if self.instance_count>1{self.actions.push(Action::DrawElementsInstanced{prim:self.prim_type,count,instances:self.instance_count});}
            else{self.actions.push(Action::DrawElements{prim:self.prim_type,count,index_type:self.index_type,offset,base_vertex:v_first});}}
        else{if v_count<=0{return;}
            if self.instance_count>1{self.actions.push(Action::DrawArraysInstanced{prim:self.prim_type,first:v_first,count:v_count,instances:self.instance_count});}
            else{self.actions.push(Action::DrawArrays{prim:self.prim_type,first:v_first,count:v_count});}}}
    pub fn draw_indirect(&mut self,indirect_buf:u64,offset:i64){self.actions.push(Action::BindDrawIndirectBuffer(indirect_buf));self.actions.push(Action::DrawIndirect{offset});}
    pub fn multi_draw_indirect(&mut self,indirect_buf:u64,count:i32,offset:i64,stride:i64){
        if count<=0{return;}self.actions.push(Action::BindDrawIndirectBuffer(indirect_buf));self.actions.push(Action::MultiDrawIndirect{count,offset,stride});}
}
#[cfg(test)]mod tests{use super::*;
#[test]fn indexed_draw_offset(){let mut b=GlBatch{elem:Some(1),index_size:4,..Default::default()};b.draw(0,0,3,6);assert!(matches!(b.actions[0],Action::DrawElements{offset:12,count:6,..}));}
#[test]fn cache_reuse(){let mut c=GlVaoCache::new();assert_eq!(c.vao_get(1,7),c.vao_get(1,7));}}
