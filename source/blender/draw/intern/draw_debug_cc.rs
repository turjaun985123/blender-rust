//! Debug shape recording into swap-chained buffers and display planning.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_debug.cc` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_debug.cc";
pub const ORIGINAL_LINES: u32 = 309;
pub const STATUS: &str = "written-partial: GPU display/indirect draw recorded as plan";


use std::sync::atomic::{AtomicI32,Ordering};
use std::sync::Mutex;
pub const DRW_DEBUG_DRAW_VERT_MAX:i32=(2*1024)-1;
pub const DRW_DEBUG_DRAW_SLOT:u32=14;
pub const DRW_DEBUG_DRAW_FEEDBACK_SLOT:u32=15;
pub const DRW_DEBUG_PERSISTENT_LIFETIME:u32=u32::MAX;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DebugVertPair{ pub pos1:[u32;3], pub vert_color:u32, pub pos2:[u32;3], pub lifetime:u32 }
pub fn debug_color_pack(color:[f32;4])->u32{
    let c=color.map(|v|v.clamp(0.0,1.0));
    ((c[0]*255.0) as u32)|(((c[1]*255.0) as u32)<<8)|(((c[2]*255.0) as u32)<<16)|(((c[3]*255.0) as u32)<<24)
}
#[derive(Clone,Debug)]
pub struct DebugDrawBuf{ pub vertex_len:i32, pub vertex_first:i32, pub instance_len:i32, pub instance_first:i32,
    pub verts:Vec<DebugVertPair>, pub push_updates:u64 }
impl Default for DebugDrawBuf{ fn default()->Self{Self{vertex_len:0,vertex_first:0,instance_len:1,instance_first:0,
    verts:vec![DebugVertPair::default();DRW_DEBUG_DRAW_VERT_MAX as usize],push_updates:0}} }
impl DebugDrawBuf{
    pub fn reset_command(&mut self){ self.vertex_len=0; self.vertex_first=0; self.instance_len=1; self.instance_first=0; }
    pub fn push_update(&mut self){ self.push_updates+=1; }
}
#[derive(Clone,Debug,Default)]
pub struct SwapChain2<T:Default>{ pub bufs:[Option<T>;2], pub current:usize }
impl<T:Default> SwapChain2<T>{
    pub fn current(&mut self)->&mut Option<T>{ &mut self.bufs[self.current] }
    pub fn next(&mut self)->&mut Option<T>{ &mut self.bufs[1-self.current] }
    pub fn swap(&mut self){ self.current=1-self.current; }
}
pub struct DebugDraw{
    pub vertex_len:AtomicI32,
    pub cpu_draw_buf:Mutex<SwapChain2<DebugDrawBuf>>,
    pub gpu_draw_buf:Mutex<SwapChain2<DebugDrawBuf>>,
    pub gpu_draw_buf_used:Mutex<bool>,
    pub supports_stores_atomics:bool,
    pub with_draw_debug:bool,
}
impl Default for DebugDraw{ fn default()->Self{Self{vertex_len:AtomicI32::new(0),
    cpu_draw_buf:Mutex::new(SwapChain2::default()),gpu_draw_buf:Mutex::new(SwapChain2::default()),
    gpu_draw_buf_used:Mutex::new(false),supports_stores_atomics:true,with_draw_debug:true}} }
impl DebugDraw{
    pub fn new()->Self{Self::default()}
    pub fn reset(&self){
        for _ in 0..2{
            self.vertex_len.store(0,Ordering::SeqCst);
            if let Ok(mut cpu)=self.cpu_draw_buf.lock(){
                if cpu.current().is_none(){ *cpu.current()=Some(DebugDrawBuf::default()); }
                cpu.current().as_mut().unwrap().reset_command(); cpu.swap();
            }
            if let Ok(mut gpu)=self.gpu_draw_buf.lock(){
                if gpu.current().is_none(){ *gpu.current()=Some(DebugDrawBuf::default()); }
                let buf=gpu.current().as_mut().unwrap(); buf.reset_command(); buf.push_update(); gpu.swap();
            }
        }
        if let Ok(mut u)=self.gpu_draw_buf_used.lock(){ *u=false; }
    }
    pub fn gpu_draw_buf_get(&self)->bool{
        if !self.with_draw_debug{ return false; }
        if let Ok(mut u)=self.gpu_draw_buf_used.lock(){ *u=true; }
        true
    }
    pub fn clear_gpu_data(&self){
        for _ in 0..2{
            if let Ok(mut cpu)=self.cpu_draw_buf.lock(){ *cpu.current()=None; cpu.swap(); }
            if let Ok(mut gpu)=self.gpu_draw_buf.lock(){ *gpu.current()=None; gpu.swap(); }
        }
    }
    pub fn draw_line(&self,v1:[f32;3],v2:[f32;3],color:u32,lifetime:u32){
        if !self.supports_stores_atomics{ return; }
        let index=self.vertex_len.fetch_add(2,Ordering::SeqCst);
        if index+2<DRW_DEBUG_DRAW_VERT_MAX{
            if let Ok(mut cpu)=self.cpu_draw_buf.lock(){
                if cpu.current().is_none(){ *cpu.current()=Some(DebugDrawBuf::default()); }
                let buf=cpu.current().as_mut().unwrap();
                buf.verts[(index/2) as usize]=DebugVertPair{
                    pos1:[v1[0].to_bits(),v1[1].to_bits(),v1[2].to_bits()],vert_color:color,
                    pos2:[v2[0].to_bits(),v2[1].to_bits(),v2[2].to_bits()],lifetime};
                buf.vertex_len+=2;
            }
        }
    }
    pub fn line_count(&self)->i32{ self.vertex_len.load(Ordering::SeqCst)/2 }
    /// Lifetime feedback: surviving lines (lifetime>1 or persistent) move to
    /// the next buffer with decremented lifetime, mirroring the GPU feedback.
    pub fn display_lines(&self,viewport_size:[f32;4],persmat:[[f32;4];4])->Vec<String>{
        let mut plan=Vec::new();
        if !self.supports_stores_atomics{ return plan; }
        let cpu_used=self.vertex_len.load(Ordering::SeqCst)!=0;
        let gpu_used=self.gpu_draw_buf_used.lock().map(|u|*u).unwrap_or(false);
        if !cpu_used && !gpu_used{ return plan; }
        plan.push("state_set:write_color|write_depth|depth_less".into());
        plan.push(format!("uniform:persmat={persmat:?} size_viewport=[{},{}]",viewport_size[2],viewport_size[3]));
        if gpu_used{
            plan.push("debug_group:GPU".into());
            plan.push(format!("bind_storagebuf:gpu_current@{DRW_DEBUG_DRAW_SLOT}"));
            plan.push(format!("bind_storagebuf:gpu_next@{DRW_DEBUG_DRAW_FEEDBACK_SLOT}"));
            plan.push("draw_indirect:procedural_lines gpu_current".into());
            plan.push("debug_group_end".into());
        }
        plan.push("debug_group:CPU".into());
        // Apply lifetime feedback on CPU buffer.
        let mut survivors:Vec<DebugVertPair>=Vec::new();
        if let Ok(mut cpu)=self.cpu_draw_buf.lock(){
            if let Some(buf)=cpu.current(){
                let count=(self.vertex_len.load(Ordering::SeqCst)/2).max(0) as usize;
                for line in buf.verts.iter().take(count){
                    if line.lifetime==DRW_DEBUG_PERSISTENT_LIFETIME{ survivors.push(*line); }
                    else if line.lifetime>1{ let mut l=*line; l.lifetime-=1; survivors.push(l); }
                }
            }
            plan.push(format!("bind_storagebuf:cpu_current@{DRW_DEBUG_DRAW_SLOT}"));
            plan.push(format!("bind_storagebuf:cpu_next@{DRW_DEBUG_DRAW_FEEDBACK_SLOT}"));
            plan.push("draw_indirect:procedural_lines cpu_current".into());
            // Swap: survivors become current for next display.
            cpu.swap();
            if cpu.current().is_none(){ *cpu.current()=Some(DebugDrawBuf::default()); }
            let buf=cpu.current().as_mut().unwrap();
            buf.reset_command();
            for (i,l) in survivors.iter().enumerate(){ buf.verts[i]=*l; }
            buf.vertex_len=(survivors.len()*2) as i32;
            buf.push_update();
        }
        if let Ok(mut gpu)=self.gpu_draw_buf.lock(){ gpu.swap(); }
        self.vertex_len.store((survivors.len()*2) as i32,Ordering::SeqCst);
        plan.push("debug_group_end".into());
        plan
    }
    pub fn display_to_view(&self,viewport_size:[f32;4],persmat:[[f32;4];4])->Vec<String>{
        if !self.supports_stores_atomics{ return Vec::new(); }
        let mut plan=vec!["debug_group:DebugDraw".to_string()];
        plan.extend(self.display_lines(viewport_size,persmat));
        plan.push("debug_group_end".into());
        plan
    }
}
pub fn drw_debug_clear(dd:&DebugDraw){ dd.reset(); }
pub fn drw_debug_line(dd:&DebugDraw,v1:[f32;3],v2:[f32;3],color:[f32;4],lifetime:u32){
    dd.draw_line(v1,v2,debug_color_pack(color),lifetime);
}
pub fn drw_debug_polygon(dd:&DebugDraw,verts:&[[f32;3]],color:[f32;4],lifetime:u32){
    debug_assert!(!verts.is_empty());
    let col=debug_color_pack(color);
    let mut v0=*verts.last().unwrap_or(&[0.0;3]);
    for &v1 in verts{ dd.draw_line(v0,v1,col,lifetime); v0=v1; }
}
pub fn drw_debug_bbox(dd:&DebugDraw,corners:&[[f32;3];8],color:[f32;4],lifetime:u32){
    let col=debug_color_pack(color); let v=corners;
    for (a,b) in [(0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),(0,4),(1,5),(2,6),(3,7)]{
        dd.draw_line(v[a],v[b],col,lifetime);
    }
}
pub fn precompute_sphere_points(circle_resolution:usize)->Vec<[f32;3]>{
    let mut result=Vec::new();
    for axis in 0..3{
        for edge in 0..circle_resolution{
            for vert in 0..2{
                let angle=std::f32::consts::TAU*(edge+vert) as f32/circle_resolution as f32;
                let point=[angle.cos(),angle.sin(),0.0];
                result.push([point[axis%3],point[(1+axis)%3],point[(2+axis)%3]]);
            }
        }
    }
    result
}
pub fn drw_debug_sphere(dd:&DebugDraw,center:[f32;3],radius:f32,color:[f32;4],lifetime:u32){
    let verts=precompute_sphere_points(16); let col=debug_color_pack(color);
    for i in 0..verts.len()/2{
        let v0=[verts[i*2][0]*radius+center[0],verts[i*2][1]*radius+center[1],verts[i*2][2]*radius+center[2]];
        let v1=[verts[i*2+1][0]*radius+center[0],verts[i*2+1][1]*radius+center[1],verts[i*2+1][2]*radius+center[2]];
        dd.draw_line(v0,v1,col,lifetime);
    }
}
pub fn drw_debug_point(dd:&DebugDraw,pos:[f32;3],rad:f32,col:[f32;4],lifetime:u32){
    let verts=precompute_sphere_points(4); let color=debug_color_pack(col);
    for i in 0..verts.len()/2{
        let v0=[verts[i*2][0]*rad+pos[0],verts[i*2][1]*rad+pos[1],verts[i*2][2]*rad+pos[2]];
        let v1=[verts[i*2+1][0]*rad+pos[0],verts[i*2+1][1]*rad+pos[1],verts[i*2+1][2]*rad+pos[2]];
        dd.draw_line(v0,v1,color,lifetime);
    }
}
fn transform_point(m:&[[f32;4];4],p:[f32;3])->[f32;3]{
    [m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],
     m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],
     m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]]
}
pub fn drw_debug_matrix(dd:&DebugDraw,m:&[[f32;4];4],lifetime:u32){
    let v0=transform_point(m,[0.0,0.0,0.0]);
    dd.draw_line(v0,transform_point(m,[1.0,0.0,0.0]),debug_color_pack([1.0,0.0,0.0,1.0]),lifetime);
    dd.draw_line(v0,transform_point(m,[0.0,1.0,0.0]),debug_color_pack([0.0,1.0,0.0,1.0]),lifetime);
    dd.draw_line(v0,transform_point(m,[0.0,0.0,1.0]),debug_color_pack([0.0,0.0,1.0,1.0]),lifetime);
}
pub fn drw_debug_matrix_as_bbox(dd:&DebugDraw,mat:&[[f32;4];4],color:[f32;4],lifetime:u32){
    let mut corners=[[0.0;3];8];
    for (i,c) in corners.iter_mut().enumerate(){
        let p=[if i&1==0{-1.0}else{1.0},if i&2==0{-1.0}else{1.0},if i&4==0{-1.0}else{1.0}];
        *c=transform_point(mat,p);
    }
    // Reorder to BoundBox corner convention used by drw_debug_bbox edges.
    let ordered=[corners[0],corners[1],corners[3],corners[2],corners[4],corners[5],corners[7],corners[6]];
    drw_debug_bbox(dd,&ordered,color,lifetime);
}
#[cfg(test)] mod tests{ use super::*; #[test] fn shapes_and_lifetime(){
 let dd=DebugDraw::new(); dd.reset();
 drw_debug_sphere(&dd,[0.0;3],1.0,[1.0,0.0,0.0,1.0],2);
 assert_eq!(dd.line_count(),48); // 3 axes * 16 edges
 let plan=dd.display_to_view([0.0,0.0,800.0,600.0],[[0.0;4];4]);
 assert!(!plan.is_empty()); assert_eq!(dd.line_count(),48); // lifetime 2 -> survives once
 dd.display_to_view([0.0,0.0,800.0,600.0],[[0.0;4];4]);
 assert_eq!(dd.line_count(),0);
 assert_eq!(precompute_sphere_points(4).len(),24);} }

