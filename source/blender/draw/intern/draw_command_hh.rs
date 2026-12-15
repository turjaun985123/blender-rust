//! Draw command types, recording state, simple and multi command buffers.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_command.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_command.hh";
pub const ORIGINAL_LINES: u32 = 795;
pub const STATUS: &str = "written-partial: GPU execution in companion .cc recorded as plans";


use std::collections::HashMap;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)] pub struct BatchId(pub u64);
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)] pub struct ShaderId(pub u64);
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct ResourceId{ pub raw:u32 }
impl ResourceId{ pub fn new(index:u32,inverted:bool)->Self{Self{raw:index|if inverted{0x8000_0000}else{0}}}
    pub fn index(&self)->u32{self.raw&0x7FFF_FFFF} pub fn inverted(&self)->bool{self.raw&0x8000_0000!=0} }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct ResourceIdRange{ pub first:ResourceId, pub count:u32 }
impl ResourceIdRange{ pub fn id_range(&self)->std::ops::Range<u32>{self.first.raw..self.first.raw+self.count}
    pub fn has_inverted_handedness(&self)->bool{self.first.inverted()} }
pub const GPU_PRIM_NONE:u32=0;
#[derive(Clone,Debug,Default,PartialEq)] pub struct SpecializationConstants{ pub values:Vec<(i32,u64)> }
#[derive(Clone,Debug)] pub struct RecordingState{
    pub specialization_constants:SpecializationConstants,
    pub specialization_constants_in_use:bool, pub shader_use_specialization:bool,
    pub shader:Option<ShaderId>, pub front_facing:bool, pub inverted_view:bool,
    pub pipeline_state:u64, pub clip_plane_count:i32, pub instance_offset:i32,
    pub recorded:Vec<String>,
}
impl Default for RecordingState{ fn default()->Self{Self{specialization_constants:SpecializationConstants::default(),
    specialization_constants_in_use:false,shader_use_specialization:false,shader:None,front_facing:true,
    inverted_view:false,pipeline_state:0,clip_plane_count:0,instance_offset:1,recorded:Vec::new()}} }
impl RecordingState{
    pub fn front_facing_set(&mut self,facing:bool){
        let facing=self.inverted_view==facing;
        if self.front_facing!=facing{ self.front_facing=facing; self.recorded.push(format!("front_facing:{}",!facing)); }
    }
    pub fn cleanup(&mut self,debug_gpu:bool){
        if !self.front_facing{ self.recorded.push("front_facing:false".into()); }
        if debug_gpu{ self.recorded.push("unbind_all_debug".into()); }
    }
    pub fn specialization_constants_get(&self)->Option<&SpecializationConstants>{
        if self.shader_use_specialization{Some(&self.specialization_constants)}else{None}
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(u8)]
pub enum CommandType{ None=0, Barrier, Clear, ClearMulti, Dispatch, DispatchIndirect, Draw, DrawIndirect,
    FramebufferBind, PushConstant, SpecializeConstant, ResourceBind, ShaderBind, SubPassTransition,
    StateSet, StencilSet, TextureCopy, SubPass, DrawMulti }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Header{ pub ty:CommandType, pub index:u32 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct ShaderBind{ pub shader:ShaderId }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct FramebufferBind{ pub framebuffer:u64 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct SubPassTransition{ pub depth_state:u8, pub color_states:[u8;8] }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(u8)]
pub enum ResourceBindType{ Sampler=0, BufferSampler, Image, UniformBuf, StorageBuf, UniformAsStorageBuf, VertexAsStorageBuf, IndexAsStorageBuf, TopLevelAs }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ResourceBind{ pub sampler:u64, pub slot:i32, pub is_reference:bool, pub ty:ResourceBindType, pub resource:u64 }
impl ResourceBind{
    pub fn new(slot:i32,ty:ResourceBindType,resource:u64,is_reference:bool)->Self{Self{sampler:0,slot,is_reference,ty,resource}}
    pub fn sampler(slot:i32,texture:u64,sampler:u64,is_reference:bool)->Self{Self{sampler,slot,is_reference,ty:ResourceBindType::Sampler,resource:texture}}
}
#[derive(Clone,Debug,PartialEq)]
pub enum PushConstantValue{ Ints(Vec<i32>), Floats(Vec<f32>) }
#[derive(Clone,Debug,PartialEq)]
pub struct PushConstant{ pub location:i32, pub array_len:u8, pub comp_len:u8, pub is_reference:bool, pub value:PushConstantValue }
impl PushConstant{
    pub fn float(loc:i32,v:f32)->Self{Self{location:loc,array_len:1,comp_len:1,is_reference:false,value:PushConstantValue::Floats(vec![v])}}
    pub fn float4(loc:i32,v:[f32;4])->Self{Self{location:loc,array_len:1,comp_len:4,is_reference:false,value:PushConstantValue::Floats(v.to_vec())}}
    pub fn int(loc:i32,v:i32)->Self{Self{location:loc,array_len:1,comp_len:1,is_reference:false,value:PushConstantValue::Ints(vec![v])}}
    pub fn float_array_ref(loc:i32,v:&[f32],comp_len:u8)->Self{Self{location:loc,array_len:(v.len()/comp_len.max(1) as usize) as u8,comp_len,is_reference:true,value:PushConstantValue::Floats(v.to_vec())}}
    pub fn mat4_ref(loc:i32,m:&[[f32;4];4])->Self{Self{location:loc,array_len:1,comp_len:16,is_reference:true,value:PushConstantValue::Floats(m.iter().flatten().copied().collect())}}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum SpecializeValue{ Int(i32), Uint(u32), Float(f32), Bool(bool) }
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SpecializeConstant{ pub shader:ShaderId, pub location:i32, pub is_reference:bool, pub value:SpecializeValue }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Draw{ pub batch:BatchId, pub instance_len:u32, pub expand_prim_type:u32, pub expand_prim_len:u32,
    pub vertex_first:u32, pub vertex_len:u32, pub res_id:ResourceId }
impl Draw{
    pub fn new(batch:BatchId,instance_len:u32,vertex_len:u32,vertex_first:u32,expand_prim_type:u32,expand_prim_len:u32,res_id:ResourceId)->Self{
        debug_assert!(expand_prim_type<=15); debug_assert!(expand_prim_len<=15);
        Self{batch,instance_len:instance_len.min((1<<24)-1),expand_prim_type,expand_prim_len,vertex_first,vertex_len,res_id}
    }
    pub fn is_primitive_expansion(&self)->bool{ self.expand_prim_type!=GPU_PRIM_NONE }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct DrawMulti{ pub batch:BatchId, pub group_first:u32, pub uuid:u32 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct DrawIndirect{ pub batch:BatchId, pub indirect_buf:u64, pub res_id:ResourceId }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Dispatch{ pub is_reference:bool, pub size:[i32;3] }
impl Dispatch{ pub fn new(size:[i32;3])->Self{Self{is_reference:false,size}} pub fn reference(size:[i32;3])->Self{Self{is_reference:true,size}} }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct DispatchIndirect{ pub indirect_buf:u64 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Barrier{ pub ty:u32 }
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Clear{ pub clear_channels:u8, pub stencil:u8, pub depth:f32, pub color:[f32;4] }
#[derive(Clone,Debug,PartialEq)] pub struct ClearMulti{ pub colors:Vec<[f64;4]> }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct StateSet{ pub new_state:u64, pub clip_plane_count:i32 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct StencilSet{ pub write_mask:u32, pub compare_mask:u32, pub reference:u32 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct TextureCopy{ pub src:u64, pub dst:u64, pub src_is_ref:bool, pub dst_is_ref:bool }
#[derive(Clone,Debug,PartialEq)]
pub enum Undetermined{
    ShaderBind(ShaderBind), ResourceBind(ResourceBind), FramebufferBind(FramebufferBind),
    SubPassTransition(SubPassTransition), PushConstant(PushConstant), SpecializeConstant(SpecializeConstant),
    Draw(Draw), DrawMulti(DrawMulti), DrawIndirect(DrawIndirect), Dispatch(Dispatch),
    DispatchIndirect(DispatchIndirect), Barrier(Barrier), Clear(Clear), ClearMulti(ClearMulti),
    StateSet(StateSet), StencilSet(StencilSet), TextureCopy(TextureCopy), None,
}
impl Undetermined{ pub fn ty(&self)->CommandType{ match self{
    Self::ShaderBind(_)=>CommandType::ShaderBind, Self::ResourceBind(_)=>CommandType::ResourceBind,
    Self::FramebufferBind(_)=>CommandType::FramebufferBind, Self::SubPassTransition(_)=>CommandType::SubPassTransition,
    Self::PushConstant(_)=>CommandType::PushConstant, Self::SpecializeConstant(_)=>CommandType::SpecializeConstant,
    Self::Draw(_)=>CommandType::Draw, Self::DrawMulti(_)=>CommandType::DrawMulti,
    Self::DrawIndirect(_)=>CommandType::DrawIndirect, Self::Dispatch(_)=>CommandType::Dispatch,
    Self::DispatchIndirect(_)=>CommandType::DispatchIndirect, Self::Barrier(_)=>CommandType::Barrier,
    Self::Clear(_)=>CommandType::Clear, Self::ClearMulti(_)=>CommandType::ClearMulti,
    Self::StateSet(_)=>CommandType::StateSet, Self::StencilSet(_)=>CommandType::StencilSet,
    Self::TextureCopy(_)=>CommandType::TextureCopy, Self::None=>CommandType::None } } }
pub fn procedural_batch_get(primitive:u32)->BatchId{ BatchId(1000+primitive as u64) }
fn trim_to_next_power_of_2(len:usize)->usize{ if len==0{0}else{len.next_power_of_two()} }
/// Simple buffer: one Draw per resource id, resource-id buffer for shader parity.
#[derive(Clone,Debug,Default)]
pub struct DrawCommandBuf{ pub resource_ids:Vec<u32>, pub resource_id_count:u32, pub capacity:usize }
impl DrawCommandBuf{
    pub fn clear(&mut self){ self.capacity=trim_to_next_power_of_2(self.resource_id_count as usize); self.resource_ids.clear(); self.resource_id_count=0; }
    #[allow(clippy::too_many_arguments)]
    pub fn append_draw(&mut self,headers:&mut Vec<Header>,commands:&mut Vec<Undetermined>,batch:BatchId,
        instance_len:i64,vertex_len:u32,vertex_first:i64,id_range:ResourceIdRange,custom_id:u32,
        expanded_prim_type:u32,expanded_prim_len:u16){
        let vertex_first=if vertex_first!=-1{vertex_first as u32}else{0};
        let instance_len=if instance_len!=-1{instance_len as u32}else{1};
        debug_assert_eq!(custom_id,0,"Custom ID is not supported in PassSimple");
        for res_id in id_range.id_range(){
            let index=commands.len() as u32;
            commands.push(Undetermined::Draw(Draw::new(batch,instance_len,vertex_len,vertex_first,expanded_prim_type,expanded_prim_len as u32,ResourceId{raw:res_id})));
            headers.push(Header{ty:CommandType::Draw,index});
        }
    }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DrawGroup{ pub next:u32, pub start:u32, pub len:u32, pub front_facing_len:u32,
    pub vertex_len:i32, pub vertex_first:i32, pub base_index:i32,
    pub total_counter:u32, pub front_facing_counter:u32, pub back_facing_counter:u32,
    pub desc_vertex_first:u32, pub desc_expand_prim_type:u32, pub desc_expand_prim_len:u32,
    pub desc_vertex_len:u32, pub desc_batch:BatchId }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DrawPrototype{ pub group_id:u32, pub res_id:u32, pub custom_id:u32, pub instance_len:u32 }
/// Multi buffer: groups identical batch+state draws for GPU compaction.
#[derive(Clone,Debug,Default)]
pub struct DrawMultiBuf{
    pub group_ids:HashMap<(u32,BatchId),u32>,
    pub groups:Vec<DrawGroup>, pub prototypes:Vec<DrawPrototype>,
    pub commands_capacity:usize, pub resource_ids_capacity:usize,
    pub header_id_counter:u32, pub group_count:u32, pub prototype_count:u32, pub resource_id_count:u32,
}
impl DrawMultiBuf{
    pub fn clear(&mut self){
        self.commands_capacity=trim_to_next_power_of_2((self.group_count*2) as usize);
        self.resource_ids_capacity=trim_to_next_power_of_2(self.resource_id_count as usize);
        self.header_id_counter=0; self.group_count=0; self.prototype_count=0;
        self.groups.clear(); self.prototypes.clear(); self.group_ids.clear();
    }
    #[allow(clippy::too_many_arguments)]
    pub fn append_draw(&mut self,headers:&mut Vec<Header>,commands:&mut Vec<Undetermined>,batch:BatchId,
        instance_len:i64,vertex_len:i64,vertex_first:i64,id_range:ResourceIdRange,custom_id:u32,
        expanded_prim_type:u32,expanded_prim_len:u16){
        let custom_group=(vertex_first!=0 && vertex_first!=-1) || vertex_len!=-1;
        debug_assert_ne!(vertex_len,0);
        let vertex_len_u=if vertex_len==-1{0}else{vertex_len as u32};
        let instance_len_u=if instance_len!=-1{instance_len as u32}else{1};
        if headers.last().map(|h|h.ty)!=Some(CommandType::DrawMulti){
            let index=commands.len() as u32;
            commands.push(Undetermined::DrawMulti(DrawMulti{batch,group_first:u32::MAX,uuid:self.header_id_counter}));
            self.header_id_counter+=1;
            headers.push(Header{ty:CommandType::DrawMulti,index});
        }
        let cmd_index=headers.last().unwrap().index as usize;
        let uuid=match &commands[cmd_index]{Undetermined::DrawMulti(d)=>d.uuid,_=>0};
        let mut group_id=*self.group_ids.entry((uuid,batch)).or_insert(u32::MAX);
        let inverted=id_range.has_inverted_handedness();
        for res_id in id_range.id_range(){
            let mut proto=DrawPrototype{group_id,res_id,custom_id,instance_len:instance_len_u};
            if group_id==u32::MAX || custom_group{
                let new_group_id=self.group_count; self.group_count+=1;
                proto.group_id=new_group_id;
                let group_first=match &commands[cmd_index]{Undetermined::DrawMulti(d)=>d.group_first,_=>u32::MAX};
                let mut group=DrawGroup{next:group_first,len:instance_len_u,
                    front_facing_len:if inverted{0}else{instance_len_u},
                    desc_vertex_len:vertex_len_u,desc_vertex_first:vertex_first.max(0) as u32,
                    desc_batch:batch,desc_expand_prim_type:expanded_prim_type,
                    desc_expand_prim_len:expanded_prim_len as u32,..Default::default()};
                debug_assert!(expanded_prim_len<8);
                if inverted{group.back_facing_counter+=1;}else{group.front_facing_counter+=1;}
                if (new_group_id as usize)>=self.groups.len(){self.groups.resize(new_group_id as usize+1,DrawGroup::default());}
                self.groups[new_group_id as usize]=group;
                if !custom_group{ group_id=new_group_id; self.group_ids.insert((uuid,batch),group_id); }
                if let Undetermined::DrawMulti(d)=&mut commands[cmd_index]{ d.group_first=new_group_id; }
            } else {
                let group=&mut self.groups[group_id as usize];
                group.len+=instance_len_u;
                if !inverted{group.front_facing_len+=instance_len_u;}
                if inverted{group.back_facing_counter+=1;}else{group.front_facing_counter+=1;}
                debug_assert_eq!(group.desc_expand_prim_type,expanded_prim_type);
                debug_assert_eq!(group.desc_expand_prim_len,expanded_prim_len as u32);
            }
            if (self.prototype_count as usize)>=self.prototypes.len(){self.prototypes.push(proto);}else{self.prototypes[self.prototype_count as usize]=proto;}
            self.prototype_count+=1;
        }
    }
}
#[cfg(test)] mod tests{ use super::*; #[test] fn multi_groups(){
 let mut buf=DrawMultiBuf::default(); let mut h=Vec::new(); let mut c=Vec::new();
 let range=ResourceIdRange{first:ResourceId::new(1,false),count:2};
 buf.append_draw(&mut h,&mut c,BatchId(1),1,-1,0,range,0,0,0);
 buf.append_draw(&mut h,&mut c,BatchId(1),1,-1,0,range,0,0,0);
 assert_eq!(buf.group_count,1); assert_eq!(buf.groups[0].len,4); assert_eq!(buf.prototype_count,4);
 let mut simple=DrawCommandBuf::default(); let mut h2=Vec::new(); let mut c2=Vec::new();
 simple.append_draw(&mut h2,&mut c2,BatchId(1),-1,36,-1,range,0,0,0); assert_eq!(c2.len(),2);} }

