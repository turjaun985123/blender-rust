//! Debug draw API: lifetime-tagged wire shapes shared across viewports.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_debug.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_debug.hh";
pub const ORIGINAL_LINES: u32 = 145;
pub const STATUS: &str = "written-partial: GPU display pass recorded as plan";


use std::sync::atomic::{AtomicI32,Ordering};
use std::sync::Mutex;
pub const DRW_DEBUG_PERSISTENT_LIFETIME:u32=u32::MAX;
pub const DEFAULT_COLOR:[f32;4]=[1.0,0.0,0.0,1.0];
#[derive(Clone,Copy,Debug,PartialEq)] pub struct DebugLine{ pub v1:[f32;3], pub v2:[f32;3], pub color:u32, pub lifetime:u32 }
#[derive(Clone,Debug,Default)] pub struct DebugDrawBuffer{ pub lines:Vec<DebugLine>, pub gpu_used:bool }
/// Swap chain of 2 buffers (CPU / GPU), as upstream.
#[derive(Clone,Debug,Default)] pub struct SwapChain2<T:Default>{ pub bufs:[T;2], pub current:usize }
impl<T:Default> SwapChain2<T>{ pub fn current(&mut self)->&mut T{ &mut self.bufs[self.current] }
    pub fn next(&mut self)->&mut T{ &mut self.bufs[1-self.current] } pub fn swap(&mut self){ self.current=1-self.current; } }
pub struct DebugDraw{
    pub vertex_len:AtomicI32,
    pub cpu_draw_buf:Mutex<SwapChain2<DebugDrawBuffer>>,
    pub gpu_draw_buf:Mutex<SwapChain2<DebugDrawBuffer>>,
    pub gpu_draw_buf_used:Mutex<bool>,
    ref_count:Mutex<i32>,
}
impl Default for DebugDraw{ fn default()->Self{Self{vertex_len:AtomicI32::new(0),
    cpu_draw_buf:Mutex::new(SwapChain2::default()),gpu_draw_buf:Mutex::new(SwapChain2::default()),
    gpu_draw_buf_used:Mutex::new(false),ref_count:Mutex::new(0)}} }
impl DebugDraw{
    pub fn new()->Self{Self::default()}
    pub fn reset(&self){
        self.vertex_len.store(0,Ordering::SeqCst);
        if let Ok(mut b)=self.cpu_draw_buf.lock(){ for buf in &mut b.bufs{buf.lines.clear();} }
        self.clear_gpu_data();
    }
    pub fn clear_gpu_data(&self){
        if let Ok(mut b)=self.gpu_draw_buf.lock(){ for buf in &mut b.bufs{buf.lines.clear(); buf.gpu_used=false;} }
        if let Ok(mut u)=self.gpu_draw_buf_used.lock(){ *u=false; }
    }
    pub fn gpu_draw_buf_get(&self)->bool{ self.gpu_draw_buf_used.lock().map(|u|*u).unwrap_or(false) }
    pub fn acquire(&self){ if let Ok(mut r)=self.ref_count.lock(){ *r+=1; if *r==1{ drop(r); self.reset(); } } }
    pub fn release(&self){ if let Ok(mut r)=self.ref_count.lock(){ *r-=1; if *r==0{ drop(r); self.clear_gpu_data(); } } }
    pub fn ref_count(&self)->i32{ self.ref_count.lock().map(|r|*r).unwrap_or(0) }
    pub fn draw_line(&self,v1:[f32;3],v2:[f32;3],color:u32,lifetime:u32){
        if let Ok(mut b)=self.cpu_draw_buf.lock(){
            b.current().lines.push(DebugLine{v1,v2,color,lifetime});
            self.vertex_len.fetch_add(2,Ordering::SeqCst);
        }
    }
    pub fn color_pack(color:[f32;4])->u32{
        let c=color.map(|v|v.clamp(0.0,1.0));
        ((c[0]*255.0) as u32)|(((c[1]*255.0) as u32)<<8)|(((c[2]*255.0) as u32)<<16)|(((c[3]*255.0) as u32)<<24)
    }
    /// Display once: returns lines to draw, decrements lifetimes, drops expired.
    pub fn display_to_view(&self,_view_id:u64)->Vec<DebugLine>{
        let mut out=Vec::new();
        if let Ok(mut b)=self.cpu_draw_buf.lock(){
            let buf=b.current();
            out=buf.lines.clone();
            buf.lines.retain_mut(|l|{ if l.lifetime==DRW_DEBUG_PERSISTENT_LIFETIME{true}else{l.lifetime=l.lifetime.saturating_sub(1); l.lifetime>0} });
            self.vertex_len.store((buf.lines.len()*2) as i32,Ordering::SeqCst);
        }
        out
    }
    pub fn line_count(&self)->usize{ self.cpu_draw_buf.lock().map(|mut b|b.current().lines.len()).unwrap_or(0) }
}
// Free-function API operating on an explicit module (upstream: global get()).
pub fn drw_debug_clear(dd:&DebugDraw){ dd.reset(); }
pub fn drw_debug_line(dd:&DebugDraw,v1:[f32;3],v2:[f32;3],color:[f32;4],lifetime:u32){ dd.draw_line(v1,v2,DebugDraw::color_pack(color),lifetime); }
pub fn drw_debug_polygon(dd:&DebugDraw,verts:&[[f32;3]],color:[f32;4],lifetime:u32){
    if verts.len()<2{return;}
    for i in 0..verts.len(){ drw_debug_line(dd,verts[i],verts[(i+1)%verts.len()],color,lifetime); }
}
pub fn drw_debug_bbox(dd:&DebugDraw,min:[f32;3],max:[f32;3],color:[f32;4],lifetime:u32){
    let c=[[min[0],min[1],min[2]],[max[0],min[1],min[2]],[max[0],max[1],min[2]],[min[0],max[1],min[2]],
           [min[0],min[1],max[2]],[max[0],min[1],max[2]],[max[0],max[1],max[2]],[min[0],max[1],max[2]]];
    for (a,b) in [(0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),(0,4),(1,5),(2,6),(3,7)]{
        drw_debug_line(dd,c[a],c[b],color,lifetime);
    }
}
pub fn drw_debug_sphere(dd:&DebugDraw,center:[f32;3],radius:f32,color:[f32;4],lifetime:u32){
    for axis in 0..3{
        let res=32; let mut prev=None;
        for i in 0..=res{ let a=std::f32::consts::TAU*i as f32/res as f32; let (s,c)=(a.sin()*radius,a.cos()*radius);
            let p=match axis{0=>[center[0],center[1]+c,center[2]+s],1=>[center[0]+c,center[1],center[2]+s],_=>[center[0]+c,center[1]+s,center[2]]};
            if let Some(pr)=prev{ drw_debug_line(dd,pr,p,color,lifetime); } prev=Some(p); }
    }
}
pub fn drw_debug_point(dd:&DebugDraw,pos:[f32;3],rad:f32,col:[f32;4],lifetime:u32){ drw_debug_sphere(dd,pos,rad,col,lifetime); }
pub fn drw_debug_matrix(dd:&DebugDraw,m:[[f32;4];4],lifetime:u32){
    let o=[m[3][0],m[3][1],m[3][2]];
    let cols=[[1.0,0.0,0.0,1.0],[0.0,1.0,0.0,1.0],[0.0,0.0,1.0,1.0]];
    for i in 0..3{ let end=[o[0]+m[i][0],o[1]+m[i][1],o[2]+m[i][2]]; drw_debug_line(dd,o,end,cols[i],lifetime); }
}
#[cfg(test)] mod tests{ use super::*; #[test] fn lifetime(){ let dd=DebugDraw::new(); dd.acquire();
 drw_debug_line(&dd,[0.0;3],[1.0,0.0,0.0],DEFAULT_COLOR,1); assert_eq!(dd.line_count(),1);
 assert_eq!(dd.display_to_view(0).len(),1); assert_eq!(dd.line_count(),0); dd.release(); } }

