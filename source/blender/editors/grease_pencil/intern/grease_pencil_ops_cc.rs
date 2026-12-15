//! Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_ops.cc` (upstream 7d892b4e).
//! Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_ops.cc";
pub const ORIGINAL_LINES: u32 = 397;
pub const STATUS: &str = "written-partial: RNA/keymap registration recorded as definition tables; poll logic implemented over context stand-in";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Mode{Object,Edit,Paint,Sculpt,WeightPaint,VertexPaint}
#[derive(Clone,Debug,Default)] pub struct Context{pub has_object:bool,pub is_grease_pencil:bool,
  pub mode:Option<Mode>,pub in_view3d:bool,pub has_active_material:bool,pub has_active_layer:bool,
  pub has_active_group:bool,pub editable:bool,pub point_selection:bool,pub any_selection:bool}
pub fn grease_pencil_context_poll(c:&Context)->bool{c.has_object&&c.is_grease_pencil}
pub fn active_grease_pencil_poll(c:&Context)->bool{grease_pencil_context_poll(c)}
pub fn active_material_poll(c:&Context)->bool{grease_pencil_context_poll(c)&&c.has_active_material}
pub fn editable_poll(c:&Context)->bool{grease_pencil_context_poll(c)&&c.editable}
pub fn editable_with_view3d_poll(c:&Context)->bool{editable_poll(c)&&c.in_view3d}
pub fn active_layer_poll(c:&Context)->bool{grease_pencil_context_poll(c)&&c.has_active_layer}
pub fn active_layer_group_poll(c:&Context)->bool{grease_pencil_context_poll(c)&&c.has_active_group}
pub fn editable_point_selection_poll(c:&Context)->bool{editable_poll(c)&&c.point_selection}
pub fn selection_poll(c:&Context)->bool{grease_pencil_context_poll(c)&&c.any_selection}
pub fn painting_poll(c:&Context)->bool{editable_poll(c)&&c.mode==Some(Mode::Paint)}
pub fn edit_poll(c:&Context)->bool{editable_poll(c)&&c.mode==Some(Mode::Edit)}
pub fn sculpting_poll(c:&Context)->bool{editable_poll(c)&&c.mode==Some(Mode::Sculpt)}
pub fn weight_painting_poll(c:&Context)->bool{editable_poll(c)&&c.mode==Some(Mode::WeightPaint)}
pub fn vertex_painting_poll(c:&Context)->bool{editable_poll(c)&&c.mode==Some(Mode::VertexPaint)}
#[derive(Clone,Debug,Default)] pub struct Brush{pub material_name:String,pub use_material:bool}
pub fn check_brush_needs_new_material(existing:&[String],brush:&Brush)->bool{
  brush.use_material&&!brush.material_name.is_empty()
    &&!existing.iter().any(|m|m==&brush.material_name)}
#[derive(Clone,Copy,Debug)] pub struct OperatorGroup{pub registrar:&'static str,pub operators:&'static [&'static str]}
pub const OPERATOR_GROUPS:&[OperatorGroup]=&[
 OperatorGroup{registrar:"frames",operators:&["GREASE_PENCIL_OT_insert_blank_frame","GREASE_PENCIL_OT_frame_duplicate","GREASE_PENCIL_OT_active_frame_delete"]},
 OperatorGroup{registrar:"layers",operators:&["GREASE_PENCIL_OT_layer_add","GREASE_PENCIL_OT_layer_remove","GREASE_PENCIL_OT_layer_move"]},
 OperatorGroup{registrar:"material",operators:&["GREASE_PENCIL_OT_material_reveal","GREASE_PENCIL_OT_material_hide","GREASE_PENCIL_OT_material_isolate"]},
 OperatorGroup{registrar:"modes",operators:&["GREASE_PENCIL_OT_paintmode_toggle","GREASE_PENCIL_OT_sculptmode_toggle"]},
 OperatorGroup{registrar:"primitives",operators:&["GREASE_PENCIL_OT_primitive_line","GREASE_PENCIL_OT_primitive_polyline","GREASE_PENCIL_OT_primitive_arc","GREASE_PENCIL_OT_primitive_curve","GREASE_PENCIL_OT_primitive_box","GREASE_PENCIL_OT_primitive_circle"]},
 OperatorGroup{registrar:"pen",operators:&["GREASE_PENCIL_OT_pen"]},
 OperatorGroup{registrar:"join",operators:&["GREASE_PENCIL_OT_join_selection"]},
 OperatorGroup{registrar:"lineart",operators:&["OBJECT_OT_lineart_bake_strokes","OBJECT_OT_lineart_clear"]}];
pub fn all_operator_idnames()->Vec<&'static str>{
  OPERATOR_GROUPS.iter().flat_map(|g|g.operators.iter().copied()).collect()}
#[derive(Clone,Copy,Debug)] pub struct MacroDef{pub idname:&'static str,pub steps:&'static [&'static str]}
pub const MACROS:&[MacroDef]=&[
 MacroDef{idname:"GREASE_PENCIL_OT_duplicate_move",steps:&["GREASE_PENCIL_OT_duplicate","TRANSFORM_OT_translate"]},
 MacroDef{idname:"GREASE_PENCIL_OT_extrude_move",steps:&["GREASE_PENCIL_OT_extrude","TRANSFORM_OT_translate"]}];
#[derive(Clone,Copy,Debug)] pub struct KeymapItem{pub keymap:&'static str,pub key:&'static str,
  pub event:&'static str,pub operator:&'static str}
pub const KEYMAPS:&[KeymapItem]=&[
 KeymapItem{keymap:"Grease Pencil Selection",key:"A",event:"PRESS",operator:"GREASE_PENCIL_OT_select_all"},
 KeymapItem{keymap:"Grease Pencil Edit Mode",key:"X",event:"PRESS",operator:"GREASE_PENCIL_OT_delete"},
 KeymapItem{keymap:"Grease Pencil Edit Mode",key:"E",event:"PRESS",operator:"GREASE_PENCIL_OT_extrude_move"},
 KeymapItem{keymap:"Grease Pencil Edit Mode",key:"SHIFT_D",event:"PRESS",operator:"GREASE_PENCIL_OT_duplicate_move"},
 KeymapItem{keymap:"Grease Pencil Paint Mode",key:"LEFTMOUSE",event:"PRESS",operator:"GREASE_PENCIL_OT_brush_stroke"},
 KeymapItem{keymap:"Grease Pencil Sculpt Mode",key:"LEFTMOUSE",event:"PRESS",operator:"GREASE_PENCIL_OT_brush_stroke"},
 KeymapItem{keymap:"Grease Pencil Weight Paint Mode",key:"LEFTMOUSE",event:"PRESS",operator:"GREASE_PENCIL_OT_weight_brush_stroke"},
 KeymapItem{keymap:"Grease Pencil Vertex Paint Mode",key:"LEFTMOUSE",event:"PRESS",operator:"GREASE_PENCIL_OT_vertex_brush_stroke"},
 KeymapItem{keymap:"Grease Pencil Fill Tool",key:"LEFTMOUSE",event:"PRESS",operator:"GREASE_PENCIL_OT_fill"}];
pub fn keymap_for(mode:Mode)->Vec<&'static KeymapItem>{
  let name=match mode{Mode::Edit=>"Grease Pencil Edit Mode",Mode::Paint=>"Grease Pencil Paint Mode",
    Mode::Sculpt=>"Grease Pencil Sculpt Mode",Mode::WeightPaint=>"Grease Pencil Weight Paint Mode",
    Mode::VertexPaint=>"Grease Pencil Vertex Paint Mode",Mode::Object=>""};
  KEYMAPS.iter().filter(|k|k.keymap==name).collect()}
pub const PRIMITIVE_TOOLS:&[&str]=&["builtin.line","builtin.polyline","builtin.arc",
  "builtin.curve","builtin.box","builtin.circle"];
#[cfg(test)] mod tests{use super::*;
 fn ctx()->Context{Context{has_object:true,is_grease_pencil:true,mode:Some(Mode::Paint),
   in_view3d:true,has_active_material:true,has_active_layer:true,has_active_group:false,
   editable:true,point_selection:false,any_selection:true}}
 #[test]fn polls(){let c=ctx();assert!(painting_poll(&c));assert!(!edit_poll(&c));
   assert!(active_layer_poll(&c));assert!(!active_layer_group_poll(&c));}
 #[test]fn brush_material(){let b=Brush{material_name:"Ink".into(),use_material:true};
   assert!(check_brush_needs_new_material(&[],&b));
   assert!(!check_brush_needs_new_material(&["Ink".into()],&b));}
 #[test]fn registry_unique(){let all=all_operator_idnames();let mut s=all.clone();s.sort();s.dedup();
   assert_eq!(all.len(),s.len());}
 #[test]fn keymaps_by_mode(){assert!(!keymap_for(Mode::Edit).is_empty());
   assert!(keymap_for(Mode::Object).is_empty());}}
