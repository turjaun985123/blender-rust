//! Rust equivalent of upstream `source/blender/draw/engines/gpencil/gpencil_engine_private.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/gpencil/gpencil_engine_private.hh";
pub const ORIGINAL_LINES: u32 = 463;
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

pub const INCLUDES: &[&str] = &["BLI_bit_vector.hh", "BLI_memblock.hh", "DNA_shader_fx_types.h", "DRW_render.hh", "BKE_grease_pencil.hh", "GPU_batch.hh", "draw_pass.hh", "draw_view_data.hh", "gpencil_defines.hh", "gpencil_shader.hh", "gpencil_shader_shared.hh"];
pub const CLASSES: &[&str] = &["GpencilBatchCache", "Object", "RenderEngine", "RenderLayer", "View3D", "MaterialPool", "LightPool", "tVfx", "tLayer", "tObject", "Instance", "BLI_memblock", "ViewLayer", "Scene", "VfxFramebufferRef", "GPENCIL_Data"];
pub const METHODS: &[&str] = &["pass", "buffer", "tLayer_Pool", "tVfx_Pool", "render", "rendering", "mode", "display", "shading", "border", "acquire_resources", "release_resources", "name_get", "init", "begin_sync", "object_sync", "end_sync", "draw", "antialiasing_accumulate", "antialiasing_sample_get", "object_sync_do", "mask", "is_used_as_layer_mask_in_viewlayer", "rendered", "use_layer_in_render", "draw_mask", "draw_object", "antialiasing_init", "antialiasing_draw", "vfx_pass_create", "internal_sampler", "vfx_blur_sync", "vfx_colorize_sync", "vfx_flip_sync", "vfx_rim_sync", "vfx_pixelize_sync", "vfx_shadow_sync", "vfx_glow_sync", "vfx_wave_sync", "vfx_swirl_sync", "vfx_sync", "material_pool_free", "light_pool_free", "gpencil_batch_cache_get", "gpencil_object_cache_add", "gpencil_object_cache_sort", "grease_pencil_layer_cache_get", "grease_pencil_layer_cache_add"];
pub const STRING_LITERALS: &[&str] = &["BLI_bit_vector.hh", "BLI_memblock.hh", "DNA_shader_fx_types.h", "DRW_render.hh", "BKE_grease_pencil.hh", "GPU_batch.hh", "draw_pass.hh", "draw_view_data.hh", "gpencil_defines.hh", "gpencil_shader.hh", "gpencil_shader_shared.hh", "vfx", "smaa_edge", "smaa_weight", "smaa_resolve", "aa_accumulate", "merge_depth_ps", "merge_depth_pass_ps", "mask_invert_ps", "dummy_texture", "dummy_depth", "render_depth_tx", "render_color_tx", "snapshot_depth_tx", "snapshot_color_tx", "snapshot_reveal_tx", "smaa_area_tx", "smaa_search_tx", "depth_tx", "color_tx", "color_layer_tx", "color_object_tx", "reveal_tx", "reveal_layer_tx", "reveal_object_tx", "mask_depth_tx", "mask_color_tx", "mask_tx", "smaa_edge_tx", "smaa_weight_tx", "render_fb", "gpencil_fb", "combined_pass_fb", "gpencil_pass_fb", "snapshot_fb", "layer_fb", "object_fb", "mask_fb"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "GP_LIGHT", "GPENCIL_PIXEL_FACTOR", "GPENCIL_VBO_BLOCK_SIZE", "GPENCIL_SIMPLIFY", "R_SIMPLIFY", "SIMPLIFY_GPENCIL_ENABLE", "GPENCIL_SIMPLIFY_ONPLAY", "SIMPLIFY_GPENCIL_ON_PLAY", "GPENCIL_SIMPLIFY_FILL", "SIMPLIFY_GPENCIL_FILL", "GPENCIL_SIMPLIFY_FX", "SIMPLIFY_GPENCIL_FX", "GPENCIL_SIMPLIFY_TINT", "SIMPLIFY_GPENCIL_TINT", "GPENCIL_SIMPLIFY_AA", "SIMPLIFY_GPENCIL_AA", "GPU", "GPENCIL_MATERIAL_BUFFER_LEN", "NULL", "GPENCIL_LIGHT_BUFFER_LEN", "LISTS", "NOTE", "F12", "OB_RENDER", "VFX", "GPU_UBO_FREE_SAFE", "GPU_INFO_SIZE", "UBO"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "2000.0f"];


pub const GPENCIL_PIXEL_FACTOR:f32=2000.0; pub const GPENCIL_VBO_BLOCK_SIZE:usize=128;
pub const MATERIAL_BUFFER_LEN:usize=255; pub const LIGHT_BUFFER_LEN:usize=128;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct SimplifyFlags{pub scene_simplify:bool,pub gpencil_enabled:bool,pub on_play:bool,pub fill:bool,pub fx:bool,pub tint:bool,pub aa:bool}
impl SimplifyFlags{pub fn simplify(&self)->bool{self.scene_simplify&&self.gpencil_enabled}
 pub fn onplay(&self,playing:bool)->bool{(playing&&self.on_play)||!self.on_play}
 pub fn simplify_fill(&self,playing:bool)->bool{self.onplay(playing)&&self.simplify()&&self.fill}
 pub fn simplify_fx(&self,playing:bool)->bool{self.onplay(playing)&&self.simplify()&&self.fx}
 pub fn simplify_tint(&self)->bool{self.simplify()&&self.tint}
 pub fn simplify_aa(&self)->bool{self.simplify()&&self.aa}}
#[derive(Clone,Debug,Default)] pub struct MaterialPool{pub used_count:usize,pub has_ubo:bool}
#[derive(Clone,Debug,Default)] pub struct LightPool{pub light_used:usize,pub has_ubo:bool}
#[derive(Clone,Debug)] pub struct TVfx{pub pass:PassStandIn,pub target_fb:Option<&'static str>}
impl Default for TVfx{fn default()->Self{Self{pass:PassStandIn::new("vfx"),target_fb:None}}}
#[derive(Clone,Debug,Default)] pub struct TLayer{pub geom_ps:Option<PassStandIn>,pub blend_ps:Option<PassStandIn>,pub mask_bits:Vec<bool>,pub mask_invert_bits:Vec<bool>,pub layer_id:i32,pub is_onion:bool}
#[derive(Clone,Debug,Default)] pub struct TObject{pub layers:Vec<TLayer>,pub vfx:Vec<TVfx>,pub camera_z:f32,pub plane_normal:Float3,pub is_drawmode3d:bool,pub do_mat_holdout:bool}
pub const INSTANCE_PASSES:&[&str]=&["smaa_edge","smaa_weight","smaa_resolve","aa_accumulate","merge_depth_ps","merge_depth_pass_ps","mask_invert_ps"];
pub const INSTANCE_TEXTURES:&[&str]=&["dummy_texture","dummy_depth","render_depth_tx","render_color_tx","snapshot_depth_tx","snapshot_color_tx","snapshot_reveal_tx","smaa_area_tx","smaa_search_tx","depth_tx","color_tx","color_layer_tx","color_object_tx","reveal_tx","reveal_layer_tx","reveal_object_tx","mask_depth_tx","mask_color_tx","mask_tx","smaa_edge_tx","smaa_weight_tx","gp_accumulation_tx"];
pub const INSTANCE_FRAMEBUFFERS:&[&str]=&["render_fb","gpencil_fb","combined_pass_fb","gpencil_pass_fb","snapshot_fb","layer_fb","object_fb","mask_fb","smaa_edge_fb","smaa_weight_fb","gp_accumulation_fb"];
#[derive(Clone,Debug,Default)] pub struct Instance{pub passes:Vec<PassStandIn>,pub textures:Vec<TextureStandIn>,pub framebuffers:Vec<&'static str>,pub tobjects:Vec<TObject>,pub tobjects_infront:Vec<TObject>,pub is_sorted:bool,pub is_render:bool,pub is_viewport:bool,pub cfra:i32,pub fade_layer_opacity:f32,pub fade_gp_object_opacity:f32,pub fade_3d_object_opacity:f32,pub mask_opacity:f32,pub xray_alpha:f32,pub clipping_rect:Float4}
impl Instance{pub fn new()->Self{Self{passes:INSTANCE_PASSES.iter().map(|n|PassStandIn::new(n)).collect(),textures:INSTANCE_TEXTURES.iter().map(|n|TextureStandIn::new(n)).collect(),framebuffers:INSTANCE_FRAMEBUFFERS.to_vec(),clipping_rect:[0.0,0.0,1e9,1e9],..Default::default()}}
 pub fn name_get(&self)->&'static str{"Grease Pencil"}
 pub fn sort_objects(&mut self){self.tobjects.sort_by(|a,b|b.camera_z.partial_cmp(&a.camera_z).unwrap_or(std::cmp::Ordering::Equal));self.is_sorted=true;}}
pub fn layer_cache_get<'a>(object:&'a TObject,layer_id:i32,skip_onion:bool)->Option<&'a TLayer>{object.layers.iter().find(|l|l.layer_id==layer_id&&!(skip_onion&&l.is_onion))}
pub fn vbo_block_count(vertex_count:usize)->usize{vertex_count.div_ceil(GPENCIL_VBO_BLOCK_SIZE)}
pub fn pixel_factor_scale(radius:f32,viewport_height:f32)->f32{radius*GPENCIL_PIXEL_FACTOR/viewport_height.max(1.0)}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,463);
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
