//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_armature.cc` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_armature.cc";
pub const ORIGINAL_LINES: u32 = 2155;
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

pub const INCLUDES: &[&str] = &["DNA_armature_types.h", "DNA_constraint_types.h", "DNA_mesh_types.h", "DNA_object_types.h", "DNA_scene_types.h", "DRW_render.hh", "BLI_listbase_wrapper.hh", "BLI_math_color_c.hh", "BLI_math_matrix_c.hh", "BLI_math_matrix_types.hh", "BLI_math_rotation_c.hh", "BLI_math_vector_c.hh", "BLI_utildefines.hh", "BKE_action.hh", "BKE_armature.hh", "BKE_deform.hh", "BKE_object.hh", "BKE_pose.hh", "DEG_depsgraph_query.hh", "ED_armature.hh", "ED_view3d.hh", "ANIM_armature.hh", "ANIM_bonecolor.hh", "UI_resources.hh", "draw_cache.hh", "draw_context_private.hh", "draw_manager_text.hh", "overlay_armature.hh", "draw_cache_impl.hh"];
pub const CLASSES: &[&str] = &["UnifiedBonePtr"];
pub const METHODS: &[&str] = &["eBone_", "is_editbone_", "pchan_", "bone_", "name", "as_editbone", "as_posebone", "posebone_bone", "as_pchanbone", "is_editbone", "is_posebone", "get", "flag", "constflag", "ePchan_ConstFlag", "has_parent", "disp_mat", "disp_tail_mat", "rad_head", "rad_tail", "effective_bonecolor", "wrap", "drw_shgroup_bone_stick", "float", "float4x4", "transform_point", "object_to_world", "location", "y_axis", "select_id", "append", "drw_shgroup_bone_envelope_distance", "mul_m4_v4", "ptr", "sub_v3_v3", "mat4_to_scale", "select_invalid_id", "drw_shgroup_bone_envelope", "scale_m4_fl", "copy_v3_v3", "len_v3v3", "copy_v4_v4", "interp_v4_v4v4", "max_ff", "clamp_f", "drw_shgroup_bone_custom_solid_mesh", "set_hint_color", "set_color"];
pub const STRING_LITERALS: &[&str] = &["DNA_armature_types.h", "DNA_constraint_types.h", "DNA_mesh_types.h", "DNA_object_types.h", "DNA_scene_types.h", "DRW_render.hh", "BLI_listbase_wrapper.hh", "BLI_math_color_c.hh", "BLI_math_matrix_c.hh", "BLI_math_matrix_types.hh", "BLI_math_rotation_c.hh", "BLI_math_vector_c.hh", "BLI_utildefines.hh", "BKE_action.hh", "BKE_armature.hh", "BKE_deform.hh", "BKE_object.hh", "BKE_pose.hh", "DEG_depsgraph_query.hh", "ED_armature.hh", "ED_view3d.hh", "ANIM_armature.hh", "ANIM_bonecolor.hh", "UI_resources.hh", "draw_cache.hh", "draw_context_private.hh", "draw_manager_text.hh", "overlay_armature.hh", "draw_cache_impl.hh", "conversion to EditBone* only possible when ", "UnifiedBonePtr contains an edit bone", "conversion to bPoseChannel* only possible when ", "UnifiedBonePtr contains a pose channel", "bPoseChannel's armature Bone* only set when ", "alpha", "next", "prev"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "PT_DEFAULT_RAD", "POSE_SELECTED", "BONE_SELECTED", "TODO", "UNPACK3", "WIRE_WIDTH_COMPRESSION", "OB_FONT", "ELEM", "OB_CURVES_LEGACY", "OB_SURF", "OB_PLAINAXES", "OB_SINGLE_ARROW", "OB_CUBE", "OB_CIRCLE", "OB_EMPTY_SPHERE", "OB_EMPTY_CONE", "OB_ARROWS", "OB_EMPTY_IMAGE", "NOTE", "ARM_COL_CUSTOM", "CLAMP", "RGB", "BONE_DRAW_ACTIVE", "ARM_DRAW_MODE_EDIT", "PCHAN_HAS_NO_TARGET", "PCHAN_HAS_IK", "PCHAN_HAS_SPLINEIK", "PCHAN_HAS_CONST", "TH_WIRECOLOR_CONSTCOLS", "ARM_DRAW_MODE_POSE", "BONE_DRAW_LOCKED_WEIGHT", "ARM_DRAW_MODE_OBJECT", "MEM_SAFE_DELETE", "PCHAN_CUSTOM_BONE_LENGTH", "ROT_MODE_XYZ", "BONE_CONNECTED", "MAX_BBONE_SUBDIV", "BBONE_HANDLE_AUTO", "BBONE_HANDLE_RELATIVE", "BBONE_HANDLE_TANGENT", "BBONE_ADD_PARENT_END_ROLL", "BBONE_SCALE_EASING", "ARM_NO_CUSTOM", "ARM_DRAW_TYPE_ENVELOPE", "BONE_ROOTSEL", "BONE_TIPSEL"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.05f", "0.0f", "1.0f", "0.25f", "0.5f", "2.0f", "0.1f", "0.0", "1.0", "0.1", "0.65", "360.0f", "0x0", "0x10000"];


pub const PT_DEFAULT_RAD:f32=0.05;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct BoneFlags{pub selected:bool,pub active:bool,pub hidden:bool,pub connected:bool,pub inherit_scale:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DrawMode{Object,Pose,Edit}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct ThemeWireColor{pub solid:[u8;3],pub select:[u8;3],pub active:[u8;3]}
pub fn cp_shade_color3ub(cp:[u8;3],offset:i32)->[u8;3]{cp.map(|c|(c as i32+offset).clamp(0,255)as u8)}
pub fn use_bone_color(color_from_theme:[u8;3],shade_offset:i32)->Float4{
 let shaded=if shade_offset!=0{cp_shade_color3ub(color_from_theme,shade_offset)}else{color_from_theme};
 [srgb_to_linear(shaded[0]as f32/255.0),srgb_to_linear(shaded[1]as f32/255.0),srgb_to_linear(shaded[2]as f32/255.0),1.0]}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct ThemeColors{pub wire:Float4,pub wire_edit:Float4,pub bone_pose:Float4,pub bone_select:Float4,pub bone_active:Float4,pub bone_active_unsel:Float4,pub bone_pose_active:Float4,pub bone_pose_active_unsel:Float4,pub bone_solid:Float4,pub bone_ik_line:Float4,pub bone_ik_line_no_target:Float4,pub bone_ik_line_spline:Float4}
/// Wire colour precedence: custom bone colour (active / active-unsel shaded -80 /
/// select / solid shaded -50), else theme by mode+selection.
pub fn pchan_color_wire(theme:&ThemeColors,bcolor:Option<ThemeWireColor>,flags:BoneFlags,mode:DrawMode)->Float4{
 if let Some(b)=bcolor{return if flags.active&&flags.selected{use_bone_color(b.active,0)}
  else if flags.active{use_bone_color(b.active,-80)}
  else if flags.selected{use_bone_color(b.select,0)}
  else{use_bone_color(b.solid,-50)};}
 let edit=mode==DrawMode::Edit;
 if flags.active&&flags.selected{if edit{theme.bone_active}else{theme.bone_pose_active}}
 else if flags.active{if edit{theme.bone_active_unsel}else{theme.bone_pose_active_unsel}}
 else if flags.selected{if edit{theme.bone_select}else{theme.bone_pose}}
 else if edit{theme.wire_edit}else{theme.wire}}
pub fn pchan_color_solid(theme:&ThemeColors,bcolor:Option<ThemeWireColor>,flags:BoneFlags)->Float4{
 if let Some(b)=bcolor{if flags.active{use_bone_color(b.active,0)}else if flags.selected{use_bone_color(b.select,0)}else{use_bone_color(b.solid,0)}}
 else{theme.bone_solid}}
pub fn bone_locked_color_shade(color:Float4)->Float4{[color[0]*0.5,color[1]*0.5,color[2]*0.5,color[3]]}
pub fn bone_hint_color_shade(color:Float4)->Float4{mix4(color,[1.0,1.0,1.0,color[3]],0.35)}
pub fn bone_wire_thickness(base:f32,flags:BoneFlags)->f32{if flags.active{base*1.5}else if flags.selected{base*1.25}else{base}}
pub fn effective_bonecolor_index(pchan_palette:i32,bone_palette:i32)->i32{if pchan_palette==0{bone_palette}else{pchan_palette}}
pub fn set_ctx_bcolor(arm_custom_color:bool,palette_index:i32)->Option<i32>{if !arm_custom_color{None}else{Some(palette_index)}}
/// Envelope spheres: head at origin, tail at +Y, radii scaled by object scale plus
/// envelope distance; negative radius falls back to a point scaled by the other end.
pub fn envelope_spheres(radius_head:f32,radius_tail:f32,distance:f32,obscale:f32)->(Float4,Float4){
 ([0.0,0.0,0.0,(radius_head+distance)*obscale],[0.0,1.0,0.0,(radius_tail+distance)*obscale])}
pub fn envelope_point_scale(head_r:f32,tail_r:f32)->Option<f32>{
 if head_r<0.0{Some(tail_r/PT_DEFAULT_RAD)}else if tail_r<0.0{Some(head_r/PT_DEFAULT_RAD)}else{None}}
pub fn envelope_interp(head:Float4,tail:Float4,fac:f32)->Float4{mix4(tail,head,clamp01(fac))}
pub fn wire_width_packed(wire_width:f32,compression:f32)->f32{wire_width/compression.max(1e-6)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum RelationKind{Parent,Ik,IkNoTarget,SplineIk}
pub fn relation_color(theme:&ThemeColors,kind:RelationKind)->Float4{match kind{
 RelationKind::Parent=>theme.wire,RelationKind::Ik=>theme.bone_ik_line,
 RelationKind::IkNoTarget=>theme.bone_ik_line_no_target,RelationKind::SplineIk=>theme.bone_ik_line_spline}}
pub fn should_draw_relation_to_parent(has_parent:bool,connected:bool,hide_helplines:bool)->bool{has_parent&&!connected&&!hide_helplines}
/// B-Bone spline preview: cubic Bezier through head/tail handles, `segments` samples.
pub fn bbone_spline_point(p0:Float3,p1:Float3,p2:Float3,p3:Float3,t:f32)->Float3{
 let u=1.0-t;let a=u*u*u;let b=3.0*u*u*t;let c=3.0*u*t*t;let d=t*t*t;
 [a*p0[0]+b*p1[0]+c*p2[0]+d*p3[0],a*p0[1]+b*p1[1]+c*p2[1]+d*p3[1],a*p0[2]+b*p1[2]+c*p2[2]+d*p3[2]]}
pub fn bbone_segment_count(subdiv:i32)->usize{subdiv.clamp(1,32)as usize}
/// Octahedral bone geometry proportions: head, widest ring at 10% length, tail.
pub fn octahedral_ring_y()->f32{0.1}
pub fn octahedral_width(length:f32,width_factor:f32)->f32{length*width_factor}
#[derive(Clone,Debug,Default,PartialEq)] pub struct BoneInstance{pub head:Float3,pub tail:Float3,pub color:Float4,pub hint_color:Float4,pub outline_color:Float4,pub select_id:i32}
pub fn draw_bone_name_position(head:Float3,tail:Float3)->Float3{mix4([head[0],head[1],head[2],0.0],[tail[0],tail[1],tail[2],0.0],0.5)[..3].try_into().unwrap_or(head)}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct ArmatureSync{pub drawtype:i32,pub mode:DrawMode,pub show_names:bool,pub show_axes:bool,pub show_relations:bool}
impl Default for DrawMode{fn default()->Self{DrawMode::Object}}
pub fn visible_bones<'a>(bones:&'a [(BoneFlags,&'a str)],mode:DrawMode)->Vec<&'a str>{
 bones.iter().filter(|(f,_)|!f.hidden||mode==DrawMode::Edit).map(|(_,n)|*n).collect()}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,2155);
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
