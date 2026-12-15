//! Rust mirror of `source/blender/gpu/intern/gpu_validation.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_validation.hh";
pub const ORIGINAL_LINES: u32 = 159;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,Default)] pub struct ShaderInterface{
    pub ubo_slots:Vec<u32>,pub ssbo_slots:Vec<u32>,pub tlas_slots:Vec<u32>,pub texture_slots:Vec<u32>,pub image_slots:Vec<u32>}
#[derive(Clone,Debug,PartialEq)] pub struct ValidationError{
    pub category:&'static str,pub slot:u32,pub info:String}
impl std::fmt::Display for ValidationError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        write!(f,"gpu.validation: {} slot {} not bound ({})",self.category,self.slot,self.info)}
}
pub fn missing_slots(required:&[u32],bound_mask:u64)->Vec<u32>{
    required.iter().copied().filter(|&s|s>=64||bound_mask>>s&1==0).collect()}
pub fn validate_category(category:&'static str,required:&[u32],bound_mask:u64,info:&str)->Vec<ValidationError>{
    missing_slots(required,bound_mask).into_iter().map(|slot|ValidationError{
        category,slot,info:info.into()}).collect()}
pub fn gpu_shader_validate_ubo_bindings(s:&ShaderInterface,mask:u16,info:&str)->Vec<ValidationError>{
    validate_category("ubo",&s.ubo_slots,mask as u64,info)}
pub fn gpu_shader_validate_ssbo_bindings(s:&ShaderInterface,mask:u16,info:&str)->Vec<ValidationError>{
    validate_category("ssbo",&s.ssbo_slots,mask as u64,info)}
pub fn gpu_shader_validate_tlas_bindings(s:&ShaderInterface,mask:u16,info:&str)->Vec<ValidationError>{
    validate_category("tlas",&s.tlas_slots,mask as u64,info)}
pub fn gpu_shader_validate_texture_bindings(s:&ShaderInterface,mask:u64,info:&str)->Vec<ValidationError>{
    validate_category("texture",&s.texture_slots,mask,info)}
pub fn gpu_shader_validate_image_bindings(s:&ShaderInterface,mask:u8,info:&str)->Vec<ValidationError>{
    validate_category("image",&s.image_slots,mask as u64,info)}
/// Order: SSBO, texture, image, UBO, TLAS.
pub fn gpu_validate_resources(s:&ShaderInterface,ssbo:u16,tex:u64,image:u8,ubo:u16,tlas:u16,info:&str)->Vec<ValidationError>{
    let mut e=vec![];
    e.extend(gpu_shader_validate_ssbo_bindings(s,ssbo,info));
    e.extend(gpu_shader_validate_texture_bindings(s,tex,info));
    e.extend(gpu_shader_validate_image_bindings(s,image,info));
    e.extend(gpu_shader_validate_ubo_bindings(s,ubo,info));
    e.extend(gpu_shader_validate_tlas_bindings(s,tlas,info));
    e}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct CopyRange{
    pub src_offset:u64,pub dst_offset:u64,pub size:u64}
pub fn intervals_overlap(a:(u64,u64),b:(u64,u64))->bool{
    a.0<b.1&&b.0<a.1}
pub fn validate_intervals(intervals:&[(u64,u64)])->bool{
    let mut v:Vec<_>=intervals.iter().copied().filter(|i|i.1>i.0).collect();
    v.sort();
    v.windows(2).all(|w|!intervals_overlap(w[0],w[1]))}
pub fn validate_non_overlapping_copy_ranges(same_buffer:bool,ranges:&[CopyRange])->bool{
    let dst:Vec<_>=ranges.iter().map(|r|(r.dst_offset,r.dst_offset+r.size)).collect();
    if !validate_intervals(&dst){
        return false;
    }
    if same_buffer{
        let src:Vec<_>=ranges.iter().map(|r|(r.src_offset,r.src_offset+r.size)).collect();
        if src.iter().any(|&s|dst.iter().any(|&d|intervals_overlap(s,d))){
            return false;
        }
    }
    true}
pub fn gpu_vertbuf_validate_non_overlapping_copy_ranges(dst_id:u64,src_id:u64,ranges:&[CopyRange])->bool{
    validate_non_overlapping_copy_ranges(dst_id==src_id,ranges)}
pub fn gpu_indexbuf_validate_non_overlapping_copy_ranges(dst_id:u64,src_id:u64,ranges:&[CopyRange])->bool{
    validate_non_overlapping_copy_ranges(dst_id==src_id,ranges)}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn missing(){
        let s=ShaderInterface{
            ubo_slots:vec![0,2],..Default::default()};
        assert_eq!(gpu_shader_validate_ubo_bindings(&s,0b01,"Batch").len(),1);
    }
    #[test]fn overlap(){
        assert!(!validate_non_overlapping_copy_ranges(false,&[CopyRange{
            src_offset:0,dst_offset:0,size:8},CopyRange{
            src_offset:16,dst_offset:4,size:8}]));
    }
}
