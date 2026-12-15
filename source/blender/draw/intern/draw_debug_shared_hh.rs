//! Host/shared debug line vertex pair and draw buffer layout.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_debug_shared.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_debug_shared.hh";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written";


pub const DRW_DEBUG_DRAW_VERT_MAX:usize=(2*1024)-1;
pub const DRW_DEBUG_DRAW_OFFSET:usize=1;
/// Layout doubles as a DrawCommand header for the first element.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DrwDebugVertPair{
    pub pos1_x:u32, pub pos1_y:u32, pub pos1_z:u32, pub vert_color:u32,
    pub pos2_x:u32, pub pos2_y:u32, pub pos2_z:u32, pub lifetime:u32,
}
pub fn debug_line_make(p1:[u32;3],p2:[u32;3],vert_color:u32,lifetime:u32)->DrwDebugVertPair{
    DrwDebugVertPair{pos1_x:p1[0],pos1_y:p1[1],pos1_z:p1[2],vert_color,pos2_x:p2[0],pos2_y:p2[1],pos2_z:p2[2],lifetime}
}
pub fn debug_line_from_floats(p1:[f32;3],p2:[f32;3],color:[f32;4],lifetime:u32)->DrwDebugVertPair{
    debug_line_make([p1[0].to_bits(),p1[1].to_bits(),p1[2].to_bits()],
                    [p2[0].to_bits(),p2[1].to_bits(),p2[2].to_bits()],debug_color_pack(color),lifetime)
}
impl DrwDebugVertPair{
    pub fn pos1(&self)->[f32;3]{[f32::from_bits(self.pos1_x),f32::from_bits(self.pos1_y),f32::from_bits(self.pos1_z)]}
    pub fn pos2(&self)->[f32;3]{[f32::from_bits(self.pos2_x),f32::from_bits(self.pos2_y),f32::from_bits(self.pos2_z)]}
}
pub fn debug_color_pack(color:[f32;4])->u32{
    let c=color.map(|v|v.clamp(0.0,1.0));
    ((c[0]*255.0) as u32) | (((c[1]*255.0) as u32)<<8) | (((c[2]*255.0) as u32)<<16) | (((c[3]*255.0) as u32)<<24)
}
pub fn debug_color_unpack(packed:u32)->[f32;4]{
    [(packed&0xFF) as f32/255.0,((packed>>8)&0xFF) as f32/255.0,((packed>>16)&0xFF) as f32/255.0,((packed>>24)&0xFF) as f32/255.0]
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DrawCommandHeader{ pub vertex_len:u32, pub instance_len:u32, pub vertex_first:u32, pub instance_first:u32, pub pad:[u32;4] }
/// Header command followed by up to DRW_DEBUG_DRAW_VERT_MAX line pairs.
#[derive(Clone,Debug)]
pub struct DrwDebugDrawBuffer{ pub command:DrawCommandHeader, pub verts:Vec<DrwDebugVertPair> }
impl Default for DrwDebugDrawBuffer{ fn default()->Self{Self{command:DrawCommandHeader::default(),verts:Vec::new()}} }
impl DrwDebugDrawBuffer{
    pub fn v_count(&self)->u32{ self.command.vertex_len }
    pub fn push(&mut self,line:DrwDebugVertPair)->bool{
        if self.verts.len()>=DRW_DEBUG_DRAW_VERT_MAX{ return false; }
        self.verts.push(line); self.command.vertex_len=(self.verts.len()*2) as u32; true
    }
    pub fn clear(&mut self){ self.verts.clear(); self.command.vertex_len=0; }
}
#[cfg(test)] mod tests{ use super::*; #[test] fn pack(){ assert_eq!(debug_color_pack([1.0,0.0,0.0,1.0]),0xFF0000FF);
 let l=debug_line_from_floats([0.0,0.0,0.0],[1.0,2.0,3.0],[1.0,0.0,0.0,1.0],1); assert_eq!(l.pos2(),[1.0,2.0,3.0]);
 assert_eq!(DRW_DEBUG_DRAW_VERT_MAX,2047);} }

