//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_volume.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables plus substantive logic over stand-ins; shader
//! descriptor/source summary embedded with a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_volume.bsl.hh";
pub const ORIGINAL_LINES: u32 = 453;
pub const STATUS: &str = "written-partial: froxel scatter/integrate/resolve GPU passes and light loop omitted; phase/step CPU mirror written";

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

pub const INCLUDES: &[&str] = &["eevee_colorspace_lib.bsl.hh", "eevee_hiz.bsl.hh", "eevee_light_eval.bsl.hh", "eevee_light_lib.bsl.hh", "eevee_light_shared.hh", "eevee_lightprobe_volume.bsl.hh", "eevee_renderpass.bsl.hh", "eevee_shadow.bsl.hh", "eevee_volume_lib.bsl.hh", "eevee_volume_shared.hh", "gpu_shader_fullscreen.bsl.hh"];
pub const CLASSES: &[&str] = &["ScatterConstants", "Scatter", "LightEvalCtx", "Integrate", "FragOut"];
pub const METHODS: &[&str] = &["volume_light", "volume_shadow", "volume_lightprobe_eval", "light_eval_single", "eval_directional", "eval_local", "scatter_main", "integration_main", "resolve_vert", "resolve_frag"];
pub const STRING_LITERALS: &[&str] = &["eevee_colorspace_lib.bsl.hh", "eevee_hiz.bsl.hh", "eevee_light_eval.bsl.hh", "eevee_light_lib.bsl.hh", "eevee_light_shared.hh", "eevee_lightprobe_volume.bsl.hh", "eevee_renderpass.bsl.hh", "eevee_shadow.bsl.hh", "eevee_volume_lib.bsl.hh", "eevee_volume_shared.hh", "gpu_shader_fullscreen.bsl.hh", "Point Light Attenuation Without Singularity"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "IWYU", "LIGHT_RECT", "LIGHT_ELLIPSE", "LIGHT_VOLUME", "VOLUMETRIC_SHADOW_MAX_STEP", "NDC", "TODO", "UFLOAT_11_11_10", "LIGHT_ATTENUATION_THRESHOLD", "LIGHT_NO_SHADOW", "VOLUME_GROUP_SIZE", "SAMPLING_VOLUME_W", "VOLUME_INTEGRATION_GROUP_SIZE", "NOTE", "AMD"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2023", "2.0", "1.0f", "2.0f", "128.0f", "0.0f", "6", "0", "1", "9", "5", "2", "0.5f", "3", "1.0", "0.0", "0.4", "65771", "4"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader/pass descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_volume.bsl.hh
// stage: compute/fragment/vertex (bsl)
// types: ScatterConstants, Scatter, LightEvalCtx, Integrate, FragOut
// entries: volume_light, volume_shadow, volume_lightprobe_eval, light_eval_single, eval_directional, eval_local, scatter_main, integration_main, resolve_vert, resolve_frag
// includes: eevee_colorspace_lib.bsl.hh, eevee_hiz.bsl.hh, eevee_light_eval.bsl.hh, eevee_light_lib.bsl.hh, eevee_light_shared.hh, eevee_lightprobe_volume.bsl.hh, eevee_renderpass.bsl.hh, eevee_shadow.bsl.hh, eevee_volume_lib.bsl.hh, eevee_volume_shared.hh, gpu_shader_fullscreen.bsl.hh"#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_volume.bsl_hh.rs",stage:"compute/fragment/vertex (bsl)",entry:"volume_light",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_volume.bsl_hh.rs");p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR","WRITE_DEPTH"]);for i in INCLUDES{p.bind(i);}p}


pub const VOLUMETRIC_SHADOW_MAX_STEP:f32=128.0; pub const VOLUME_GROUP_SIZE:u32=4; pub const VOLUME_INTEGRATION_GROUP_SIZE:u32=8;
pub fn volume_phase_hg(cos_theta:f32,g:f32)->f32{let g=g.clamp(-0.99,0.99);let denom=1.0+g*g-2.0*g*cos_theta.clamp(-1.0,1.0);(1.0-g*g)/(4.0*std::f32::consts::PI*denom.max(1e-6).powf(1.5))}
pub fn volume_light_shadow_steps(distance:f32,step_size:f32)->f32{if step_size<=0.0{VOLUMETRIC_SHADOW_MAX_STEP}else{(distance/step_size).ceil().clamp(1.0,VOLUMETRIC_SHADOW_MAX_STEP)}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct ScatterConstants{pub anisotropy:f32,pub density:f32}
#[derive(Clone,Debug,Default,PartialEq)] pub struct Scatter{pub accumulated:Float3,pub transmittance:f32}
impl Scatter{pub fn step(&mut self,scattering:Float3,extinction:f32,step:f32,light:Float3){let t=(-extinction.max(0.0)*step.max(0.0)).exp();
  self.accumulated=add3(self.accumulated,scale3([scattering[0]*light[0],scattering[1]*light[1],scattering[2]*light[2]],self.transmittance*(1.0-t)));self.transmittance*=t;}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct LightEvalCtx{pub position:Float3,pub view_dir:Float3}
#[derive(Clone,Debug,Default,PartialEq)] pub struct Integrate{pub radiance:Float3,pub transmittance:f32}
impl Integrate{pub fn integrate(&mut self,steps:&[(Float3,f32)],step_size:f32){self.transmittance=1.0;for(scatter,ext)in steps{let t=(-ext.max(0.0)*step_size).exp();self.radiance=add3(self.radiance,scale3(*scatter,self.transmittance*(1.0-t)));self.transmittance*=t;}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct FragOut{pub color:Float4}
pub fn resolve_vert(vert_id:i32)->Float4{let p=fullscreen_triangle(vert_id);[p[0],p[1],0.0,1.0]}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,453);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(dispatch_groups(17,8),3);
 let p=make_pass();assert!(p.is_ready());assert!(!SHADER_SOURCE.is_empty());
assert!((volume_phase_hg(0.0,0.0)-1.0/(4.0*std::f32::consts::PI)).abs()<1e-6);assert_eq!(volume_light_shadow_steps(1000.0,1.0),128.0);let mut s=Scatter{transmittance:1.0,..Default::default()};s.step([1.0;3],1.0,1.0,[1.0;3]);assert!(s.transmittance<0.37);
}}
