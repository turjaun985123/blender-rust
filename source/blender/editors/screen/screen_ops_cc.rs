//! Screen operators: area/region manipulation, frame/animation, cycling,
//! repeat history, and the ED_operator_* poll family. Operator definition
//! table mirrors upstream registrations; logic over stand-in types.
pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/screen_ops.cc";
pub const ORIGINAL_LINES: u32 = 8253;
pub const STATUS: &str = "written-partial: modal event loops, GPU region drawing/blending, gesture handling and live WM/BKE screen/area mutation omitted";

pub const F_INTERNAL: u32 = 1 << 3;
pub const F_BLOCKING: u32 = 1 << 4;
pub const F_UNDO_GROUPED: u32 = 1 << 5;
pub const F_DEPENDS_ON_CURSOR: u32 = 1 << 16;

#[derive(Clone, Debug)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub exec: &'static str, pub invoke: &'static str, pub modal: &'static str,
    pub cancel: &'static str, pub poll: &'static str, pub flag: u32,
    pub props: &'static [(&'static str, &'static str)],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Handle Area Action Zones", idname: "SCREEN_OT_actionzone",
        description: "Handle area action zones for mouse actions/gestures", exec: "", invoke: "actionzone_invoke",
        modal: "actionzone_modal", cancel: "actionzone_cancel", poll: "actionzone_area_poll",
        flag: F_BLOCKING | F_INTERNAL, props: &[("int", "modifier")] },
    OperatorDef { name: "Swap Areas", idname: "SCREEN_OT_area_swap",
        description: "Swap selected areas screen positions", exec: "area_swap_exec", invoke: "area_swap_invoke",
        modal: "area_swap_modal", cancel: "area_swap_cancel", poll: "screen_active_editable",
        flag: F_BLOCKING, props: &[] },
    OperatorDef { name: "Duplicate Area into New Window", idname: "SCREEN_OT_area_dupli",
        description: "Duplicate selected area into new window", exec: "area_close_exec", invoke: "area_dupli_invoke",
        modal: "", cancel: "", poll: "area_dupli_poll",
        flag: 0, props: &[] },
    OperatorDef { name: "Close Area", idname: "SCREEN_OT_area_close",
        description: "Close selected area", exec: "area_close_exec", invoke: "",
        modal: "", cancel: "", poll: "area_close_poll",
        flag: 0, props: &[] },
    OperatorDef { name: "Move Area Edges", idname: "SCREEN_OT_area_move",
        description: "Move selected area edges", exec: "area_move_exec", invoke: "area_move_invoke",
        modal: "area_move_modal", cancel: "area_move_cancel", poll: "ED_operator_screen_mainwinactive",
        flag: F_BLOCKING | F_INTERNAL, props: &[("int", "x"), ("int", "y"), ("int", "delta"), ("bool", "snap")] },
    OperatorDef { name: "Merge Area Edge", idname: "SCREEN_OT_edge_merge",
        description: "Merge aligned area edges", exec: "area_edge_merge_exec", invoke: "",
        modal: "", cancel: "", poll: "ED_operator_screenactive",
        flag: F_INTERNAL, props: &[] },
    OperatorDef { name: "Split Area", idname: "SCREEN_OT_area_split",
        description: "Split selected area into new windows", exec: "area_split_exec", invoke: "area_split_invoke",
        modal: "area_split_modal", cancel: "area_split_cancel", poll: "screen_active_editable",
        flag: F_BLOCKING | F_INTERNAL, props: &[("enum", "direction"), ("float", "factor")] },
    OperatorDef { name: "Scale Region Size", idname: "SCREEN_OT_region_scale",
        description: "Scale selected area", exec: "", invoke: "region_scale_invoke",
        modal: "region_scale_modal", cancel: "region_scale_cancel", poll: "ED_operator_areaactive",
        flag: F_BLOCKING | F_INTERNAL, props: &[] },
    OperatorDef { name: "Quad View Resize", idname: "SCREEN_OT_quadview_size",
        description: "Resize Quad View areas", exec: "", invoke: "quadview_size_invoke",
        modal: "quadview_size_modal", cancel: "quadview_size_cancel", poll: "ED_operator_areaactive",
        flag: F_BLOCKING | F_INTERNAL, props: &[] },
    OperatorDef { name: "Frame Offset", idname: "SCREEN_OT_frame_offset",
        description: "Move current frame forward/backward by a given number", exec: "frame_offset_exec", invoke: "",
        modal: "", cancel: "", poll: "operator_screenactive_norender",
        flag: F_UNDO_GROUPED, props: &[("int", "delta"), ("bool", "end")] },
    OperatorDef { name: "Jump to Endpoint", idname: "SCREEN_OT_frame_jump",
        description: "Jump to first/last frame in frame range", exec: "frame_jump_exec", invoke: "",
        modal: "", cancel: "", poll: "operator_screenactive_norender",
        flag: F_UNDO_GROUPED, props: &[("bool", "end"), ("bool", "backward")] },
    OperatorDef { name: "Jump Time by Delta", idname: "SCREEN_OT_time_jump",
        description: "Jump forward/backward by a given number of frames or seconds", exec: "frame_jump_delta_exec", invoke: "",
        modal: "", cancel: "", poll: "operator_screenactive_norender",
        flag: F_UNDO_GROUPED, props: &[("bool", "backward")] },
    OperatorDef { name: "Jump to Keyframe", idname: "SCREEN_OT_keyframe_jump",
        description: "Jump to previous/next keyframe", exec: "keyframe_jump_exec", invoke: "",
        modal: "", cancel: "", poll: "keyframe_jump_poll",
        flag: F_UNDO_GROUPED, props: &[("bool", "next")] },
    OperatorDef { name: "Jump to Marker", idname: "SCREEN_OT_marker_jump",
        description: "Jump to previous/next marker", exec: "marker_jump_exec", invoke: "",
        modal: "", cancel: "", poll: "operator_screenactive_norender",
        flag: F_UNDO_GROUPED, props: &[("bool", "next"), ("int", "delta")] },
    OperatorDef { name: "Set Screen", idname: "SCREEN_OT_screen_set",
        description: "Cycle through available screens", exec: "screen_set_exec", invoke: "",
        modal: "", cancel: "", poll: "ED_operator_screenactive",
        flag: 0, props: &[("int", "delta"), ("bool", "use_hide_panels")] },
    OperatorDef { name: "Toggle Maximize Area", idname: "SCREEN_OT_screen_full_area",
        description: "Toggle display selected area as fullscreen/maximized", exec: "screen_maximize_area_exec", invoke: "",
        modal: "", cancel: "", poll: "screen_maximize_area_poll",
        flag: 0, props: &[("bool", "use_hide_panels")] },
    OperatorDef { name: "Join Area", idname: "SCREEN_OT_area_join",
        description: "Join selected areas into new window", exec: "area_join_exec", invoke: "area_join_invoke",
        modal: "area_join_modal", cancel: "area_join_cancel", poll: "area_join_poll",
        flag: F_BLOCKING, props: &[] },
    OperatorDef { name: "Area Edge Options", idname: "SCREEN_OT_area_options",
        description: "Operations for splitting and merging", exec: "spacedata_cleanup_exec", invoke: "screen_area_options_invoke",
        modal: "", cancel: "", poll: "ED_operator_screen_mainwinactive",
        flag: F_INTERNAL, props: &[] },
    OperatorDef { name: "Clean Up Space Data", idname: "SCREEN_OT_spacedata_cleanup",
        description: "Remove unused settings for invisible editors", exec: "spacedata_cleanup_exec", invoke: "",
        modal: "", cancel: "", poll: "WM_operator_winactive",
        flag: 0, props: &[] },
    OperatorDef { name: "Repeat Last", idname: "SCREEN_OT_repeat_last",
        description: "Repeat last action", exec: "repeat_last_exec", invoke: "repeat_history_invoke",
        modal: "", cancel: "", poll: "repeat_history_poll",
        flag: 0, props: &[("int", "index")] },
    OperatorDef { name: "Repeat History", idname: "SCREEN_OT_repeat_history",
        description: "Display menu for previous actions performed", exec: "repeat_history_exec", invoke: "repeat_history_invoke",
        modal: "", cancel: "", poll: "repeat_history_poll",
        flag: 0, props: &[("int", "index")] },
    OperatorDef { name: "Redo Last", idname: "SCREEN_OT_redo_last",
        description: "Display parameters for last action performed", exec: "", invoke: "redo_last_invoke",
        modal: "", cancel: "", poll: "repeat_history_poll",
        flag: 0, props: &[] },
    OperatorDef { name: "Toggle Quad View", idname: "SCREEN_OT_region_quadview",
        description: "Split selected area into camera, front, right, and top views", exec: "region_quadview_exec", invoke: "",
        modal: "", cancel: "", poll: "ED_operator_region_view3d_active",
        flag: 0, props: &[("enum", "region_type")] },
    OperatorDef { name: "Toggle Region", idname: "SCREEN_OT_region_toggle",
        description: "Hide or unhide the region", exec: "region_toggle_exec", invoke: "",
        modal: "", cancel: "", poll: "region_toggle_poll",
        flag: 0, props: &[("enum", "region_type")] },
    OperatorDef { name: "Flip Region", idname: "SCREEN_OT_region_flip",
        description: "Toggle the region's alignment (left/right or top/bottom)", exec: "region_flip_exec", invoke: "",
        modal: "", cancel: "", poll: "region_flip_poll",
        flag: 0, props: &[] },
    OperatorDef { name: "Expand/Collapse Header Menus", idname: "SCREEN_OT_header_toggle_menus",
        description: "Expand or collapse the header pull-down menus", exec: "header_toggle_menus_exec", invoke: "",
        modal: "", cancel: "", poll: "ED_operator_areaactive",
        flag: 0, props: &[] },
    OperatorDef { name: "Region", idname: "SCREEN_OT_region_context_menu",
        description: "Display region context menu", exec: "", invoke: "screen_context_menu_invoke",
        modal: "", cancel: "", poll: "",
        flag: 0, props: &[] },
    OperatorDef { name: "Animation Step", idname: "SCREEN_OT_animation_step",
        description: "Step through animation by position", exec: "", invoke: "screen_animation_step_invoke",
        modal: "", cancel: "", poll: "operator_screenactive_norender",
        flag: 0, props: &[] },
    OperatorDef { name: "Play Animation", idname: "SCREEN_OT_animation_play",
        description: "Play animation", exec: "screen_animation_play_exec", invoke: "",
        modal: "", cancel: "", poll: "operator_screenactive_norender",
        flag: F_UNDO_GROUPED, props: &[("bool", "reverse"), ("bool", "sync")] },
    OperatorDef { name: "Pause Animation", idname: "SCREEN_OT_animation_pause",
        description: "Pause animation, stopping at the current frame", exec: "screen_animation_pause_exec", invoke: "",
        modal: "", cancel: "", poll: "ED_operator_screenactive",
        flag: F_UNDO_GROUPED, props: &[("bool", "restore_frame")] },
    OperatorDef { name: "Cancel Animation", idname: "SCREEN_OT_animation_cancel",
        description: "Cancel animation, returning to the original frame", exec: "screen_animation_cancel_exec", invoke: "WM_gesture_box_invoke",
        modal: "WM_gesture_box_modal", cancel: "WM_gesture_box_cancel", poll: "ED_operator_screenactive",
        flag: 0, props: &[("bool", "restore_frame"), ("int", "event_type")] },
    OperatorDef { name: "Box Select", idname: "SCREEN_OT_box_select",
        description: "Revert back to the original screen layout, before fullscreen area overlay", exec: "box_select_exec", invoke: "WM_gesture_box_invoke",
        modal: "WM_gesture_box_modal", cancel: "WM_gesture_box_cancel", poll: "ED_operator_areaactive",
        flag: 0, props: &[("int", "event_type")] },
    OperatorDef { name: "Back to Previous Screen", idname: "SCREEN_OT_back_to_previous",
        description: "Revert back to the original screen layout, before fullscreen area overlay", exec: "fullscreen_back_exec", invoke: "",
        modal: "", cancel: "", poll: "ED_operator_screenactive",
        flag: 0, props: &[("enum", "section")] },
    OperatorDef { name: "Open Preferences...", idname: "SCREEN_OT_userpref_show",
        description: "Edit user preferences and system settings", exec: "userpref_show_exec", invoke: "",
        modal: "", cancel: "", poll: "ED_operator_screenactive_nobackground",
        flag: 0, props: &[("enum", "section"), ("string", "section")] },
    OperatorDef { name: "Open Project Settings...", idname: "SCREEN_OT_project_settings_show",
        description: "Create and manage projects", exec: "project_settings_show_exec", invoke: "",
        modal: "", cancel: "", poll: "ED_operator_screenactive_nobackground",
        flag: 0, props: &[("string", "section")] },
    OperatorDef { name: "Show Drivers Editor", idname: "SCREEN_OT_drivers_editor_show",
        description: "Show drivers editor in a separate window", exec: "drivers_editor_show_exec", invoke: "",
        modal: "", cancel: "", poll: "ED_operator_screenactive_nobackground",
        flag: 0, props: &[] },
    OperatorDef { name: "Show Info Log", idname: "SCREEN_OT_info_log_show",
        description: "Show info log in a separate window", exec: "info_log_show_exec", invoke: "",
        modal: "", cancel: "", poll: "ED_operator_screenactive_nobackground",
        flag: 0, props: &[] },
    OperatorDef { name: "New Screen", idname: "SCREEN_OT_new",
        description: "Add a new screen", exec: "screen_new_exec", invoke: "",
        modal: "", cancel: "", poll: "WM_operator_winactive",
        flag: 0, props: &[] },
    OperatorDef { name: "Delete Screen", idname: "SCREEN_OT_delete",
        description: "Delete active screen", exec: "screen_delete_exec", invoke: "",
        modal: "", cancel: "", poll: "",
        flag: 0, props: &[] },
    OperatorDef { name: "Region Alpha", idname: "SCREEN_OT_region_blend",
        description: "Blend in and out overlapping region", exec: "space_type_set_or_cycle_exec", invoke: "region_blend_invoke",
        modal: "", cancel: "", poll: "space_type_set_or_cycle_poll",
        flag: F_INTERNAL, props: &[("enum", "space_type")] },
    OperatorDef { name: "Cycle Space Type Set", idname: "SCREEN_OT_space_type_set_or_cycle",
        description: "Set the space type or cycle subtype", exec: "space_type_set_or_cycle_exec", invoke: "space_context_cycle_invoke",
        modal: "", cancel: "", poll: "space_type_set_or_cycle_poll",
        flag: 0, props: &[("enum", "space_type")] },
    OperatorDef { name: "Cycle Space Context", idname: "SCREEN_OT_space_context_cycle",
        description: "Cycle through the editor context by activating the next/previous one", exec: "", invoke: "space_context_cycle_invoke",
        modal: "", cancel: "", poll: "space_context_cycle_poll",
        flag: 0, props: &[("enum", "direction"), ("enum", "direction")] },
    OperatorDef { name: "Cycle Workspace", idname: "SCREEN_OT_workspace_cycle",
        description: "Cycle through workspaces", exec: "", invoke: "space_workspace_cycle_invoke",
        modal: "", cancel: "", poll: "ED_operator_screenactive",
        flag: 0, props: &[("enum", "direction")] },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled, RunningModal, Interface, PassThrough }

/// Context stand-in for poll predicates (ED_operator_* family).
#[derive(Clone, Debug, Default)]
pub struct PollContext {
    pub has_window: bool, pub has_screen: bool, pub has_scene: bool,
    pub scene_editable: bool, pub background: bool, pub rendering: bool,
    pub main_window: bool,
    pub space_type: Option<&'static str>, pub region_type: Option<&'static str>,
    pub object_mode: bool, pub has_active_object: bool, pub object_editable: bool,
    pub object_local: bool, pub object_type: Option<&'static str>,
    pub edit_object_type: Option<&'static str>, pub pose_object: bool,
    pub sequencer_scene: bool,
}
pub fn ed_operator_regionactive(c: &PollContext) -> bool { c.region_type.is_some() }
pub fn ed_operator_areaactive(c: &PollContext) -> bool { c.space_type.is_some() }
pub fn ed_operator_screenactive(c: &PollContext) -> bool { c.has_screen }
pub fn ed_operator_active_screen_and_scene(c: &PollContext) -> bool { c.has_screen && c.has_scene }
pub fn ed_operator_screenactive_nobackground(c: &PollContext) -> bool { c.has_screen && !c.background }
pub fn operator_screenactive_norender(c: &PollContext) -> bool { c.has_screen && !c.rendering }
pub fn ed_operator_screen_mainwinactive(c: &PollContext) -> bool { c.has_screen && c.main_window }
pub fn ed_operator_scene(c: &PollContext) -> bool { c.has_scene }
pub fn ed_operator_scene_editable(c: &PollContext) -> bool { c.has_scene && c.scene_editable }
pub fn ed_operator_sequencer_scene(c: &PollContext) -> bool { c.sequencer_scene }
pub fn ed_operator_sequencer_scene_editable(c: &PollContext) -> bool { c.sequencer_scene && c.scene_editable }
pub fn ed_operator_objectmode(c: &PollContext) -> bool { c.object_mode }
fn space_is(c: &PollContext, s: &str) -> bool { c.space_type == Some(s) }
fn region_is(c: &PollContext, r: &str) -> bool { c.region_type == Some(r) }
pub fn ed_operator_view3d_active(c: &PollContext) -> bool { space_is(c, "VIEW_3D") }
pub fn ed_operator_region_view3d_active(c: &PollContext) -> bool { space_is(c,"VIEW_3D") && region_is(c,"WINDOW") }
pub fn ed_operator_region_gizmo_active(c: &PollContext) -> bool { region_is(c,"WINDOW") && c.space_type.is_some() }
pub fn ed_operator_animview_active(c: &PollContext) -> bool {
    matches!(c.space_type, Some("DOPESHEET_EDITOR")|Some("GRAPH_EDITOR")|Some("NLA_EDITOR")|Some("SEQUENCE_EDITOR"))
}
pub fn ed_operator_region_animview_active(c: &PollContext) -> bool { ed_operator_animview_active(c) && region_is(c,"WINDOW") }
pub fn ed_operator_outliner_active(c: &PollContext) -> bool { space_is(c,"OUTLINER") }
pub fn ed_operator_region_outliner_active(c: &PollContext) -> bool { space_is(c,"OUTLINER") && region_is(c,"WINDOW") }
pub fn ed_operator_outliner_active_no_editobject(c: &PollContext) -> bool {
    ed_operator_outliner_active(c) && c.edit_object_type.is_none()
}
pub fn ed_operator_file_active(c: &PollContext) -> bool { space_is(c,"FILE_BROWSER") }
pub fn ed_operator_region_file_active(c: &PollContext) -> bool { space_is(c,"FILE_BROWSER") && region_is(c,"WINDOW") }
pub fn ed_operator_asset_browsing_active(c: &PollContext) -> bool { space_is(c,"FILE_BROWSER") }
pub fn ed_operator_spreadsheet_active(c: &PollContext) -> bool { space_is(c,"SPREADSHEET") }
pub fn ed_operator_action_active(c: &PollContext) -> bool { space_is(c,"DOPESHEET_EDITOR") }
pub fn ed_operator_region_action_active(c: &PollContext) -> bool { space_is(c,"DOPESHEET_EDITOR") && region_is(c,"WINDOW") }
pub fn ed_operator_buttons_active(c: &PollContext) -> bool { space_is(c,"PROPERTIES") }
pub fn ed_operator_preferences_active(c: &PollContext) -> bool { space_is(c,"PREFERENCES") }
pub fn ed_operator_node_active(c: &PollContext) -> bool { space_is(c,"NODE_EDITOR") }
pub fn ed_operator_node_editable(c: &PollContext) -> bool { space_is(c,"NODE_EDITOR") && c.scene_editable }
pub fn ed_operator_graphedit_active(c: &PollContext) -> bool { space_is(c,"GRAPH_EDITOR") }
pub fn ed_operator_region_graphedit_active(c: &PollContext) -> bool { space_is(c,"GRAPH_EDITOR") && region_is(c,"WINDOW") }
pub fn ed_operator_sequencer_active(c: &PollContext) -> bool { space_is(c,"SEQUENCE_EDITOR") }
pub fn ed_operator_sequencer_active_editable(c: &PollContext) -> bool { space_is(c,"SEQUENCE_EDITOR") && c.scene_editable }
pub fn ed_operator_image_active(c: &PollContext) -> bool { space_is(c,"IMAGE_EDITOR") }
pub fn ed_operator_nla_active(c: &PollContext) -> bool { space_is(c,"NLA_EDITOR") }
pub fn ed_operator_region_nla_active(c: &PollContext) -> bool { space_is(c,"NLA_EDITOR") && region_is(c,"WINDOW") }
pub fn ed_operator_info_active(c: &PollContext) -> bool { space_is(c,"INFO") }
pub fn ed_operator_region_info_active(c: &PollContext) -> bool { space_is(c,"INFO") && region_is(c,"WINDOW") }
pub fn ed_operator_console_active(c: &PollContext) -> bool { space_is(c,"CONSOLE") }
pub fn ed_operator_object_active(c: &PollContext) -> bool { c.has_active_object }
pub fn ed_operator_object_active_only(c: &PollContext) -> bool { c.has_active_object }
pub fn ed_operator_object_active_objectmode(c: &PollContext) -> bool { c.has_active_object && c.object_mode }
pub fn ed_operator_object_active_editable(c: &PollContext) -> bool { c.has_active_object && c.object_editable }
pub fn ed_operator_object_active_local_editable(c: &PollContext) -> bool {
    c.has_active_object && c.object_editable && c.object_local
}
pub fn ed_operator_object_active_editable_mesh(c: &PollContext) -> bool {
    ed_operator_object_active_editable(c) && c.object_type == Some("MESH")
}
pub fn ed_operator_object_active_editable_font(c: &PollContext) -> bool {
    ed_operator_object_active_editable(c) && c.object_type == Some("FONT")
}
pub fn ed_operator_editable_mesh(c: &PollContext) -> bool { c.object_type == Some("MESH") && c.object_editable }
fn edit_type(c: &PollContext, t: &str) -> bool { c.edit_object_type == Some(t) }
pub fn ed_operator_editmesh(c: &PollContext) -> bool { edit_type(c,"MESH") }
pub fn ed_operator_editmesh_view3d(c: &PollContext) -> bool { edit_type(c,"MESH") && space_is(c,"VIEW_3D") }
pub fn ed_operator_editmesh_region_view3d(c: &PollContext) -> bool { edit_type(c,"MESH") && ed_operator_region_view3d_active(c) }
pub fn ed_operator_editarmature(c: &PollContext) -> bool { edit_type(c,"ARMATURE") }
pub fn ed_operator_posemode(c: &PollContext) -> bool { c.pose_object }
pub fn ed_operator_posemode_exclusive(c: &PollContext) -> bool { c.pose_object && c.edit_object_type.is_none() }
pub fn ed_operator_uvedit(c: &PollContext) -> bool { edit_type(c,"MESH") && space_is(c,"IMAGE_EDITOR") }
pub fn ed_operator_uvmap(c: &PollContext) -> bool { c.object_type == Some("MESH") }
pub fn ed_operator_editcurve(c: &PollContext) -> bool { edit_type(c,"CURVE") }
pub fn ed_operator_editcurve_3d(c: &PollContext) -> bool { edit_type(c,"CURVE") && space_is(c,"VIEW_3D") }
pub fn ed_operator_editsurf(c: &PollContext) -> bool { edit_type(c,"SURFACE") }
pub fn ed_operator_editfont(c: &PollContext) -> bool { edit_type(c,"FONT") }
pub fn ed_operator_editlattice(c: &PollContext) -> bool { edit_type(c,"LATTICE") }
pub fn ed_operator_editmetaball(c: &PollContext) -> bool { edit_type(c,"META") }
pub fn ed_operator_editgreasepencil(c: &PollContext) -> bool { edit_type(c,"GREASE_PENCIL") }
pub fn ed_operator_sculpt_mode(c: &PollContext) -> bool { c.object_type == Some("MESH") && !c.object_mode && c.edit_object_type.is_none() }
pub fn ed_operator_vertexpaint_mode(c: &PollContext) -> bool { c.object_type == Some("MESH") && !c.object_mode }
pub fn ed_operator_weightpaint_mode(c: &PollContext) -> bool { ed_operator_vertexpaint_mode(c) }
pub fn ed_operator_imagepaint_mode(c: &PollContext) -> bool { ed_operator_vertexpaint_mode(c) }
pub fn ed_operator_particle_mode(c: &PollContext) -> bool { c.has_active_object && !c.object_mode }

/// Poll messages for object-mode family (ED_operator_objectmode_poll_msg).
pub fn objectmode_poll_message(c: &PollContext) -> Option<&'static str> {
    if c.object_mode { None } else { Some("Object Mode only") }
}

/// ---- Area geometry (split/join/swap/move/close) ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
impl Rect {
    pub fn x_max(&self) -> i32 { self.x + self.w }
    pub fn y_max(&self) -> i32 { self.y + self.h }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x_max() && y >= self.y && y < self.y_max()
    }
    pub fn area(&self) -> i64 { self.w as i64 * self.h as i64 }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitDirection { Horizontal, Vertical } // SCREEN_AXIS_H / V
impl SplitDirection {
    pub fn identifier(&self) -> &'static str {
        match self { Self::Horizontal => "HORIZONTAL", Self::Vertical => "VERTICAL" }
    }
}
/// area_split: factor in (0,1); minimum area size enforced upstream by
/// clamping the split position so both sides keep >= min_size.
pub fn area_split(rect: Rect, dir: SplitDirection, factor: f32, min_size: i32) -> Option<(Rect, Rect)> {
    let f = factor.clamp(0.0, 1.0);
    match dir {
        SplitDirection::Vertical => {
            if rect.w < min_size * 2 { return None; }
            let cut = ((rect.w as f32 * f) as i32).clamp(min_size, rect.w - min_size);
            Some((Rect { w: cut, ..rect }, Rect { x: rect.x + cut, w: rect.w - cut, ..rect }))
        }
        SplitDirection::Horizontal => {
            if rect.h < min_size * 2 { return None; }
            let cut = ((rect.h as f32 * f) as i32).clamp(min_size, rect.h - min_size);
            Some((Rect { h: cut, ..rect }, Rect { y: rect.y + cut, h: rect.h - cut, ..rect }))
        }
    }
}
/// area_join: joinable iff sharing a full edge (aligned) — union rect.
pub fn area_join(a: Rect, b: Rect) -> Option<Rect> {
    if a.y == b.y && a.h == b.h && (a.x_max() == b.x || b.x_max() == a.x) {
        Some(Rect { x: a.x.min(b.x), y: a.y, w: a.w + b.w, h: a.h })
    } else if a.x == b.x && a.w == b.w && (a.y_max() == b.y || b.y_max() == a.y) {
        Some(Rect { x: a.x, y: a.y.min(b.y), w: a.w, h: a.h + b.h })
    } else { None }
}
pub fn areas_joinable(a: Rect, b: Rect) -> bool { area_join(a, b).is_some() }
/// area_swap: exchange rects (contents move, geometry stays).
pub fn area_swap<T>(areas: &mut [T], i: usize, j: usize) -> bool {
    if i >= areas.len() || j >= areas.len() || i == j { return false; }
    areas.swap(i, j); true
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AreaMoveSnap { None, SnapOn, SnapOff }
/// area_move: move shared edge by delta, clamped so neither side < min.
pub fn area_move_edge(a: Rect, b: Rect, delta: i32, min_size: i32, snap: bool, snap_step: i32) -> Option<(Rect, Rect)> {
    let mut d = delta;
    if snap && snap_step > 0 { d = (d as f32 / snap_step as f32).round() as i32 * snap_step; }
    // Vertical shared edge: a left of b.
    if a.x_max() == b.x && a.y == b.y && a.h == b.h {
        let d = d.clamp(min_size - a.w, b.w - min_size);
        return Some((Rect { w: a.w + d, ..a }, Rect { x: b.x + d, w: b.w - d, ..b }));
    }
    if a.y_max() == b.y && a.x == b.x && a.w == b.w {
        let d = d.clamp(min_size - a.h, b.h - min_size);
        return Some((Rect { h: a.h + d, ..a }, Rect { y: b.y + d, h: b.h - d, ..b }));
    }
    None
}
/// area_close poll: cannot close the last area.
pub fn area_close_poll(area_count: usize) -> bool { area_count > 1 }
/// Action zones: corners/edges of an area trigger split/join/swap gestures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionZone { None, TopLeft, TopRight, BottomLeft, BottomRight, LeftEdge, RightEdge, TopEdge, BottomEdge }
pub fn action_zone_at(rect: Rect, x: i32, y: i32, margin: i32) -> ActionZone {
    if !rect.contains(x, y) { return ActionZone::None; }
    let (l, r) = (x - rect.x < margin, rect.x_max() - 1 - x < margin);
    let (b, t) = (y - rect.y < margin, rect.y_max() - 1 - y < margin);
    if l && t { ActionZone::TopLeft }
    else if r && t { ActionZone::TopRight }
    else if l && b { ActionZone::BottomLeft }
    else if r && b { ActionZone::BottomRight }
    else if l { ActionZone::LeftEdge }
    else if r { ActionZone::RightEdge }
    else if t { ActionZone::TopEdge }
    else if b { ActionZone::BottomEdge }
    else { ActionZone::None }
}

/// ---- Regions ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionAlign { Left, Right, Top, Bottom }
pub fn region_flip(align: RegionAlign) -> RegionAlign {
    match align { RegionAlign::Left => RegionAlign::Right, RegionAlign::Right => RegionAlign::Left,
                  RegionAlign::Top => RegionAlign::Bottom, RegionAlign::Bottom => RegionAlign::Top }
}
/// region_blend alpha animation: fade toward target by step, clamp 0..=1.
pub fn region_blend_step(alpha: f32, target: f32, step: f32) -> f32 {
    if alpha < target { (alpha + step).min(target) } else { (alpha - step).max(target) }
        .clamp(0.0, 1.0)
}
/// region_scale: scale region size by factor, clamped to [min, max].
pub fn region_scale(size: i32, factor: f32, min: i32, max: i32) -> i32 {
    ((size as f32 * factor) as i32).clamp(min, max)
}
/// Quad view: split rect into 4 quadrants (camera/front/right/top) with
/// centre at (cx, cy) fractions.
pub fn quadview_rects(rect: Rect, cx: f32, cy: f32) -> [Rect; 4] {
    let mx = rect.x + (rect.w as f32 * cx.clamp(0.05, 0.95)) as i32;
    let my = rect.y + (rect.h as f32 * cy.clamp(0.05, 0.95)) as i32;
    [
        Rect { x: rect.x, y: my, w: mx - rect.x, h: rect.y_max() - my },       // top-left
        Rect { x: mx, y: my, w: rect.x_max() - mx, h: rect.y_max() - my },     // top-right
        Rect { x: rect.x, y: rect.y, w: mx - rect.x, h: my - rect.y },         // bottom-left
        Rect { x: mx, y: rect.y, w: rect.x_max() - mx, h: my - rect.y },      // bottom-right
    ]
}

/// ---- Frame / animation operators ----
#[derive(Clone, Copy, Debug)]
pub struct FrameRange { pub start: i32, pub end: i32, pub current: i32 }
pub fn frame_offset(r: FrameRange, delta: i32) -> i32 { r.current + delta }
pub fn frame_jump(r: FrameRange, end: bool) -> i32 { if end { r.end } else { r.start } }
/// time_jump: delta frames, or seconds*fps when sync-to-seconds behaviour.
pub fn time_jump(r: FrameRange, delta: i32, fps: f32, use_seconds: bool) -> i32 {
    if use_seconds { r.current + (delta as f32 * fps).round() as i32 }
    else { r.current + delta }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchDirection { Next, Prev }
/// keyframe/marker jump: nearest key strictly after/before current;
/// wraps only if requested by caller via repeated search (upstream stops).
pub fn jump_to_key(keys: &[i32], current: i32, dir: SearchDirection) -> Option<i32> {
    match dir {
        SearchDirection::Next => keys.iter().copied().filter(|&k| k > current).min(),
        SearchDirection::Prev => keys.iter().copied().filter(|&k| k < current).max(),
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct AnimationPlayback { pub playing: bool, pub reverse: bool, pub start_frame: i32 }
impl AnimationPlayback {
    pub fn play(&mut self, current: i32, reverse: bool) {
        self.playing = true; self.reverse = reverse; self.start_frame = current;
    }
    /// animation_cancel returns to original frame; pause stays.
    pub fn cancel(&mut self) -> i32 { self.playing = false; self.start_frame }
    pub fn pause(&mut self, current: i32) -> i32 { self.playing = false; current }
    /// Advance one step, looping within range when sync/loop enabled.
    pub fn step(&self, r: FrameRange, loop_playback: bool) -> i32 {
        let next = r.current + if self.reverse { -1 } else { 1 };
        if loop_playback {
            if next > r.end { r.start } else if next < r.start { r.end } else { next }
        } else { next.clamp(r.start, r.end) }
    }
}

/// ---- Screen / space cycling ----
pub fn cycle_index(current: usize, count: usize, reverse: bool) -> Option<usize> {
    if count == 0 { return None; }
    Some(if reverse { (current + count - 1) % count } else { (current + 1) % count })
}
/// screen_set by index prop; out-of-range cancels.
pub fn screen_set_index(index: i32, count: usize) -> Option<usize> {
    if index >= 0 && (index as usize) < count { Some(index as usize) } else { None }
}
/// Maximize/full-area toggle state.
#[derive(Clone, Copy, Debug, Default)]
pub struct FullAreaState { pub is_fullscreen: bool, pub use_hide_panels: bool }
impl FullAreaState {
    pub fn toggle(&mut self, use_hide_panels: bool) -> bool {
        self.is_fullscreen = !self.is_fullscreen;
        self.use_hide_panels = use_hide_panels && self.is_fullscreen;
        self.is_fullscreen
    }
}

/// ---- Repeat history ----
#[derive(Clone, Debug, Default)]
pub struct RepeatHistory { pub entries: Vec<String>, pub max_entries: usize }
impl RepeatHistory {
    pub fn new(max_entries: usize) -> Self { Self { entries: Vec::new(), max_entries } }
    pub fn push(&mut self, idname: &str) {
        self.entries.push(idname.to_string());
        while self.entries.len() > self.max_entries && !self.entries.is_empty() {
            self.entries.remove(0);
        }
    }
    pub fn last(&self) -> Option<&str> { self.entries.last().map(|s| s.as_str()) }
    pub fn repeat_last_poll(&self) -> bool { !self.entries.is_empty() }
    /// repeat_history exec by index from most recent (0 = last).
    pub fn by_index(&self, index: usize) -> Option<&str> {
        self.entries.iter().rev().nth(index).map(|s| s.as_str())
    }
}

/// Box select gesture rect normalisation.
pub fn box_select_rect(x1: i32, y1: i32, x2: i32, y2: i32) -> Rect {
    Rect { x: x1.min(x2), y: y1.min(y2), w: (x2 - x1).abs(), h: (y2 - y1).abs() }
}
/// Header menus expand/collapse toggle.
pub fn header_toggle_menus(collapsed: bool) -> bool { !collapsed }
/// Spacedata cleanup: keep only space types currently visible.
pub fn spacedata_cleanup<'a>(stored: &[&'a str], visible: &[&str]) -> Vec<&'a str> {
    stored.iter().copied().filter(|s| visible.contains(s)).collect()
}
/// Preferences section prop validation (userpref_show).
pub const USERPREF_SECTIONS: &[&str] = &[
    "INTERFACE", "EDITING", "ANIMATION", "ADDONS", "INPUT", "NAVIGATION",
    "KEYMAP", "SYSTEM", "SAVE_LOAD", "FILE_PATHS", "EXPERIMENTAL",
];
pub fn userpref_section_valid(section: &str) -> bool {
    section.is_empty() || USERPREF_SECTIONS.contains(&section)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn operator_table_complete() {
        assert!(OPERATORS.len() >= 40);
        let mut ids: Vec<&str> = OPERATORS.iter().map(|o| o.idname).collect();
        ids.sort_unstable(); let n = ids.len(); ids.dedup();
        assert_eq!(ids.len(), n);
        assert!(OPERATORS.iter().all(|o| o.idname.starts_with("SCREEN_OT_")));
        assert!(OPERATORS.iter().any(|o| o.idname == "SCREEN_OT_animation_play"));
    }
    #[test] fn polls() {
        let mut c = PollContext { has_screen: true, space_type: Some("VIEW_3D"),
            region_type: Some("WINDOW"), ..Default::default() };
        assert!(ed_operator_screenactive(&c));
        assert!(ed_operator_region_view3d_active(&c));
        assert!(!operator_screenactive_norender(&PollContext { rendering: true, ..c.clone() }));
        c.edit_object_type = Some("MESH");
        assert!(ed_operator_editmesh_region_view3d(&c));
        assert_eq!(objectmode_poll_message(&c), Some("Object Mode only"));
    }
    #[test] fn split_join_move() {
        let r = Rect { x: 0, y: 0, w: 100, h: 50 };
        let (a, b) = area_split(r, SplitDirection::Vertical, 0.5, 10).unwrap();
        assert_eq!(a.w + b.w, 100);
        assert_eq!(area_join(a, b), Some(r));
        assert!(area_split(r, SplitDirection::Vertical, 0.01, 10).unwrap().0.w >= 10);
        let (a2, b2) = area_move_edge(a, b, 10, 10, false, 1).unwrap();
        assert_eq!(a2.w, a.w + 10); assert_eq!(b2.w, b.w - 10);
        let (a3, _) = area_move_edge(a, b, 13, 10, true, 5).unwrap();
        assert_eq!(a3.w, a.w + 15);
        assert!(!areas_joinable(a, Rect { x: 0, y: 60, w: 50, h: 10 }));
        assert!(!area_close_poll(1) && area_close_poll(2));
    }
    #[test] fn zones_regions_quad() {
        let r = Rect { x: 0, y: 0, w: 100, h: 100 };
        assert_eq!(action_zone_at(r, 2, 98, 8), ActionZone::TopLeft);
        assert_eq!(action_zone_at(r, 50, 50, 8), ActionZone::None);
        assert_eq!(region_flip(RegionAlign::Left), RegionAlign::Right);
        assert_eq!(region_blend_step(0.9, 1.0, 0.2), 1.0);
        assert_eq!(region_scale(100, 2.0, 10, 150), 150);
        let q = quadview_rects(r, 0.5, 0.5);
        assert_eq!(q.iter().map(|x| x.area()).sum::<i64>(), r.area());
    }
    #[test] fn frames_and_playback() {
        let r = FrameRange { start: 1, end: 250, current: 10 };
        assert_eq!(frame_offset(r, 5), 15);
        assert_eq!(frame_jump(r, true), 250);
        assert_eq!(time_jump(r, 2, 24.0, true), 58);
        assert_eq!(jump_to_key(&[1, 10, 20], 10, SearchDirection::Next), Some(20));
        assert_eq!(jump_to_key(&[1, 10, 20], 10, SearchDirection::Prev), Some(1));
        assert_eq!(jump_to_key(&[1], 10, SearchDirection::Next), None);
        let mut p = AnimationPlayback::default(); p.play(10, false);
        assert_eq!(p.step(FrameRange { current: 250, ..r }, true), 1);
        assert_eq!(p.cancel(), 10);
    }
    #[test] fn cycling_history_misc() {
        assert_eq!(cycle_index(2, 3, false), Some(0));
        assert_eq!(cycle_index(0, 3, true), Some(2));
        assert_eq!(screen_set_index(5, 3), None);
        let mut h = RepeatHistory::new(2);
        h.push("A"); h.push("B"); h.push("C");
        assert_eq!(h.last(), Some("C")); assert_eq!(h.by_index(1), Some("B"));
        assert_eq!(box_select_rect(10, 10, 0, 0), Rect { x: 0, y: 0, w: 10, h: 10 });
        assert_eq!(spacedata_cleanup(&["VIEW_3D", "IMAGE_EDITOR"], &["VIEW_3D"]), vec!["VIEW_3D"]);
        assert!(userpref_section_valid("ADDONS") && !userpref_section_valid("NOPE"));
        let mut f = FullAreaState::default();
        assert!(f.toggle(true) && f.use_hide_panels);
        assert!(!f.toggle(true) && !f.use_hide_panels);
    }
}
