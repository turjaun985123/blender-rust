//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_shader_shared.hh` (write-only conversion, commit 7d892b4e).
//! Overlay engine/data file: pass/state/shader tables and logic over stand-ins. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_shader_shared.hh";
pub const ORIGINAL_LINES: u32 = 478;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ShaderStage{Vertex,Fragment,Compute,Geometry,Library,Method}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct Binding{pub kind:&'static str,pub slot:&'static str,pub decl:&'static str}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct PipelineDef{pub name:&'static str,pub kind:&'static str,pub args:&'static str}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct PassDef{pub name:&'static str,pub kind:&'static str,pub field:&'static str}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct StructDef{pub name:&'static str,pub fields:&'static [&'static str]}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct EnumDef{pub name:&'static str,pub variants:&'static [&'static str]}
pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub fn clamp01(x:f32)->f32{x.clamp(0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix4(a:Float4,b:Float4,t:f32)->Float4{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn variant_name(base:&str,clipped:bool,selectable:bool)->String{let mut s=base.to_string();if selectable{s+="_selectable";}if clipped{s+="_clipped";}s}
pub fn pipeline_named(name:&str)->Option<&'static PipelineDef>{PIPELINES.iter().find(|p|p.name==name)}
pub fn state_flag_bit(index:usize)->u64{1u64<<index.min(63)}

pub const INCLUDES: &[&str] = &["GPU_shader_shared_utils.hh"];
pub const NAMESPACES: &[&str] = &[];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[("OVERLAY_GRID_STEPS_LEN","8u"), ("OVERLAY_GRID_STEPS_DRAW","3u"), ("OVERLAY_GRID_ITER_LEN","4u"), ("OVERLAY_GSPLAT_OUTLINE_THRESHOLD","0.1f"), ("VERT_GPENCIL_BEZT_HANDLE","(1u << 30)"), ("WIRE_WIDTH_COMPRESSION","16.0f"), ("PARTICLE_SHAPE_CIRCLE_RESOLUTION","7"), ("M_1_SQRTPI","0.5641895835477563f /* `1/sqrt(pi)`. */"), ("DISC_RADIUS","(M_1_SQRTPI * 1.05f)"), ("LINE_SMOOTH_START","(0.5f - DISC_RADIUS)"), ("LINE_SMOOTH_END","(0.5f + DISC_RADIUS)")];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[];
pub const BINDINGS: &[Binding] = &[
];
pub const PIPELINES: &[PipelineDef] = &[
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"ThemeColors",fields:&["float4 wire", "float4 wire_edit", "float4 library_select", "float4 library", "float4 transform", "float4 light", "float4 speaker", "float4 camera", "float4 camera_path", "float4 empty", "float4 vert_select", "float4 vert_unreferenced", "float4 vert_missing_data", "float4 edit_mesh_active", "float4 edge_seam", "float4 edge_sharp", "float4 edge_crease", "float4 edge_bweight", "float4 edge_face_select", "float4 edge_freestyle", "float4 face", "float4 face_retopology", "float4 face_freestyle", "float4 gpencil_wire_edit", "float4 gpencil_vertex", "float4 gpencil_vertex_select", "float4 normal", "float4 vnormal", "float4 lnormal", "float4 facedot", "float4 skinroot", "float4 deselect", "float4 outline", "float4 light_no_alpha", "float4 background", "float4 background_gradient", "float4 checker_primary", "float4 checker_secondary", "float4 clipping_border", "float4 edit_mesh_middle"]},
    StructDef{name:"ThemeSizes",fields:&["float object_center", "float light_center", "float light_circle", "float light_circle_shadow", "float edge", "float face_dot", "float checker", "float vertex_gpencil", "float _pad1", "float _pad2"]},
    StructDef{name:"UniformData",fields:&["struct ThemeColors colors", "struct ThemeSizes sizes", "float2 size_viewport", "float2 size_viewport_inv", "float fresnel_mix_edit", "float pixel_fac", "bool32_t backface_culling", "float _pad1"]},
    StructDef{name:"ExtraInstanceData",fields:&["float4 color_", "float4x4 object_to_world", "this->color_ = color", "this->object_to_world = object_to_world", "this->object_to_world[3][3] = draw_size", "}", "ExtraInstanceData copy = *this", "copy.color_ = color", "return copy", "this->color_ = color", "this->object_to_world = object_to_world", "this->object_to_world[0][3] = angle_min_x", "this->object_to_world[1][3] = angle_min_z", "this->object_to_world[2][3] = angle_max_x", "this->object_to_world[3][3] = angle_max_z", "}"]},
    StructDef{name:"VertexData",fields:&["float4 pos_", "float4 color_"]},
    StructDef{name:"ParticlePointData",fields:&["packed_float3 position", "float value", "float4 rotation"]},
    StructDef{name:"BoneEnvelopeData",fields:&["float4 head_sphere", "float4 tail_sphere", "float4 bone_color_and_wire_width", "float4 state_color", "float4 x_axis"]},
    StructDef{name:"BoneStickData",fields:&["float4 bone_start", "float4 bone_end", "float4 wire_color", "float4 bone_color", "float4 head_color", "float4 tail_color"]},
];
pub const ENUMS: &[EnumDef] = &[
    EnumDef{name:"OVERLAY_BackgroundType",variants:&["BG_SOLID = 0u", "BG_GRADIENT = 1u", "BG_CHECKER = 2u", "BG_RADIAL = 3u", "BG_SOLID_CHECKER = 4u", "BG_MASK = 5u"]},
    EnumDef{name:"OVERLAY_UVLineStyle",variants:&["OVERLAY_UV_LINE_STYLE_OUTLINE", "OVERLAY_UV_LINE_STYLE_DASH", "OVERLAY_UV_LINE_STYLE_BLACK", "OVERLAY_UV_LINE_STYLE_WHITE", "OVERLAY_UV_LINE_STYLE_SHADOW"]},
    EnumDef{name:"OVERLAY_GridBits",variants:&["SHOW_GRID = (1u << 0u)", "SHOW_AXIS_X = (1u << 1u)", "SHOW_AXIS_Y = (1u << 2u)", "SHOW_AXIS_Z = (1u << 3u)", "PLANE_XY = (1u << 4u)", "PLANE_XZ = (1u << 5u)", "PLANE_YZ = (1u << 6u)", "GRID_ALIGNED = (1u << 7u)", "GRID_SIMA = (1u << 8u)", "GRID_CAMERA = (1u << 9u)", "GRID_OVER_IMAGE = (1u << 10u)", "GRID_BEHIND_GEOMETRY = (1u << 11u)"]},
    EnumDef{name:"VertexClass",variants:&["VCLASS_NONE = 0", "VCLASS_LIGHT_AREA_SHAPE = 1 << 0", "VCLASS_LIGHT_SPOT_SHAPE = 1 << 1", "VCLASS_LIGHT_SPOT_BLEND = 1 << 2", "VCLASS_LIGHT_SPOT_CONE = 1 << 3", "VCLASS_LIGHT_DIST = 1 << 4", "VCLASS_CAMERA_FRAME = 1 << 5", "VCLASS_CAMERA_DIST = 1 << 6", "VCLASS_CAMERA_VOLUME = 1 << 7", "VCLASS_SCREENSPACE = 1 << 8", "VCLASS_SCREENALIGNED = 1 << 9", "VCLASS_EMPTY_SCALED = 1 << 10", "VCLASS_EMPTY_AXES = 1 << 11", "VCLASS_EMPTY_AXES_NAME = 1 << 12", "VCLASS_EMPTY_AXES_SHADOW = 1 << 13", "VCLASS_EMPTY_SIZE = 1 << 14"]},
    EnumDef{name:"StickBoneFlag",variants:&["COL_WIRE = (1u << 0u)", "COL_HEAD = (1u << 1u)", "COL_TAIL = (1u << 2u)", "COL_BONE = (1u << 3u)", "POS_HEAD = (1u << 4u)", "POS_TAIL = (1u << 5u)", "POS_BONE = (1u << 6u)"]},
    EnumDef{name:"EditFaceUvFlag",variants:&["FACE_ACTIVE = (1u << 0)", "FACE_SELECTED = (1u << 1)", "FACE_FREESTYLE = (1u << 2)", "VERT_UV_SELECT = (1u << 3)", "VERT_UV_PINNED = (1u << 4)", "EDGE_UV_SELECT = (1u << 5)", "FACE_UV_ACTIVE = (1u << 6)", "FACE_UV_SELECT = (1u << 7)"]},
    EnumDef{name:"EditVertEdgeFlag",variants:&["VERT_ACTIVE = (1u << 0)", "VERT_SELECTED = (1u << 1)", "VERT_SELECTED_BEZT_HANDLE = (1u << 2)", "EDGE_ACTIVE = (1u << 3)", "EDGE_SELECTED = (1u << 4)", "EDGE_SEAM = (1u << 5)", "EDGE_SHARP = (1u << 6)", "EDGE_FREESTYLE = (1u << 7)"]},
    EnumDef{name:"OVERLAY_ParticleShape",variants:&["PART_SHAPE_AXIS = 1", "PART_SHAPE_CIRCLE = 2", "PART_SHAPE_CROSS = 3"]},
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_shader_shared.hh
"#;

pub fn outline_id_pack(outline_id:u32,object_id:u32)->u32{(outline_id<<14)|((object_id<<18)>>18)}
pub fn outline_id_unpack(packed:u32)->(u32,u32){(packed>>14,packed&0x3fff)}
pub fn grid_step_visible(step:u32)->bool{step<OVERLAY_GRID_STEPS_DRAW_VALUE}
pub const OVERLAY_GRID_STEPS_DRAW_VALUE:u32=3;


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,478);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

#[test] fn pack(){assert_eq!(outline_id_unpack(outline_id_pack(7,9)),(7,9));}
}
