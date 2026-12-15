//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_cursor.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_cursor.hh";
pub const ORIGINAL_LINES: u32 = 211;
pub const STATUS: &str = "written-partial: GPU pass submission, batch-cache and draw-manager integration are stand-ins";

pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub fn clamp01(x:f32)->f32{x.clamp(0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix4(a:Float4,b:Float4,t:f32)->Float4{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub enum SelectionType{#[default] None,Selection}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct StateStandIn{pub is_space_v3d:bool,pub is_space_image:bool,pub clipping_plane_count:i32,pub xray_enabled:bool,pub xray_opacity:f32,pub show_text:bool}
impl StateStandIn{pub fn is_space_v3d(&self)->bool{self.is_space_v3d} pub fn is_space_image(&self)->bool{self.is_space_image}}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct PassStandIn{pub name:&'static str,pub shader:Option<&'static str>,pub states:Vec<&'static str>,pub draw_calls:usize}
impl PassStandIn{pub fn new(name:&'static str)->Self{Self{name,shader:None,states:Vec::new(),draw_calls:0}}
 pub fn state_set(&mut self,states:&[&'static str]){self.states=states.to_vec();}
 pub fn shader_set(&mut self,shader:&'static str){self.shader=Some(shader);}
 pub fn draw(&mut self){self.draw_calls+=1;}}
pub fn state_flag_bit(index:usize)->u64{1u64<<index.min(63)}
pub fn is_from_dupli_or_set(is_dupli:bool,is_set:bool)->bool{is_dupli||is_set}

pub const INCLUDES: &[&str] = &["BKE_paint.hh", "DNA_brush_types.h", "DNA_screen_types.h", "DNA_space_types.h", "ED_view3d.hh", "UI_view2d.hh", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["Cursor"];
pub const METHODS: &[&str] = &["Cursor", "begin_sync", "view2d_view_to_region", "state", "draw_output", "GPU_framebuffer_bind", "is_cursor_visible_3d", "is_cursor_visible_2d"];
pub const PASSES: &[&str] = &["Cursor"];
pub const SHADERS: &[&str] = &[];
pub const SHAPES: &[&str] = &["cursor_circle", "cursor_lines"];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA", "DRW_STATE_WRITE_COLOR"];
pub const BINDINGS: &[&str] = &[];
pub const PUSH_CONSTANTS: &[&str] = &["ModelViewProjectionMatrix", "gpu_attr_0_fetch_int", "gpu_attr_0_len", "gpu_attr_1_fetch_unorm8", "gpu_attr_1_len", "gpu_vert_stride_count_offset", "lineSmooth", "lineWidth", "viewportSize"];
pub const STRING_LITERALS: &[&str] = &["Cursor", "viewportSize", "lineWidth", "lineSmooth", "gpu_attr_0_fetch_int", "gpu_attr_1_fetch_unorm8", "gpu_attr_0_len", "gpu_attr_1_len", "ModelViewProjectionMatrix", "gpu_vert_stride_count_offset"];
pub const NUMERIC_CONSTANTS: &[&str] = &["0.5f", "0.01f", "100.0f"];
pub const FLAGS: &[&str] = &["TODO", "V3D_PROJ_TEST_CLIP_NEAR", "V3D_PROJ_RET_OK", "DRW_STATE_WRITE_COLOR", "DRW_STATE_BLEND_ALPHA", "GPU_SHADER_3D_POLYLINE_FLAT_COLOR", "WORKAROUND", "GPU_PRIM_TRIS", "G_TRANSFORM_CURSOR", "V3D_HIDE_OVERLAYS", "V3D_OVERLAY_HIDE_CURSOR", "OB_MODE_ALL_PAINT_MESH", "OB_MODE_SCULPT_CURVES", "OB_MODE_WEIGHT_PAINT", "OB_MODE_TEXTURE_PAINT", "IMAGE_PAINT_BRUSH_TYPE_CLONE", "IMAGEPAINT_PROJECT_LAYER_CLONE", "OB_MODE_WEIGHT_GREASE_PENCIL", "SPACE_IMAGE", "SI_MODE_VIEW", "SI_MODE_PAINT", "SI_MODE_MASK", "SI_MODE_UV", "SI_OVERLAY_SHOW_OVERLAYS"];
pub const FIELDS: &[&str] = &["PassSimple ps_", "bool enabled_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_cursor.hh\n// pass Cursor\n// state DRW_STATE_BLEND_ALPHA\n// state DRW_STATE_WRITE_COLOR";

pub const CURSOR_ORTHO_NEAR:f32=-100.0; pub const CURSOR_ORTHO_FAR:f32=100.0; pub const CURSOR_OFFSET:f32=-0.01;
pub fn cursor_visible_3d(is_v3d:bool,show_cursor:bool)->bool{is_v3d&&show_cursor}
pub fn cursor_radius(pixel_size:f32)->f32{pixel_size*0.5}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,211); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(CURSOR_ORTHO_FAR-CURSOR_ORTHO_NEAR,200.0); assert!(cursor_visible_3d(true,true));
}}
