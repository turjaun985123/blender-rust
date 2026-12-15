//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_velocity.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables plus substantive logic over stand-ins; shader
//! descriptor/source summary embedded with a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_velocity.bsl.hh";
pub const ORIGINAL_LINES: u32 = 391;
pub const STATUS: &str = "written-partial: camera/object velocity raster passes omitted; pack/copy/NDC CPU mirror written";

pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub type Int2=[i32;2]; pub type Int3=[i32;3]; pub type Uint2=[u32;2];
pub fn clamp01(x:f32)->f32{if x.is_nan(){0.0}else{x.clamp(0.0,1.0)}}
pub fn saturate(x:f32)->f32{clamp01(x)}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x.is_nan(){lo}else{x.clamp(lo,hi)}}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Float3,b:Float3,t:f32)->Float3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn mix4(a:Float4,b:Float4,t:f32)->Float4{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn dot2(a:Float2,b:Float2)->f32{a[0]*b[0]+a[1]*b[1]}
pub fn dot3(a:Float3,b:Float3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len2(a:Float2)->f32{dot2(a,a).sqrt()} pub fn len3(a:Float3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Float3)->Float3{let l=len3(a);if l>1e-8{[a[0]/l,a[1]/l,a[2]/l]}else{[0.0;3]}}
pub fn add3(a:Float3,b:Float3)->Float3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Float3,b:Float3)->Float3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Float3,s:f32)->Float3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn hash_u32(mut x:u32)->u32{x^=x>>16;x=x.wrapping_mul(0x7feb352d);x^=x>>15;x=x.wrapping_mul(0x846ca68b);x^(x>>16)}
pub fn hash01(seed:u32)->f32{(hash_u32(seed)>>8) as f32/16777216.0}
pub fn fullscreen_triangle(vert_id:i32)->Float2{let v=vert_id.rem_euclid(3);[-1.0+(((v&1)<<2) as f32),-1.0+(((v&2)<<1) as f32)]}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PassStandIn{pub name:&'static str,pub shader:Option<&'static str>,pub states:Vec<&'static str>,pub bindings:Vec<&'static str>,pub push_constants:Vec<(&'static str,f32)>,pub draw_calls:usize,pub procedural_vertices:usize,pub dispatch:[u32;3]}
impl PassStandIn{pub fn new(name:&'static str)->Self{Self{name,..Default::default()}}
 pub fn init(&mut self){self.shader=None;self.states.clear();self.bindings.clear();self.push_constants.clear();self.draw_calls=0;self.procedural_vertices=0;self.dispatch=[0;3];}
 pub fn state_set(&mut self,s:&[&'static str]){self.states=s.to_vec();}
 pub fn shader_set(&mut self,s:&'static str){self.shader=Some(s);}
 pub fn bind(&mut self,b:&'static str){if !self.bindings.contains(&b){self.bindings.push(b);}}
 pub fn push_constant(&mut self,n:&'static str,v:f32){self.push_constants.retain(|(k,_)|*k!=n);self.push_constants.push((n,v));}
 pub fn draw(&mut self){self.draw_calls+=1;}
 pub fn draw_procedural(&mut self,v:usize){self.draw_calls+=1;self.procedural_vertices+=v;}
 pub fn dispatch(&mut self,g:[u32;3]){self.dispatch=g;self.draw_calls+=1;}
 pub fn is_ready(&self)->bool{self.shader.is_some()}}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct TextureStandIn{pub name:&'static str,pub size:Int3,pub format:&'static str,pub valid:bool}
impl TextureStandIn{pub fn new(name:&'static str)->Self{Self{name,size:[0;3],format:"",valid:false}}
 pub fn ensure_2d(&mut self,format:&'static str,size:Int2){self.format=format;self.size=[size[0],size[1],1];self.valid=size[0]>0&&size[1]>0;}
 pub fn ensure_3d(&mut self,format:&'static str,size:Int3){self.format=format;self.size=size;self.valid=size.iter().all(|&v|v>0);}
 pub fn free(&mut self){self.valid=false;self.size=[0;3];} pub fn is_valid(&self)->bool{self.valid}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ShaderDescriptor{pub name:&'static str,pub stage:&'static str,pub entry:&'static str,pub workgroup:[u32;3]}
pub fn dispatch_groups(items:u32,group:u32)->u32{if group==0{0}else{items.div_ceil(group)}}

pub const INCLUDES: &[&str] = &["draw_view.bsl.hh", "eevee_camera_lib.bsl.hh", "eevee_camera_shared.hh", "eevee_defines.hh", "eevee_velocity_shared.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_math_matrix_transform.bsl.hh"];
pub const CLASSES: &[&str] = &["VertexCopy", "CameraVelocity", "VertOutVelocity", "GeometryVelocity"];
pub const METHODS: &[&str] = &["pack", "unpack", "vertex_copy", "equirect_motion_wrap", "surface_velocity", "surface_velocity_local", "background_world_direction", "resolve_local", "local_to_panoramic", "panoramic_uv_is_valid", "panoramic_validate_uvs", "resolve_panoramic", "local_position_deltas", "vertex_velocity"];
pub const STRING_LITERALS: &[&str] = &["draw_view.bsl.hh", "eevee_camera_lib.bsl.hh", "eevee_camera_shared.hh", "eevee_defines.hh", "eevee_velocity_shared.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_math_matrix_transform.bsl.hh"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "VERTEX_COPY_GROUP_SIZE", "TODO", "VELOCITY_CAMERA_PREV_BUF", "VELOCITY_CAMERA_CURR_BUF", "VELOCITY_CAMERA_NEXT_BUF", "CAMERA_PANO_EQUIRECT", "M_TAU", "NOTE", "TAA", "RGRG", "NDC", "VELOCITY_INVALID", "CAMERA_PANO_FISHEYE_LENS_POLYNOMIAL", "WARNING", "VELOCITY_OBJ_PREV_BUF_SLOT", "VELOCITY_OBJ_NEXT_BUF_SLOT", "VELOCITY_GEO_PREV_BUF_SLOT", "VELOCITY_GEO_NEXT_BUF_SLOT", "VELOCITY_INDIRECTION_BUF_SLOT", "STEP_PREVIOUS", "STEP_NEXT"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2022", "2.0", "0.01f", "100.0f", "0", "1", "2", "1.0f", "0.5f", "5.0f", "2.0f", "90", "0.0f", "0.99999f", "3"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader/pass descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_velocity.bsl.hh
// stage: compute/fragment/vertex (bsl)
// types: VertexCopy, CameraVelocity, VertOutVelocity, GeometryVelocity
// entries: pack, unpack, vertex_copy, equirect_motion_wrap, surface_velocity, surface_velocity_local, background_world_direction, resolve_local, local_to_panoramic, panoramic_uv_is_valid, panoramic_validate_uvs, resolve_panoramic, local_position_deltas, vertex_velocity
// includes: draw_view.bsl.hh, eevee_camera_lib.bsl.hh, eevee_camera_shared.hh, eevee_defines.hh, eevee_velocity_shared.hh, gpu_shader_math_base.bsl.hh, gpu_shader_math_matrix_transform.bsl.hh"#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_velocity.bsl_hh.rs",stage:"compute/fragment/vertex (bsl)",entry:"pack",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_velocity.bsl_hh.rs");p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR","WRITE_DEPTH"]);for i in INCLUDES{p.bind(i);}p}


pub const VELOCITY_INVALID:f32=512.0; pub const MAX_VALID_NDC:f32=5.0; pub const MAX_VALID_UV:f32=5.0;
pub fn velocity_pack(data:Float4)->Float4{[data[0]*0.01,data[1]*0.01,data[2]*0.01,data[3]*0.01]}
pub fn velocity_unpack(data:Float4)->Float4{[data[0]*100.0,data[1]*100.0,data[2]*100.0,data[3]*100.0]}
#[derive(Clone,Debug,Default,PartialEq)] pub struct VertexCopy{pub start_offset:i32,pub vertex_stride:i32,pub vertex_count:i32}
impl VertexCopy{pub fn copy(&self,input:&[f32])->Vec<Float4>{let mut out=Vec::new();for v in 0..self.vertex_count.max(0){let base=(v*self.vertex_stride.max(1)) as usize;
   out.push([input.get(base).copied().unwrap_or(0.0),input.get(base+1).copied().unwrap_or(0.0),input.get(base+2).copied().unwrap_or(0.0),1.0]);}out}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct CameraVelocity{pub curr_ndc:Float2,pub prev_ndc:Float2,pub next_ndc:Float2}
impl CameraVelocity{pub fn velocity(&self)->Float2{let d=[self.next_ndc[0]-self.prev_ndc[0],self.next_ndc[1]-self.prev_ndc[1]];
  if d[0].abs()>MAX_VALID_NDC||d[1].abs()>MAX_VALID_NDC{[VELOCITY_INVALID,VELOCITY_INVALID]}else{[d[0]*0.5,d[1]*0.5]}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct VertOutVelocity{pub curr:Float4,pub prev:Float4,pub next:Float4}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct GeometryVelocity{pub object_velocity:Float3,pub geometry_velocity:Float3}
pub fn velocity_is_valid(v:Float2)->bool{v[0].abs()<VELOCITY_INVALID&&v[1].abs()<VELOCITY_INVALID}
pub fn panoramic_wrap(delta:f32,period:f32)->f32{if period<=0.0{delta}else{let mut d=delta%period;if d>period*0.5{d-=period;}if d<-period*0.5{d+=period;}d}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,391);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(dispatch_groups(17,8),3);
 let p=make_pass();assert!(p.is_ready());assert!(!SHADER_SOURCE.is_empty());
assert_eq!(velocity_unpack(velocity_pack([100.0,0.0,0.0,1.0]))[0],100.0);let c=VertexCopy{start_offset:0,vertex_stride:3,vertex_count:1};assert_eq!(c.copy(&[1.0,2.0,3.0])[0],[1.0,2.0,3.0,1.0]);assert!(!velocity_is_valid([512.0,0.0]));
}}
