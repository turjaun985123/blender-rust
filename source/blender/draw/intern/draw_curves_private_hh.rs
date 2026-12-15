//! Curves evaluation cache, particle draw source and shader kinds.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_curves_private.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_curves_private.hh";
pub const ORIGINAL_LINES: u32 = 280;
pub const STATUS: &str = "written-partial: GPU buffer upload and attribute extraction recorded as plans";


pub const MAX_FACE_PER_SEGMENT:usize=5;
pub const MAX_HAIR_SUBDIV:i32=4;
pub const CURVES_EVAL_SHADER_NUM:usize=5;
pub const GPU_MAX_ATTR:usize=16;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum CurvesEvalShader{ Position=0, Float=1, Float2=2, Float3=3, Float4=4, LengthIntercept=5 }
impl CurvesEvalShader{
    pub fn components(&self)->usize{ match self{Self::Position=>4,Self::Float=>1,Self::Float2=>2,Self::Float3=>3,Self::Float4=>4,Self::LengthIntercept=>1} }
}
#[derive(Clone,Debug,Default)] pub struct ParticleSpans{ pub parent_keys:Vec<usize>, pub children_keys:Vec<usize> }
impl ParticleSpans{
    pub fn foreach_strand<F:FnMut(&[usize])>(&self,mut f:F){ if !self.parent_keys.is_empty(){f(&self.parent_keys);} if !self.children_keys.is_empty(){f(&self.children_keys);} }
}
/// Legacy hair particle source; offsets are points-by-curve prefix sums.
#[derive(Clone,Debug,Default)] pub struct ParticleDrawSource{
    pub object:u64, pub psys:u64, pub md:u64, pub has_edit:bool,
    pub points_by_curve_storage:Vec<i32>, pub evaluated_points_by_curve_storage:Vec<i32>,
    pub additional_subdivision:i32, pub strand_point_counts:Vec<i32>,
}
impl ParticleDrawSource{
    pub fn points_by_curve(&mut self)->&[i32]{
        if self.points_by_curve_storage.is_empty(){
            let mut acc=0; self.points_by_curve_storage.push(0);
            for &n in &self.strand_point_counts{ acc+=n; self.points_by_curve_storage.push(acc); }
            if self.points_by_curve_storage.len()==1{ self.points_by_curve_storage.push(0); }
        }
        &self.points_by_curve_storage
    }
    pub fn evaluated_points_by_curve(&mut self)->&[i32]{
        if self.evaluated_points_by_curve_storage.is_empty(){
            let res=self.resolution(); let base:Vec<i32>=self.points_by_curve().to_vec();
            self.evaluated_points_by_curve_storage=base.windows(2).scan(0,|acc,w|{ let n=(w[1]-w[0]).max(0); let ev=if n==0{0}else{(n-1)*res+1}; *acc+=ev; Some(*acc)}).collect();
            self.evaluated_points_by_curve_storage.insert(0,0);
        }
        &self.evaluated_points_by_curve_storage
    }
    pub fn curves_num(&mut self)->i32{ (self.points_by_curve().len() as i32-1).max(0) }
    pub fn points_num(&mut self)->i32{ *self.points_by_curve().last().unwrap_or(&0) }
    pub fn evaluated_points_num(&mut self)->i32{
        if self.additional_subdivision==0{ return self.points_num(); }
        *self.evaluated_points_by_curve().last().unwrap_or(&0)
    }
    pub fn resolution(&self)->i32{ 1<<self.additional_subdivision.clamp(0,MAX_HAIR_SUBDIV) }
}
#[derive(Clone,Debug,Default)] pub struct VertBuf{ pub id:u64, pub vertex_len:usize, pub components:usize }
#[derive(Clone,Debug,Default)] pub struct Batch{ pub id:u64, pub vertex_len:u32, pub face_per_segment:i32 }
#[derive(Clone,Debug,Default)] pub struct CurvesEvalCache{
    pub evaluated_pos_rad_buf:Option<VertBuf>, pub evaluated_time_buf:Option<VertBuf>, pub curves_length_buf:Option<VertBuf>,
    pub indirection_ribbon_buf:Option<VertBuf>, pub indirection_cylinder_buf:Option<VertBuf>,
    pub points_by_curve_buf:Option<VertBuf>, pub evaluated_points_by_curve_buf:Option<VertBuf>,
    pub curves_type_buf:Option<VertBuf>, pub curves_resolution_buf:Option<VertBuf>, pub curves_cyclic_buf:Option<VertBuf>,
    pub handles_positions_left_buf:Option<VertBuf>, pub handles_positions_right_buf:Option<VertBuf>, pub bezier_offsets_buf:Option<VertBuf>,
    pub curves_order_buf:Option<VertBuf>, pub control_weights_buf:Option<VertBuf>,
    pub basis_cache_buf:Option<VertBuf>, pub basis_cache_offset_buf:Option<VertBuf>,
    pub attr_used:Vec<String>, pub attr_used_over_time:Vec<String>, pub last_attr_matching_time:i32,
    pub curve_attributes_buf:Vec<Option<VertBuf>>, pub evaluated_attributes_buf:Vec<Option<VertBuf>>,
    pub attributes_point_domain:Vec<bool>,
    pub batch:Vec<Option<Batch>>, pub resolution:i32, pub recorded:Vec<String>,
}
impl CurvesEvalCache{
    pub fn new()->Self{ Self{curve_attributes_buf:vec![None;GPU_MAX_ATTR],evaluated_attributes_buf:vec![None;GPU_MAX_ATTR],
        attributes_point_domain:vec![false;GPU_MAX_ATTR],batch:vec![None;MAX_FACE_PER_SEGMENT],..Default::default()} }
    fn ensure(slot:&mut Option<VertBuf>,len:usize,comp:usize){ if slot.is_none(){*slot=Some(VertBuf{id:1,vertex_len:len,components:comp});} }
    pub fn ensure_common(&mut self,curves:usize,points:usize){
        Self::ensure(&mut self.points_by_curve_buf,curves+1,1);
        Self::ensure(&mut self.evaluated_points_by_curve_buf,curves+1,1);
        Self::ensure(&mut self.curves_type_buf,curves,1);
        Self::ensure(&mut self.curves_resolution_buf,curves,1);
        Self::ensure(&mut self.curves_cyclic_buf,curves,1);
        let _=points; self.recorded.push("ensure_common".into());
    }
    pub fn ensure_bezier(&mut self,points:usize){
        Self::ensure(&mut self.handles_positions_left_buf,points,3);
        Self::ensure(&mut self.handles_positions_right_buf,points,3);
        Self::ensure(&mut self.bezier_offsets_buf,points,1);
    }
    pub fn ensure_nurbs(&mut self,curves:usize,points:usize){
        Self::ensure(&mut self.curves_order_buf,curves,1);
        Self::ensure(&mut self.control_weights_buf,points,1);
        Self::ensure(&mut self.basis_cache_buf,points,1);
        Self::ensure(&mut self.basis_cache_offset_buf,curves,1);
    }
    pub fn ensure_positions(&mut self,evaluated_points:usize){
        Self::ensure(&mut self.evaluated_pos_rad_buf,evaluated_points,4);
        self.recorded.push("evaluate_positions".into());
    }
    pub fn ensure_attribute(&mut self,name:&str,index:usize,point_domain:bool,len:usize){
        if !self.attr_used.iter().any(|a|a==name){self.attr_used.push(name.to_string());}
        if !self.attr_used_over_time.iter().any(|a|a==name){self.attr_used_over_time.push(name.to_string());}
        if index<GPU_MAX_ATTR{
            self.attributes_point_domain[index]=point_domain;
            if point_domain{ Self::ensure(&mut self.evaluated_attributes_buf[index],len,4); }
            else{ Self::ensure(&mut self.curve_attributes_buf[index],len,4); }
        }
    }
    pub fn indirection_buf_get(&mut self,face_per_segment:i32,evaluated_points:usize)->&Option<VertBuf>{
        if face_per_segment>=3{ Self::ensure(&mut self.indirection_cylinder_buf,evaluated_points,2); &self.indirection_cylinder_buf }
        else{ Self::ensure(&mut self.indirection_ribbon_buf,evaluated_points,2); &self.indirection_ribbon_buf }
    }
    /// Procedural batch; over_limit when segment count exceeds hardware plan cap.
    pub fn batch_get(&mut self,evaluated_point_count:i32,curve_count:i32,face_per_segment:i32,use_cyclic:bool)->(Batch,bool){
        let segments=(evaluated_point_count-curve_count).max(0) as i64;
        let over_limit=segments> (1<<28);
        let verts=if face_per_segment==0{ evaluated_point_count } else { (segments as i32).saturating_mul(face_per_segment*2) };
        let _=use_cyclic;
        (Batch{id:1,vertex_len:verts.max(0) as u32,face_per_segment},over_limit)
    }
    pub fn discard_attributes(&mut self){
        self.curve_attributes_buf=vec![None;GPU_MAX_ATTR];
        self.evaluated_attributes_buf=vec![None;GPU_MAX_ATTR];
        self.attr_used.clear();
    }
    pub fn clear(&mut self){ *self=Self::new(); }
    pub fn evaluated_point_count_with_cyclic(evaluated:usize,cyclic_curves:usize)->usize{ evaluated+cyclic_curves }
}
pub fn drw_curves_get_attribute_sampler_name(layer_name:&str)->String{
    // Sampler names fit in 32 bytes upstream (char[32]).
    let mut s=format!("a_{}",layer_name); s.truncate(31); s
}
#[cfg(test)] mod tests{ use super::*; #[test] fn source(){ let mut s=ParticleDrawSource{strand_point_counts:vec![3,2],additional_subdivision:1,..Default::default()};
 assert_eq!(s.curves_num(),2); assert_eq!(s.points_num(),5); assert_eq!(s.evaluated_points_num(),8); assert_eq!(s.resolution(),2);
 let mut c=CurvesEvalCache::new(); let (b,over)=c.batch_get(10,2,3,false); assert!(!over); assert_eq!(b.vertex_len,48);} }

