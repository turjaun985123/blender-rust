//! Sub-pass setup declarations for hair, curves, pointcloud, gsplat, volume.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_common.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_common.hh";
pub const ORIGINAL_LINES: u32 = 108;
pub const STATUS: &str = "written";


#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PassKind{ Main, Simple }
#[derive(Clone,Debug,Default)] pub struct SubPass{ pub kind:Option<PassKind>, pub name:String, pub bindings:Vec<String>, pub draws:u32 }
impl SubPass{
    pub fn main(name:&str)->Self{Self{kind:Some(PassKind::Main),name:name.into(),..Default::default()}}
    pub fn simple(name:&str)->Self{Self{kind:Some(PassKind::Simple),name:name.into(),..Default::default()}}
    pub fn bind(&mut self, what:&str){ self.bindings.push(what.to_string()); }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)] pub struct ObjectId(pub u64);
#[derive(Clone,Debug,Default)] pub struct ObjectRef{ pub object:ObjectId, pub is_dupli:bool, pub instances:u32 }
#[derive(Clone,Copy,Debug,Default)] pub struct ResourceHandleRange{ pub first_raw:u32, pub count:u32 }
#[derive(Clone,Debug,Default)] pub struct Batch{ pub id:u64, pub vertex_len:u32, pub prim:String }
#[derive(Clone,Debug,Default)] pub struct VertBuf{ pub id:u64, pub vertex_len:usize, pub valid:bool }
#[derive(Clone,Copy,Debug,Default)] pub struct GpuMaterialRef(pub u64);
pub fn hair_init(){}
/// Only valid after curves update; recorded as a buffer handle.
pub fn hair_pos_buffer_get(evaluated_points:usize)->VertBuf{ VertBuf{id:1,vertex_len:evaluated_points,valid:evaluated_points>0} }
pub fn hair_sub_pass_setup(sub:&mut SubPass,_scene:u64,ob:&ObjectRef,_psys:u64,_md:u64,material:Option<GpuMaterialRef>,evaluated_points:usize,face_per_segment:i32)->Batch{
    sub.bind("hair_pos_rad"); if material.is_some(){sub.bind("material_attrs");}
    let _=ob; Batch{id:2,vertex_len:(evaluated_points as i32).saturating_mul(face_per_segment.max(0)) as u32,prim:"hair".into()}
}
pub fn curves_pos_buffer_get(evaluated_points:usize)->VertBuf{ VertBuf{id:3,vertex_len:evaluated_points,valid:evaluated_points>0} }
pub fn curves_sub_pass_setup(sub:&mut SubPass,_scene:u64,_ob:ObjectId,material:Option<GpuMaterialRef>,evaluated_points:usize,error:Option<&str>)->Result<Batch,String>{
    if let Some(e)=error{ return Err(e.to_string()); }
    sub.bind("curves_pos_rad"); if material.is_some(){sub.bind("material_attrs");}
    Ok(Batch{id:4,vertex_len:evaluated_points as u32,prim:"curves".into()})
}
pub fn pointcloud_sub_pass_setup(sub:&mut SubPass,ob:&ObjectRef,handle:ResourceHandleRange,material:Option<GpuMaterialRef>,points:usize)->Batch{
    sub.bind("pointcloud_pos"); let _=(ob,handle,material);
    Batch{id:5,vertex_len:points as u32,prim:"points".into()}
}
pub fn gsplat_sub_pass_setup(sub:&mut SubPass,ob:&ObjectRef,handle:ResourceHandleRange,material:Option<GpuMaterialRef>,splats:usize)->Batch{
    sub.bind("gsplat_shape"); sub.bind("gsplat_ellipses"); let _=(ob,handle,material);
    Batch{id:6,vertex_len:(splats*6) as u32,prim:"gsplat_quads".into()}
}
/// Adds volume grid attribute bindings; None when nothing to draw.
pub fn volume_sub_pass<'a>(sub:&'a mut SubPass,_scene:u64,_ob:ObjectId,material:Option<GpuMaterialRef>,has_grids:bool)->Option<&'a mut SubPass>{
    if !has_grids{ return None; }
    sub.bind("volume_grids"); if material.is_some(){sub.bind("material_attrs");}
    Some(sub)
}
#[cfg(test)] mod tests{ use super::*; #[test] fn setups(){ let mut s=SubPass::main("p"); let b=gsplat_sub_pass_setup(&mut s,&ObjectRef::default(),ResourceHandleRange::default(),None,10); assert_eq!(b.vertex_len,60); assert!(volume_sub_pass(&mut s,0,ObjectId(0),None,false).is_none()); } }

