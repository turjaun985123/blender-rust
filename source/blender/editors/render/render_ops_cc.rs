//! Render operator registration table with Freestyle/Cycles feature gates.
//!
//! Original: `source/blender/editors/render/render_ops.cc` (94 lines, upstream commit 7d892b4e).
//! Self-contained Rust re-implementation over stand-in types; no upstream
//! code copied. Host integration (DNA/RNA/window-manager/GPU) is modelled
//! by the plain data types below so the logic is testable in isolation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/render/render_ops.cc";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderFeatures { pub freestyle: bool, pub cycles: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registration { pub idname: &'static str, pub gate: Option<&'static str>,
    pub origin: &'static str }
const fn reg(idname: &'static str, gate: Option<&'static str>, origin: &'static str)
    -> Registration { Registration{idname,gate,origin} }
/// Ordered registrations of `ED_operatortypes_render` with feature gates.
pub const REGISTRATIONS: &[Registration] = &[
    reg("OBJECT_OT_material_slot_add", None, "render_shading"),
    reg("OBJECT_OT_material_slot_remove", None, "render_shading"),
    reg("OBJECT_OT_material_slot_assign", None, "render_shading"),
    reg("OBJECT_OT_material_slot_select", None, "render_shading"),
    reg("OBJECT_OT_material_slot_deselect", None, "render_shading"),
    reg("OBJECT_OT_material_slot_copy", None, "render_shading"),
    reg("OBJECT_OT_material_slot_move", None, "render_shading"),
    reg("OBJECT_OT_material_slot_remove_unused", None, "render_shading"),
    reg("OBJECT_OT_material_slot_remove_all", None, "render_shading"),
    reg("OBJECT_OT_lightprobe_cache_bake", None, "render_shading"),
    reg("OBJECT_OT_lightprobe_cache_free", None, "render_shading"),
    reg("MATERIAL_OT_new", None, "render_shading"),
    reg("TEXTURE_OT_new", None, "render_shading"),
    reg("WORLD_OT_new", None, "render_shading"),
    reg("MATERIAL_OT_copy", None, "render_shading"),
    reg("MATERIAL_OT_paste", None, "render_shading"),
    reg("SCENE_OT_view_layer_add", None, "render_shading"),
    reg("SCENE_OT_view_layer_remove", None, "render_shading"),
    reg("SCENE_OT_view_layer_add_aov", None, "render_shading"),
    reg("SCENE_OT_view_layer_remove_aov", None, "render_shading"),
    reg("SCENE_OT_view_layer_add_lightgroup", None, "render_shading"),
    reg("SCENE_OT_view_layer_remove_lightgroup", None, "render_shading"),
    reg("SCENE_OT_view_layer_add_used_lightgroups", None, "render_shading"),
    reg("SCENE_OT_view_layer_remove_unused_lightgroups", None, "render_shading"),
    reg("SCENE_OT_render_view_add", None, "render_shading"),
    reg("SCENE_OT_render_view_remove", None, "render_shading"),
    reg("SCENE_OT_freestyle_module_add", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_module_remove", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_module_move", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_lineset_add", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_lineset_copy", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_lineset_paste", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_lineset_remove", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_lineset_move", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_linestyle_new", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_color_modifier_add", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_alpha_modifier_add", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_thickness_modifier_add", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_geometry_modifier_add", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_modifier_remove", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_modifier_move", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_modifier_copy", Some("WITH_FREESTYLE"), "render_shading"),
    reg("SCENE_OT_freestyle_stroke_material_create", Some("WITH_FREESTYLE"), "render_shading"),
    reg("TEXTURE_OT_slot_copy", None, "render_shading"),
    reg("TEXTURE_OT_slot_paste", None, "render_shading"),
    reg("TEXTURE_OT_slot_move", None, "render_shading"),
    reg("RENDER_OT_generate_texture_cache", Some("WITH_CYCLES"), "render_texture_cache"),
    reg("RENDER_OT_clear_texture_cache", Some("WITH_CYCLES"), "render_texture_cache"),
    reg("RENDER_OT_view_show", None, "render_internal"),
    reg("RENDER_OT_render", None, "render_internal"),
    reg("RENDER_OT_view_cancel", None, "render_internal"),
    reg("RENDER_OT_shutter_curve_preset", None, "render_internal"),
    reg("RENDER_OT_opengl", None, "render_opengl"),
];
fn gate_open(gate: Option<&str>, f: RenderFeatures) -> bool {
    match gate { None => true, Some("WITH_FREESTYLE") => f.freestyle,
                 Some("WITH_CYCLES") => f.cycles, Some(_) => false }
}
pub fn ed_operatortypes_render(features: RenderFeatures) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for r in REGISTRATIONS {
        if gate_open(r.gate, features) && !out.contains(&r.idname) { out.push(r.idname); }
    }
    out
}
pub fn is_registered(idname: &str, features: RenderFeatures) -> bool {
    ed_operatortypes_render(features).contains(&idname)
}
pub fn registrations_from(origin: &str) -> Vec<&'static str> {
    REGISTRATIONS.iter().filter(|r| r.origin == origin).map(|r| r.idname).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn gates_and_order() {
        let none = ed_operatortypes_render(RenderFeatures::default());
        assert_eq!(none.first(), Some(&"OBJECT_OT_material_slot_add"));
        assert_eq!(none.last(), Some(&"RENDER_OT_opengl"));
        assert!(!none.contains(&"RENDER_OT_generate_texture_cache"));
        let all = ed_operatortypes_render(RenderFeatures{freestyle:true,cycles:true});
        assert_eq!(all.len(), REGISTRATIONS.len());
        let mut s = all.clone(); s.sort_unstable(); s.dedup();
        assert_eq!(s.len(), all.len());
    }
}
