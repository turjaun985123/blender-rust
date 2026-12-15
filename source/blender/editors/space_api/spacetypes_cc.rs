//! Global editor registration: space types, operators, macros, keymaps,
//! and region draw callbacks.
//! Original: `source/blender/editors/space_api/spacetypes.cc` (288 lines).
//! STATUS: written-partial — registration tables/order and draw-callback list
//! logic modelled; omitted: live WM/BKE registry mutation, gizmo creation.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_api/spacetypes.cc";
pub const ORIGINAL_LINES: u32 = 288;
pub const STATUS: &str = "written-partial";
pub const WIDGET_UNIT: i32 = 20; // U.widget_unit set in ED_spacetypes_init

/// Space-type registrars, in ED_spacetypes_init call order.
pub const SPACETYPE_REGISTRARS: &[&str] = &[
    "ED_spacetype_outliner","ED_spacetype_view3d","ED_spacetype_ipo",
    "ED_spacetype_image","ED_spacetype_node","ED_spacetype_buttons",
    "ED_spacetype_info","ED_spacetype_file","ED_spacetype_action",
    "ED_spacetype_nla","ED_spacetype_script","ED_spacetype_text",
    "vse::ED_spacetype_sequencer","ED_spacetype_console",
    "ED_spacetype_userpref","ED_spacetype_clip","ED_spacetype_project",
    "ED_spacetype_statusbar","ED_spacetype_topbar","spreadsheet::register_spacetype",
];
/// Non-space operator/menu/uilist/gizmo registrars, in call order.
pub const OPERATOR_REGISTRARS: &[&str] = &[
    "ED_operatortypes_userpref","ED_operatortypes_workspace","ED_operatortypes_scene",
    "ED_operatortypes_scene_compositor","ED_menutypes_scene_compositor",
    "ED_operatortypes_screen","ED_operatortypes_anim","ED_operatortypes_animchannels",
    "asset::operatortypes_asset","ED_operatortypes_gpencil_legacy",
    "ED_operatortypes_grease_pencil","object::operatortypes_object",
    "ED_operatortypes_lattice","ED_operatortypes_mesh","geometry::operatortypes_geometry",
    "sculpt_paint::operatortypes_sculpt","ED_operatortypes_sculpt_curves",
    "ED_operatortypes_uvedit","ED_operatortypes_paint","ED_operatortypes_physics",
    "ED_operatortypes_curve","curves::operatortypes_curves","pointcloud::operatortypes_pointcloud",
    "ED_operatortypes_armature","ED_operatortypes_marker","ED_operatortypes_metaball",
    "ED_operatortypes_sound","ED_operatortypes_render","ED_operatortypes_mask",
    "ED_operatortypes_io","ED_operatortypes_edutils","ui::ED_operatortypes_view2d",
    "ui::operatortypes_ui","ui::menutypes_ui","ui::operatortypes_dynamic_override",
    "ED_screen_user_menu_register","ui::uilisttypes_ui",
];
pub const GIZMO_REGISTRARS: &[&str] = &[
    "ED_gizmotypes_button_2d","ED_gizmotypes_dial_3d","ED_gizmotypes_move_3d",
    "ED_gizmotypes_arrow_3d","ED_gizmotypes_preselect_3d","ED_gizmotypes_primitive_3d",
    "ED_gizmotypes_blank_3d","ED_gizmotypes_cage_2d","ED_gizmotypes_cage_3d",
    "ED_gizmotypes_snap_3d",
];
/// ED_spacemacros_init call order (dropboxes follow).
pub const MACRO_REGISTRARS: &[&str] = &[
    "ED_operatormacros_armature","ED_operatormacros_mesh","ED_operatormacros_uvedit",
    "ED_operatormacros_metaball","ED_operatormacros_node","object::operatormacros_object",
    "ED_operatormacros_file","ED_operatormacros_graph","ED_operatormacros_action",
    "ED_operatormacros_clip","ED_operatormacros_curve","curves::operatormacros_curves",
    "pointcloud::operatormacros_pointcloud","ED_operatormacros_mask",
    "vse::ED_operatormacros_sequencer","ED_operatormacros_paint",
    "ED_operatormacros_grease_pencil","ED_operatormacros_nla","ui::dropboxes_ui",
];
/// ED_spacetypes_keymap call order (per-space keymaps follow).
pub const KEYMAP_REGISTRARS: &[&str] = &[
    "ED_keymap_screen","ED_keymap_anim","ED_keymap_animchannels",
    "ED_keymap_gpencil_legacy","ED_keymap_grease_pencil","object::keymap_object",
    "ED_keymap_lattice","ED_keymap_mesh","ED_keymap_uvedit","ED_keymap_curve",
    "curves::keymap_curves","pointcloud::keymap_pointcloud","ED_keymap_armature",
    "ED_keymap_physics","ED_keymap_metaball","ED_keymap_paint","ED_keymap_mask",
    "ED_keymap_marker","sculpt_paint::keymap_sculpt","ui::ED_keymap_view2d",
    "ui::keymap_ui","transform::keymap_transform",
];

/// A registered space type with its optional callbacks (stand-in).
#[derive(Clone, Debug, Default)]
pub struct SpaceTypeStandIn {
    pub name: String, pub has_gizmos: bool, pub has_operatortypes: bool,
    pub has_dropboxes: bool, pub has_keymap: bool,
}

#[derive(Default, Debug)]
pub struct EditorRegistry {
    pub widget_unit: i32,
    pub call_log: Vec<&'static str>,
    pub space_types: Vec<SpaceTypeStandIn>,
}
impl EditorRegistry {
    /// ED_spacetypes_init: spaces, operators, gizmos, then per-space callbacks.
    pub fn spacetypes_init(&mut self) {
        self.widget_unit = WIDGET_UNIT;
        self.call_log.extend(SPACETYPE_REGISTRARS);
        self.call_log.extend(OPERATOR_REGISTRARS);
        self.call_log.extend(GIZMO_REGISTRARS);
        for st in &self.space_types {
            if st.has_gizmos { self.call_log.push("type->gizmos"); }
            if st.has_operatortypes { self.call_log.push("type->operatortypes"); }
        }
    }
    /// ED_spacemacros_init.
    pub fn spacemacros_init(&mut self) {
        self.call_log.extend(MACRO_REGISTRARS);
        for st in &self.space_types {
            if st.has_dropboxes { self.call_log.push("type->dropboxes"); }
        }
    }
    /// ED_spacetypes_keymap.
    pub fn spacetypes_keymap(&mut self) {
        self.call_log.extend(KEYMAP_REGISTRARS);
        for st in &self.space_types {
            if st.has_keymap { self.call_log.push("type->keymap"); }
        }
    }
}

/// Region draw callback entry (RegionDrawCB stand-in; handle = id).
#[derive(Clone, Debug, PartialEq)]
pub struct RegionDrawCb {
    pub id: u64, pub draw_name: &'static str,
    pub customdata: Option<String>, pub draw_type: i32,
}
#[derive(Default, Debug)]
pub struct RegionTypeStandIn { pub drawcalls: Vec<RegionDrawCb>, next_id: u64 }
impl RegionTypeStandIn {
    /// ED_region_draw_cb_activate: appends, returns handle.
    pub fn draw_cb_activate(&mut self, draw_name: &'static str,
                            customdata: Option<String>, draw_type: i32) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.drawcalls.push(RegionDrawCb { id, draw_name, customdata, draw_type });
        id
    }
    /// ED_region_draw_cb_exit: remove by handle.
    pub fn draw_cb_exit(&mut self, handle: u64) -> bool {
        if let Some(pos) = self.drawcalls.iter().position(|c| c.id == handle) {
            self.drawcalls.remove(pos); true
        } else { false }
    }
    /// Callbacks fired for a draw type, in registration order.
    pub fn callbacks_for(&self, draw_type: i32) -> Vec<&RegionDrawCb> {
        self.drawcalls.iter().filter(|c| c.draw_type == draw_type).collect()
    }
    /// ED_region_draw_cb_remove_by_type: remove all with this draw fn,
    /// invoking the free hook on their customdata; returns freed payloads.
    pub fn draw_cb_remove_by_type(&mut self, draw_name: &str) -> Vec<Option<String>> {
        let mut freed = Vec::new();
        self.drawcalls.retain(|c| {
            if c.draw_name == draw_name { freed.push(c.customdata.clone()); false } else { true }
        });
        freed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn init_order() {
        let mut r = EditorRegistry::default();
        r.space_types.push(SpaceTypeStandIn { name: "Action".into(), has_gizmos: true,
            has_operatortypes: true, has_dropboxes: true, has_keymap: true });
        r.spacetypes_init();
        assert_eq!(r.widget_unit, 20);
        assert_eq!(r.call_log[0], "ED_spacetype_outliner");
        assert_eq!(*r.call_log.last().unwrap(), "type->operatortypes");
        r.spacemacros_init(); r.spacetypes_keymap();
        assert!(r.call_log.contains(&"ED_operatormacros_action"));
        assert!(r.call_log.contains(&"transform::keymap_transform"));
    }
    #[test] fn draw_callbacks() {
        let mut art = RegionTypeStandIn::default();
        let h1 = art.draw_cb_activate("draw_a", Some("x".into()), 1);
        let _h2 = art.draw_cb_activate("draw_b", None, 2);
        let _h3 = art.draw_cb_activate("draw_a", Some("y".into()), 1);
        assert_eq!(art.callbacks_for(1).len(), 2);
        assert!(art.draw_cb_exit(h1));
        assert!(!art.draw_cb_exit(h1));
        assert_eq!(art.draw_cb_remove_by_type("draw_a"), vec![Some("y".to_string())]);
        assert_eq!(art.drawcalls.len(), 1);
    }
}
