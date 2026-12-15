//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_motion_blur.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: tile velocity flatten/dilate and weighted gather along motion lines.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_motion_blur.bsl.hh";
pub const ORIGINAL_LINES: u32 = 602;
pub const STATUS: &str = "written-partial: GPU tile indirection textures, velocity texture sampling, scatter path";

pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub type Int2=[i32;2]; pub type Uint2=[u32;2]; pub type Uint4=[u32;4];
pub fn clamp01(x:f32)->f32{if x.is_nan(){0.0}else{x.clamp(0.0,1.0)}}
pub fn saturate(x:f32)->f32{clamp01(x)}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x.is_nan(){lo}else{x.clamp(lo,hi)}}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Float3,b:Float3,t:f32)->Float3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn dot2(a:Float2,b:Float2)->f32{a[0]*b[0]+a[1]*b[1]}
pub fn dot3(a:Float3,b:Float3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len2(a:Float2)->f32{dot2(a,a).sqrt()} pub fn len3(a:Float3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Float3)->Float3{let l=len3(a);if l>1e-8{[a[0]/l,a[1]/l,a[2]/l]}else{[0.0;3]}}
pub fn add3(a:Float3,b:Float3)->Float3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Float3,b:Float3)->Float3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Float3,s:f32)->Float3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn reflect3(i:Float3,n:Float3)->Float3{sub3(i,scale3(n,2.0*dot3(n,i)))}
pub fn cross3(a:Float3,b:Float3)->Float3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn hash_u32(mut x:u32)->u32{x^=x>>16;x=x.wrapping_mul(0x7feb352d);x^=x>>15;x=x.wrapping_mul(0x846ca68b);x^(x>>16)}
pub fn hash01(seed:u32)->f32{(hash_u32(seed)>>8) as f32/16777216.0}
pub fn dispatch_groups(items:u32,group:u32)->u32{if group==0{0}else{items.div_ceil(group)}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ShaderDescriptor{pub name:&'static str,pub stage:&'static str,pub entry:&'static str,pub workgroup:[u32;3]}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PassStandIn{pub name:&'static str,pub shader:Option<&'static str>,pub states:Vec<&'static str>,pub bindings:Vec<&'static str>,pub draw_calls:usize,pub dispatch:[u32;3]}
impl PassStandIn{pub fn new(name:&'static str)->Self{Self{name,..Default::default()}}
 pub fn state_set(&mut self,s:&[&'static str]){self.states=s.to_vec();}
 pub fn shader_set(&mut self,s:&'static str){self.shader=Some(s);}
 pub fn bind(&mut self,b:&'static str){if !self.bindings.contains(&b){self.bindings.push(b);}}
 pub fn draw(&mut self){self.draw_calls+=1;}
 pub fn dispatch(&mut self,g:[u32;3]){self.dispatch=g;self.draw_calls+=1;}
 pub fn is_ready(&self)->bool{self.shader.is_some()}}

pub const INCLUDES: &[&str] = &["draw_math_geom.bsl.hh", "eevee_motion_blur_shared.hh", "eevee_reverse_z_lib.bsl.hh", "eevee_sampling_lib.bsl.hh", "eevee_velocity.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh", "gpu_shader_sampling.bsl.hh", "gpu_shader_utildefines.bsl.hh"];
pub const CLASSES: &[&str] = &["TileBuf", "Resources", "MotionRect", "MotionLine", "Accumulator"];
pub const METHODS: &[&str] = &["store", "indirection_index", "pack_payload", "unpack_payload", "clamp_motion_and_get_length", "flatten_comp", "constexpr", "compute_motion_line", "compute_motion_rect", "dilate_comp", "motion_blur_sample_velocity", "spread_compare", "depth_compare", "dir_compare", "sample_weights", "gather_sample", "gather_blur", "gather_comp"];
pub const FLAGS: &[&str] = &["SPDX", "MOTION_PREV", "MOTION_NEXT", "MOTION_BLUR_MAX_TILE", "NOTE", "SFLOAT_16_16_16_16", "SFLOAT_16_16", "MB_TILE_DIVISOR", "MOTION_BLUR_GROUP_SIZE", "DEBUG_BYPASS_DILATION", "M_SQRT1_2", "M_SQRT2", "MOTION_BLUR_TILE_SIZE", "FIXME", "SAMPLING_TIME", "TODO"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0x3FFFu", "0x1FFu", "0xFFFFu", "0xFFu", "0.5f", "2.0f", "1.0f", "0.0f", "0.25f", "0.0", "50.0f", "4.0f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_motion_blur.bsl.hh
// purpose: tile velocity flatten/dilate and weighted gather along motion lines.
// types: TileBuf, Resources, MotionRect, MotionLine, Accumulator
// entries: store, indirection_index, pack_payload, unpack_payload, clamp_motion_and_get_length, flatten_comp, constexpr, compute_motion_line, compute_motion_rect, dilate_comp, motion_blur_sample_velocity, spread_compare, depth_compare, dir_compare, sample_weights, gather_sample, gather_blur, gather_comp
// includes: draw_math_geom.bsl.hh, eevee_motion_blur_shared.hh, eevee_reverse_z_lib.bsl.hh, eevee_sampling_lib.bsl.hh, eevee_velocity.bsl.hh, gpu_shader_math_vector_safe.bsl.hh, gpu_shader_sampling.bsl.hh, gpu_shader_utildefines.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_motion_blur",stage:"compute/fragment/vertex (bsl)",entry:"store",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_motion_blur");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Motion blur: flatten per-pixel velocity into tiles, dilate tile maxima,
/// then gather samples along the motion line with depth weighting.
pub const GATHER_SAMPLE_COUNT:usize=8;
pub const DEBUG_BYPASS_DILATION:bool=false;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MotionStep{Prev,Next}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct MotionLine{pub origin:Float2,pub direction:Float2,pub length:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct MotionRect{pub bottom_left:Float2,pub extent:Float2}
pub fn pack_payload(motion:Float2)->u32{
 let x=((clamp01(motion[0]*0.5+0.5)*65535.0) as u32)&0xffff;
 let y=((clamp01(motion[1]*0.5+0.5)*65535.0) as u32)&0xffff;(y<<16)|x}
pub fn unpack_payload(payload:u32)->Float2{
 [((payload&0xffff) as f32/65535.0)*2.0-1.0,
  (((payload>>16)&0xffff) as f32/65535.0)*2.0-1.0]}
pub fn clamp_motion_and_get_length(motion:Float2,max_length:f32)->(Float2,f32){
 let l=len2(motion);if l>max_length&&l>1e-8{
  ([motion[0]*max_length/l,motion[1]*max_length/l],max_length)}else{(motion,l)}}
pub fn indirection_index(tile:Uint2,tiles_x:u32)->u32{tile[1]*tiles_x+tile[0]}
pub fn flatten_comp(tile_motions:&[Float2])->Float2{
 tile_motions.iter().fold([0.0,0.0],|best,m|if len2(*m)>len2(best){*m}else{best})}
pub fn dilate_comp(tiles:&[Float2],width:u32,height:u32)->Vec<Float2>{
 let mut out=tiles.to_vec();
 for y in 0..height{for x in 0..width{
  let mut best=tiles[(y*width+x) as usize];
  for dy in -1i32..=1{for dx in -1i32..=1{
   let nx=x as i32+dx;let ny=y as i32+dy;
   if nx>=0&&ny>=0&&(nx as u32)<width&&(ny as u32)<height{
    let m=tiles[(ny as u32*width+nx as u32) as usize];
    if len2(m)>len2(best){best=m;}}}}
  out[(y*width+x) as usize]=best;}}
 out}
pub fn compute_motion_line(center:Float2,motion:Float2)->MotionLine{
 let l=len2(motion).max(1e-8);
 MotionLine{origin:center,direction:[motion[0]/l,motion[1]/l],length:l}}
pub fn compute_motion_rect(center:Float2,motion:Float2)->MotionRect{
 MotionRect{bottom_left:[center[0]-motion[0].abs(),center[1]-motion[1].abs()],
  extent:[motion[0].abs()*2.0,motion[1].abs()*2.0]}}
pub fn motion_blur_sample_velocity(uv:Float2,motion:Float2,t:f32)->Float2{
 [uv[0]+motion[0]*(t-0.5),uv[1]+motion[1]*(t-0.5)]}
pub fn spread_compare(a:f32,b:f32)->f32{clamp01(1.0-(a-b).abs())}
pub fn depth_compare(center_depth:f32,sample_depth:f32)->f32{
 if sample_depth<=center_depth{1.0}else{clamp01(1.0-(sample_depth-center_depth))}}
pub fn dir_compare(a:Float2,b:Float2)->f32{
 let la=len2(a).max(1e-8);let lb=len2(b).max(1e-8);
 clamp01(dot2(a,b)/(la*lb)*0.5+0.5)}
pub fn sample_weights(count:usize)->Vec<f32>{
 (0..count).map(|i|{let t=if count>1{i as f32/(count-1) as f32}else{0.5};
  1.0-(t-0.5).abs()*2.0}).collect()}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Accumulator{pub color:Float3,pub weight:f32}
impl Accumulator{
 pub fn add(&mut self,color:Float3,weight:f32){
  self.color=add3(self.color,scale3(color,weight));self.weight+=weight;}
 pub fn resolve(&self,fallback:Float3)->Float3{
  if self.weight>1e-8{scale3(self.color,1.0/self.weight)}else{fallback}}}
pub fn gather_blur(center:Float3,samples:&[Float3],weights:&[f32])->Float3{
 let mut acc=Accumulator::default();
 for (s,w) in samples.iter().zip(weights){acc.add(*s,*w);}
 acc.resolve(center)}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,602);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
