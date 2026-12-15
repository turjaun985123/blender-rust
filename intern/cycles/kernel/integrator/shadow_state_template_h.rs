//! Shadow-path integrator state field template, expanded into CPU AoS
//! and GPU SoA/packed layouts like the main-path template.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/shadow_state_template.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str=
    "intern/cycles/kernel/integrator/shadow_state_template.h";
pub const ORIGINAL_LINES:u32=121;
pub const STATUS:&str="written";
pub const MAX_VOLUME_STACK_SIZE:usize=32;
pub const INTEGRATOR_SHADOW_ISECT_SIZE_CPU:usize=1024;
pub const INTEGRATOR_SHADOW_ISECT_SIZE_GPU:usize=4;
pub const KERNEL_FEATURE_NODE_PORTAL:u64=1<<10;
pub const KERNEL_FEATURE_PATH_TRACING:u64=1<<11;
pub const KERNEL_FEATURE_VOLUME:u64=1<<18;
pub const KERNEL_FEATURE_LIGHT_PASSES:u64=1<<21;
pub const KERNEL_FEATURE_AO_ADDITIVE:u64=1<<23;
pub const KERNEL_FEATURE_PATH_GUIDING:u64=1<<25;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FieldType{U8,U16,U32,I32,F32,Bool,U64,PackedFloat3,
    PackedSpectrum,FloatCompressed,SpectrumCompressed,PathSegmentPtr}
impl FieldType{pub fn byte_size(self)->usize{match self{
    FieldType::U8|FieldType::Bool=>1,
    FieldType::U16|FieldType::FloatCompressed=>2,
    FieldType::U32|FieldType::I32|FieldType::F32=>4,
    FieldType::U64|FieldType::PathSegmentPtr=>8,
    FieldType::PackedFloat3|FieldType::PackedSpectrum=>12,
    FieldType::SpectrumCompressed=>6}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Field{pub group:&'static str,pub name:&'static str,
    pub ty:FieldType,pub feature:u64,pub packed:bool,
    pub cpu_array_len:usize,pub gpu_array_len:usize}
const fn f(group:&'static str,name:&'static str,ty:FieldType,
    feature:u64)->Field{Field{group,name,ty,feature,packed:false,
    cpu_array_len:1,gpu_array_len:1}}
const fn p(group:&'static str,name:&'static str,ty:FieldType,
    feature:u64)->Field{Field{group,name,ty,feature,packed:true,
    cpu_array_len:1,gpu_array_len:1}}
const fn arr(group:&'static str,name:&'static str,ty:FieldType,
    feature:u64,cpu:usize,gpu:usize)->Field{Field{group,name,ty,
    feature,packed:false,cpu_array_len:cpu,gpu_array_len:gpu}}
use FieldType::*;
const PT:u64=KERNEL_FEATURE_PATH_TRACING;
/// Every shadow-path field in template order. Groups: shadow_path,
/// shadow_ray (packed), shadow_isect and shadow_volume_stack arrays.
/// bsdf_eval_average is only needed without the light tree.
pub const SHADOW_STATE_FIELDS:&[Field]=&[
 f("shadow_path","render_pixel_index",U32,PT),
 f("shadow_path","sample",U32,PT),f("shadow_path","rng_pixel",U32,PT),
 f("shadow_path","rng_offset",U16,PT),f("shadow_path","bounce",U16,PT),
 f("shadow_path","transparent_bounce",U16,PT),
 f("shadow_path","diffuse_bounce",U16,PT),
 f("shadow_path","glossy_bounce",U16,PT),
 f("shadow_path","transmission_bounce",U16,PT),
 f("shadow_path","volume_bounds_bounce",U16,PT),
 f("shadow_path","portal_bounce",U16,KERNEL_FEATURE_NODE_PORTAL),
 f("shadow_path","queued_kernel",U16,PT),
 f("shadow_path","visibility",U8,PT),f("shadow_path","flag",U32,PT),
 f("shadow_path","throughput",PackedSpectrum,PT),
 f("shadow_path","unshadowed_throughput",PackedSpectrum,
   KERNEL_FEATURE_AO_ADDITIVE),
 f("shadow_path","pass_diffuse_weight",SpectrumCompressed,
   KERNEL_FEATURE_LIGHT_PASSES),
 f("shadow_path","pass_glossy_weight",SpectrumCompressed,
   KERNEL_FEATURE_LIGHT_PASSES),
 f("shadow_path","packed_num_hits",U16,PT),
 f("shadow_path","lightgroup",U8,PT),
 f("shadow_path","unlit_throughput",SpectrumCompressed,
   KERNEL_FEATURE_PATH_GUIDING),
 f("shadow_path","path_segment",PathSegmentPtr,
   KERNEL_FEATURE_PATH_GUIDING),
 f("shadow_path","guiding_light_linking_mis_weight",F32,
   KERNEL_FEATURE_PATH_GUIDING),
 f("shadow_path","bsdf_eval_average",F32,PT),
 p("shadow_ray","P",PackedFloat3,PT),p("shadow_ray","D",PackedFloat3,PT),
 p("shadow_ray","tmin",F32,PT),p("shadow_ray","tmax",F32,PT),
 p("shadow_ray","dP",F32,PT),p("shadow_ray","self_light_object",I32,PT),
 p("shadow_ray","self_light_prim",I32,PT),
 p("shadow_ray","time",FloatCompressed,PT),
 p("shadow_ray","dD",FloatCompressed,PT),
 arr("shadow_isect","t",F32,PT,INTEGRATOR_SHADOW_ISECT_SIZE_CPU,
     INTEGRATOR_SHADOW_ISECT_SIZE_GPU),
 arr("shadow_isect","u",F32,PT,INTEGRATOR_SHADOW_ISECT_SIZE_CPU,
     INTEGRATOR_SHADOW_ISECT_SIZE_GPU),
 arr("shadow_isect","v",F32,PT,INTEGRATOR_SHADOW_ISECT_SIZE_CPU,
     INTEGRATOR_SHADOW_ISECT_SIZE_GPU),
 arr("shadow_isect","prim",I32,PT,INTEGRATOR_SHADOW_ISECT_SIZE_CPU,
     INTEGRATOR_SHADOW_ISECT_SIZE_GPU),
 arr("shadow_isect","object",I32,PT,INTEGRATOR_SHADOW_ISECT_SIZE_CPU,
     INTEGRATOR_SHADOW_ISECT_SIZE_GPU),
 arr("shadow_isect","type",I32,PT,INTEGRATOR_SHADOW_ISECT_SIZE_CPU,
     INTEGRATOR_SHADOW_ISECT_SIZE_GPU),
 arr("shadow_volume_stack","object",I32,KERNEL_FEATURE_VOLUME,
     MAX_VOLUME_STACK_SIZE,MAX_VOLUME_STACK_SIZE),
 arr("shadow_volume_stack","shader",I32,KERNEL_FEATURE_VOLUME,
     MAX_VOLUME_STACK_SIZE,MAX_VOLUME_STACK_SIZE),
];
pub fn fields_in_group(group:&str)->impl Iterator<Item=&'static Field>{
    SHADOW_STATE_FIELDS.iter().filter(move|f|f.group==group)}
pub fn find_field(group:&str,name:&str)->Option<&'static Field>{
    SHADOW_STATE_FIELDS.iter()
        .find(|f|f.group==group&&f.name==name)}
pub fn active_fields(features:u64)->impl Iterator<Item=&'static Field>{
    SHADOW_STATE_FIELDS.iter()
        .filter(move|f|f.feature==PT||features&f.feature!=0)}
/// Unpadded footprint; shadow_isect array dominates on CPU (1024
/// entries) versus GPU (4).
pub fn shadow_state_byte_size(features:u64,gpu:bool)->usize{
    active_fields(features).map(|f|f.ty.byte_size()
        *if gpu{f.gpu_array_len}else{f.cpu_array_len}).sum()}
pub const GROUPS:&[&str]=&["shadow_path","shadow_ray","shadow_isect",
    "shadow_volume_stack"];
#[cfg(test)]mod tests{use super::*;
 #[test]fn template_shape(){
   assert_eq!(fields_in_group("shadow_path").count(),24);
   assert_eq!(fields_in_group("shadow_ray").count(),9);
   assert_eq!(fields_in_group("shadow_isect").count(),6);
   assert_eq!(find_field("shadow_path","packed_num_hits")
       .unwrap().ty,U16);
   assert_eq!(find_field("shadow_path","lightgroup").unwrap().ty,U8);}
 #[test]fn cpu_gpu_size_gap(){
   let cpu=shadow_state_byte_size(0,false);
   let gpu=shadow_state_byte_size(0,true);
   // 6 fields * 4 bytes * (1024-4) entries.
   assert_eq!(cpu-gpu,6*4*(1024-4));}}
