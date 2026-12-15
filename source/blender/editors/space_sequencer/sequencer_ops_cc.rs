//! Operator registration order, keymap regions and operator macros for
//! the Video Sequencer, as data tables.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_ops.cc";
pub const ORIGINAL_LINES: u32 = 219;
pub const STATUS: &str = "written-partial: WM registry/keyconfig mutation omitted; registration order, keymap regions and macro definitions are complete data";

pub const SPACE_SEQ: u32 = 8; // DNA_space_enums.h
pub const RGN_TYPE_WINDOW: u32 = 0; // DNA_screen_types.h
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;

/// Every operator type appended by `sequencer_operatortypes`, in order.
pub const OPERATOR_TYPES: &[&str] = &[
    "SEQUENCER_OT_split",
    "SEQUENCER_OT_box_blade",
    "SEQUENCER_OT_slip",
    "SEQUENCER_OT_mute",
    "SEQUENCER_OT_unmute",
    "SEQUENCER_OT_lock",
    "SEQUENCER_OT_unlock",
    "SEQUENCER_OT_connect",
    "SEQUENCER_OT_disconnect",
    "SEQUENCER_OT_reload",
    "SEQUENCER_OT_refresh_all",
    "SEQUENCER_OT_reassign_inputs",
    "SEQUENCER_OT_swap_inputs",
    "SEQUENCER_OT_duplicate",
    "SEQUENCER_OT_delete",
    "SEQUENCER_OT_ripple_delete",
    "SEQUENCER_OT_ripple_trim",
    "SEQUENCER_OT_offset_clear",
    "SEQUENCER_OT_images_separate",
    "SEQUENCER_OT_meta_toggle",
    "SEQUENCER_OT_meta_make",
    "SEQUENCER_OT_meta_separate",
    "SEQUENCER_OT_gap_remove",
    "SEQUENCER_OT_gap_insert",
    "SEQUENCER_OT_snap",
    "SEQUENCER_OT_strip_jump",
    "SEQUENCER_OT_swap",
    "SEQUENCER_OT_swap_data",
    "SEQUENCER_OT_rendersize",
    "SEQUENCER_OT_export_subtitles",
    "SEQUENCER_OT_copy",
    "SEQUENCER_OT_paste",
    "SEQUENCER_OT_rebuild_proxy",
    "SEQUENCER_OT_enable_proxies",
    "SEQUENCER_OT_change_effect_type",
    "SEQUENCER_OT_change_path",
    "SEQUENCER_OT_change_scene",
    "SEQUENCER_OT_set_range_to_strips",
    "SEQUENCER_OT_strip_transform_clear",
    "SEQUENCER_OT_strip_transform_fit",
    "SEQUENCER_OT_strip_color_tag_set",
    "SEQUENCER_OT_cursor_set",
    "SEQUENCER_OT_scene_frame_range_update",
    "SEQUENCER_OT_retiming_reset",
    "SEQUENCER_OT_retiming_show",
    "SEQUENCER_OT_retiming_key_add",
    "SEQUENCER_OT_retiming_freeze_frame_add",
    "SEQUENCER_OT_retiming_transition_add",
    "SEQUENCER_OT_retiming_segment_speed_set",
    "SEQUENCER_OT_retiming_key_delete",
    "SEQUENCER_OT_text_cursor_move",
    "SEQUENCER_OT_text_insert",
    "SEQUENCER_OT_text_delete",
    "SEQUENCER_OT_text_line_break",
    "SEQUENCER_OT_text_select_all",
    "SEQUENCER_OT_text_deselect_all",
    "SEQUENCER_OT_text_edit_mode_toggle",
    "SEQUENCER_OT_text_cursor_set",
    "SEQUENCER_OT_text_edit_copy",
    "SEQUENCER_OT_text_edit_paste",
    "SEQUENCER_OT_text_edit_cut",
    "SEQUENCER_OT_select_all",
    "SEQUENCER_OT_select",
    "SEQUENCER_OT_select_handle",
    "SEQUENCER_OT_select_more",
    "SEQUENCER_OT_select_less",
    "SEQUENCER_OT_select_linked_pick",
    "SEQUENCER_OT_select_linked",
    "SEQUENCER_OT_select_handles",
    "SEQUENCER_OT_select_side",
    "SEQUENCER_OT_select_side_of_frame",
    "SEQUENCER_OT_select_box",
    "SEQUENCER_OT_select_lasso",
    "SEQUENCER_OT_select_circle",
    "SEQUENCER_OT_select_grouped",
    "SEQUENCER_OT_select_by_type",
    "SEQUENCER_OT_scene_strip_add",
    "SEQUENCER_OT_scene_strip_add_new",
    "SEQUENCER_OT_movieclip_strip_add",
    "SEQUENCER_OT_mask_strip_add",
    "SEQUENCER_OT_movie_strip_add",
    "SEQUENCER_OT_sound_strip_add",
    "SEQUENCER_OT_image_strip_add",
    "SEQUENCER_OT_text_strip_add",
    "SEQUENCER_OT_effect_strip_add",
    "SEQUENCER_OT_add_scene_strip_from_scene_asset",
    "SEQUENCER_OT_strip_modifier_add",
    "SEQUENCER_OT_strip_modifier_remove",
    "SEQUENCER_OT_strip_modifier_move",
    "SEQUENCER_OT_strip_modifier_copy",
    "SEQUENCER_OT_strip_modifier_duplicate",
    "SEQUENCER_OT_strip_modifier_move_to_index",
    "SEQUENCER_OT_strip_modifier_set_active",
    "SEQUENCER_OT_strip_modifier_equalizer_redefine",
    "SEQUENCER_OT_sample",
    "SEQUENCER_OT_view_all",
    "SEQUENCER_OT_view_frame",
    "SEQUENCER_OT_view_all_preview",
    "SEQUENCER_OT_view_zoom_ratio",
    "SEQUENCER_OT_view_selected",
    "SEQUENCER_OT_view_ghost_border",
    "SEQUENCER_OT_rename_channel",
];
/// Extra registration performed after the operator appends.
pub const ASSET_REGISTRATION: &str = "sequencer_strip_modifier_add_asset_register";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeymapDef { pub name: &'static str, pub space: u32, pub region: u32 }
pub const KEYMAPS: &[KeymapDef] = &[
    KeymapDef { name: "Video Sequence Editor", space: SPACE_SEQ, region: RGN_TYPE_WINDOW },
    KeymapDef { name: "Sequencer", space: SPACE_SEQ, region: RGN_TYPE_WINDOW },
    KeymapDef { name: "Preview", space: SPACE_SEQ, region: RGN_TYPE_WINDOW },
    KeymapDef { name: "Sequencer Channels", space: SPACE_SEQ, region: RGN_TYPE_WINDOW },
];
/// Modal keymap registered alongside the region keymaps.
pub const MODAL_KEYMAP: &str = "slip_modal_keymap";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacroStep { pub operator: &'static str, pub linked: Option<bool> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacroDef {
    pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub flag: u32, pub steps: &'static [MacroStep],
}
const fn step(operator: &'static str) -> MacroStep { MacroStep { operator, linked: None } }
const fn linked_step(operator: &'static str) -> MacroStep { MacroStep { operator, linked: Some(true) } }
pub const OPERATOR_MACROS: &[MacroDef] = &[
    MacroDef { idname: "SEQUENCER_OT_duplicate_move", name: "Duplicate Strips",
        description: "Duplicate selected strips and move them",
        flag: OPTYPE_UNDO | OPTYPE_REGISTER,
        steps: &[step("SEQUENCER_OT_duplicate"), step("TRANSFORM_OT_seq_slide")] },
    MacroDef { idname: "SEQUENCER_OT_duplicate_move_linked", name: "Duplicate Strips",
        description: "Duplicate selected strips, but not their data, and move them",
        flag: OPTYPE_UNDO | OPTYPE_REGISTER,
        steps: &[linked_step("SEQUENCER_OT_duplicate"), step("TRANSFORM_OT_seq_slide")] },
    MacroDef { idname: "SEQUENCER_OT_preview_duplicate_move", name: "Duplicate Strips",
        description: "Duplicate selected strips and move them",
        flag: OPTYPE_UNDO | OPTYPE_REGISTER,
        steps: &[step("SEQUENCER_OT_duplicate"), step("TRANSFORM_OT_translate")] },
    MacroDef { idname: "SEQUENCER_OT_preview_duplicate_move_linked", name: "Duplicate Strips",
        description: "Duplicate selected strips, but not their data, and move them",
        flag: OPTYPE_UNDO | OPTYPE_REGISTER,
        steps: &[linked_step("SEQUENCER_OT_duplicate"), step("TRANSFORM_OT_translate")] },
    MacroDef { idname: "SEQUENCER_OT_retiming_add_freeze_frame_slide", name: "Add Freeze Frame And Slide",
        description: "Add freeze frame and move it",
        flag: OPTYPE_UNDO | OPTYPE_REGISTER,
        steps: &[step("SEQUENCER_OT_retiming_freeze_frame_add"), step("TRANSFORM_OT_seq_slide")] },
    MacroDef { idname: "SEQUENCER_OT_retiming_add_transition_slide", name: "Add Speed Transition And Slide",
        description: "Add smooth transition between 2 retimed segments and change its duration",
        flag: OPTYPE_UNDO | OPTYPE_REGISTER,
        steps: &[step("SEQUENCER_OT_retiming_transition_add"), step("TRANSFORM_OT_seq_slide")] },
];
pub fn sequencer_operatortypes() -> &'static [&'static str] { OPERATOR_TYPES }
pub fn sequencer_keymap() -> &'static [KeymapDef] { KEYMAPS }
pub fn ed_operatormacros_sequencer() -> &'static [MacroDef] { OPERATOR_MACROS }
pub fn find_macro(idname: &str) -> Option<&'static MacroDef> {
    OPERATOR_MACROS.iter().find(|m| m.idname == idname)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registration_shape() {
        assert_eq!(OPERATOR_TYPES.first(), Some(&"SEQUENCER_OT_split"));
        assert!(OPERATOR_TYPES.contains(&"SEQUENCER_OT_rename_channel"));
        assert_eq!(KEYMAPS.len(), 4);
        assert_eq!(OPERATOR_MACROS.len(), 6);
        assert_eq!(find_macro("SEQUENCER_OT_duplicate_move_linked").unwrap().steps[0].linked, Some(true));
    }
}
