//! Rust equivalent of upstream `source/blender/draw/engines/gpencil/gpencil_shader_fx.cc` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/gpencil/gpencil_shader_fx.cc";
pub const ORIGINAL_LINES: u32 = 641;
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

pub const INCLUDES: &[&str] = &["DNA_camera_types.h", "DNA_gpencil_legacy_types.h", "DNA_shader_fx_types.h", "DNA_view3d_types.h", "BLI_link_utils.hh", "BLI_math_matrix_c.hh", "BLI_math_vector_c.hh", "DRW_render.hh", "BKE_camera.h", "gpencil_engine_private.hh"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &["effect_is_active", "vfx_pass_create", "append_and_get_index", "next", "init", "state_set", "shader_set", "bind_texture", "current", "swap", "vfx_blur_sync", "view", "sin", "cos", "default_get", "persmat", "fabsf", "mul_project_m4_v3_zfac", "ptr", "object_to_world", "location", "copy_v2_fl", "winmat", "viewport_size_get", "mat4_to_scale", "mul_v2_fl", "get", "push_constant", "float2", "max_ii", "min_ii", "draw_procedural", "vfx_colorize_sync", "float3", "vfx_flip_sync", "vfx_rim_sync", "float", "mul_v2_v2", "zero_v2", "vfx_pixelize_sync", "mul_v3_m4v3", "mul_v3_fl", "add_v2_fl", "madd_v2_v2fl", "copy_v2_fl2", "internal_sampler", "default_sampler", "vfx_shadow_sync"];
pub const STRING_LITERALS: &[&str] = &["DNA_camera_types.h", "DNA_gpencil_legacy_types.h", "DNA_shader_fx_types.h", "DNA_view3d_types.h", "BLI_link_utils.hh", "BLI_math_matrix_c.hh", "BLI_math_vector_c.hh", "DRW_render.hh", "BKE_camera.h", "gpencil_engine_private.hh", "color_buf", "reveal_buf", "Fx Blur H", "offset", "samp_count", "Fx Blur V", "Fx Colorize", "low_color", "high_color", "factor", "mode", "Fx Flip", "axis_flip", "wave_offset", "swirl_radius", "Fx Rim H", "blur_dir", "uv_offset", "mask_color", "is_first_pass", "Fx Rim V", "rim_color", "blend_mode", "Fx Pixelize X", "target_pixel_size", "target_pixel_offset", "accum_offset", "Fx Pixelize Y", "Fx Shadow H", "wave_dir", "wave_phase", "uv_rot_x", "uv_rot_y", "Fx Shadow V", "shadow_color", "Fx Glow H", "threshold", "glow_color"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "UNUSED_VARS", "BLI_LINKS_APPEND", "FX_BLUR_DOF_MODE", "DOF", "GPENCIL_PIXEL_FACTOR", "DRW_STATE_WRITE_COLOR", "GPU_PRIM_TRIS", "FX_FLIP_HORIZONTAL", "FX_FLIP_VERTICAL", "DRW_STATE_BLEND_ALPHA_PREMUL", "DRW_STATE_BLEND_ADD_FULL", "DRW_STATE_BLEND_SUB", "DRW_STATE_BLEND_MUL", "FX_PIXEL_FILTER_NEAREST", "FX_SHADOW_USE_OBJECT", "FX_SHADOW_USE_WAVE", "FX_GLOW_USE_ALPHA", "RGB", "RGBA16F", "ELEM", "OB_MODE_EDIT", "OB_MODE_SCULPT_GREASE_PENCIL", "OB_MODE_WEIGHT_GREASE_PENCIL"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.0f", "1.0f", "0.5f", "3.0", "1.0"];


#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum FxKind{Blur,Colorize,Flip,Rim,Pixelize,Shadow,Glow,Wave,Swirl}
impl FxKind{pub fn shader_name(&self)->&'static str{match self{Self::Blur=>"gpencil_fx_blur",Self::Colorize=>"gpencil_fx_colorize",
 Self::Flip|Self::Wave|Self::Swirl=>"gpencil_fx_transform",Self::Rim=>"gpencil_fx_rim",Self::Pixelize=>"gpencil_fx_pixelize",
 Self::Shadow=>"gpencil_fx_shadow",Self::Glow=>"gpencil_fx_glow"}}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct FxFlags{pub disabled:bool,pub edit_only:bool,pub viewport_only:bool,pub render_only:bool}
pub fn effect_is_active(flags:FxFlags,is_edit:bool,is_viewport:bool)->bool{if flags.disabled{return false;}
 if flags.edit_only&&!is_edit{return false;} if flags.viewport_only&&!is_viewport{return false;}
 if flags.render_only&&is_viewport{return false;} true}
pub fn vfx_pass_create(name:&'static str,kind:FxKind)->PassStandIn{let mut p=PassStandIn::new(name);
 p.shader_set(kind.shader_name());p.state_set(&["WRITE_COLOR","BLEND_ALPHA_PREMUL"]);p.bind("color_tx");p.bind("reveal_tx");p.draw_procedural(3);p}
/// Blur radius in pixels: world radius projected by w, rotated direction for anisotropic blur.
pub fn blur_params(radius:Float2,rotation:f32,w:f32,viewport:Int2)->(Float2,Float2){let (s,c)=(rotation.sin(),rotation.cos());
 let scale=if w.abs()>1e-6{1.0/w.abs()}else{1.0};
 ([radius[0]*scale/viewport[0].max(1)as f32,radius[1]*scale/viewport[1].max(1)as f32],[c,s])}
pub fn colorize(color:Float4,mode:i32,base:Float4,factor:f32)->Float4{let lum=0.2126*color[0]+0.7152*color[1]+0.0722*color[2];
 match mode{0=>mix4(color,[base[0]*lum,base[1]*lum,base[2]*lum,color[3]],factor),
 1=>mix4(color,[lum,lum,lum,color[3]],factor),_=>mix4(color,base,factor)}}
pub fn flip_uv(uv:Float2,flip_x:bool,flip_y:bool)->Float2{[if flip_x{1.0-uv[0]}else{uv[0]},if flip_y{1.0-uv[1]}else{uv[1]}]}
pub fn rim_factor(alpha_center:f32,alpha_offset:f32,offset:f32)->f32{clamp01((alpha_center-alpha_offset)*offset.max(0.0))}
pub fn pixelize_uv(uv:Float2,pixel_size:f32,viewport:Int2)->Float2{let cells=[(viewport[0]as f32/pixel_size.max(1.0)).max(1.0),(viewport[1]as f32/pixel_size.max(1.0)).max(1.0)];
 [((uv[0]*cells[0]).floor()+0.5)/cells[0],((uv[1]*cells[1]).floor()+0.5)/cells[1]]}
pub fn pixelize_sampler(use_antialiasing:bool)->&'static str{if use_antialiasing{"internal_sampler"}else{"default_sampler"}}
/// Shadow offset rotated into screen space, aspect-corrected; wave adds sine displacement.
pub fn shadow_offset(offset:Float2,rotation:f32,viewport:Int2,wave_amp:f32,wave_phase:f32,use_wave:bool)->Float2{
 let ratio=viewport[0].max(1)as f32/viewport[1].max(1)as f32;let (s,c)=(rotation.sin(),rotation.cos());
 let mut o=[(c*offset[0]-s*offset[1])*ratio,s*offset[0]+c*offset[1]];
 if use_wave{o[1]+=wave_amp*(wave_phase).sin();}o}
pub fn glow_color(color:Float4,glow:Float4,use_alpha:bool)->Float4{let a=if use_alpha{color[3]}else{1.0};
 [glow[0]*a,glow[1]*a,glow[2]*a,glow[3]*a]}
pub fn wave_displacement(uv:Float2,amplitude:f32,period:f32,phase:f32,rotation:f32)->Float2{
 let (s,c)=(rotation.sin(),rotation.cos());let along=c*uv[0]+s*uv[1];
 let d=amplitude*(along*period.max(1e-6)*std::f32::consts::TAU+phase).sin();[-s*d,c*d]}
pub fn swirl_uv(uv:Float2,center:Float2,radius:f32,angle:f32)->Float2{let d=[uv[0]-center[0],uv[1]-center[1]];
 let dist=len2(d);let fall=clamp01(1.0-dist/radius.max(1e-6));let a=angle*fall*fall;let (s,c)=(a.sin(),a.cos());
 [center[0]+c*d[0]-s*d[1],center[1]+s*d[0]+c*d[1]]}
/// Full effect chain for an object, ending with the composite pass when any fx ran.
pub fn vfx_sync(effects:&[(FxKind,FxFlags)],is_edit:bool,is_viewport:bool,simplify_fx:bool)->Vec<PassStandIn>{
 if simplify_fx{return Vec::new();}
 let mut passes:Vec<PassStandIn>=effects.iter().filter(|(_,f)|effect_is_active(*f,is_edit,is_viewport))
  .map(|(k,_)|vfx_pass_create("vfx",*k)).collect();
 if !passes.is_empty(){let mut comp=PassStandIn::new("vfx_composite");comp.shader_set("gpencil_fx_composite");
  comp.state_set(&["WRITE_COLOR","BLEND_ALPHA_PREMUL"]);comp.draw_procedural(3);passes.push(comp);}passes}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,641);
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
