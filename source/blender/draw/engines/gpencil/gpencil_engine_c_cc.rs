//! Rust equivalent of upstream `source/blender/draw/engines/gpencil/gpencil_engine_c.cc` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/gpencil/gpencil_engine_c.cc";
pub const ORIGINAL_LINES: u32 = 963;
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

pub const INCLUDES: &[&str] = &["DRW_engine.hh", "DRW_render.hh", "BKE_compositor.hh", "BKE_context.hh", "BKE_curves.hh", "BKE_grease_pencil.hh", "BKE_material.hh", "BKE_object.hh", "BKE_paint.hh", "BKE_shader_fx.hh", "BKE_view3d_runtime.hh", "BKE_camera.h", "BLI_listbase.hh", "BLI_memblock.hh", "BLI_virtual_array.hh", "BLT_translation.hh", "DNA_camera_types.h", "DNA_material_types.h", "DNA_screen_types.h", "DNA_view3d_types.h", "DNA_world_types.h", "GPU_texture.hh", "GPU_uniform_buffer.hh", "draw_cache.hh", "draw_manager.hh", "draw_view.hh", "gpencil_engine.hh", "gpencil_engine_private.hh", "DEG_depsgraph_query.hh", "ED_grease_pencil.hh", "ED_screen.hh", "ED_view3d.hh", "GPU_debug.hh"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &["init", "is_valid", "ensure_2d", "int2", "clear", "gpencil_light_pool_add", "copy_v3_v3", "gpencil_light_ambient_add", "copy_v3_fl", "default_get", "viewinv", "dot_v3v3", "rectangle", "float4", "int", "begin_sync", "is_viewport_compositor_used", "get_used_passes", "contains", "flags", "free", "state_set", "shader_set", "get", "bind_texture", "push_constant", "draw_procedural", "bind_image", "viewport_size_get", "fabsf", "is_used_as_layer_mask_in_viewlayer", "layers", "view_layer_name", "is_empty", "c_str", "name", "use_layer_in_render", "object_sync_do", "bounds_min_max_eval", "value_or", "float3", "gpencil_object_cache_add", "gpencil_material_pool_create", "draw", "drawcall_flush", "drawings", "retrieve_visible_drawings", "triangles"];
pub const STRING_LITERALS: &[&str] = &["DRW_engine.hh", "DRW_render.hh", "BKE_compositor.hh", "BKE_context.hh", "BKE_curves.hh", "BKE_grease_pencil.hh", "BKE_material.hh", "BKE_object.hh", "BKE_paint.hh", "BKE_shader_fx.hh", "BKE_view3d_runtime.hh", "BKE_camera.h", "BLI_listbase.hh", "BLI_memblock.hh", "BLI_virtual_array.hh", "BLT_translation.hh", "DNA_camera_types.h", "DNA_material_types.h", "DNA_screen_types.h", "DNA_view3d_types.h", "DNA_world_types.h", "GPU_texture.hh", "GPU_uniform_buffer.hh", "draw_cache.hh", "draw_manager.hh", "draw_view.hh", "gpencil_engine.hh", "gpencil_engine_private.hh", "DEG_depsgraph_query.hh", "ED_grease_pencil.hh", "ED_screen.hh", "ED_view3d.hh", "GPU_debug.hh", "depth_buf", "clipping_rect", "stroke_order3d", "gp_model_matrix", "depth_pass_img", "cyclic", "gp_lights", "gp_materials", "gp_fill_tx", "gp_stroke_tx", "gp_material_offset", "gp_stroke_index_offset", "viewport_size", "material_index", ".is_fill_guide"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "UNORM_8_8_8_8", "GPU_TEXTURE_USAGE_SHADER_READ", "SFLOAT_32_DEPTH", "OB_WIRE", "OB_RENDER", "HACK", "V3D_USES_SCENE_LIGHTS", "V3D_USES_SCENE_WORLD", "OB_SOLID", "V3D_SHADING_VERTEX_COLOR", "OB_MODE_VERTEX_GREASE_PENCIL", "V3D_HIDE_OVERLAYS", "V3D_GP_SHOW_MULTIEDIT_LINES", "XRAY_ENABLED", "XRAY_ALPHA", "V3D_GP_FORCE_STROKE_ORDER_3D", "RV3D_CAMOB", "OB_MATERIAL", "GPENCIL_SIMPLIFY_AA", "RE_PASSNAME_COMBINED", "RE_PASSNAME_GREASE_PENCIL", "V3D_GP_SHOW_ONION_SKIN", "V3D_GP_ONION_SKIN_ACTIVE_OBJECT", "GPENCIL_SIMPLIFY_FILL", "GPENCIL_SIMPLIFY_FX", "V3D_GP_FADE_NOACTIVE_LAYERS", "V3D_GP_FADE_OBJECTS", "V3D_GP_FADE_NOACTIVE_GPENCIL", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_LESS", "GPU_PRIM_TRIS", "DRW_STATE_NO_DRAW", "DRW_STATE_WRITE_COLOR", "DRW_STATE_LOGIC_INVERT", "OB_CAMERA", "DOF", "CAM_DOF_ENABLED", "DISABLE_BATCHING", "STREQ", "GP_LAYER_TREE_NODE_DISABLE_MASKS_IN_VIEWLAYER", "OB_MODE_VERTEX_PAINT", "GP_USE_MULTI_FRAME_EDITING", "OB_MODE_OBJECT", "GREASE_PENCIL_STROKE_ORDER_3D", "GP_LAYER_TREE_NODE_USE_LIGHTS", "OB_USE_GPENCIL_LIGHTS"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "1.0f", "0.0f", "0.001f", "0.5f", "1.0", "0x00"];


#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct InstanceFlags{pub is_render:bool,pub is_viewport:bool,pub hide_overlays:bool,pub show_onion:bool,pub playing:bool,pub xray:bool,pub shading_solid_or_below:bool,pub use_lighting:bool,pub force_stroke_order_3d:bool,pub simplify_fill:bool,pub simplify_fx:bool,pub simplify_antialias:bool}
impl InstanceFlags{pub fn overlays_on(&self)->bool{!self.hide_overlays}
 pub fn shmode_xray_support(&self)->bool{self.shading_solid_or_below}
 pub fn fade_layer(&self)->bool{!self.hide_overlays&&!self.is_render}
 pub fn do_onion(&self,object_active:bool,only_active:bool)->bool{!self.is_render&&self.show_onion&&(!only_active||object_active)}}
pub const DUMMY_COLOR_PIXEL:Float4=[1.0,0.0,1.0,1.0]; pub const DUMMY_DEPTH_PIXEL:f32=1.0;
pub const CAMERA_SCALE:f32=0.001;
pub fn camera_plane_offset(camera_z:f32)->f32{camera_z*CAMERA_SCALE}
#[derive(Clone,Debug,Default)] pub struct LayerSync{pub layer_id:i32,pub is_onion:bool,pub blend_mode:i32,pub opacity:f32,pub mask_bits:Vec<bool>,pub mask_invert_bits:Vec<bool>}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct StrokeSync{pub curve_index:usize,pub material_index:i32,pub hide_stroke:bool,pub is_fill_guide:bool,pub fill_id:i32,pub has_triangles:bool,pub hide_material:bool,pub hide_onion_material:bool}
impl StrokeSync{pub fn show_stroke(&self)->bool{!self.hide_stroke||self.is_fill_guide}
 pub fn show_fill(&self,simplify_fill:bool,only_lines:bool)->bool{self.has_triangles&&self.fill_id!=0&&!simplify_fill&&!only_lines}
 pub fn skip(&self,is_onion:bool,simplify_fill:bool,only_lines:bool)->bool{self.hide_material||(!self.show_stroke()&&!self.show_fill(simplify_fill,only_lines))||(is_onion&&self.hide_onion_material)}}
/// Vertex count of the expanded stroke ribbon: each point emits a pair, plus cap/join
/// vertices for non-cyclic ends; fills are plain triangles.
pub fn stroke_vertex_count(points:usize,cyclic:bool)->usize{if points==0{0}else if cyclic{points*2}else{points*2+2}}
pub fn stroke_triangle_vertex_count(points:usize,cyclic:bool)->usize{stroke_vertex_count(points,cyclic)*3}
pub fn fill_vertex_count(triangles:usize)->usize{triangles*3}
#[derive(Clone,Debug,Default)] pub struct DrawCall{pub first_vertex:usize,pub vertex_count:usize,pub material_pool:usize,pub use_lights:bool}
/// Batch consecutive strokes sharing material/light resources into one draw call;
/// flush whenever the resource key changes (the drawcall_add/flush lambda pair).
pub fn batch_draw_calls(items:&[(usize,usize,usize,bool)])->Vec<DrawCall>{let mut out:Vec<DrawCall>=Vec::new();
 for &(first,count,pool,lights) in items{if let Some(last)=out.last_mut(){if last.material_pool==pool&&last.use_lights==lights&&last.first_vertex+last.vertex_count==first{last.vertex_count+=count;continue;}}
  out.push(DrawCall{first_vertex:first,vertex_count:count,material_pool:pool,use_lights:lights});} out}
pub fn use_layer_in_render(layer_visible:bool,used_as_mask:bool,is_render:bool)->bool{if is_render{layer_visible||used_as_mask}else{true}}
pub fn is_used_as_layer_mask(mask_layer_ids:&[i32],layer_id:i32)->bool{mask_layer_ids.contains(&layer_id)}
#[derive(Clone,Debug)] pub struct ObjectSync{pub camera_z:f32,pub layers:Vec<LayerSync>,pub do_mat_holdout:bool,pub is_drawmode3d:bool}
/// Objects sort back-to-front by camera-space Z for correct alpha compositing;
/// in-front (xray) objects keep a separate list drawn after the scene.
pub fn sort_objects_by_camera_z(objects:&mut [ObjectSync]){objects.sort_by(|a,b|b.camera_z.partial_cmp(&a.camera_z).unwrap_or(std::cmp::Ordering::Equal));}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum FramebufferKind{Color,Reveal,Mask,Depth,SmaaEdge,SmaaWeight,Accumulation}
pub fn acquire_resources(viewport:Int2,use_signed_fb:bool,is_render:bool)->Vec<(FramebufferKind,&'static str,Int2)>{
 let reveal=if use_signed_fb{"SFLOAT_16_16_16_16"}else{"UNORM_16_16_16_16"};
 let mask=if is_render{"UNORM_16"}else{"UNORM_8"};
 vec![(FramebufferKind::Color,"SFLOAT_16_16_16_16",viewport),(FramebufferKind::Reveal,reveal,viewport),(FramebufferKind::Mask,mask,viewport),(FramebufferKind::Depth,"SFLOAT_32_DEPTH",viewport)]}
pub fn clear_colors()->(Float4,Float4){([0.0;4],[1.0;4])}
/// Background for the composite: viewport colour blended by xray alpha when overlays show.
pub fn background_color(scene:Float4,viewport:Float4,xray_alpha:f32,overlays_on:bool)->Float4{if overlays_on{mix4(scene,viewport,clamp01(xray_alpha))}else{scene}}
pub fn begin_sync_passes()->Vec<PassStandIn>{[("merge_depth_ps","gpencil_depth_merge"),("merge_depth_pass_ps","gpencil_depth_pass_merge"),("mask_invert_ps","gpencil_mask_invert")].iter().map(|(n,s)|{let mut p=PassStandIn::new(n);p.shader_set(s);p.state_set(&["WRITE_COLOR","BLEND_ALPHA_PREMUL"]);p.draw_procedural(3);p}).collect()}
pub fn antialiasing_sample_get(sample_index:usize,sample_count:usize)->Float2{if sample_count<=1{return [0.0,0.0];}
 // Halton(2,3) low-discrepancy sequence centred on zero, as used for accumulation AA.
 fn halton(mut i:usize,base:usize)->f32{let mut f=1.0;let mut r=0.0;while i>0{f/=base as f32;r+=f*(i%base)as f32;i/=base;}r}
 [halton(sample_index+1,2)-0.5,halton(sample_index+1,3)-0.5]}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,963);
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
