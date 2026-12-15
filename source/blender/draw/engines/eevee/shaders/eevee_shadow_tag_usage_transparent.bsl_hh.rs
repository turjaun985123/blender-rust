//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_shadow_tag_usage_transparent.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables plus substantive logic over stand-ins; shader
//! descriptor/source summary embedded with a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_shadow_tag_usage_transparent.bsl.hh";
pub const ORIGINAL_LINES: u32 = 295;
pub const STATUS: &str = "written-partial: transparent raster tagging and depth prepass omitted; ray/AABB CPU mirror written";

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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "eevee_shadow_tag_usage.bsl.hh"];
pub const CLASSES: &[&str] = &["VertIn", "VertOut", "TagUsageTransparent"];
pub const METHODS: &[&str] = &["ray_aabb", "pixel_size_at", "step_bounding_sphere", "inflate_bounds", "nextafter", "tag_usage_vert", "tag_usage_frag"];
pub const STRING_LITERALS: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "eevee_shadow_tag_usage.bsl.hh"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "AABB", "LOD0", "NAN_FLT", "FLT_MAX", "TODO"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2023", "2.0", "0", "4", "0.0f", "1.0f", "3", "0.01f", "0.5f", "1", "2", "8", "121629", "137566"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader/pass descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_shadow_tag_usage_transparent.bsl.hh
// stage: compute/fragment/vertex (bsl)
// types: VertIn, VertOut, TagUsageTransparent
// entries: ray_aabb, pixel_size_at, step_bounding_sphere, inflate_bounds, nextafter, tag_usage_vert, tag_usage_frag
// includes: draw_model.bsl.hh, draw_view.bsl.hh, eevee_shadow_tag_usage.bsl.hh"#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_shadow_tag_usage_transparent.bsl_hh.rs",stage:"compute/fragment/vertex (bsl)",entry:"ray_aabb",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_shadow_tag_usage_transparent.bsl_hh.rs");p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR","WRITE_DEPTH"]);for i in INCLUDES{p.bind(i);}p}


pub fn ray_aabb(origin:Float3,dir:Float3,bmin:Float3,bmax:Float3)->f32{let mut tmin=0.0f32;let mut tmax=f32::INFINITY;
 for i in 0..3{if dir[i].abs()<1e-8{if origin[i]<bmin[i]||origin[i]>bmax[i]{return -1.0;}}else{let inv=1.0/dir[i];let mut t0=(bmin[i]-origin[i])*inv;let mut t1=(bmax[i]-origin[i])*inv;if t0>t1{std::mem::swap(&mut t0,&mut t1);}tmin=tmin.max(t0);tmax=tmax.min(t1);if tmax<tmin{return -1.0;}}}tmin}
pub fn pixel_size_at(linear_depth:f32,focal:f32,viewport_h:f32)->f32{if focal<=0.0||viewport_h<=0.0{0.0}else{linear_depth.abs()/(focal*viewport_h)}}
pub fn nextafter_up(value:f32)->f32{if value.is_nan()||value==f32::INFINITY{value}else if value==0.0{f32::from_bits(1)}else if value>0.0{f32::from_bits(value.to_bits()+1)}else{f32::from_bits(value.to_bits()-1)}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct VertIn{pub pos:Float3} #[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct VertOut{pub position:Float4,pub resource_id:u32}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct TagUsageTransparent{pub tagged:u32}
impl TagUsageTransparent{pub fn tag_if_hit(&mut self,origin:Float3,dir:Float3,bmin:Float3,bmax:Float3)->bool{let hit=ray_aabb(origin,dir,bmin,bmax)>=0.0;if hit{self.tagged+=1;}hit}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,295);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(dispatch_groups(17,8),3);
 let p=make_pass();assert!(p.is_ready());assert!(!SHADER_SOURCE.is_empty());
assert_eq!(ray_aabb([0.0,0.0,0.0],[1.0,0.0,0.0],[2.0,-1.0,-1.0],[3.0,1.0,1.0]),2.0);assert!(nextafter_up(1.0)>1.0);
}}
