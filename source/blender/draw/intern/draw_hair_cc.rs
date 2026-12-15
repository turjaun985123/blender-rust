//! Legacy particle hair sub-pass setup via curves evaluation cache.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_hair.cc` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_hair.cc";
pub const ORIGINAL_LINES: u32 = 123;
pub const STATUS: &str = "written-partial: particle cache/GPU recorded as plan";


pub const SCE_HAIR_SHAPE_STRAND:i32=0;
pub const SCE_HAIR_SHAPE_CYLINDER:i32=1;
#[derive(Clone,Debug,Default)] pub struct VertBuf{ pub id:u64, pub vertex_len:usize, pub components:usize }
#[derive(Clone,Debug,Default)] pub struct Batch{ pub vertex_len:u32, pub face_per_segment:i32 }
#[derive(Clone,Debug,Default)] pub struct SubPass{ pub name:String, pub plan:Vec<String> }
#[derive(Clone,Debug,Default)] pub struct ParticleDrawSource{
    pub object:u64, pub psys:u64, pub md:u64, pub additional_subdivision:i32,
    pub curves_num:i32, pub evaluated_points:i32, pub active_uv:Option<String>,
}
#[derive(Clone,Debug,Default)] pub struct CurvesEvalCache{ pub positions_ensured:bool, pub attributes_ensured:bool, pub plan:Vec<String> }
impl CurvesEvalCache{
    pub fn ensure_positions(&mut self,source:&ParticleDrawSource){
        self.positions_ensured=true;
        self.plan.push(format!("ensure_positions:curves={} points={}",source.curves_num,source.evaluated_points));
    }
    pub fn ensure_attributes(&mut self,has_material:bool){
        self.attributes_ensured=true;
        self.plan.push(format!("ensure_attributes:material={has_material}"));
    }
    pub fn indirection_buf_get(&mut self,face_per_segment:i32)->VertBuf{
        self.plan.push(format!("indirection:face={face_per_segment}"));
        VertBuf{id:2,vertex_len:0,components:2}
    }
    pub fn batch_get(&self,evaluated_points:i32,curves_num:i32,face_per_segment:i32)->(Batch,bool){
        let segments=(evaluated_points-curves_num).max(0) as i64;
        let over=segments>(1<<28);
        let verts=if face_per_segment==0{evaluated_points}else{(segments as i32)*face_per_segment*2};
        (Batch{vertex_len:verts.max(0) as u32,face_per_segment},over)
    }
}
pub fn face_per_segment_for_hair_type(hair_type:i32)->i32{
    if hair_type==SCE_HAIR_SHAPE_STRAND{0}else if hair_type==SCE_HAIR_SHAPE_CYLINDER{3}else{1}
}
pub fn hair_pos_buffer_get(cache:&mut CurvesEvalCache,source:&ParticleDrawSource,log:&mut Vec<String>)->VertBuf{
    log.push(format!("update_ptcache:{}:{}",source.object,source.psys));
    cache.ensure_positions(source);
    VertBuf{id:1,vertex_len:source.evaluated_points.max(0) as usize,components:4}
}
pub fn hair_sub_pass_setup(sub:&mut SubPass,cache:&mut CurvesEvalCache,source:&ParticleDrawSource,
                           hair_type:i32,has_material:bool,log:&mut Vec<String>)->Batch{
    log.push(format!("update_ptcache:{}:{}",source.object,source.psys));
    let face=face_per_segment_for_hair_type(hair_type);
    if source.evaluated_points==0{
        return cache.batch_get(0,0,face).0;
    }
    cache.ensure_positions(source);
    cache.ensure_attributes(has_material);
    let _indirection=cache.indirection_buf_get(face);
    sub.plan.push("bind_texture:curves_pos_rad_buf".into());
    sub.plan.push("bind_texture:curves_indirection_buf".into());
    if let Some(uv)=&source.active_uv{ sub.plan.push(format!("active_uv:{uv}")); }
    if has_material{ sub.plan.push("bind:material_attrs".into()); }
    cache.batch_get(source.evaluated_points,source.curves_num,face).0
}
#[cfg(test)] mod tests{ use super::*; #[test] fn hair_setup(){
 let source=ParticleDrawSource{object:1,psys:2,curves_num:10,evaluated_points:100,active_uv:Some("UVMap".into()),..Default::default()};
 let mut cache=CurvesEvalCache::default(); let mut sub=SubPass::default(); let mut log=Vec::new();
 let batch=hair_sub_pass_setup(&mut sub,&mut cache,&source,SCE_HAIR_SHAPE_CYLINDER,true,&mut log);
 assert_eq!(batch.vertex_len,540); assert!(cache.positions_ensured);
 let empty=ParticleDrawSource::default();
 assert_eq!(hair_sub_pass_setup(&mut sub,&mut cache,&empty,0,false,&mut log).vertex_len,0);} }

