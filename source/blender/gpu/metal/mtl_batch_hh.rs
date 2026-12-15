//! Rust mirror of `source/blender/gpu/metal/mtl_batch.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_batch.hh";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written";

pub const GPU_VAO_STATIC_LEN:usize=64;
pub const GPU_BATCH_VBO_MAX_LEN:usize=16;
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct VertBufBinding{
    pub desc_id:i32,pub slot_id:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct VertexBufferId{
    pub id:u32,pub used:bool,pub slot:u32}
impl VertexBufferId{
    pub fn pack(self)->u32{
        (self.id&0xffff)|((self.used as u32)<<16)|((self.slot&0x7fff)<<17)}
    pub fn unpack(v:u32)->Self{
        Self{
            id:v&0xffff,used:v>>16&1!=0,slot:(v>>17)&0x7fff}
    }
}
#[derive(Clone,Debug,Default,PartialEq)] pub struct VertexDescriptor{
    pub attributes:Vec<(u32,u32,u32)>,pub layouts:Vec<(u32,u32)>}
#[derive(Clone,Debug)] pub struct VertexDescriptorShaderInterfacePair{
    pub vertex_descriptor:VertexDescriptor,pub interface:Option<u64>,pub attr_mask:u16,pub num_buffers:i32,pub buffer_ids:[VertexBufferId;
    GPU_BATCH_VBO_MAX_LEN],pub cache_life_index:u32}
impl Default for VertexDescriptorShaderInterfacePair{
    fn default()->Self{
        Self{
            vertex_descriptor:VertexDescriptor::default(),interface:None,attr_mask:0,num_buffers:0,buffer_ids:[VertexBufferId::default();
            GPU_BATCH_VBO_MAX_LEN],cache_life_index:0}
    }
}
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    Bind,Unbind,Draw{
        v_first:i32,v_count:i32,i_first:i32,i_count:i32},DrawIndirect{
        buf:u64,offset:i64},MultiDrawIndirect{
        buf:u64,count:i32,offset:i64,stride:i64},EmulatedTopology{
        prim:u32,in_verts:u32,out_verts:u32}
}
pub struct MtlVertexDescriptorCache{
    cache:Vec<VertexDescriptorShaderInterfacePair>,cache_context:Option<u64>,cache_life_index:u32}
impl Default for MtlVertexDescriptorCache{
    fn default()->Self{
        Self{
            cache:vec![],cache_context:None,cache_life_index:0}
    }
}
impl MtlVertexDescriptorCache{
    pub fn init(&mut self,ctx:u64){
        if self.cache_context!=Some(ctx){
            self.clear();
            self.cache_context=Some(ctx);
        }
    }
    pub fn clear(&mut self){
        self.cache.clear();
    }
    pub fn ensure(&mut self,ctx:u64,life:u32){
        self.init(ctx);
        if life!=self.cache_life_index{
            self.cache_life_index=life;
            self.cache.retain(|e|e.cache_life_index==life);
        }
    }
    pub fn find(&mut self,interface:u64)->Option<&mut VertexDescriptorShaderInterfacePair>{
        self.cache.iter_mut().find(|e|e.interface==Some(interface)&&e.cache_life_index==self.cache_life_index)}
    pub fn insert(&mut self,data:VertexDescriptorShaderInterfacePair)->bool{
        if let Some(existing)=self.cache.iter_mut().find(|e|e.interface==data.interface){
            *existing=data;
            return true;
        }
        if self.cache.len()>=GPU_VAO_STATIC_LEN{
            self.cache.remove(0);
        }
        self.cache.push(data);
        true}
    pub fn len(&self)->usize{
        self.cache.len()}
}
pub struct MtlBatch{
    pub active_shader:Option<u64>,pub vao_cache:MtlVertexDescriptorCache,pub emulated_topology_buffer:Option<u64>,pub emulated_topology_type:u32,pub topology_input_v_count:u32,pub topology_output_v_count:u32,pub verts:Vec<u64>,pub elem:Option<u64>,pub cache_life_index:u32,pub actions:Vec<Action>}
impl Default for MtlBatch{
    fn default()->Self{
        Self{
            active_shader:None,vao_cache:MtlVertexDescriptorCache::default(),emulated_topology_buffer:None,emulated_topology_type:0,topology_input_v_count:0,topology_output_v_count:0,verts:vec![],elem:None,cache_life_index:0,actions:vec![]}
    }
}
impl MtlBatch{
    pub fn mark_dirty(&mut self){
        self.cache_life_index+=1;
    }
    pub fn bind(&mut self)->Option<u64>{
        self.actions.push(Action::Bind);
        Some(1)}
    pub fn unbind(&mut self,_rec:u64){
        self.actions.push(Action::Unbind);
    }
    pub fn draw(&mut self,v_first:i32,v_count:i32,i_first:i32,i_count:i32){
        self.actions.push(Action::Draw{
            v_first,v_count,i_first,i_count});
    }
    pub fn draw_indirect(&mut self,buf:u64,offset:i64){
        self.actions.push(Action::DrawIndirect{
            buf,offset});
    }
    pub fn multi_draw_indirect(&mut self,buf:u64,count:i32,offset:i64,stride:i64){
        self.actions.push(Action::MultiDrawIndirect{
            buf,count,offset,stride});
    }
    pub fn elem(&self)->Option<u64>{
        self.elem}
    pub fn verts_at(&self,index:usize)->Option<u64>{
        self.verts.get(index).copied()}
    pub fn active_shader_get(&self)->Option<u64>{
        self.active_shader}
    pub fn prepare_vertex_binding(&self,desc_id:i32,slot_id:i32)->VertBufBinding{
        VertBufBinding{
            desc_id,slot_id}
    }
    pub fn get_emulated_topology_buffer(&mut self,prim:u32,v_count:u32)->u64{
        let out=emulated_vertex_count(prim,v_count);
        self.emulated_topology_type=prim;
        self.topology_input_v_count=v_count;
        self.topology_output_v_count=out;
        self.actions.push(Action::EmulatedTopology{
            prim,in_verts:v_count,out_verts:out});
        self.emulated_topology_buffer.unwrap_or(0)}
    pub fn prepare_vertex_descriptor_and_bindings(&self,buffers:&[u64])->(Vec<u64>,Vec<i32>,i32){
        let slots:Vec<i32>=(0..buffers.len() as i32).collect();
        (buffers.to_vec(),slots,buffers.len() as i32)}
}
pub fn emulated_vertex_count(prim:u32,v:u32)->u32{
    match prim{
        0=>v,1=>v,2=>v,3=>v,4=>v.saturating_sub(2)*3,5=>v.saturating_sub(2)*3,_=>v}
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn cache_evicts(){
        let mut c=MtlVertexDescriptorCache::default();
        for i in 0..70{
            c.insert(VertexDescriptorShaderInterfacePair{
                interface:Some(i),..Default::default()});
        }
        assert_eq!(c.len(),GPU_VAO_STATIC_LEN);
    }
    #[test]fn id_pack(){
        let id=VertexBufferId{
            id:5,used:true,slot:9};
        assert_eq!(VertexBufferId::unpack(id.pack()),id);
    }
}
