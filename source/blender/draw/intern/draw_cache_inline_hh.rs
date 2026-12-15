//! Inline cache-request helpers: lazily create batch/buffers only when requested.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_cache_inline.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_inline.hh";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written";


#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PrimType { None, Points, Lines, Tris, LineStrip, TriStrip, LineLoop, TriFan, LinesAdj, TrisAdj, LineStripAdj }
#[derive(Clone,Debug,Default)] pub struct VertBuf { pub initialized: bool, pub vertex_len: usize }
#[derive(Clone,Debug,Default)] pub struct IndexBuf { pub initialized: bool, pub index_len: usize }
#[derive(Clone,Debug,Default)] pub struct BottomLevelAs { pub built: bool }
#[derive(Clone,Debug)] pub struct Batch {
    pub prim_type: PrimType,
    pub verts: Vec<Option<VertBuf>>,
    pub elem: Option<IndexBuf>,
    pub procedural_vertices: i32,
    pub initialized: bool,
}
impl Default for Batch { fn default()->Self{Self{prim_type:PrimType::None,verts:vec![None],elem:None,procedural_vertices:-1,initialized:false}} }
impl Batch {
    pub fn calloc()->Self{Self::default()}
    fn init_ex(&mut self, prim:PrimType){ self.prim_type=prim; self.initialized=true; if self.verts.is_empty(){self.verts.push(None);} }
}
/// Equivalent of DRW_batch_request: create on first request, reuse afterwards.
pub fn drw_batch_request(slot:&mut Option<Batch>)->&mut Batch{ slot.get_or_insert_with(Batch::calloc) }
/// A batch is "requested" when created but verts[0] is still empty; the
/// request consumes the flag by initialising primitive type (upstream hack
/// of a sentinel VBO, modelled here without unsafe pointers).
pub fn drw_batch_requested(batch:Option<&mut Batch>, prim:PrimType)->bool{
    match batch { Some(b) if b.verts.first().map(|v|v.is_none()).unwrap_or(true) => { b.init_ex(prim); b.verts[0]=None; true } _=>false }
}
pub fn drw_ibo_request(batch:Option<&mut Batch>, ibo:&mut Option<IndexBuf>){
    if ibo.is_none(){ *ibo=Some(IndexBuf::default()); }
    if let Some(b)=batch { b.elem=ibo.clone(); }
}
pub fn drw_ibo_requested(ibo:Option<&IndexBuf>)->bool{ ibo.map(|i|!i.initialized).unwrap_or(false) }
pub fn drw_vbo_request(batch:Option<&mut Batch>, vbo:&mut Option<VertBuf>){
    if vbo.is_none(){ *vbo=Some(VertBuf::default()); }
    if let Some(b)=batch {
        debug_assert_eq!(b.procedural_vertices,-1,"VBO request for procedural batch is invalid");
        // Replace sentinel/empty first slot, else append (GPU_batch_vertbuf_add).
        if b.verts.first().map(|v|v.is_none()).unwrap_or(false){ b.verts[0]=vbo.clone(); }
        else { b.verts.push(vbo.clone()); }
    }
}
pub fn drw_vbo_requested(vbo:Option<&VertBuf>)->bool{ vbo.map(|v|!v.initialized).unwrap_or(false) }
pub fn drw_blas_request(blas:&mut Option<BottomLevelAs>){ if blas.is_none(){ *blas=Some(BottomLevelAs::default()); } }
/// DRW_ADD_FLAG_FROM_VBO_REQUEST / IBO variant (debug printf omitted).
pub fn add_flag_from_vbo_request(flag:&mut u32, vbo:Option<&VertBuf>, value:u32){ if drw_vbo_requested(vbo){ *flag|=value; } }
pub fn add_flag_from_ibo_request(flag:&mut u32, ibo:Option<&IndexBuf>, value:u32){ if drw_ibo_requested(ibo){ *flag|=value; } }
#[cfg(test)] mod tests{ use super::*;
 #[test] fn request_cycle(){ let mut s=None; drw_batch_request(&mut s); assert!(drw_batch_requested(s.as_mut(),PrimType::Tris));
   let mut v=None; assert!(!drw_vbo_requested(v.as_ref())); drw_vbo_request(s.as_mut(),&mut v); assert!(drw_vbo_requested(v.as_ref()));
   let mut f=0; add_flag_from_vbo_request(&mut f,v.as_ref(),4); assert_eq!(f,4); }
}

