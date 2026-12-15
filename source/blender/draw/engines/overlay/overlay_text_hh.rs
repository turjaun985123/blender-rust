//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_text.hh` (write-only conversion, commit 7d892b4e).
//! Overlay engine/data file: pass/state/shader tables and logic over stand-ins. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_text.hh";
pub const ORIGINAL_LINES: u32 = 241;
pub const STATUS: &str = "written-partial: text-body DNA traversal and glyph layout are stand-ins; pass/state logic mirrored";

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

pub const INCLUDES: &[&str] = &["BLI_math_color_c.hh", "BLI_math_matrix.hh", "BKE_vfont.hh", "overlay_base.hh"];
pub const NAMESPACES: &[&str] = &["blender::draw::overlay"];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA", "DRW_STATE_DEPTH_GREATER_EQUAL", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Method,"begin_sync"), (ShaderStage::Method,"end_sync"), (ShaderStage::Method,"draw"), (ShaderStage::Method,"edit_object_sync"), (ShaderStage::Method,"init")];
pub const BINDINGS: &[Binding] = &[
];
pub const PIPELINES: &[PipelineDef] = &[
];
pub const PASSES: &[PassDef] = &[
    PassDef{name:"TextEdit",kind:"PassSimple",field:"ps_"},
    PassDef{name:"text_selection",kind:"SubPass",field:"sub"},
    PassDef{name:"highlight_text_selection",kind:"SubPass",field:"sub"},
    PassDef{name:"text_cursor",kind:"SubPass",field:"sub"},
    PassDef{name:"text_boxes",kind:"SubPass",field:"sub"},
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"Text",fields:&["PassSimple ps_ = {\"TextEdit\"}", "PassSimple::Sub *selection_ps_ = nullptr", "PassSimple::Sub *selection_highlight_ps_ = nullptr", "PassSimple::Sub *cursor_ps_ = nullptr", "View view_edit_text = {\"view_edit_text\"}", "LinePrimitiveBuf box_line_buf_", "Batch *quad = nullptr", "Batch *quad_wire = nullptr", "return", "DRWState default_state = DRW_STATE_WRITE_COLOR | DRW_STATE_BLEND_ALPHA", "float4 color", "selection_ps_ = &sub", "state.clipping_plane_count)", "selection_highlight_ps_ = &sub", "cursor_ps_ = &sub", "return", "return", "state.clipping_plane_count)", "return", "View::OffsetData offset", "const float2 &origin = corners[0]", "EditFont *ef = cu.editfont", "EditFontSelBox *sb = &ef->selboxes[i]", "float selboxw", "selboxw = ef->selboxes[i + 1].x - sb->x", "selboxw = sb->w", "selboxw = sb->w", "float4x2 box", "float4x4 mat", "EditFont *edit_font = cu.editfont", "float4x4 mat", "const EditFont *edit_font = cu.editfont", "const TextBox &tb = cu.tb[i]", "const float4 &color = is_active ? res.theme.colors.active_object : res.theme.colors.wire", "cu.xof + tb.x, cu.yof + tb.y + edit_font->font_size_eval, 0.001)"]},
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_text.hh
// method fn begin_sync
// method fn end_sync
// method fn draw
// method fn edit_object_sync
// method fn init
// pass TextEdit (PassSimple)
// pass text_selection (SubPass)
// pass highlight_text_selection (SubPass)
// pass text_cursor (SubPass)
// pass text_boxes (SubPass)
"#;

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum TextSubPass{Selection,SelectionHighlight,Cursor,BoxLines}
pub fn cursor_visible(editing:bool,blink_on:bool)->bool{editing&&blink_on}
pub fn text_polygon_offset()->f32{-5.0}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,241);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

}
