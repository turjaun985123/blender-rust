// Rust conversion of upstream Blender `source/blender/gpu/opengl/gl_batch.hh` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_batch.hh";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written";

pub const GPU_VAO_STATIC_LEN:usize=3;
#[derive(Clone,Debug,PartialEq)]
pub enum Action{GenVertexArray(u32),DeleteVertexArray(u32),BindVertexArray(u32),Draw{first:i32,count:i32},DrawIndirect{offset:i64},MultiDrawIndirect{count:i32,offset:i64,stride:i64}}
#[derive(Clone,Debug)]
pub struct GlVaoCache{
    pub context:Option<u64>,pub interface:Option<u64>,pub vao_id:u32,pub vao_base_instance:u32,pub base_instance:i32,
    pub is_dynamic_vao_count:bool,
    pub static_interfaces:[Option<u64>;GPU_VAO_STATIC_LEN],pub static_vao_ids:[u32;GPU_VAO_STATIC_LEN],
    pub dynamic_interfaces:Vec<u64>,pub dynamic_vao_ids:Vec<u32>,pub actions:Vec<Action>,next_vao:u32,
}
impl Default for GlVaoCache{fn default()->Self{Self{context:None,interface:None,vao_id:0,vao_base_instance:0,base_instance:0,is_dynamic_vao_count:false,static_interfaces:[None;3],static_vao_ids:[0;3],dynamic_interfaces:vec![],dynamic_vao_ids:vec![],actions:vec![],next_vao:1}}}
impl GlVaoCache{
    pub fn new()->Self{Self::default()}
    pub fn interfaces_get(&self)->Vec<Option<u64>>{if self.is_dynamic_vao_count{self.dynamic_interfaces.iter().map(|i|Some(*i)).collect()}else{self.static_interfaces.to_vec()}}
    pub fn vao_ids_get(&self)->Vec<u32>{if self.is_dynamic_vao_count{self.dynamic_vao_ids.clone()}else{self.static_vao_ids.to_vec()}}
    pub fn lookup(&self,interface:u64)->u32{
        if self.interface==Some(interface)&&self.vao_id!=0{return self.vao_id;}
        if self.is_dynamic_vao_count{self.dynamic_interfaces.iter().position(|i|*i==interface).map(|i|self.dynamic_vao_ids[i]).unwrap_or(0)}
        else{self.static_interfaces.iter().position(|i|*i==Some(interface)).map(|i|self.static_vao_ids[i]).unwrap_or(0)}}
    pub fn insert(&mut self,interface:u64,vao_id:u32){
        if !self.is_dynamic_vao_count{
            if let Some(i)=self.static_interfaces.iter().position(|x|x.is_none()){self.static_interfaces[i]=Some(interface);self.static_vao_ids[i]=vao_id;return;}
            // Once dynamic, never goes back (upstream invariant).
            self.is_dynamic_vao_count=true;
            for i in 0..GPU_VAO_STATIC_LEN{if let Some(iface)=self.static_interfaces[i]{self.dynamic_interfaces.push(iface);self.dynamic_vao_ids.push(self.static_vao_ids[i]);}}}
        self.dynamic_interfaces.push(interface);self.dynamic_vao_ids.push(vao_id);}
    pub fn remove(&mut self,interface:u64){
        if self.interface==Some(interface){self.interface=None;self.vao_id=0;}
        if self.is_dynamic_vao_count{if let Some(i)=self.dynamic_interfaces.iter().position(|x|*x==interface){self.dynamic_interfaces.remove(i);self.dynamic_vao_ids.remove(i);}}
        else if let Some(i)=self.static_interfaces.iter().position(|x|*x==Some(interface)){self.static_interfaces[i]=None;self.static_vao_ids[i]=0;}}
    pub fn clear(&mut self){for id in self.vao_ids_get(){if id!=0{self.actions.push(Action::DeleteVertexArray(id));}}
        self.static_interfaces=[None;3];self.static_vao_ids=[0;3];self.dynamic_interfaces.clear();self.dynamic_vao_ids.clear();self.is_dynamic_vao_count=false;self.interface=None;self.vao_id=0;}
    pub fn context_check(&mut self,context:u64){if self.context!=Some(context){self.clear();self.context=Some(context);}}
    pub fn vao_get(&mut self,context:u64,interface:u64)->u32{
        self.context_check(context);
        let found=self.lookup(interface);
        if found!=0{self.interface=Some(interface);self.vao_id=found;return found;}
        let id=self.next_vao;self.next_vao+=1;self.actions.push(Action::GenVertexArray(id));self.insert(interface,id);
        self.interface=Some(interface);self.vao_id=id;id}
}
#[derive(Clone,Debug,Default)]
pub struct GlBatch{pub vao_cache:GlVaoCache,pub elem:Option<u64>,pub verts:Vec<u64>,pub prim_type:u32,pub actions:Vec<Action>}
impl GlBatch{
    pub fn bind(&mut self,context:u64,interface:u64)->u32{let v=self.vao_cache.vao_get(context,interface);self.actions.push(Action::BindVertexArray(v));v}
    pub fn draw(&mut self,v_first:i32,v_count:i32,i_first:i32,i_count:i32){
        let(first,count)=if self.elem.is_some()&&(i_count>0){(i_first,i_count)}else{(v_first,v_count)};
        if count>0{self.actions.push(Action::Draw{first,count});}}
    pub fn draw_indirect(&mut self,offset:i64){self.actions.push(Action::DrawIndirect{offset});}
    pub fn multi_draw_indirect(&mut self,count:i32,offset:i64,stride:i64){if count>0{self.actions.push(Action::MultiDrawIndirect{count,offset,stride});}}
    pub fn elem_id(&self)->Option<u64>{self.elem}
    pub fn verts_id(&self,index:usize)->Option<u64>{self.verts.get(index).copied()}
}
#[cfg(test)]mod tests{use super::*;#[test]fn static_to_dynamic(){let mut c=GlVaoCache::new();for i in 0..4{c.vao_get(1,i);}assert!(c.is_dynamic_vao_count);assert_eq!(c.lookup(0),1);}
#[test]fn context_switch_clears(){let mut c=GlVaoCache::new();c.vao_get(1,0);c.vao_get(2,0);assert_eq!(c.lookup(0),2);}}
