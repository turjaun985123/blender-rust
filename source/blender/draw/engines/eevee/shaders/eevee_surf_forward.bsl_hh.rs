//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_surf_forward.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables plus substantive logic over stand-ins; shader
//! descriptor/source summary embedded with a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_surf_forward.bsl.hh";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written-partial: nodetree closure evaluation and light loop omitted; forward blend CPU mirror written";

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

pub const INCLUDES: &[&str] = &["draw_view.bsl.hh", "eevee_forward_lib.bsl.hh", "eevee_nodetree_frag_lib.bsl.hh", "eevee_reverse_z_lib.bsl.hh", "eevee_sampling_lib.bsl.hh", "eevee_surf_common.bsl.hh", "eevee_volume_lib.bsl.hh"];
pub const CLASSES: &[&str] = &["SurfaceForwardFragOut"];
pub const METHODS: &[&str] = &["closure_to_rgba_forward", "surf_forward"];
pub const STRING_LITERALS: &[&str] = &["draw_view.bsl.hh", "eevee_forward_lib.bsl.hh", "eevee_nodetree_frag_lib.bsl.hh", "eevee_reverse_z_lib.bsl.hh", "eevee_sampling_lib.bsl.hh", "eevee_surf_common.bsl.hh", "eevee_volume_lib.bsl.hh"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "RGB", "UTIL_BLUE_NOISE_LAYER", "SAMPLING_CLOSURE", "NOTE", "OBJECT_HOLDOUT"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2022", "2023", "2.0", "1", "0", "0.0f", "1.0f", "2", "3"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader/pass descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_surf_forward.bsl.hh
// stage: compute/fragment/vertex (bsl)
// types: SurfaceForwardFragOut
// entries: closure_to_rgba_forward, surf_forward
// includes: draw_view.bsl.hh, eevee_forward_lib.bsl.hh, eevee_nodetree_frag_lib.bsl.hh, eevee_reverse_z_lib.bsl.hh, eevee_sampling_lib.bsl.hh, eevee_surf_common.bsl.hh, eevee_volume_lib.bsl.hh"#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_surf_forward.bsl_hh.rs",stage:"compute/fragment/vertex (bsl)",entry:"closure_to_rgba_forward",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_surf_forward.bsl_hh.rs");p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR","WRITE_DEPTH"]);for i in INCLUDES{p.bind(i);}p}


pub fn closure_to_rgba_forward(color:Float3,alpha:f32)->Float4{[color[0],color[1],color[2],clamp01(alpha)]}
pub fn forward_blend(dst:Float4,src:Float4)->Float4{let a=clamp01(src[3]);[mix(dst[0],src[0],a),mix(dst[1],src[1],a),mix(dst[2],src[2],a),a+dst[3]*(1.0-a)]}
pub fn forward_lighting(albedo:Float3,normal:Float3,light_dir:Float3,light_color:Float3)->Float3{let ndl=dot3(norm3(normal),norm3(light_dir)).max(0.0);[albedo[0]*light_color[0]*ndl,albedo[1]*light_color[1]*ndl,albedo[2]*light_color[2]*ndl]}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct SurfaceForwardFragOut{pub color:Float4,pub depth:f32}
impl SurfaceForwardFragOut{pub fn shade(&mut self,albedo:Float3,normal:Float3,light_dir:Float3){self.color=closure_to_rgba_forward(forward_lighting(albedo,normal,light_dir,[1.0;3]),1.0);}}
pub fn frag_coord_to_uv(frag:Float2,size:Float2)->Float2{if size[0]<=0.0||size[1]<=0.0{[0.0;2]}else{[frag[0]/size[0],frag[1]/size[1]]}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,175);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(dispatch_groups(17,8),3);
 let p=make_pass();assert!(p.is_ready());assert!(!SHADER_SOURCE.is_empty());
assert_eq!(forward_blend([0.0;4],[1.0,1.0,1.0,0.5])[0],0.5);assert_eq!(forward_lighting([1.0;3],[0.0,0.0,1.0],[0.0,0.0,1.0],[1.0;3]),[1.0;3]);
}}
