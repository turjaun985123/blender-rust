//! Rust port of `source/blender/editors/render/render_intern.hh` (editors; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/render/render_intern.hh";
pub const ORIGINAL_LINES: u32 = 110;
pub const STATUS: &str = "written";

//! Internal declarations for the render editor module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct SceneId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct ReportListId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct ScrAreaId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct ContextId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct OperatorTypeId(pub u64);
/// Base of a running render job (scene it renders, if any).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub struct RenderJobBase { pub scene: Option<SceneId> }
pub const OPERATOR_DECLS: &[&str] = &[
    "OBJECT_OT_material_slot_add",
    "OBJECT_OT_material_slot_remove",
    "OBJECT_OT_material_slot_assign",
    "OBJECT_OT_material_slot_select",
    "OBJECT_OT_material_slot_deselect",
    "OBJECT_OT_material_slot_copy",
    "OBJECT_OT_material_slot_move",
    "OBJECT_OT_material_slot_remove_unused",
    "OBJECT_OT_material_slot_remove_all",
    "MATERIAL_OT_new",
    "TEXTURE_OT_new",
    "WORLD_OT_new",
    "MATERIAL_OT_copy",
    "MATERIAL_OT_paste",
    "SCENE_OT_view_layer_add",
    "SCENE_OT_view_layer_remove",
    "SCENE_OT_view_layer_add_aov",
    "SCENE_OT_view_layer_remove_aov",
    "SCENE_OT_view_layer_add_lightgroup",
    "SCENE_OT_view_layer_remove_lightgroup",
    "SCENE_OT_view_layer_add_used_lightgroups",
    "SCENE_OT_view_layer_remove_unused_lightgroups",
    "OBJECT_OT_lightprobe_cache_bake",
    "OBJECT_OT_lightprobe_cache_free",
    "SCENE_OT_render_view_add",
    "SCENE_OT_render_view_remove",
    "SCENE_OT_freestyle_module_add",
    "SCENE_OT_freestyle_module_remove",
    "SCENE_OT_freestyle_module_move",
    "SCENE_OT_freestyle_lineset_add",
    "SCENE_OT_freestyle_lineset_copy",
    "SCENE_OT_freestyle_lineset_paste",
    "SCENE_OT_freestyle_lineset_remove",
    "SCENE_OT_freestyle_lineset_move",
    "SCENE_OT_freestyle_linestyle_new",
    "SCENE_OT_freestyle_color_modifier_add",
    "SCENE_OT_freestyle_alpha_modifier_add",
    "SCENE_OT_freestyle_thickness_modifier_add",
    "SCENE_OT_freestyle_geometry_modifier_add",
    "SCENE_OT_freestyle_modifier_remove",
    "SCENE_OT_freestyle_modifier_move",
    "SCENE_OT_freestyle_modifier_copy",
    "SCENE_OT_freestyle_stroke_material_create",
    "TEXTURE_OT_slot_copy",
    "TEXTURE_OT_slot_paste",
    "TEXTURE_OT_slot_move",
    "RENDER_OT_generate_texture_cache",
    "RENDER_OT_clear_texture_cache",
    "RENDER_OT_render",
    "RENDER_OT_shutter_curve_preset",
    "RENDER_OT_view_show",
    "RENDER_OT_view_cancel",
    "RENDER_OT_opengl",
];
pub fn has_decl(n: &str) -> bool { OPERATOR_DECLS.contains(&n) }
pub fn decls_with_prefix(p: &str) -> Vec<&'static str> {
    OPERATOR_DECLS.iter().copied().filter(|n| n.starts_with(p)).collect() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn render_declared() { assert!(has_decl("RENDER_OT_render")); assert!(!decls_with_prefix("SCENE_OT_freestyle").is_empty()); } }
