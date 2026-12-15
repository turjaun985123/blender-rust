//! Main-path integrator state field template: the single declaration
//! list expanded into CPU AoS and GPU SoA/packed layouts.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/state_template.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/state_template.h";
pub const ORIGINAL_LINES:u32=187;
pub const STATUS:&str="written";
pub type Vec3=[f32;3];pub type Spectrum=[f32;3];
pub const MAX_VOLUME_STACK_SIZE:usize=32;
pub const KERNEL_FEATURE_NODE_PORTAL:u64=1<<10;
pub const KERNEL_FEATURE_PATH_TRACING:u64=1<<11;
pub const KERNEL_FEATURE_SUBSURFACE:u64=1<<17;
pub const KERNEL_FEATURE_VOLUME:u64=1<<18;
pub const KERNEL_FEATURE_SHADOW_CATCHER:u64=1<<20;
pub const KERNEL_FEATURE_LIGHT_PASSES:u64=1<<21;
pub const KERNEL_FEATURE_MNEE:u64=1<<24;
pub const KERNEL_FEATURE_PATH_GUIDING:u64=1<<25;
pub const KERNEL_FEATURE_LIGHT_LINKING:u64=1<<28;
pub const KERNEL_FEATURE_SHADOW_LINKING:u64=1<<29;
pub const KERNEL_FEATURE_DENOISING:u64=1<<30;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FieldType{U8,U16,U32,I32,F32,Bool,U64,PackedFloat3,
    PackedSpectrum,FloatCompressed,SpectrumCompressed,PathSegmentPtr}
impl FieldType{
    /// Scalar storage size in bytes (packed/compressed forms included).
    pub fn byte_size(self)->usize{match self{
        FieldType::U8|FieldType::Bool=>1,
        FieldType::U16|FieldType::FloatCompressed=>2,
        FieldType::U32|FieldType::I32|FieldType::F32=>4,
        FieldType::U64|FieldType::PathSegmentPtr=>8,
        FieldType::PackedFloat3|FieldType::PackedSpectrum=>12,
        FieldType::SpectrumCompressed=>6}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Field{pub group:&'static str,pub name:&'static str,
    pub ty:FieldType,pub feature:u64,pub packed:bool,
    pub array_len:usize}
const fn f(group:&'static str,name:&'static str,ty:FieldType,
    feature:u64)->Field{Field{group,name,ty,feature,packed:false,
    array_len:1}}
const fn p(group:&'static str,name:&'static str,ty:FieldType,
    feature:u64)->Field{Field{group,name,ty,feature,packed:true,
    array_len:1}}
use FieldType::*;
const PT:u64=KERNEL_FEATURE_PATH_TRACING;
/// Every main-path field, in template order. Groups: path, ray, isect,
/// subsurface, volume_stack, guiding, shadow_link.
pub const STATE_FIELDS:&[Field]=&[
 f("path","render_pixel_index",U32,PT),f("path","sample",U32,PT),
 f("path","bounce",U16,PT),f("path","transparent_bounce",U16,PT),
 f("path","diffuse_bounce",U16,PT),f("path","glossy_bounce",U16,PT),
 f("path","transmission_bounce",U16,PT),
 f("path","volume_bounce",U16,PT),
 f("path","volume_bounds_bounce",U16,PT),
 f("path","portal_bounce",U16,KERNEL_FEATURE_NODE_PORTAL),
 f("path","queued_kernel",U16,PT),f("path","rng_pixel",U32,PT),
 f("path","rng_offset",U16,PT),f("path","visibility",U8,PT),
 f("path","flag",U32,PT),f("path","mnee",U8,PT),
 f("path","mnee_shadow_state",I32,KERNEL_FEATURE_MNEE),
 f("path","optical_depth",F32,PT),f("path","mis_ray_pdf",F32,PT),
 f("path","mis_ray_object",I32,KERNEL_FEATURE_LIGHT_LINKING),
 f("path","mis_origin_n",PackedFloat3,PT),
 f("path","min_ray_pdf",F32,PT),
 f("path","continuation_probability",FloatCompressed,PT),
 f("path","throughput",PackedSpectrum,PT),
 f("path","unguided_throughput",F32,KERNEL_FEATURE_PATH_GUIDING),
 f("path","pass_diffuse_weight",SpectrumCompressed,
   KERNEL_FEATURE_LIGHT_PASSES),
 f("path","pass_glossy_weight",SpectrumCompressed,
   KERNEL_FEATURE_LIGHT_PASSES),
 f("path","denoising_feature_throughput",SpectrumCompressed,
   KERNEL_FEATURE_DENOISING),
 f("path","shader_sort_key",U32,PT),
 p("ray","P",PackedFloat3,PT),p("ray","D",PackedFloat3,PT),
 p("ray","tmin",F32,PT),p("ray","tmax",F32,PT),p("ray","dP",F32,PT),
 p("ray","dD",FloatCompressed,PT),p("ray","time",FloatCompressed,PT),
 f("ray","previous_dt",F32,1<<31),
 p("isect","t",F32,PT),p("isect","u",F32,PT),p("isect","v",F32,PT),
 p("isect","prim",I32,PT),p("isect","object",I32,PT),
 p("isect","type",I32,PT),
 p("subsurface","radius",PackedSpectrum,KERNEL_FEATURE_SUBSURFACE),
 p("subsurface","N",PackedFloat3,KERNEL_FEATURE_SUBSURFACE),
 p("subsurface","albedo",SpectrumCompressed,KERNEL_FEATURE_SUBSURFACE),
 p("subsurface","anisotropy",FloatCompressed,KERNEL_FEATURE_SUBSURFACE),
 Field{group:"volume_stack",name:"object",ty:I32,
       feature:KERNEL_FEATURE_VOLUME,packed:false,
       array_len:MAX_VOLUME_STACK_SIZE},
 Field{group:"volume_stack",name:"shader",ty:I32,
       feature:KERNEL_FEATURE_VOLUME,packed:false,
       array_len:MAX_VOLUME_STACK_SIZE},
 f("guiding","path_segment",PathSegmentPtr,KERNEL_FEATURE_PATH_GUIDING),
 f("guiding","use_surface_guiding",Bool,KERNEL_FEATURE_PATH_GUIDING),
 f("guiding","sample_surface_guiding_rand",FloatCompressed,
   KERNEL_FEATURE_PATH_GUIDING),
 f("guiding","surface_guiding_sampling_prob",FloatCompressed,
   KERNEL_FEATURE_PATH_GUIDING),
 f("guiding","bssrdf_sampling_prob",FloatCompressed,
   KERNEL_FEATURE_PATH_GUIDING),
 f("guiding","use_volume_guiding",Bool,KERNEL_FEATURE_PATH_GUIDING),
 f("guiding","sample_volume_guiding_rand",FloatCompressed,
   KERNEL_FEATURE_PATH_GUIDING),
 f("guiding","volume_guiding_sampling_prob",FloatCompressed,
   KERNEL_FEATURE_PATH_GUIDING),
 f("shadow_link","dedicated_light_weight",U16,
   KERNEL_FEATURE_SHADOW_LINKING),
 f("shadow_link","last_isect_prim",I32,KERNEL_FEATURE_SHADOW_LINKING),
 f("shadow_link","last_isect_object",I32,KERNEL_FEATURE_SHADOW_LINKING),
];
pub fn fields_in_group(group:&str)->impl Iterator<Item=&'static Field>{
    STATE_FIELDS.iter().filter(move|f|f.group==group)}
pub fn find_field(group:&str,name:&str)->Option<&'static Field>{
    STATE_FIELDS.iter().find(|f|f.group==group&&f.name==name)}
/// Fields present for a feature set: path-tracing fields always,
/// others only when their feature bit is set.
pub fn active_fields(features:u64)->impl Iterator<Item=&'static Field>{
    STATE_FIELDS.iter().filter(move|f|f.feature==PT
        ||features&f.feature!=0)}
/// Unpadded byte footprint of the active fields (arrays expanded).
pub fn state_byte_size(features:u64)->usize{
    active_fields(features)
        .map(|f|f.ty.byte_size()*f.array_len).sum()}
/// Packed groups (ray/isect/subsurface) collapse into one struct field
/// in the GPU packed layout.
pub fn is_packed_group(group:&str)->bool{
    matches!(group,"ray"|"isect"|"subsurface")}
pub const GROUPS:&[&str]=&["path","ray","isect","subsurface",
    "volume_stack","guiding","shadow_link"];
#[cfg(test)]mod tests{use super::*;
 #[test]fn template_shape(){
   assert_eq!(fields_in_group("path").count(),29);
   assert_eq!(fields_in_group("ray").count(),8);
   assert_eq!(fields_in_group("isect").count(),6);
   assert_eq!(find_field("path","queued_kernel").unwrap().ty,U16);
   assert_eq!(find_field("volume_stack","shader").unwrap().array_len,
              MAX_VOLUME_STACK_SIZE);
   assert!(is_packed_group("ray")&&!is_packed_group("path"));}
 #[test]fn feature_filtering(){
   let base=state_byte_size(0);
   let with_volume=state_byte_size(KERNEL_FEATURE_VOLUME);
   assert_eq!(with_volume-base,2*4*MAX_VOLUME_STACK_SIZE);
   assert!(active_fields(0).all(|f|f.feature==PT));}}
