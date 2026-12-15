//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_armature.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_armature.hh";
pub const ORIGINAL_LINES: u32 = 676;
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

pub const INCLUDES: &[&str] = &["DNA_userdef_types.h", "ED_view3d.hh", "DRW_render.hh", "overlay_base.hh", "overlay_shader_shared.hh"];
pub const CLASSES: &[&str] = &["eArmatureDrawMode", "Armatures", "BoneBuffers", "DrawContext"];
pub const METHODS: &[&str] = &["points", "custom_shape_fill_get_buffer", "lookup_or_add_cb", "custom_shape_outline_get_buffer", "custom_shape_wire_get_buffer", "gpu_batch", "selection_type_", "begin_sync", "is_space_v3d", "show_bones", "is_selection", "init", "bind_ubo", "select_bind", "sub", "state_set", "shader_set", "get", "push_constant", "bind_texture", "clear", "shape_instance_bufs_begin_sync", "draw_armature_pose", "create_draw_context", "eArmature_Drawtype", "object_wire_color", "edit_object_sync", "draw_armature_edit", "object_sync", "is_pose_mode", "end_sync", "items", "draw_line", "submit"];
pub const STRING_LITERALS: &[&str] = &["DNA_userdef_types.h", "ED_view3d.hh", "DRW_render.hh", "overlay_base.hh", "overlay_shader_shared.hh", "Armature", "bbones_fill_buf", "bbones_outline_buf", "octahedral_fill_buf", "octahedral_outline_buf", "sphere_fill_buf", "sphere_outline_buf", "envelope_fill_buf", "envelope_outline_buf", "envelope_distance_buf", "stick_buf", "wire_buf", "arrows_buf", "degrees_of_freedom_buf", "relations_buf", "CustomBoneSolid", "CustomBoneOutline", "CustomBoneWireStrip", "CustomBoneWire", "opaque.envelope_distance", "alpha", "is_distance", "transparent.envelope_distance", "opaque.degrees_of_freedom_fill", "transparent.degrees_of_freedom_fill", "opaque.sphere_fill", "transparent.sphere_fill", "opaque.shape_fill", "transparent.shape_fill", "opaque.sphere_outline", "transparent.sphere_outline", "opaque.shape_outline", "transparent.shape_outline", "depth_tx", "do_smooth_wire", "opaque.shape_wire", "use_arrow_drawing", "transparent.shape_wire", "opaque.shape_wire_strip", "transparent.shape_wire_strip", "opaque.degrees_of_freedom_wire", "transparent.degrees_of_freedom_wire", "opaque.stick"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "ARM_DRAW_MODE_OBJECT", "ARM_DRAW_MODE_POSE", "ARM_DRAW_MODE_EDIT", "DISABLED", "GPU_PRIM_LINE_STRIP", "OB_WIRE", "XRAY_FLAG_ENABLED", "V3D_HIDE_HELPLINES", "V3D_SELECT_OUTLINE", "USER_GPU_FLAG_OVERLAY_SMOOTH_WIRE", "CTX_MODE_PAINT_WEIGHT", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "DRW_STATE_WRITE_COLOR", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_BLEND_ADD", "DRW_STATE_CULL_FRONT", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_BLEND_ALPHA", "DRW_STATE_CULL_BACK", "TODO", "ARM_DRAW_TYPE_OCTA", "OB_SOLID", "ARM_DRAW_RELATION_FROM_HEAD", "BASE_SELECTED", "OB_BOUNDBOX", "GPU_PRIM_LINES", "WORKAROUND", "API", "GPU_PRIM_TRIS", "OB_MODE_POSE", "OB_MODE_ALL_WEIGHT_PAINT"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "1.0f", "0.4f", "0.6f", "0.0f", "1.5f"];


#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ArmatureDrawMode{Object,Pose,Edit}
pub const BUFFER_NAMES:&[&str]=&["bbones_fill_buf","bbones_outline_buf","octahedral_fill_buf","octahedral_outline_buf","sphere_fill_buf","sphere_outline_buf","envelope_fill_buf","envelope_outline_buf","envelope_distance_buf","stick_buf","wire_buf","arrows_buf","degrees_of_freedom_buf","relations_buf"];
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct BeginSyncState{pub is_space_v3d:bool,pub show_bones:bool,pub shading_wire:bool,pub xray:bool,pub hide_helplines:bool,pub is_selection:bool,pub select_outline:bool,pub smooth_wire_pref:bool,pub weight_paint:bool,pub bone_wire_alpha:f32,pub clipping_plane_count:i32}
#[derive(Clone,Debug,Default,PartialEq)] pub struct SubPass{pub name:&'static str,pub shader:&'static str,pub states:Vec<&'static str>,pub alpha:f32,pub is_distance:Option<bool>,pub do_smooth_wire:Option<bool>,pub use_arrow_drawing:Option<bool>,pub bind_depth:bool}
fn sub(name:&'static str,shader:&'static str,states:&[&'static str],alpha:f32)->SubPass{
 SubPass{name,shader,states:states.to_vec(),alpha,..Default::default()}}
/// Port of Armatures::begin_sync pass construction: opaque/transparent pairs, where
/// transparent variants are only distinct sub-passes when wire alpha < 1 (weight paint);
/// otherwise they alias the opaque sub-pass. Alpha factors: sphere fill 0.4, shape/
/// envelope fill and outlines/wires 0.6 of wire_alpha.
pub fn begin_sync(state:BeginSyncState)->Vec<SubPass>{if !(state.is_space_v3d&&state.show_bones){return Vec::new();}
 let wire_alpha=if state.weight_paint{state.bone_wire_alpha}else{1.0};
 let use_wire_alpha=wire_alpha<1.0;let smooth=state.smooth_wire_pref;
 let transparent=&["WRITE_COLOR","DEPTH_LESS_EQUAL","BLEND_ADD"];
 let default=&["WRITE_COLOR","DEPTH_LESS_EQUAL","WRITE_DEPTH"];
 let no_depth_blend=&["WRITE_COLOR","DEPTH_LESS_EQUAL","BLEND_ALPHA"];
 let mut v=Vec::new();
 let mut pair=|v:&mut Vec<SubPass>,base:&'static str,shader:&'static str,opaque_states:&[&'static str],trans_states:&[&'static str],trans_alpha:f32,always_transparent:bool|{
  v.push(sub(Box::leak(format!("opaque.{base}").into_boxed_str()),shader,opaque_states,1.0));
  if use_wire_alpha||always_transparent{v.push(sub(Box::leak(format!("transparent.{base}").into_boxed_str()),shader,trans_states,trans_alpha));}};
 // envelope distance + DOF fill: additive transparent state, cull-front for distance.
 let mut d=sub("opaque.envelope_distance","armature_envelope_fill",&["WRITE_COLOR","DEPTH_LESS_EQUAL","BLEND_ADD","CULL_FRONT"],1.0);d.is_distance=Some(true);v.push(d);
 if use_wire_alpha{let mut d=sub("transparent.envelope_distance","armature_envelope_fill",&["WRITE_COLOR","DEPTH_LESS_EQUAL","BLEND_ADD","CULL_FRONT"],wire_alpha);d.is_distance=Some(true);v.push(d);}
 pair(&mut v,"degrees_of_freedom_fill","armature_degrees_of_freedom",transparent,transparent,wire_alpha,false);
 pair(&mut v,"sphere_fill","armature_sphere_fill",default,no_depth_blend,wire_alpha*0.4,true);
 pair(&mut v,"shape_fill","armature_shape_fill",default,no_depth_blend,wire_alpha*0.6,true);
 pair(&mut v,"sphere_outline","armature_sphere_outline",default,&["WRITE_COLOR","DEPTH_LESS_EQUAL","WRITE_DEPTH","BLEND_ALPHA"],wire_alpha,false);
 pair(&mut v,"shape_outline","armature_shape_outline",default,&["WRITE_COLOR","DEPTH_LESS_EQUAL","WRITE_DEPTH","BLEND_ALPHA"],wire_alpha*0.6,false);
 for (base,shader) in [("shape_wire","armature_shape_wire"),("shape_wire_strip","armature_shape_wire_strip")]{
  let mut o=sub(Box::leak(format!("opaque.{base}").into_boxed_str()),shader,&["WRITE_COLOR","DEPTH_LESS_EQUAL","WRITE_DEPTH","BLEND_ALPHA"],1.0);
  o.do_smooth_wire=Some(smooth);o.use_arrow_drawing=Some(false);v.push(o);
  if use_wire_alpha{let mut t=sub(Box::leak(format!("transparent.{base}").into_boxed_str()),shader,&["WRITE_COLOR","DEPTH_LESS_EQUAL","WRITE_DEPTH","BLEND_ALPHA"],wire_alpha*0.6);
   t.do_smooth_wire=Some(smooth);t.use_arrow_drawing=Some(false);t.bind_depth=true;v.push(t);}}
 pair(&mut v,"degrees_of_freedom_wire","armature_degrees_of_freedom",default,&["WRITE_COLOR","DEPTH_LESS_EQUAL","WRITE_DEPTH","BLEND_ALPHA"],wire_alpha,false);
 pair(&mut v,"stick","armature_stick",default,&["WRITE_COLOR","DEPTH_LESS_EQUAL","WRITE_DEPTH","BLEND_ALPHA"],wire_alpha,false);
 let mut ef=sub("opaque.envelope_fill","armature_envelope_fill",&["WRITE_COLOR","DEPTH_LESS_EQUAL","WRITE_DEPTH","CULL_BACK"],1.0);ef.is_distance=Some(false);v.push(ef);
 v.push(sub("transparent.envelope_fill","armature_envelope_fill",&["WRITE_COLOR","DEPTH_LESS_EQUAL","BLEND_ALPHA","CULL_BACK"],wire_alpha*0.6));
 pair(&mut v,"envelope_outline","armature_envelope_outline",&["WRITE_COLOR","DEPTH_LESS_EQUAL","WRITE_DEPTH","CULL_BACK"],&["WRITE_COLOR","DEPTH_LESS_EQUAL","BLEND_ALPHA","CULL_BACK"],wire_alpha,false);
 pair(&mut v,"wire","armature_wire",default,&["WRITE_COLOR","DEPTH_LESS_EQUAL","WRITE_DEPTH","BLEND_ALPHA"],wire_alpha,false);
 v.push(sub("opaque.arrow","extra_shape",default,1.0));
 v.push(sub("opaque.relations","extra_wire",default,1.0));
 v}
pub fn draw_transparent(state:BeginSyncState)->bool{state.shading_wire||state.xray}
pub fn show_relations(state:BeginSyncState)->bool{!state.hide_helplines&&!state.is_selection}
pub fn show_outline(state:BeginSyncState)->bool{state.select_outline}
#[derive(Clone,Debug,Default)] pub struct BoneBuffers{pub counts:Vec<(&'static str,usize)>,pub custom_shape_fill:Vec<u64>,pub custom_shape_outline:Vec<u64>,pub custom_shape_wire:Vec<u64>,pub custom_shape_wire_strip:Vec<u64>}
impl BoneBuffers{pub fn clear(&mut self){self.counts=BUFFER_NAMES.iter().map(|n|(*n,0)).collect();
  self.custom_shape_fill.clear();self.custom_shape_outline.clear();self.custom_shape_wire.clear();self.custom_shape_wire_strip.clear();}
 pub fn custom_wire_buffer(&mut self,geom:u64,is_line_strip:bool)->&'static str{
  if is_line_strip{if !self.custom_shape_wire_strip.contains(&geom){self.custom_shape_wire_strip.push(geom);}"CustomBoneWireStrip"}
  else{if !self.custom_shape_wire.contains(&geom){self.custom_shape_wire.push(geom);}"CustomBoneWire"}}}
pub fn is_pose_mode(object_is_armature:bool,mode:ArmatureDrawMode)->bool{object_is_armature&&mode==ArmatureDrawMode::Pose}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,676);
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
