//! Host/shared multi-draw group, prototype and indirect command layouts.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_command_shared.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_command_shared.hh";
pub const ORIGINAL_LINES: u32 = 164;
pub const STATUS: &str = "written";


/// CPU-side descriptor packed into DrawGroup (bitfields expanded to fields
/// with the same ranges: expand_prim_type 4 bits, expand_prim_len 3 bits,
/// vertex_len 25 bits).
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DrawGroupDesc{ pub vertex_first:u32, pub expand_prim_type:u32, pub expand_prim_len:u32, pub vertex_len:u32, pub batch_id:u64 }
impl DrawGroupDesc{
    pub fn new(vertex_first:u32,expand_prim_type:u32,expand_prim_len:u32,vertex_len:u32,batch_id:u64)->Self{
        debug_assert!(expand_prim_type<16); debug_assert!(expand_prim_len<8); debug_assert!(vertex_len<(1<<25));
        Self{vertex_first,expand_prim_type:expand_prim_type&0xF,expand_prim_len:expand_prim_len&0x7,vertex_len:vertex_len&((1<<25)-1),batch_id}
    }
    pub fn is_primitive_expansion(&self)->bool{ self.expand_prim_type!=0 }
}
/// Splits the command stream into batch-able chunks of equal render state.
/// len/front_facing_len/start count input instances only (not multi-view).
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DrawGroup{
    pub next:u32, pub start:u32, pub len:u32, pub front_facing_len:u32,
    pub vertex_len:i32, pub vertex_first:i32, pub base_index:i32, // -1 = not indexed
    pub total_counter:u32, pub front_facing_counter:u32, pub back_facing_counter:u32,
    pub desc:DrawGroupDesc,
}
pub const DRAW_GROUP_ALIGN:usize=16;
impl DrawGroup{
    pub fn back_facing_len(&self)->u32{ self.len.saturating_sub(self.front_facing_len) }
    pub fn reset_counters(&mut self){ self.total_counter=0; self.front_facing_counter=0; self.back_facing_counter=0; }
    /// Host-shared word layout (16 u32 words incl. CPU descriptor words).
    pub fn to_words(&self)->[u32;16]{ [self.next,self.start,self.len,self.front_facing_len,
        self.vertex_len as u32,self.vertex_first as u32,self.base_index as u32,self.total_counter,
        self.front_facing_counter,self.back_facing_counter,self.desc.vertex_first,
        (self.desc.expand_prim_type) | (self.desc.expand_prim_len<<4) | (self.desc.vertex_len<<7),
        self.desc.batch_id as u32,(self.desc.batch_id>>32) as u32,0,0] }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DrawPrototype{ pub group_id:u32, pub res_id:u32, pub custom_id:u32, pub instance_len:u32 }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DrawCommandArray{ pub vertex_len:u32, pub instance_len:u32, pub vertex_first:u32, pub instance_first:u32, pub pad:[u32;4] }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DrawCommandIndexed{ pub vertex_len:u32, pub instance_len:u32, pub vertex_first:u32, pub base_index:u32, pub instance_first:u32, pub pad:[u32;3] }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DrawCommand{ Array(DrawCommandArray), Indexed(DrawCommandIndexed) }
impl Default for DrawCommand{ fn default()->Self{Self::Array(DrawCommandArray::default())} }
impl DrawCommand{
    pub fn vertex_len(&self)->u32{ match self{Self::Array(a)=>a.vertex_len,Self::Indexed(i)=>i.vertex_len} }
    pub fn instance_len(&self)->u32{ match self{Self::Array(a)=>a.instance_len,Self::Indexed(i)=>i.instance_len} }
    pub fn to_words(&self)->[u32;8]{ match self{
        Self::Array(a)=>[a.vertex_len,a.instance_len,a.vertex_first,a.instance_first,0,0,0,0],
        Self::Indexed(i)=>[i.vertex_len,i.instance_len,i.vertex_first,i.base_index,i.instance_first,0,0,0]} }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DispatchCommand{ pub num_groups_x:u32, pub num_groups_y:u32, pub num_groups_z:u32, pub pad:u32 }
impl DispatchCommand{ pub fn total_groups(&self)->u64{ self.num_groups_x as u64*self.num_groups_y as u64*self.num_groups_z as u64 } }
#[cfg(test)] mod tests{ use super::*; #[test] fn layout(){ let mut g=DrawGroup::default(); g.len=10; g.front_facing_len=7; assert_eq!(g.back_facing_len(),3); assert_eq!(g.to_words().len(),16);
 let c=DrawCommand::Indexed(DrawCommandIndexed{vertex_len:36,instance_len:2,..Default::default()}); assert_eq!(c.to_words()[0],36);} }

