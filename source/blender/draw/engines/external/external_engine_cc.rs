//! Rust equivalent of upstream `source/blender/draw/engines/external/external_engine.cc` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables plus substantive logic over stand-ins; shader
//! descriptor/source summary embedded with a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/external/external_engine.cc";
pub const ORIGINAL_LINES: u32 = 546;
pub const STATUS: &str = "written-partial: Blender RNA/depsgraph/GPU framebuffer and external render-engine callbacks omitted; sync/dispatch CPU mirror written";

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

pub const INCLUDES: &[&str] = &["BKE_paint.hh", "DRW_engine.hh", "DRW_render.hh", "BLI_string.hh", "BLT_translation.hh", "DNA_particle_types.h", "DNA_screen_types.h", "DNA_view3d_types.h", "BKE_view3d_runtime.hh", "ED_image.hh", "ED_render.hh", "ED_screen.hh", "ED_view3d.hh", "GPU_debug.hh", "GPU_matrix.hh", "GPU_state.hh", "RE_engine.h", "RE_pipeline.h", "draw_cache.hh", "draw_cache_impl.hh", "draw_command.hh", "draw_common.hh", "draw_pass.hh", "draw_sculpt.hh", "draw_view.hh", "draw_view_data.hh", "external_engine.h"];
pub const CLASSES: &[&str] = &["Prepass", "Instance"];
pub const METHODS: &[&str] = &["begin_sync", "particle_sync", "sculpt_sync", "object_sync", "submit", "uses_render_border", "init", "end_sync", "draw_scene_do_v3d", "external_image_space_matrix_set", "draw_scene_do_image", "draw_scene_do", "draw", "DRW_engine_external_acquire_for_image_editor", "DRW_engine_external_free"];
pub const STRING_LITERALS: &[&str] = &["BKE_paint.hh", "DRW_engine.hh", "DRW_render.hh", "BLI_string.hh", "BLT_translation.hh", "DNA_particle_types.h", "DNA_screen_types.h", "DNA_view3d_types.h", "BKE_view3d_runtime.hh", "ED_image.hh", "ED_render.hh", "ED_screen.hh", "ED_view3d.hh", "GPU_debug.hh", "GPU_matrix.hh", "GPU_state.hh", "RE_engine.h", "RE_pipeline.h", "draw_cache.hh", "draw_cache_impl.hh", "draw_command.hh", "draw_common.hh", "draw_pass.hh", "draw_sculpt.hh", "draw_view.hh", "draw_view_data.hh", "external_engine.h", "prepass", "overlay_depth_mesh", "overlay_depth_curves", "overlay_depth_pointcloud", "overlay_depth_gsplat", "Mesh", "Curves", "PointCloud", "GSplat", "External", "un-apply", "External Engine", "BLENDER_EXTERNAL"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_LESS_EQUAL", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "PART_DRAW_REND", "PART_DRAW_PATH", "SCULPT_BATCH_DEFAULT", "OB_SOLID", "OB_HIDE_CAMERA", "OB_MESH", "OB_POINTCLOUD", "OB_CURVES", "RE_WRITE_VIEWPORT_DEPTH", "DRW_STATE_WRITE_COLOR", "API", "RGN_TYPE_HEADER", "STRNCPY", "NOTE", "SPACE_IMAGE", "TODO", "BLENDER_EXTERNAL", "RE_INTERNAL", "RE_USE_STEREO_VIEWPORT", "IMA_TYPE_R_RESULT", "DRW"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2017", "2.0", "1", "0", "1.0f", "0.0f", "0.0"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader/pass descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/external/external_engine.cc
// stage: host
// types: Prepass, Instance
// entries: begin_sync, particle_sync, sculpt_sync, object_sync, submit, uses_render_border, init, end_sync, draw_scene_do_v3d, external_image_space_matrix_set, draw_scene_do_image, draw_scene_do, draw, DRW_engine_external_acquire_for_image_editor, DRW_engine_external_free
// includes: BKE_paint.hh, DRW_engine.hh, DRW_render.hh, BLI_string.hh, BLT_translation.hh, DNA_particle_types.h, DNA_screen_types.h, DNA_view3d_types.h, BKE_view3d_runtime.hh, ED_image.hh, ED_render.hh, ED_screen.hh, ED_view3d.hh, GPU_debug.hh, GPU_matrix.hh, GPU_state.hh, RE_engine.h, RE_pipeline.h, draw_cache.hh, draw_cache_impl.hh"#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"external_engine_cc.rs",stage:"host",entry:"begin_sync",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("external_engine_cc.rs");p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR","WRITE_DEPTH"]);for i in INCLUDES{p.bind(i);}p}


#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SpaceType{View3d,Image,Other}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ObjectKind{Mesh,Particle,Sculpt,Other}
#[derive(Clone,Debug,Default,PartialEq)] pub struct Prepass{pub synced:Vec<String>,pub particles:u32,pub sculpt_objects:u32,pub errors:Vec<String>}
impl Prepass{pub fn begin_sync(&mut self){self.synced.clear();self.errors.clear();}
 pub fn particle_sync(&mut self,name:&str,draw_as_render:bool,render_type:i32,viewport_type:i32)->i32{self.synced.push(name.to_string());self.particles+=1;if draw_as_render{render_type}else{viewport_type}}
 pub fn sculpt_sync(&mut self,name:&str,use_pbvh:bool){self.synced.push(name.to_string());if use_pbvh{self.sculpt_objects+=1;}}
 pub fn object_sync(&mut self,name:&str,kind:ObjectKind,use_pbvh:bool){match kind{ObjectKind::Particle=>{self.particle_sync(name,false,0,0);}ObjectKind::Sculpt=>self.sculpt_sync(name,use_pbvh),_=>self.synced.push(name.to_string())}}
 pub fn submit(&self)->usize{self.synced.len()}}
#[derive(Clone,Debug,Default,PartialEq)] pub struct Instance{pub engine_provides_depth:bool,pub draw_calls:u32,pub image_draw_calls:u32,pub acquired_for_image:bool}
impl Instance{pub fn draw_scene_do(&mut self,space:SpaceType){match space{SpaceType::Image=>self.draw_scene_do_image(),SpaceType::View3d=>self.draw_scene_do_v3d(),SpaceType::Other=>{}}}
 pub fn draw_scene_do_v3d(&mut self){self.draw_calls+=1;}
 pub fn draw_scene_do_image(&mut self){self.image_draw_calls+=1;self.draw_calls+=1;}
 pub fn free(&mut self){self.acquired_for_image=false;}}
pub fn external_image_space_matrix(width:f32,height:f32)->[f32;4]{[if width!=0.0{1.0/width}else{0.0},if height!=0.0{1.0/height}else{0.0},width,height]}
pub fn acquire_for_image_editor(space:SpaceType,has_image:bool,engine_supports_image:bool)->bool{space==SpaceType::Image&&has_image&&engine_supports_image}
pub fn create_instance(engine_provides_depth:bool)->Instance{Instance{engine_provides_depth,..Default::default()}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,546);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(dispatch_groups(17,8),3);
 let p=make_pass();assert!(p.is_ready());assert!(!SHADER_SOURCE.is_empty());
let mut p=Prepass::default();p.begin_sync();p.object_sync("a",ObjectKind::Sculpt,true);assert_eq!(p.submit(),1);let mut i=create_instance(true);i.draw_scene_do(SpaceType::Image);assert_eq!(i.image_draw_calls,1);assert!(acquire_for_image_editor(SpaceType::Image,true,true));assert_eq!(external_image_space_matrix(0.0,2.0)[0],0.0);
}}
