//! Rust conversion of upstream Blender tool `tools/utils_maintenance/blender_menu_search_coverage.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/blender_menu_search_coverage.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 669;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator/menu introspection, context setup and event simulation recorded as actions, not executed";

use std::collections::BTreeSet;

pub const EVENT_ARGS_NOP: (&str, &str) = ("MOUSEMOVE", "NOTHING");

/// Shell-glob operator ids excluded from coverage.
pub const OPERATOR_IGNORE: &[&str] = &[
    "action.clickselect",
    "action.select_lasso",
    "armature.select_linked_pick",
    "armature.shortest_path_pick",
    "buttons.context_menu",
    "buttons.directory_browse",
    "buttons.file_browse",
    "clip.cursor_set",
    "clip.select_lasso",
    "console.*",
    "curve.draw",
    "curve.select_linked_pick",
    "ed.undo_redo",
    "file.bookmark_add",
    "file.bookmark_cleanup",
    "file.bookmark_delete",
    "file.bookmark_move",
    "file.cancel",
    "file.delete",
    "file.directory_new",
    "file.execute",
    "file.filenum",
    "file.filepath_drop",
    "file.hidedot",
    "file.highlight",
    "file.next",
    "file.parent",
    "file.previous",
    "file.refresh",
    "file.rename",
    "file.reset_recent",
    "file.select",
    "file.select_bookmark",
    "file.select_walk",
    "file.smoothscroll",
    "font.line_break",
    "font.move",
    "gizmogroup.gizmo_select",
    "gizmogroup.gizmo_tweak",
    "gpencil.draw",
    "gpencil.select_lasso",
    "gpencil.vertex_paint",
    "gpencil.weight_paint",
    "graph.click_insert",
    "graph.clickselect",
    "graph.cursor_set",
    "graph.select_lasso",
    "grease_pencil.select_linked_pick",
    "mask.select_lasso",
    "mask.select_linked_pick",
    "mesh.polybuild_*",
    "mesh.primitive_cube_add_gizmo",
    "mesh.rip",
    "mesh.rip_edge",
    "mesh.select_linked_pick",
    "mesh.shortest_path_pick",
    "node.select_lasso",
    "object.add_named",
    "object.material_slot_move",
    "object.mode_set",
    "object.mode_set_with_submode",
    "object.posemode_toggle",
    "paint.face_select_linked_pick",
    "paint.weight_sample",
    "paint.weight_sample_group",
    "paintcurve.draw",
    "particle.select_linked_pick",
    "pose.select_linked_pick",
    "preferences.addon_disable",
    "preferences.addon_enable",
    "preferences.addon_install",
    "preferences.addon_refresh",
    "preferences.addon_remove",
    "preferences.copy_prev",
    "preferences.keyconfig_activate",
    "preferences.keyconfig_export",
    "preferences.keyconfig_import",
    "preferences.keyconfig_remove",
    "preferences.keyconfig_test",
    "preferences.keyitem_add",
    "preferences.keyitem_remove",
    "preferences.keyitem_restore",
    "preferences.keymap_restore",
    "preferences.reset_default_theme",
    "preferences.studiolight_copy_settings",
    "preferences.studiolight_install",
    "preferences.studiolight_new",
    "preferences.studiolight_uninstall",
    "preferences.theme_install",
    "scene.delete",
    "scene.light_cache_bake",
    "scene.light_cache_free",
    "scene.new",
    "scene.render_view_add",
    "scene.render_view_remove",
    "screen.animation_cancel",
    "screen.animation_step",
    "screen.area_swap",
    "screen.back_to_previous",
    "screen.delete",
    "screen.drivers_editor_show",
    "screen.frame_jump",
    "screen.frame_offset",
    "screen.header_toggle_menus",
    "screen.new",
    "screen.region_context_menu",
    "screen.region_flip",
    "screen.region_toggle",
    "screen.screen_set",
    "screen.space_context_cycle",
    "screen.space_type_set_or_cycle",
    "script.execute_preset",
    "sequencer.select_linked_pick",
    "text.cursor_set",
    "text.find",
    "text.indent_or_autocomplete",
    "text.insert",
    "text.line_break",
    "text.replace",
    "text.replace_set_selected",
    "text.resolve_conflict",
    "text.selection_set",
    "ui.*",
    "uv.rip",
    "uv.select",
    "uv.select_edge_ring",
    "uv.select_lasso",
    "uv.select_linked_pick",
    "uv.select_loop",
    "uv.shortest_path_pick",
    "view2d.scroll_down",
    "view2d.scroll_left",
    "view2d.scroll_right",
    "view2d.scroll_up",
    "view2d.scroller_activate",
    "view3d.cursor3d",
    "view3d.select",
    "view3d.select_lasso",
    "view3d.select_menu",
    "view3d.view_center_pick",
    "wm.doc_view",
    "wm.doc_view_manual",
    "wm.doc_view_manual_ui_context",
    "wm.owner_disable",
    "wm.owner_enable",
    "wm.radial_control",
    "wm.search_operator",
    "wm.tool_set_by_id",
    "wm.tool_set_by_index",
    "wm.toolbar",
    "wm.toolbar_fallback_pie",
    "wm.toolbar_prompt",
    "wm.window_close",
    "workspace.*"
];

/// (context setup function, space ui_type) coverage matrix.
pub const CONTEXTS: &[(&str, &str)] = &[
    ("ctx_objectmode_default", "VIEW_3D"),
    ("ctx_object_particle_edit", "VIEW_3D"),
    ("ctx_object_pose", "VIEW_3D"),
    ("ctx_object_volume", "VIEW_3D"),
    ("ctx_editmode_armature", "VIEW_3D"),
    ("ctx_editmode_curve", "VIEW_3D"),
    ("ctx_editmode_lattice", "VIEW_3D"),
    ("ctx_editmode_mball", "VIEW_3D"),
    ("ctx_editmode_mesh", "VIEW_3D"),
    ("ctx_editmode_mesh_extra", "VIEW_3D"),
    ("ctx_editmode_surface", "VIEW_3D"),
    ("ctx_editmode_text", "VIEW_3D"),
    ("ctx_object_paint_sculpt", "VIEW_3D"),
    ("ctx_object_paint_texture", "VIEW_3D"),
    ("ctx_object_paint_texture_with_face_mask", "VIEW_3D"),
    ("ctx_object_paint_vertex", "VIEW_3D"),
    ("ctx_object_paint_weight", "VIEW_3D"),
    ("ctx_object_paint_weight_with_vert_mask", "VIEW_3D"),
    ("ctx_gpencil_edit", "VIEW_3D"),
    ("ctx_gpencil_paint_draw", "VIEW_3D"),
    ("ctx_gpencil_paint_vertex", "VIEW_3D"),
    ("ctx_gpencil_paint_weight", "VIEW_3D"),
    ("ctx_gpencil_sculpt", "VIEW_3D"),
    ("ctx_clip_default", "CLIP_EDITOR"),
    ("ctx_editmode_mesh", "UV"),
    ("ctx_image_mask_default", "IMAGE_EDITOR"),
    ("ctx_image_paint_default", "IMAGE_EDITOR"),
    ("ctx_image_view_default", "IMAGE_EDITOR"),
    ("ctx_image_view_render", "IMAGE_EDITOR"),
    ("ctx_text_default", "INFO"),
    ("ctx_text_default", "TEXT_EDITOR"),
    ("ctx_objectmode_default", "CONSOLE"),
    ("ctx_objectmode_default", "CompositorNodeTree"),
    ("ctx_objectmode_default", "DOPESHEET"),
    ("ctx_objectmode_default", "DRIVERS"),
    ("ctx_objectmode_default", "FCURVES"),
    ("ctx_objectmode_default", "FILE_BROWSER"),
    ("ctx_objectmode_default", "INFO"),
    ("ctx_objectmode_default", "NLA_EDITOR"),
    ("ctx_objectmode_default", "OUTLINER"),
    ("ctx_objectmode_default", "PREFERENCES"),
    ("ctx_objectmode_default", "PROPERTIES"),
    ("ctx_objectmode_default", "SEQUENCE_EDITOR"),
    ("ctx_objectmode_default", "ShaderNodeTree"),
    ("ctx_objectmode_default", "TIMELINE"),
    ("ctx_objectmode_default", "TextureNodeTree")
];

/// bpy calls each context setup performs (recorded, not executed).
pub const CONTEXT_ACTIONS: &[(&str, &[&str])] = &[
    ("ctx_objectmode_default", &[]),
    ("ctx_text_default", &["bpy.data.texts.new(name='Text')"]),
    ("ctx_image_view_default", &["bpy.data.images.new(name='Image', width=1, height=1)"]),
    ("ctx_image_view_render", &[]),
    ("ctx_image_mask_default", &["bpy.data.masks.new(name='Mask')"]),
    ("ctx_image_paint_default", &["bpy.data.images.new(name='Image', width=1, height=1)"]),
    ("ctx_clip_default", &["bpy.data.movieclips.load(filepath='.')"]),
    ("ctx_editmode_mesh", &["bpy.ops.object.mode_set(mode='EDIT')"]),
    ("ctx_editmode_mesh_extra", &["bpy.ops.object.vertex_group_add()", "bpy.ops.object.shape_key_add(from_mix=False)", "bpy.ops.object.shape_key_add(from_mix=True)", "bpy.ops.mesh.uv_texture_add()", "bpy.ops.mesh.vertex_color_add()", "bpy.ops.object.material_slot_add()", "bpy.ops.object.mode_set(mode='EDIT')"]),
    ("ctx_editmode_curve", &["bpy.ops.curve.primitive_nurbs_circle_add()", "bpy.ops.object.mode_set(mode='EDIT')"]),
    ("ctx_editmode_surface", &["bpy.ops.surface.primitive_nurbs_surface_torus_add()", "bpy.ops.object.mode_set(mode='EDIT')"]),
    ("ctx_editmode_mball", &["bpy.ops.object.metaball_add()", "bpy.ops.object.mode_set(mode='EDIT')"]),
    ("ctx_editmode_text", &["bpy.ops.object.text_add()", "bpy.ops.object.mode_set(mode='EDIT')"]),
    ("ctx_editmode_armature", &["bpy.ops.object.armature_add()", "bpy.ops.object.mode_set(mode='EDIT')"]),
    ("ctx_editmode_armature_empty", &["bpy.ops.object.armature_add()", "bpy.ops.object.mode_set(mode='EDIT')", "bpy.ops.armature.select_all(action='SELECT')", "bpy.ops.armature.delete()"]),
    ("ctx_editmode_lattice", &["bpy.ops.object.add(type='LATTICE')", "bpy.ops.object.mode_set(mode='EDIT')"]),
    ("ctx_object_empty", &["bpy.ops.object.add(type='EMPTY')"]),
    ("ctx_gpencil_edit", &["bpy.ops.object.gpencil_add(type='STROKE')", "bpy.ops.object.mode_set(mode='EDIT_GPENCIL')"]),
    ("ctx_gpencil_sculpt", &["bpy.ops.object.grease_pencil_add(type='STROKE')", "bpy.ops.object.mode_set(mode='SCULPT_GREASE_PENCIL')"]),
    ("ctx_gpencil_paint_weight", &["bpy.ops.object.grease_pencil_add(type='STROKE')", "bpy.ops.object.mode_set(mode='WEIGHT_GREASE_PENCIL')"]),
    ("ctx_gpencil_paint_vertex", &["bpy.ops.object.grease_pencil_add(type='STROKE')", "bpy.ops.object.mode_set(mode='VERTEX_GREASE_PENCIL')"]),
    ("ctx_gpencil_paint_draw", &["bpy.ops.object.grease_pencil_add(type='STROKE')", "bpy.ops.object.mode_set(mode='PAINT_GREASE_PENCIL')"]),
    ("ctx_object_pose", &["bpy.ops.object.armature_add()", "bpy.ops.object.mode_set(mode='POSE')", "bpy.ops.pose.select_all(action='SELECT')"]),
    ("ctx_object_particle_edit", &["bpy.ops.object.quick_fur()", "bpy.ops.object.mode_set(mode='PARTICLE_EDIT')"]),
    ("ctx_object_volume", &["bpy.ops.object.add(type='VOLUME')"]),
    ("ctx_object_paint_weight", &["bpy.ops.object.mode_set(mode='WEIGHT_PAINT')"]),
    ("ctx_object_paint_weight_with_vert_mask", &["bpy.ops.object.mode_set(mode='WEIGHT_PAINT')"]),
    ("ctx_object_paint_vertex", &["bpy.ops.object.mode_set(mode='VERTEX_PAINT')"]),
    ("ctx_object_paint_sculpt", &["bpy.ops.object.mode_set(mode='SCULPT')"]),
    ("ctx_object_paint_texture", &["bpy.ops.object.mode_set(mode='TEXTURE_PAINT')"]),
    ("ctx_object_paint_texture_with_face_mask", &["bpy.ops.object.mode_set(mode='TEXTURE_PAINT')"]),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    SetupPreferences,
    /// Collect registered Menu subclasses into the type map.
    SetupConstants,
    /// Append the introspection draw callback to every menu.
    WrapMenuDraw,
    /// Simulate one event (type, value, ctrl).
    EventSimulate { event_type: String, value: String, ctrl: bool },
    ReadHomefile,
    SetSpaceUiType(String),
    ContextSetup(String),
    Print(String),
}

/// fnmatch-style glob match supporting `*` (and literal text).
pub fn fnmatchcase(name: &str, pattern: &str) -> bool {
    fn inner(name: &[u8], pat: &[u8]) -> bool {
        if pat.is_empty() { return name.is_empty(); }
        if pat[0] == b'*' {
            return (0..=name.len()).any(|i| inner(&name[i..], &pat[1..]));
        }
        if name.is_empty() { return false; }
        if pat[0] == b'?' || pat[0] == name[0] {
            return inner(&name[1..], &pat[1..]);
        }
        false
    }
    inner(name.as_bytes(), pattern.as_bytes())
}

pub fn is_op_ok(op: &str) -> bool {
    !OPERATOR_IGNORE.iter().any(|pattern| fnmatchcase(op, pattern))
}

/// Filter `(op_id, is_internal)` pairs to the coverage operator list.
pub fn operator_list(ops: &[(String, bool)]) -> Vec<String> {
    let mut out: Vec<String> = ops.iter()
        .filter(|(_, internal)| !internal)
        .filter(|(op, _)| is_op_ok(op))
        .map(|(op, _)| op.clone()).collect();
    out.sort();
    out
}

/// Operator ids referenced by a layout introspection tree, given as
/// nested `operator` values like `bpy.ops.mesh.primitive_cube_add(...)`.
pub fn operator_from_layout_value(value: &str) -> Option<String> {
    let rest = value.strip_prefix("bpy.ops.")?;
    Some(rest.split('(').next().unwrap_or(rest).to_string())
}

#[derive(Debug, Clone, Default)]
pub struct Coverage {
    pub menu_type_map: Vec<String>,
    pub menu_called_runtime: BTreeSet<String>,
    pub operator_found: BTreeSet<String>,
}

impl Coverage {
    pub fn setup_constants(&mut self, registered_menus: &[String]) {
        self.menu_type_map = registered_menus.to_vec();
    }
    pub fn menu_draw_introspect(&mut self, bl_idname: &str, layout_operators: &[String]) {
        for value in layout_operators {
            if let Some(op) = operator_from_layout_value(value) {
                self.operator_found.insert(op);
            }
        }
        self.menu_called_runtime.insert(bl_idname.to_string());
    }
}

/// Preference values set for automation.
pub const DEFAULT_PREFERENCES: &[(&str, &str)] = &[
    ("view.show_splash", "False"),
    ("view.smooth_view", "0"),
    ("view.use_save_prompt", "False"),
    ("view.show_developer_ui", "True"),
    ("filepaths.use_auto_save_temporary_files", "False"),
];

/// Event sequence for the coverage test (menu search open/close per
/// context), mirroring the generator in the original.
pub fn coverage_event_plan() -> Vec<Action> {
    let mut actions = Vec::new();
    for (ctx_fn, space) in CONTEXTS {
        actions.push(Action::ReadHomefile);
        actions.push(Action::EventSimulate {
            event_type: "SPACE".into(), value: "TAP".into(), ctrl: true });
        if *space != "VIEW_3D" {
            actions.push(Action::SetSpaceUiType(space.to_string()));
            actions.push(Action::EventSimulate {
                event_type: EVENT_ARGS_NOP.0.into(),
                value: EVENT_ARGS_NOP.1.into(), ctrl: false });
        }
        actions.push(Action::ContextSetup(ctx_fn.to_string()));
        actions.push(Action::EventSimulate {
            event_type: "F3".into(), value: "TAP".into(), ctrl: false });
        actions.push(Action::EventSimulate {
            event_type: "ESC".into(), value: "TAP".into(), ctrl: false });
    }
    actions
}

/// TAP expands to PRESS+RELEASE; missing x/y default to window centre.
pub fn expand_event(event_type: &str, value: &str, x: Option<i64>, y: Option<i64>,
                    win_width: i64, win_height: i64) -> Vec<(String, String, i64, i64)> {
    let (x, y) = (x.unwrap_or(win_width / 2), y.unwrap_or(win_height / 2));
    if value == "TAP" {
        vec![(event_type.into(), "PRESS".into(), x, y),
             (event_type.into(), "RELEASE".into(), x, y)]
    } else {
        vec![(event_type.into(), value.into(), x, y)]
    }
}

/// Final report lines: uncovered operators, then coverage percentage.
pub fn coverage_report(operators_all: &BTreeSet<String>,
                       operator_found: &BTreeSet<String>) -> Vec<String> {
    let menu: BTreeSet<&String> = operators_all.intersection(operator_found).collect();
    let mut lines: Vec<String> = operators_all.difference(operator_found)
        .cloned().collect();
    let pct = if operators_all.is_empty() { 0.0 }
        else { menu.len() as f64 / operators_all.len() as f64 * 100.0 };
    lines.push(format!("Coverage {pct:.2} ({} of {})", menu.len(), operators_all.len()));
    lines
}

pub fn main_plan() -> Vec<Action> {
    let mut actions = vec![
        Action::SetupPreferences, Action::SetupConstants, Action::WrapMenuDraw];
    actions.extend(coverage_event_plan());
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ignore_and_report() {
        assert!(!is_op_ok("console.execute"));
        assert!(!is_op_ok("mesh.polybuild_extrude"));
        assert!(is_op_ok("mesh.primitive_cube_add"));
        let all: BTreeSet<String> = ["a.b".into(), "c.d".into()].into_iter().collect();
        let found: BTreeSet<String> = ["a.b".into()].into_iter().collect();
        assert_eq!(coverage_report(&all, &found),
                   vec!["c.d".to_string(), "Coverage 50.00 (1 of 2)".to_string()]);
        assert_eq!(operator_from_layout_value("bpy.ops.mesh.add()").as_deref(),
                   Some("mesh.add"));
    }
}
