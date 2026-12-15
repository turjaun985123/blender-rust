//! Rust equivalent of upstream `source/blender/draw/engines/gpencil/gpencil_cache_utils.cc` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables plus substantive logic over stand-ins; shader
//! descriptor/source summary embedded with a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/gpencil/gpencil_cache_utils.cc";
pub const ORIGINAL_LINES: u32 = 476;
pub const STATUS: &str = "written-partial: Blender DNA/depsgraph/material cache population omitted; opacity/tint/onion/sort CPU mirror written";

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

pub const INCLUDES: &[&str] = &["DRW_engine.hh", "DRW_render.hh", "ED_view3d.hh", "DNA_material_types.h", "BKE_grease_pencil.hh", "BKE_material.hh", "BKE_object.hh", "BLI_ghash.hh", "BLI_hash_c.hh", "BLI_link_utils.hh", "BLI_math_color_c.hh", "BLI_math_matrix_c.hh", "BLI_math_vector.hh", "BLI_math_vector_c.hh", "BLI_memblock.hh", "IMB_colormanagement.hh", "gpencil_engine_private.hh", "DEG_depsgraph.hh", "UI_resources.hh", "../../blenlib/intern/list_sort_impl.h"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &["gpencil_object_cache_sort", "layer_tint"];
pub const STRING_LITERALS: &[&str] = &["DRW_engine.hh", "DRW_render.hh", "ED_view3d.hh", "DNA_material_types.h", "BKE_grease_pencil.hh", "BKE_material.hh", "BKE_object.hh", "BLI_ghash.hh", "BLI_hash_c.hh", "BLI_link_utils.hh", "BLI_math_color_c.hh", "BLI_math_matrix_c.hh", "BLI_math_vector.hh", "BLI_math_vector_c.hh", "BLI_memblock.hh", "IMB_colormanagement.hh", "gpencil_engine_private.hh", "DEG_depsgraph.hh", "UI_resources.hh", "normal", "../../blenlib/intern/list_sort_impl.h", "GPencil Blend Layer", "blend_mode", "blend_opacity", "color_buf", "reveal_buf", "mask_buf", "GPencil Layer", "gp_scene_depth_tx", "gp_mask_tx", "gp_normal", "gp_stroke_order3d", "gp_vertex_color_opacity", "gp_fill_tx", "gp_stroke_tx", "gp_layer_tint", "gp_layer_opacity"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "GP_MATERIAL_IS_STROKE_HOLDOUT", "GP_MATERIAL_IS_FILL_HOLDOUT", "TODO", "OB_DRAW_IN_FRONT", "BLI_LINKS_APPEND", "SORT_IMPL_LINKTYPE", "SORT_IMPL_FUNC", "GP_ONION_SKINNING_USE_CUSTOM_COLORS", "GP_ONION_SKINNING_USE_FADE", "TH_FRAME_AFTER", "TH_FRAME_BEFORE", "GPENCIL_SIMPLIFY_TINT", "V3D_SHADING_VERTEX_COLOR", "OB_MODE_VERTEX_PAINT", "OB_MODE_PAINT_GREASE_PENCIL", "STREQ", "GP_LAYER_TREE_NODE_DISABLE_MASKS_IN_VIEWLAYER", "GP_LAYER_MASK_HIDE", "GP_LAYER_MASK_INVERT", "GP_LAYER_BLEND_NONE", "DRW_STATE_WRITE_COLOR", "DRW_STATE_STENCIL_EQUAL", "DRW_STATE_BLEND_ALPHA_PREMUL", "GP_LAYER_BLEND_ADD", "DRW_STATE_BLEND_ADD_FULL", "GP_LAYER_BLEND_SUBTRACT", "DRW_STATE_BLEND_SUB", "GP_LAYER_BLEND_MULTIPLY", "GP_LAYER_BLEND_DIVIDE", "GP_LAYER_BLEND_HARDLIGHT", "DRW_STATE_BLEND_MUL", "ELEM", "GPU_PRIM_TRIS", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_DEPTH_GREATER", "DRW_STATE_WRITE_STENCIL", "DRW_STATE_STENCIL_ALWAYS", "V3D_SHADING_RANDOM_COLOR"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2017", "2.0", "0", "1", "0.5f", "4", "3", "0.0", "1e-8f", "2", "1.0f", "0.0f", "0.1f", "0.01f", "0.7f", "0.6f", "0xFF", "999"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader/pass descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/gpencil/gpencil_cache_utils.cc
// stage: host
// types: 
// entries: gpencil_object_cache_sort, layer_tint
// includes: DRW_engine.hh, DRW_render.hh, ED_view3d.hh, DNA_material_types.h, BKE_grease_pencil.hh, BKE_material.hh, BKE_object.hh, BLI_ghash.hh, BLI_hash_c.hh, BLI_link_utils.hh, BLI_math_color_c.hh, BLI_math_matrix_c.hh, BLI_math_vector.hh, BLI_math_vector_c.hh, BLI_memblock.hh, IMB_colormanagement.hh, gpencil_engine_private.hh, DEG_depsgraph.hh, UI_resources.hh, ../../blenlib/intern/list_sort_impl.h"#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"gpencil_cache_utils_cc.rs",stage:"host",entry:"gpencil_object_cache_sort",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("gpencil_cache_utils_cc.rs");p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR","WRITE_DEPTH"]);for i in INCLUDES{p.bind(i);}p}


#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct TObject{pub id:i32,pub distance:f32,pub order:i32}
pub fn gpencil_tobject_dist_sort(a:&TObject,b:&TObject)->std::cmp::Ordering{b.distance.partial_cmp(&a.distance).unwrap_or(std::cmp::Ordering::Equal).then(a.order.cmp(&b.order))}
pub fn gpencil_object_cache_sort(objects:&mut [TObject],stroke_order_3d:bool){if stroke_order_3d{objects.sort_by(gpencil_tobject_dist_sort);}else{objects.sort_by_key(|o|o.order);}}
pub fn layer_final_opacity(layer_opacity:f32,object_opacity:f32,fade_opacity:f32,is_active:bool)->f32{let mut o=clamp01(layer_opacity)*clamp01(object_opacity);if fade_opacity>-1.0&&!is_active{o*=clamp01(fade_opacity);}clamp01(o)}
pub fn onion_color(onion_id:i32,custom:bool,color_prev:Float3,color_next:Float3,opacity:f32)->Float4{if onion_id==0{return [1.0,1.0,1.0,1.0];}
 let c=if custom{if onion_id>0{color_next}else{color_prev}}else if onion_id>0{[0.0,1.0,0.0]}else{[1.0,0.0,0.0]};[c[0],c[1],c[2],clamp01(opacity)]}
pub fn layer_tint_and_alpha(tint:Float3,opacity:f32)->Float4{[tint[0],tint[1],tint[2],clamp01(opacity)]}
pub fn hsv_layer_color(hue:f32)->Float3{let h=hue.rem_euclid(1.0)*6.0;let s=0.7;let v=0.6;let c=v*s;let x=c*(1.0-(h%2.0-1.0).abs());let m=v-c;
 let rgb=match h as i32{0=>[c,x,0.0],1=>[x,c,0.0],2=>[0.0,c,x],3=>[0.0,x,c],4=>[x,0.0,c],_=>[c,0.0,x]};[rgb[0]+m,rgb[1]+m,rgb[2]+m]}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct LayerMask{pub layer_index:i32,pub invert:bool}
impl LayerMask{pub fn applies(&self,visible:bool)->bool{if self.invert{!visible}else{visible}}}
pub fn vert_color_opacity(override_color:bool,opacity:f32)->f32{if override_color{clamp01(opacity)}else{1.0}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,476);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(dispatch_groups(17,8),3);
 let p=make_pass();assert!(p.is_ready());assert!(!SHADER_SOURCE.is_empty());
let mut o=vec![TObject{id:1,distance:1.0,order:0},TObject{id:2,distance:5.0,order:1}];gpencil_object_cache_sort(&mut o,true);assert_eq!(o[0].id,2);assert_eq!(onion_color(1,false,[1.0;3],[0.0;3],0.5),[0.0,1.0,0.0,0.5]);assert_eq!(layer_final_opacity(0.5,1.0,-1.0,true),0.5);
}}
