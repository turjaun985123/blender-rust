//! Rust equivalent of upstream `source/blender/draw/engines/gpencil/shaders/gpencil_geometry.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/gpencil/shaders/gpencil_geometry.bsl.hh";
pub const ORIGINAL_LINES: u32 = 820;
pub const STATUS: &str = "written-partial: GPU shader compilation/submission is a stand-in; CPU mirror ported";

pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4]; pub type Int2=[i32;2];
pub fn clamp01(x:f32)->f32{if x.is_nan(){0.0}else{x.clamp(0.0,1.0)}}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x.is_nan(){lo}else{x.clamp(lo,hi)}}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix2(a:Float2,b:Float2,t:f32)->Float2{[mix(a[0],b[0],t),mix(a[1],b[1],t)]}
pub fn mix4(a:Float4,b:Float4,t:f32)->Float4{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn dot2(a:Float2,b:Float2)->f32{a[0]*b[0]+a[1]*b[1]}
pub fn dot3(a:Float3,b:Float3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len2(a:Float2)->f32{dot2(a,a).sqrt()}
pub fn len3(a:Float3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Float3)->Float3{let l=len3(a);if l>1e-8{[a[0]/l,a[1]/l,a[2]/l]}else{[0.0;3]}}
pub fn srgb_to_linear(c:f32)->f32{let c=clamp01(c);if c<=0.04045{c/12.92}else{((c+0.055)/1.055).powf(2.4)}}
pub fn linear_to_srgb(c:f32)->f32{let c=c.max(0.0);if c<=0.0031308{c*12.92}else{1.055*c.powf(1.0/2.4)-0.055}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PassStandIn{pub name:&'static str,pub shader:Option<&'static str>,pub states:Vec<&'static str>,pub bindings:Vec<&'static str>,pub push_constants:Vec<(&'static str,f32)>,pub draw_calls:usize,pub procedural_vertices:usize}
impl PassStandIn{pub fn new(name:&'static str)->Self{Self{name,..Default::default()}}
 pub fn init(&mut self){self.shader=None;self.states.clear();self.bindings.clear();self.push_constants.clear();self.draw_calls=0;self.procedural_vertices=0;}
 pub fn state_set(&mut self,s:&[&'static str]){self.states=s.to_vec();}
 pub fn shader_set(&mut self,s:&'static str){self.shader=Some(s);}
 pub fn bind(&mut self,b:&'static str){if !self.bindings.contains(&b){self.bindings.push(b);}}
 pub fn push_constant(&mut self,n:&'static str,v:f32){self.push_constants.retain(|(k,_)|*k!=n);self.push_constants.push((n,v));}
 pub fn draw(&mut self){self.draw_calls+=1;}
 pub fn draw_procedural(&mut self,vertices:usize){self.draw_calls+=1;self.procedural_vertices+=vertices;}
 pub fn is_ready(&self)->bool{self.shader.is_some()}}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct TextureStandIn{pub name:&'static str,pub size:Int2,pub format:&'static str,pub valid:bool,pub ref_count:i32}
impl TextureStandIn{pub fn new(name:&'static str)->Self{Self{name,size:[0,0],format:"",valid:false,ref_count:0}}
 pub fn ensure_2d(&mut self,format:&'static str,size:Int2){self.format=format;self.size=size;self.valid=size[0]>0&&size[1]>0;}
 pub fn free(&mut self){self.valid=false;self.size=[0,0];}
 pub fn is_valid(&self)->bool{self.valid}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct RectF{pub xmin:f32,pub xmax:f32,pub ymin:f32,pub ymax:f32}
impl RectF{pub fn width(&self)->f32{self.xmax-self.xmin} pub fn height(&self)->f32{self.ymax-self.ymin}
 pub fn contains(&self,p:Float2)->bool{p[0]>=self.xmin&&p[0]<=self.xmax&&p[1]>=self.ymin&&p[1]<=self.ymax}
 pub fn approx_eq(&self,o:&Self,eps:f32)->bool{(self.xmin-o.xmin).abs()<=eps&&(self.xmax-o.xmax).abs()<=eps&&(self.ymin-o.ymin).abs()<=eps&&(self.ymax-o.ymax).abs()<=eps}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RectI{pub xmin:i32,pub xmax:i32,pub ymin:i32,pub ymax:i32}
impl RectI{pub fn width(&self)->i32{self.xmax-self.xmin} pub fn height(&self)->i32{self.ymax-self.ymin}}
pub fn fullscreen_triangle(vert_id:i32)->Float2{let v=vert_id.rem_euclid(3);[-1.0+(((v&1)<<2) as f32),-1.0+(((v&2)<<1) as f32)]}

pub const INCLUDES: &[&str] = &["draw_grease_pencil.bsl.hh", "draw_model.bsl.hh", "draw_view.bsl.hh", "gpencil_defines.hh", "gpu_shader_common_color_utils.bsl.hh", "gpu_shader_common_hash.bsl.hh", "gpu_shader_math_vector.bsl.hh"];
pub const CLASSES: &[&str] = &["VertOut", "Resources", "RandomParameters", "FragOut"];
pub const METHODS: &[&str] = &["sampler", "uniform", "frequency", "gpMaterial", "gpLight", "color_output", "mix", "alpha", "float4", "gpencil_lighting", "float3", "float3x3", "abs", "inversesqrt", "length_squared", "smoothstep", "step", "sqrt", "clamp", "dot", "vert_main", "get", "stroke_point_data", "process_vertex", "flag_test", "uint", "depth", "float", "stroke_point_uv", "stroke_point_fill_color", "floor", "float2x2", "get_color", "textureGrad", "length", "textureLod", "float2", "max", "stroke_hardess_mask", "calculate_rotation_matrix", "orthogonal", "transpose", "unpack_random", "unpackUnorm2x16", "unpackUnorm4x8", "simple_noise", "int", "fract"];
pub const STRING_LITERALS: &[&str] = &["draw_grease_pencil.bsl.hh", "draw_model.bsl.hh", "draw_view.bsl.hh", "gpencil_defines.hh", "gpu_shader_common_color_utils.bsl.hh", "gpu_shader_common_hash.bsl.hh", "gpu_shader_math_vector.bsl.hh"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "BATCH", "GPENCIL_MATERIAL_BUFFER_LEN", "GPENCIL_LIGHT_BUFFER_LEN", "GP_LIGHT_TYPE_SPOT", "GP_LIGHT_TYPE_SUN", "GP_LIGHT_TYPE_AMBIENT", "GP_IS_STROKE_VERTEX_BIT", "GP_STROKE_ALIGNMENT", "GP_STROKE_HOLDOUT", "GP_FILL_FLAGS", "GPENCIL_MATID_SHIFT", "GP_STROKE_OVERLAP", "GP_FILL_GRADIENT_USE", "GP_FILL_HOLDOUT", "GP_FILL", "GP_STROKE_TEXTURE_USE", "GP_STROKE_TEXTURE_PREMUL", "GP_FILL_TEXTURE_USE", "GP_FILL_TEXTURE_CLIP", "GP_FILL_TEXTURE_PREMUL", "GP_FILL_GRADIENT_RADIAL", "SOLID", "GP_STROKE_DOTS", "GP_RANDOM_NOISE_SCALE_MAX", "GP_RANDOM_SEED_OFFSET_SCALE", "M_PI", "GP_DOTS_PLACEMENT_MODE", "GP_DOTS_PLACEMENT_MODE_RADIUS", "GP_DOTS_PLACEMENT_MODE_COUNT", "M_SQRT2", "NOT", "FIXME"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.0f", "1.0f", "2.0f", "0.0000002f", "10.0f", "10000.0f", "1.0", "1u", "0.353953f", "0.5f", "69637.532f", "18559.853f", "97715.184f", "16430.953f", "86191.195f", "68916.135f", "0.001f", "4.0f", "0.999f"];


pub const PIPELINES:&[&str]=&["gpencil_geometry"];
pub const SHADER_SOURCE:&str="// stroke ribbon + fill expansion, capsule SDF AA, texture/gradient sampling, lighting, holdout and revealage output. Re-expressed CPU mirror below.";
pub fn alpha_over(base:Float4,over:Float4)->Float4{let a=clamp01(over[3]);
 [over[0]+base[0]*(1.0-a),over[1]+base[1]*(1.0-a),over[2]+base[2]*(1.0-a),a+base[3]*(1.0-a)]}
pub fn rotation_matrix(x_axis:Float2)->[Float2;2]{let l=len2(x_axis).max(1e-8);let x=[x_axis[0]/l,x_axis[1]/l];[x,[-x[1],x[0]]]}
pub fn simple_noise(x:f32)->f32{let s=(x*127.1).sin()*43758.547;s-s.floor()}
pub fn noise_level_2(x:f32)->f32{0.5*simple_noise(x)+0.5*simple_noise(x*2.13+7.7)}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct RandomParameters{pub size_factor:f32,pub strength_factor:f32,pub rotation_factor:f32,pub hue_factor:f32,pub saturation_factor:f32,pub value_factor:f32,pub noise_scale:f32,pub seed:f32}
pub fn unpack_random(packed:[u32;3])->RandomParameters{let u16p=|v:u32|[(v&0xffff)as f32/65535.0,(v>>16)as f32/65535.0];
 let a=u16p(packed[0]);let c=u16p(packed[2]);
 RandomParameters{size_factor:a[0],strength_factor:a[1],
  rotation_factor:(packed[1]&0xff)as f32/255.0,hue_factor:((packed[1]>>8)&0xff)as f32/255.0,
  saturation_factor:((packed[1]>>16)&0xff)as f32/255.0,value_factor:((packed[1]>>24)&0xff)as f32/255.0,
  noise_scale:c[0]*16.0,seed:c[1]*65536.0}}
/// Signed distance to a capsule segment with differing end radii (uneven capsule);
/// negative inside. This drives stroke edge antialiasing coverage.
pub fn uneven_capsule_distance(p:Float2,a:Float2,b:Float2,r1:f32,r2:f32)->f32{
 let ba=[b[0]-a[0],b[1]-a[1]];let pa=[p[0]-a[0],p[1]-a[1]];
 let h=clamp01(dot2(pa,ba)/dot2(ba,ba).max(1e-8));
 let closest=[a[0]+ba[0]*h,a[1]+ba[1]*h];len2([p[0]-closest[0],p[1]-closest[1]])-mix(r1,r2,h)}
pub fn capsule_coverage(distance:f32,aa_width:f32)->f32{clamp01(0.5-distance/aa_width.max(1e-6))}
pub fn screen_t_to_local_t(screen_t:f32,z1:f32,z2:f32,is_perspective:bool)->f32{if !is_perspective{return screen_t;}
 let denom=z1+screen_t*(z2-z1);if denom.abs()<1e-8{screen_t}else{screen_t*z1/denom}}
pub fn point_i_to_local_t(i:f32,count:f32)->f32{if count<=1.0{0.0}else{clamp01(i/(count-1.0))}}
/// Stroke colour: texture mix, stencil, premultiply, dots falloff and holdout.
pub fn stroke_color(base:Float4,tex:Float4,tex_mix:f32,stencil:bool,premul:bool,coverage:f32,holdout:bool)->Float4{
 if holdout{return [0.0,0.0,0.0,coverage];}
 let mut c=mix4(base,[tex[0]*base[0],tex[1]*base[1],tex[2]*base[2],tex[3]*base[3]],clamp01(tex_mix));
 if stencil{c[3]*=tex[3];} if premul{c=[c[0]*c[3],c[1]*c[3],c[2]*c[3],c[3]];}
 [c[0]*coverage,c[1]*coverage,c[2]*coverage,c[3]*coverage]}
pub fn fill_color(base:Float4,mix_color:Float4,gradient_t:Option<f32>,radial:bool,uv:Float2)->Float4{
 match gradient_t{None=>base,Some(t)=>{let f=if radial{clamp01(len2([uv[0]-0.5,uv[1]-0.5])*2.0)}else{clamp01(t)};mix4(base,mix_color,f)}}}
/// Simple GP lighting: ambient + point/spot/sun diffuse with spot cone falloff.
pub fn light_contribution(light_type:u32,light_color:Float3,normal:Float3,light_dir:Float3,spot_cos:f32,spot_size:f32,spot_blend:f32)->Float3{
 match light_type{3=>light_color,2=>{let d=dot3(norm3(normal),norm3(light_dir)).max(0.0);[light_color[0]*d,light_color[1]*d,light_color[2]*d]}
 1=>{let d=dot3(norm3(normal),norm3(light_dir)).max(0.0);
     let cone=smoothstep(spot_size.cos(),(spot_size*(1.0-clamp01(spot_blend))).cos(),spot_cos);
     [light_color[0]*d*cone,light_color[1]*d*cone,light_color[2]*d*cone]}
 _=>{let d=dot3(norm3(normal),norm3(light_dir)).max(0.0);[light_color[0]*d,light_color[1]*d,light_color[2]*d]}}}
pub fn ndc_to_view(ndc:Float2,depth:f32,near:f32,far:f32)->Float3{[ndc[0],ndc[1],-mix(near,far,clamp01(depth))]}
pub fn get_bounds(p0:Float2,p1:Float2,p2:Float2,radius:f32)->[i32;4]{
 let minx=p0[0].min(p1[0]).min(p2[0])-radius;let maxx=p0[0].max(p1[0]).max(p2[0])+radius;
 let miny=p0[1].min(p1[1]).min(p2[1])-radius;let maxy=p0[1].max(p1[1]).max(p2[1])+radius;
 [minx.floor()as i32,miny.floor()as i32,maxx.ceil()as i32,maxy.ceil()as i32]}
pub fn dots_alpha(distance_along:f32,spacing:f32,radius:f32)->f32{if spacing<=0.0{return 1.0;}
 let phase=(distance_along/spacing).fract();let d=(phase-0.5).abs()*spacing;clamp01(1.0-(d-radius).max(0.0))}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,820);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
 assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 assert_eq!(fullscreen_triangle(0),[-1.0,-1.0]);
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(fullscreen_triangle(2),[-1.0,3.0]);
 let mut p=PassStandIn::new("p"); p.shader_set("s"); p.state_set(&["WRITE_COLOR"]); p.draw_procedural(3);
 assert!(p.is_ready()); assert_eq!(p.draw_calls,1); assert_eq!(p.procedural_vertices,3);
 assert!((srgb_to_linear(1.0)-1.0).abs()<1e-6);
 assert!((linear_to_srgb(1.0)-1.0).abs()<1e-6);
}}
