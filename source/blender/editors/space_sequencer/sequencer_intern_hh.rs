//! Internal sequencer declarations: draw-context records, poll/helper
//! signatures as data, and the full operator declaration list.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_intern.hh";
pub const ORIGINAL_LINES: u32 = 489;
pub const STATUS: &str = "written-partial: C++ forward-declared DNA/WM types represented by id stand-ins; context records, helper catalogue and operator declarations complete";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IdRef(pub u64);
pub type ARegion = IdRef;
pub type ARegionType = IdRef;
pub type BContext = IdRef;
pub type Scene = IdRef;
pub type ScrArea = IdRef;
pub type SpaceSeq = IdRef;
pub type Strip = IdRef;
pub type StripElem = IdRef;
pub type View2D = IdRef;
pub type Editing = IdRef;
pub type MenuType = IdRef;
pub type SeqRetimingKey = IdRef;
pub type SeqTimelineChannel = IdRef;
pub type WmEvent = IdRef;
pub type WmKeyConfig = IdRef;
pub type WmOperator = IdRef;
pub type WmOperatorType = IdRef;
pub type WmGizmoGroupType = IdRef;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl Rctf {
    pub fn size_x(&self) -> f32 { self.xmax - self.xmin }
    pub fn size_y(&self) -> f32 { self.ymax - self.ymin }
}
/// seq::Side values are owned by the sequencer module; order kept here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side { Left, Right, Mouse, Both, NoChange }

#[derive(Clone, Debug, Default)]
pub struct SpaceSeqRuntime {
    pub rename_channel_index: i32,
    pub timeline_clamp_custom_range: f32,
    pub scopes_last_frame: i32,
    pub has_assets_for_menu: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SeqChannelDrawContext {
    pub context: BContext, pub area: ScrArea, pub region: ARegion,
    pub timeline_region: ARegion, pub scene: Scene, pub editing: Editing,
    pub seqbase_len: usize, pub channels_len: usize,
    pub draw_offset: f32, pub channel_height: f32, pub scale: f32,
}
#[derive(Clone, Debug, Default)]
pub struct StripDrawContext {
    pub strip: Strip,
    pub has_curve: bool,
    pub content_start: f32, pub content_end: f32, pub bottom: f32, pub top: f32,
    pub left_handle: f32, pub right_handle: f32,
    pub strip_content_top: f32, pub handle_width: f32, pub strip_length: f32,
    pub can_draw_text_overlay: bool, pub can_draw_retiming_overlay: bool,
    pub can_draw_strip_content: bool, pub strip_is_too_small: bool,
    pub is_active_strip: bool, pub is_single_image: bool,
    pub show_strip_color_tag: bool, pub missing_data_block: bool,
    pub missing_media: bool, pub is_connected: bool, pub is_muted: bool,
    pub has_retiming: bool,
}
impl StripDrawContext {
    pub fn refresh_too_small(&mut self) {
        self.strip_is_too_small = !self.can_draw_text_overlay && !self.can_draw_strip_content;
    }
}
#[derive(Clone, Debug, Default)]
pub struct TimelineDrawContext {
    pub context: BContext, pub region: ARegion, pub scene: Scene,
    pub space_seq: SpaceSeq, pub editing: Editing, pub channels_len: usize,
    pub has_viewport: bool, pub has_framebuffer_overlay: bool,
    pub pixelx: f32, pub pixely: f32,
    pub retiming_selection: Vec<(SeqRetimingKey, Strip)>,
    pub has_quads_batch: bool,
}
/// Handle draw size: 5px for large strips, a quarter strip for small.
pub fn strip_handle_draw_size_get(strip_length_frames: f32, pixelx: f32) -> f32 {
    (5.0 * pixelx).min(strip_length_frames * 0.25)
}
pub fn strip_is_too_small_for_retiming(strip_length_frames: f32, pixelx: f32) -> bool {
    strip_length_frames < 16.0 * pixelx
}

/// Non-operator helper declarations grouped by defining file.
pub const HELPER_DECLARATIONS: &[(&str, &str)] = &[
    ("sequencer_timeline_draw.cc", "draw_timeline_seq"),
    ("sequencer_timeline_draw.cc", "sequencer_scrubbing_region_draw"),
    ("sequencer_timeline_draw.cc", "draw_timeline_seq_display"),
    ("sequencer_timeline_draw.cc", "sequencer_blade_handlers_add"),
    ("sequencer_timeline_draw.cc", "sequencer_blade_tooltip_show"),
    ("sequencer_timeline_draw.cc", "SEQUENCER_GGT_blade"),
    ("sequencer_timeline_draw.cc", "sequencer_visible_strips_get"),
    ("sequencer_preview_draw.cc", "sequencer_preview_region_draw"),
    ("sequencer_preview_draw.cc", "sequencer_special_update_set"),
    ("sequencer_preview_draw.cc", "sequencer_ibuf_get"),
    ("sequencer_thumbnails.cc", "draw_strip_thumbnails"),
    ("sequencer_channels_draw.cc", "draw_channels"),
    ("sequencer_channels_draw.cc", "channel_draw_context_init"),
    ("sequencer_edit.cc", "slip_modal_keymap"),
    ("sequencer_edit.cc", "strip_effect_get_new_inputs"),
    ("sequencer_edit.cc", "effect_inputs_validate"),
    ("sequencer_edit.cc", "all_strips_from_context"),
    ("sequencer_edit.cc", "split_only_selected_get"),
    ("sequencer_edit.cc", "box_blade_rect_get"),
    ("sequencer_select.cc", "strip_bounds_get"),
    ("sequencer_select.cc", "find_neighboring_strip"),
    ("sequencer_select.cc", "strip_point_image_isect"),
    ("sequencer_select.cc", "sequencer_select_do_updates"),
    ("sequencer_select.cc", "strip_under_mouse_get"),
    ("sequencer_add.cc", "frame_filename_set"),
    ("sequencer_drag_drop.cc", "sequencer_dropboxes"),
    ("sequencer_ops.cc", "sequencer_operatortypes"),
    ("sequencer_ops.cc", "sequencer_keymap"),
    ("sequencer_buttons.cc", "sequencer_buttons_register"),
    ("sequencer_view.cc", "SEQ_get_timeline_region_padding"),
    ("sequencer_view.cc", "SEQ_add_timeline_region_padding"),
    ("sequencer_view.cc", "SEQ_view_frame_fit"),
    ("sequencer_preview.cc", "sequencer_preview_add_sound"),
    ("sequencer_retiming.cc", "retiming_mouseover_key_get"),
    ("sequencer_retiming.cc", "is_mouse_over_retiming_keys_box"),
    ("sequencer_retiming.cc", "try_to_realize_fake_keys"),
    ("sequencer_retiming.cc", "sequencer_retiming_key_select_exec"),
    ("sequencer_retiming.cc", "sequencer_select_exec"),
    ("sequencer_retiming.cc", "sequencer_retiming_select_all_exec"),
    ("sequencer_retiming.cc", "sequencer_retiming_box_select_exec"),
    ("sequencer_retiming_draw.cc", "sequencer_retiming_draw_segments"),
    ("sequencer_retiming_draw.cc", "sequencer_retiming_keys_draw"),
    ("sequencer_retiming_draw.cc", "sequencer_retiming_speed_labels_draw"),
    ("sequencer_retiming_draw.cc", "strip_retiming_keys_box_get"),
    ("sequencer_retiming_draw.cc", "retiming_overlay_enabled"),
    ("sequencer_text_edit.cc", "sequencer_text_editing_active_poll"),
    ("sequencer_text_edit.cc", "sequencer_text_editing_cursor_strip_get"),
    ("sequencer_text_edit.cc", "sequencer_text_editing_cursor_region_xy_get"),
    ("sequencer_text_edit.cc", "strip_text_cursor_offset_to_position"),
    ("sequencer_text_edit.cc", "strip_text_selection_range_get"),
    ("sequencer_clipboard.cc", "sequencer_clipboard_copy_exec"),
    ("sequencer_clipboard.cc", "sequencer_clipboard_paste_exec"),
    ("sequencer_clipboard.cc", "sequencer_clipboard_paste_invoke"),
    ("sequencer_add_menu_scene_assets.cc", "add_catalog_assets_menu_type"),
    ("sequencer_add_menu_scene_assets.cc", "add_unassigned_assets_menu_type"),
    ("sequencer_add_menu_scene_assets.cc", "add_scene_menu_type"),
    ("sequencer_add_modifier_assets.cc", "sequencer_strip_modifier_add_asset_register"),
];
pub const POLL_DECLARATIONS: &[&str] = &[
    "sequencer_edit_poll", "sequencer_edit_with_channel_region_poll",
    "sequencer_editing_initialized_and_active", "sequencer_strip_editable_poll",
    "sequencer_strip_editable_and_selected_poll", "sequencer_strip_has_path_poll",
    "sequencer_view_has_preview_poll", "sequencer_view_preview_only_poll",
    "sequencer_view_strips_poll",
];
/// Extern enum tables declared here, defined in sequencer_edit.cc.
pub const EXTERN_ENUM_TABLES: &[&str] = &[
    "sequencer_prop_effect_types", "prop_snap_side_types", "prop_split_side_types",
];
/// Every `SEQUENCER_OT_*` declaration in the header, in order.
pub const OPERATOR_DECLARATIONS: &[&str] = &[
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
    "SEQUENCER_OT_change_effect_type",
    "SEQUENCER_OT_change_path",
    "SEQUENCER_OT_change_scene",
    "SEQUENCER_OT_copy",
    "SEQUENCER_OT_paste",
    "SEQUENCER_OT_rebuild_proxy",
    "SEQUENCER_OT_enable_proxies",
    "SEQUENCER_OT_export_subtitles",
    "SEQUENCER_OT_set_range_to_strips",
    "SEQUENCER_OT_strip_transform_clear",
    "SEQUENCER_OT_strip_transform_fit",
    "SEQUENCER_OT_strip_color_tag_set",
    "SEQUENCER_OT_cursor_set",
    "SEQUENCER_OT_scene_frame_range_update",
    "SEQUENCER_OT_select_all",
    "SEQUENCER_OT_select",
    "SEQUENCER_OT_select_handle",
    "SEQUENCER_OT_select_side_of_frame",
    "SEQUENCER_OT_select_more",
    "SEQUENCER_OT_select_less",
    "SEQUENCER_OT_select_linked",
    "SEQUENCER_OT_select_linked_pick",
    "SEQUENCER_OT_select_handles",
    "SEQUENCER_OT_select_side",
    "SEQUENCER_OT_select_box",
    "SEQUENCER_OT_select_lasso",
    "SEQUENCER_OT_select_circle",
    "SEQUENCER_OT_select_grouped",
    "SEQUENCER_OT_select_by_type",
    "SEQUENCER_OT_scene_strip_add",
    "SEQUENCER_OT_scene_strip_add_new",
    "SEQUENCER_OT_movie_strip_add",
    "SEQUENCER_OT_movieclip_strip_add",
    "SEQUENCER_OT_mask_strip_add",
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
    "SEQUENCER_OT_retiming_reset",
    "SEQUENCER_OT_retiming_show",
    "SEQUENCER_OT_retiming_key_add",
    "SEQUENCER_OT_retiming_freeze_frame_add",
    "SEQUENCER_OT_retiming_transition_add",
    "SEQUENCER_OT_retiming_key_delete",
    "SEQUENCER_OT_retiming_segment_speed_set",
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
];
pub fn helpers_in_file(file: &str) -> Vec<&'static str> {
    HELPER_DECLARATIONS.iter().filter(|(f, _)| *f == file).map(|(_, n)| *n).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn declarations() {
        assert!(OPERATOR_DECLARATIONS.contains(&"SEQUENCER_OT_split"));
        assert!(OPERATOR_DECLARATIONS.contains(&"SEQUENCER_OT_text_edit_cut"));
        assert_eq!(POLL_DECLARATIONS.len(), 9);
        assert!(!helpers_in_file("sequencer_retiming.cc").is_empty());
        assert_eq!(strip_handle_draw_size_get(100.0, 1.0), 5.0);
        assert_eq!(strip_handle_draw_size_get(8.0, 1.0), 2.0);
    }
}
