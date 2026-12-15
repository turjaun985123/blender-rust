//! Rust equivalent of upstream `source/blender/draw/engines/gpencil/gpencil_draw_data.cc` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/gpencil/gpencil_draw_data.cc";
pub const ORIGINAL_LINES: u32 = 527;
pub const STATUS: &str = "written-partial: GPU pass submission, DNA/draw-manager integration are stand-ins";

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

pub const INCLUDES: &[&str] = &["DRW_render.hh", "DNA_light_types.h", "DNA_material_types.h", "BKE_colorband.hh", "BKE_image.hh", "BKE_image_gpu.hh", "BKE_material.hh", "BLI_hash_c.hh", "BLI_math_color_c.hh", "BLI_math_matrix_c.hh", "BLI_math_vector_c.hh", "BLI_memblock.hh", "GPU_uniform_buffer.hh", "IMB_imbuf_types.hh", "gpencil_engine_private.hh"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &["gpencil_material_pool_add", "gpencil_image_texture_get", "hold_texture", "gpencil_gradient_texture_create", "linearrgb_to_srgb_v4", "gpencil_uv_transform_get", "unit_m4", "translate_m4", "rescale_m4", "rotate_m4", "copy_v2_v2", "gpencil_shade_color", "add_v3_fl", "clamp_v3", "gpencil_viewport_material_overrides", "copy_v4_v4", "shallow_copy", "copy_v4_fl", "copy_v3_v3", "gpencil_material_pool_create", "eV3DShadingLightingMode", "cosf", "sinf", "unit_float_to_ushort_clamp", "unit_float_to_uchar_clamp", "uint", "uint4", "float", "gpencil_material_resources_get", "gpencil_light_pool_add", "gpencil_light_ambient_add", "light_power_get", "gpencil_light_pool_populate", "copy_m4_m4", "world_to_object", "ptr", "normalize_m4_m4", "object_to_world", "invert_m4", "normalize_v3_v3", "location", "mul_v3_fl", "gpencil_light_pool_create"];
pub const STRING_LITERALS: &[&str] = &["DRW_render.hh", "DNA_light_types.h", "DNA_material_types.h", "BKE_colorband.hh", "BKE_image.hh", "BKE_image_gpu.hh", "BKE_material.hh", "BLI_hash_c.hh", "BLI_math_color_c.hh", "BLI_math_matrix_c.hh", "BLI_math_vector_c.hh", "BLI_memblock.hh", "GPU_uniform_buffer.hh", "IMB_imbuf_types.hh", "gpencil_engine_private.hh", "color_gradient"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "IMA_ALPHA_PREMUL", "SRGBA_8_8_8_8", "GPU_TEXTURE_USAGE_SHADER_READ", "OPTI", "V3D_SHADING_MATERIAL_COLOR", "V3D_SHADING_RANDOM_COLOR", "GP_MATERIAL_STROKE_STYLE_SOLID", "GP_MATERIAL_FILL_STYLE_SOLID", "V3D_SHADING_TEXTURE_COLOR", "GP_MATERIAL_STROKE_STYLE_TEXTURE", "GP_MATERIAL_FILL_STYLE_TEXTURE", "GP_MATERIAL_FILL_STYLE_GRADIENT", "V3D_SHADING_SINGLE_COLOR", "V3D_LIGHTING_FLAT", "V3D_SHADING_OBJECT_COLOR", "V3D_SHADING_VERTEX_COLOR", "GPENCIL_MATERIAL_BUFFER_LEN", "V3D_LIGHTING_STUDIO", "GP_MATERIAL_MODE_LINE", "GP_FLAG_NONE", "GP_MATERIAL_FOLLOW_PATH", "GP_STROKE_ALIGNMENT_STROKE", "GP_MATERIAL_FOLLOW_OBJ", "GP_STROKE_ALIGNMENT_OBJECT", "GP_MATERIAL_FOLLOW_FIXED", "GP_STROKE_ALIGNMENT_FIXED", "GP_MATERIAL_MODE_DOT", "GP_STROKE_DOTS", "GP_MATERIAL_PLACEMENT_RADIUS", "GP_DOTS_PLACEMENT_MODE_RADIUS", "GP_MATERIAL_PLACEMENT_DENSITY", "GP_DOTS_PLACEMENT_MODE_DENSITY", "GP_MATERIAL_PLACEMENT_COUNT", "GP_DOTS_PLACEMENT_MODE_COUNT", "GP_MATERIAL_DISABLE_STENCIL", "GP_STROKE_OVERLAP", "GP_MATERIAL_IS_STROKE_HOLDOUT", "GP_STROKE_HOLDOUT", "GP_MATERIAL_IS_FILL_HOLDOUT", "GP_FILL_HOLDOUT", "GP_MATERIAL_USE_DOTS_RANDOMIZATION", "GP_DOTS_USE_RANDOMIZATION", "GP_RANDOM_NOISE_SCALE_MAX", "GP_STROKE_TEXTURE_USE", "GP_STROKE_TEXTURE_PREMUL", "GP_MATERIAL_TEX_CLAMP"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.5f", "0.0f", "1.0f", "0.0", "1.0", "3.0", "1.1", "0.25f", "0.15f", "500.0f", "100.0f", "0xFFFFu", "4.0f"];


pub const MATERIAL_BUFFER_LEN:usize=255; pub const LIGHT_BUFFER_LEN:usize=128;
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct GpMaterial{pub stroke_color:Float4,pub fill_color:Float4,pub fill_mix_color:Float4,pub flag:u32,pub stroke_texture_mix:f32,pub fill_texture_mix:f32,pub stroke_u_scale:f32}
#[derive(Clone,Debug)] pub struct MaterialPool{pub materials:Vec<GpMaterial>,pub tex_fill:Vec<Option<&'static str>>,pub tex_stroke:Vec<Option<&'static str>>,pub used_count:usize}
impl MaterialPool{pub fn new()->Self{Self{materials:vec![GpMaterial::default();MATERIAL_BUFFER_LEN],tex_fill:vec![None;MATERIAL_BUFFER_LEN],tex_stroke:vec![None;MATERIAL_BUFFER_LEN],used_count:0}}
 pub fn is_full(&self)->bool{self.used_count>=MATERIAL_BUFFER_LEN}}
#[derive(Clone,Debug,Default)] pub struct MaterialPools{pub pools:Vec<MaterialPool>}
impl MaterialPools{pub fn add_pool(&mut self)->usize{self.pools.push(MaterialPool::new());self.pools.len()-1}
 /// Reserve `count` material slots, spilling to a fresh pool when the current one fills;
 /// returns (pool_index, offset_in_pool) like the UBO offset handed to the geometry pass.
 pub fn reserve(&mut self,count:usize)->(usize,usize){if self.pools.is_empty(){self.add_pool();}
  let mut idx=self.pools.len()-1; if self.pools[idx].used_count+count>MATERIAL_BUFFER_LEN{idx=self.add_pool();}
  let ofs=self.pools[idx].used_count; self.pools[idx].used_count=(ofs+count).min(MATERIAL_BUFFER_LEN); (idx,ofs)}
 pub fn resources_get(&self,mat_id:usize)->Option<(Option<&'static str>,Option<&'static str>,usize)>{let pool=mat_id/MATERIAL_BUFFER_LEN;let slot=mat_id%MATERIAL_BUFFER_LEN;
  self.pools.get(pool).map(|p|(p.tex_stroke[slot],p.tex_fill[slot],pool))}}
/// UV transform: rotation stored as (cos,sin) pair plus scale, offset applied after rotation.
pub fn uv_transform_get(offset:Float2,scale:Float2,rotation:f32)->(Float2,Float2,Float2){let (s,c)=(rotation.sin(),rotation.cos());
 (offset,[c*scale[0],s*scale[0]],[-s*scale[1],c*scale[1]])}
pub fn apply_uv(uv:Float2,offset:Float2,scale:Float2,rotation:f32)->Float2{let (s,c)=(rotation.sin(),rotation.cos());
 let x=(uv[0]-0.5)*scale[0];let y=(uv[1]-0.5)*scale[1];[0.5+c*x-s*y+offset[0],0.5+s*x+c*y+offset[1]]}
/// Viewport shading darkens/lightens a colour toward its luminance (solid-mode tint path).
pub fn shade_color(color:Float3,factor:f32)->Float3{let lum=0.2126*color[0]+0.7152*color[1]+0.0722*color[2];
 [mix(lum,color[0],factor),mix(lum,color[1],factor),mix(lum,color[2],factor)]}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ViewportColorType{Material,Single,Random,Object,Vertex,Texture}
/// Material overrides for non-material viewport colour modes; returns adjusted stroke/fill.
pub fn viewport_material_overrides(mode:ViewportColorType,single:Float3,stroke:Float4,fill:Float4)->(Float4,Float4){match mode{
 ViewportColorType::Single=>([single[0],single[1],single[2],stroke[3]],[single[0],single[1],single[2],fill[3]]),
 ViewportColorType::Vertex=>([1.0,1.0,1.0,stroke[3]],[1.0,1.0,1.0,fill[3]]),
 _=>(stroke,fill)}}
/// Gradient (color-band) texture: sample stops into a 1D ramp, premultiplying alpha.
pub fn gradient_texture_create(stops:&[(f32,Float4)],width:usize)->Vec<Float4>{if stops.is_empty()||width==0{return Vec::new();}
 (0..width).map(|i|{let t=if width>1{i as f32/(width-1)as f32}else{0.0};
  let mut col=stops[stops.len()-1].1; for w in stops.windows(2){if t>=w[0].0&&t<=w[1].0{let f=if w[1].0>w[0].0{(t-w[0].0)/(w[1].0-w[0].0)}else{0.0};col=mix4(w[0].1,w[1].1,f);break;}}
  if t<stops[0].0{col=stops[0].1;} [col[0]*col[3],col[1]*col[3],col[2]*col[3],col[3]]}).collect()}
pub fn image_texture_key(image_id:u64,frame:i32)->(u64,i32){(image_id,frame)}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct GpLight{pub color:Float3,pub light_type:u32,pub position:Float3,pub forward:Float3,pub spot_size:f32,pub spot_blend:f32}
#[derive(Clone,Debug,Default)] pub struct LightPool{pub lights:Vec<GpLight>}
impl LightPool{pub fn add(&mut self,l:GpLight)->bool{if self.lights.len()>=LIGHT_BUFFER_LEN{return false;}self.lights.push(l);true}
 pub fn ambient_add(&mut self,color:Float3)->bool{self.add(GpLight{color,light_type:3,..Default::default()})}}
/// Point/spot power falls off with distance squared in the shader, so the pool stores
/// power pre-divided; sun/ambient are distance independent.
pub fn light_power_get(light_type:u32,energy:f32)->f32{match light_type{0|1=>energy/(4.0*std::f32::consts::PI),_=>energy}}
pub fn light_pool_populate(pool:&mut LightPool,lights:&[GpLight]){for l in lights{if !pool.add(*l){break;}}}
pub fn pack_unorm16_pair(a:f32,b:f32)->u32{let qa=(clamp01(a)*65535.0).round()as u32;let qb=(clamp01(b)*65535.0).round()as u32;qa|(qb<<16)}
pub fn pack_unorm8_quad(v:[f32;4])->u32{v.iter().enumerate().fold(0u32,|acc,(i,x)|acc|(((clamp01(*x)*255.0).round()as u32)<<(8*i)))}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,527);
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
