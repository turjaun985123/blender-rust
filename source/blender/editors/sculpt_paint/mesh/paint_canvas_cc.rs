//! Paint canvas: sticky shading color and canvas shading override.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_canvas.cc";
pub const ORIGINAL_LINES: u32 = 170;
pub const STATUS: &str = "written-partial: context/tool-system/material lookups as stand-in inputs";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SculptBrushType{Paint,Smear,Blur,Other}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasSource{ColorAttribute,Image,Material}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShadingColorType{Orig,VertexColor,TextureColor}
#[derive(Clone,Debug,Default)]
pub struct TexPaintSlot{pub has_image:bool,pub has_attribute_name:bool}
#[derive(Clone,Debug,Default)]
pub struct Material{pub slots:Vec<TexPaintSlot>,pub paint_active_slot:i32}
/// get_active_slot: None without material/slots or active slot out of range.
pub fn get_active_slot(mat:Option<&Material>)->Option<&TexPaintSlot>{
 let mat=mat?;if mat.slots.is_empty(){return None;}
 if mat.paint_active_slot<0||mat.paint_active_slot as usize>=mat.slots.len(){return None;}
 Some(&mat.slots[mat.paint_active_slot as usize])}
pub fn paint_tool_uses_canvas(idname:&str)->bool{idname=="builtin.color_filter"}
pub fn paint_brush_uses_canvas(brush:Option<SculptBrushType>)->bool{
 matches!(brush,Some(SculptBrushType::Paint|SculptBrushType::Smear|SculptBrushType::Blur))}
pub fn paint_brush_type_shading_color_follows_last_used(idname:&str)->bool{
 idname=="builtin_brush.Mask"}
/// ED_paint_brush_type_update_sticky_shading_color. Returns new sticky
/// value, or None when it must not change (no session/tool, or Mask tool
/// which follows last used).
pub fn update_sticky_shading_color(has_session:bool,tool_idname:Option<&str>,
 brush:Option<SculptBrushType>)->Option<bool>{
 if !has_session{return None;}
 let idname=tool_idname?;
 if paint_brush_type_shading_color_follows_last_used(idname){return None;}
 Some(paint_tool_uses_canvas(idname)||paint_brush_uses_canvas(brush))}
pub fn brush_type_use_canvas(tool_idname:Option<&str>,has_context:bool,
 brush:Option<SculptBrushType>)->bool{
 match tool_idname{Some(id)=>paint_tool_uses_canvas(id)||(has_context&&paint_brush_uses_canvas(brush)),
  None=>has_context&&paint_brush_uses_canvas(brush)}}
/// ED_paint_shading_color_override. Experimental 3D texture paint gate;
/// sticky color keeps override for follow-last-used (Mask) tools.
pub fn shading_color_override(experimental_3d_texture_paint:bool,use_canvas:bool,
 follows_last_used:bool,sticky:bool,source:CanvasSource,mat:Option<&Material>,
 orig:ShadingColorType)->ShadingColorType{
 if !experimental_3d_texture_paint{return orig;}
 if !use_canvas&&!(follows_last_used&&sticky){return orig;}
 match source{
  CanvasSource::ColorAttribute=>ShadingColorType::VertexColor,
  CanvasSource::Image=>ShadingColorType::TextureColor,
  CanvasSource::Material=>{let mut color=orig;
   if let Some(slot)=get_active_slot(mat){
    if slot.has_image{color=ShadingColorType::TextureColor;}
    if slot.has_attribute_name{color=ShadingColorType::VertexColor;}}
   color}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn canvas_tools(){assert!(paint_tool_uses_canvas("builtin.color_filter"));
  assert!(!paint_tool_uses_canvas("builtin.brush"));
  assert!(paint_brush_uses_canvas(Some(SculptBrushType::Blur)));
  assert!(!paint_brush_uses_canvas(None));}
 #[test]fn sticky_mask_unchanged(){assert_eq!(update_sticky_shading_color(true,Some("builtin_brush.Mask"),Some(SculptBrushType::Paint)),None);
  assert_eq!(update_sticky_shading_color(true,Some("builtin.color_filter"),None),Some(true));}
 #[test]fn override_gates(){assert_eq!(shading_color_override(false,true,false,false,CanvasSource::Image,None,ShadingColorType::Orig),ShadingColorType::Orig);
  assert_eq!(shading_color_override(true,true,false,false,CanvasSource::Image,None,ShadingColorType::Orig),ShadingColorType::TextureColor);
  assert_eq!(shading_color_override(true,false,true,true,CanvasSource::ColorAttribute,None,ShadingColorType::Orig),ShadingColorType::VertexColor);}
 #[test]fn material_slot_attribute_wins(){let m=Material{slots:vec![TexPaintSlot{has_image:true,has_attribute_name:true}],paint_active_slot:0};
  assert_eq!(shading_color_override(true,true,false,false,CanvasSource::Material,Some(&m),ShadingColorType::Orig),ShadingColorType::VertexColor);
  let bad=Material{slots:vec![],paint_active_slot:0};assert!(get_active_slot(Some(&bad)).is_none());}}
