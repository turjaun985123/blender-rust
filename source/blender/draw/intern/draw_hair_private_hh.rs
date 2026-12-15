//! Curves module, uniform pool and refine pass declarations.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_hair_private.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_hair_private.hh";
pub const ORIGINAL_LINES: u32 = 159;
pub const STATUS: &str = "written-partial: GPU refine dispatch recorded as plan";


pub const MAX_LAYER_NAME_CT:usize=4;
pub const GPU_MAX_SAFE_ATTR_NAME:usize=31;
pub const MAX_LAYER_NAME_LEN:usize=GPU_MAX_SAFE_ATTR_NAME+2;
pub const MAX_THICKRES:i32=2;
pub const MAX_HAIR_SUBDIV:i32=4;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum ParticleRefineShader{ CatmullRom=0, MaxShader=1 }
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct CurvesInfos{ pub curve_count:i32, pub point_count:i32, pub resolution:i32, pub pad:i32 }
#[derive(Clone,Debug,Default)] pub struct CurvesInfosBuf{ pub data:CurvesInfos, pub push_updates:u64 }
impl CurvesInfosBuf{ pub fn push_update(&mut self){ self.push_updates+=1; } }
#[derive(Clone,Debug,Default)] pub struct CurvesUniformBufPool{ pub ubos:Vec<CurvesInfosBuf>, pub used:usize }
impl CurvesUniformBufPool{
    pub fn reset(&mut self){ self.used=0; self.alloc(); self.ubos[0].push_update(); }
    pub fn dummy_get(&mut self)->&mut CurvesInfosBuf{ if self.ubos.is_empty(){self.reset();} &mut self.ubos[0] }
    pub fn alloc(&mut self)->usize{
        if self.used>=self.ubos.len(){ self.ubos.push(CurvesInfosBuf::default()); }
        let idx=self.used; self.ubos[idx].data=CurvesInfos::default(); self.used+=1; idx
    }
}
#[derive(Clone,Debug)] pub struct CurveRefinePass{ pub name:String, pub state_no_draw:bool, pub recorded:Vec<String> }
impl CurveRefinePass{ pub fn new(name:&str)->Self{Self{name:name.into(),state_no_draw:false,recorded:Vec::new()}} pub fn init(&mut self){self.state_no_draw=true;} }
#[derive(Clone,Debug,Default)] pub struct VertBuf{ pub id:u64, pub vertex_len:usize, pub components:usize }
pub fn drw_curves_ensure_dummy_vbo()->VertBuf{ VertBuf{id:1,vertex_len:1,components:4} } // single zero float4
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum EvalKind{ Position, Float, Float2, Float3, Float4, LengthIntercept }
#[derive(Clone,Debug)] pub struct CurvesModule{
    pub ubo_pool:CurvesUniformBufPool, pub refine:CurveRefinePass,
    pub transient_buffers:Vec<VertBuf>, pub dummy_vbo:VertBuf,
}
impl Default for CurvesModule{ fn default()->Self{Self{ubo_pool:CurvesUniformBufPool::default(),refine:CurveRefinePass::new("CurvesEvalPass"),transient_buffers:Vec::new(),dummy_vbo:drw_curves_ensure_dummy_vbo()}} }
impl CurvesModule{
    pub fn init(&mut self){ self.ubo_pool.reset(); self.refine.init(); self.refine.state_no_draw=true; }
    pub fn dispatch(&mut self,curve_count:i32){
        // 64 curves per threadgroup (CURVES_PER_THREADGROUP).
        let groups=(curve_count.max(0) as u32).div_ceil(64);
        self.refine.recorded.push(format!("dispatch:{groups}"));
    }
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate_curve_attribute(&mut self,has_catmull:bool,has_bezier:bool,has_poly:bool,has_nurbs:bool,has_cyclic:bool,curve_count:i32,kind:EvalKind,input_len:usize,transform_identity:bool)->VertBuf{
        let _=(has_catmull,has_bezier,has_poly,has_nurbs,has_cyclic,transform_identity);
        self.ubo_pool.alloc(); self.dispatch(curve_count);
        self.refine.recorded.push(format!("eval:{kind:?}"));
        VertBuf{id:2,vertex_len:input_len,components:match kind{EvalKind::Position=>4,EvalKind::Float=>1,EvalKind::Float2=>2,EvalKind::Float3=>3,EvalKind::Float4=>4,EvalKind::LengthIntercept=>1}}
    }
    pub fn evaluate_positions(&mut self,flags:[bool;5],curve_count:i32,input_len:usize)->VertBuf{
        self.evaluate_curve_attribute(flags[0],flags[1],flags[2],flags[3],flags[4],curve_count,EvalKind::Position,input_len,true)
    }
    pub fn evaluate_curve_length_intercept(&mut self,has_cyclic:bool,curve_count:i32){
        let _=has_cyclic; self.dispatch(curve_count); self.refine.recorded.push("eval:LengthIntercept".into());
    }
    pub fn evaluate_topology_indirection(&mut self,curve_count:i32,point_count:i32,is_ribbon:bool,has_cyclic:bool)->VertBuf{
        let _=(curve_count,has_cyclic); self.dispatch(curve_count);
        VertBuf{id:3,vertex_len:point_count.max(0) as usize,components:if is_ribbon{2}else{2}}
    }
}
// Legacy particle entry points (recorded).
pub fn drw_particle_update_ptcache(object:u64,psys:u64,log:&mut Vec<String>){ log.push(format!("ptcache:{object}:{psys}")); }
#[derive(Clone,Debug,Default)] pub struct ParticleSourcePlan{ pub object:u64, pub psys:u64, pub md:u64, pub additional_subdivision:i32 }
pub fn drw_particle_get_hair_source(object:u64,psys:u64,md:u64,additional_subdivision:i32)->ParticleSourcePlan{
    ParticleSourcePlan{object,psys,md,additional_subdivision:additional_subdivision.clamp(0,MAX_HAIR_SUBDIV)}
}
#[cfg(test)] mod tests{ use super::*; #[test] fn pool(){ let mut m=CurvesModule::default(); m.init(); assert_eq!(m.refine.name,"CurvesEvalPass");
 let out=m.evaluate_positions([true,false,false,false,false],128,10); assert_eq!(out.components,4); assert!(m.refine.recorded.iter().any(|s|s=="dispatch:2"));} }

