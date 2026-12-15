// The public window-manager API surface. Typed stand-in state covers
// init state, capabilities, cursor, clipboard, progress, jobs and
// operator/menu/panel/ui-list registries; every declared function is
// in `API_FUNCTIONS` and can be dispatched through `WmApi::call`,
// which validates the name and records the action instead of
// performing GHOST/platform/GPU/UI effects.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/WM_api.hh";
pub const ORIGINAL_LINES: u32 = 2652;
pub const STATUS: &str =
    "written-partial: GHOST/platform/GPU/UI effects recorded as actions; per-function typed signatures via catalog dispatch";

/// Every function declared by the header, in declaration order.
pub const API_FUNCTIONS: &[&str] = &[
    "WM_init_state_app_template_set",
    "WM_init_state_app_template_get",
    "WM_init_state_size_set",
    "WM_init_state_fullscreen_set",
    "WM_init_state_normal_set",
    "WM_init_state_maximized_set",
    "WM_init_state_start_with_console_set",
    "WM_init_window_focus_set",
    "WM_init_window_frame_get",
    "WM_init_window_frame_set",
    "WM_init_native_pixels",
    "WM_init_input_devices",
    "WM_init",
    "WM_exit_ex",
    "WM_exit",
    "WM_main",
    "WM_init_splash_on_startup",
    "WM_init_splash",
    "WM_project_splash_image_filepath",
    "WM_project_splash_image_load",
    "WM_init_gpu_backend",
    "WM_init_gpu_offscreen",
    "WM_ghost_backend",
    "WM_capabilities_flag",
    "WM_check",
    "WM_reinit_gizmomap_all",
    "WM_script_tag_reload",
    "WM_window_find_under_cursor",
    "WM_window_find_by_area",
    "WM_desktop_cursor_sample_read",
    "WM_window_pixels_read_from_frontbuffer",
    "WM_window_pixels_read_sample_from_frontbuffer",
    "WM_window_pixels_read_from_offscreen",
    "WM_window_pixels_read_sample_from_offscreen",
    "WM_window_pixels_read",
    "WM_window_pixels_read_sample",
    "WM_window_native_pixel_x",
    "WM_window_native_pixel_y",
    "WM_window_native_pixel_size",
    "WM_window_native_pixel_coords",
    "WM_window_csd_is_active",
    "WM_window_is_csd",
    "WM_window_csd_rect_calc",
    "WM_window_rect_calc",
    "WM_window_screen_rect_calc",
    "WM_window_is_main_top_level",
    "WM_window_is_fullscreen",
    "WM_window_is_maximized",
    "WM_window_IME_begin",
    "WM_window_IME_reposition",
    "WM_window_IME_end",
    "WM_window_IME_end_if_needed",
    "WM_window_IME_region_refresh",
    "WM_window_IME_data_get",
    "WM_window_IME_composite_select_range",
    "WM_window_support_hdr_color",
    "WM_windows_scene_data_sync",
    "WM_windows_scene_get_from_screen",
    "WM_windows_view_layer_get_from_screen",
    "WM_windows_workspace_get_from_screen",
    "WM_window_get_active_scene",
    "WM_window_set_active_scene",
    "WM_window_get_active_workspace",
    "WM_window_set_active_workspace",
    "WM_window_get_active_layout",
    "WM_window_set_active_layout",
    "WM_window_get_active_screen",
    "WM_window_set_active_screen",
    "WM_window_get_active_view_layer",
    "WM_window_set_active_view_layer",
    "WM_window_ensure_active_view_layer",
    "WM_window_is_temp_screen",
    "WM_system_gpu_context_create",
    "WM_system_gpu_context_dispose",
    "WM_system_gpu_context_activate",
    "WM_system_gpu_context_release",
    "WM_window_open",
    "WM_window_open_temp",
    "WM_window_dpi_set_userdef",
    "WM_window_dpi_get_scale",
    "WM_window_title_set",
    "WM_window_title_refresh",
    "WM_window_csd_params_update",
    "WM_stereo3d_enabled",
    "WM_window_decoration_set_style",
    "WM_window_decoration_style_flags_get",
    "WM_window_decoration_style_flags_set",
    "WM_window_decoration_style_apply",
    "WM_file_autoexec_init",
    "WM_file_read",
    "WM_file_read_project",
    "WM_file_autosave_init",
    "WM_file_recover_last_session",
    "WM_file_tag_modified",
    "WM_file_link_datablock",
    "WM_file_append_datablock",
    "WM_lib_reload",
    "WM_cursor_set",
    "WM_cursor_set_from_tool",
    "WM_cursor_modal_is_set_ok",
    "WM_cursor_modal_set",
    "WM_cursor_modal_restore",
    "WM_cursor_wait",
    "WM_cursor_grab_enable",
    "WM_cursor_grab_disable",
    "WM_cursor_time",
    "WM_cursor_progress",
    "WM_cursor_overlay_activate",
    "WM_cursor_overlay_end",
    "WM_cursor_overlay_remove_by_type",
    "WM_cursor_overlay_tag_redraw",
    "WM_cursor_warp",
    "WM_cursor_preferred_logical_size",
    "WM_event_add_keymap_handler",
    "WM_event_add_keymap_handler_poll",
    "WM_event_handler_region_v2d_mask_poll",
    "WM_event_handler_region_marker_poll",
    "WM_event_handler_region_v2d_mask_no_marker_poll",
    "WM_event_add_keymap_handler_v2d_mask",
    "WM_event_add_keymap_handler_priority",
    "WM_event_get_keymap_from_toolsystem_with_gizmos",
    "WM_event_get_keymap_from_toolsystem",
    "WM_event_add_keymap_handler_dynamic",
    "WM_event_remove_keymap_handler",
    "WM_event_set_keymap_handler_post_callback",
    "WM_event_get_keymaps_from_handler",
    "WM_event_match_keymap_item",
    "WM_event_match_keymap_item_from_handlers",
    "WM_event_match",
    "WM_event_modifier_flag_match_kmi_press",
    "WM_event_add_ui_handler",
    "WM_operator_find_modal_by_type",
    "WM_event_remove_ui_handler",
    "WM_event_remove_handlers_by_area",
    "WM_event_free_ui_handler_all",
    "WM_event_add_modal_handler_ex",
    "WM_event_add_modal_handler",
    "WM_event_remove_modal_handler",
    "WM_event_remove_modal_handler_all",
    "WM_event_modal_handler_area_replace",
    "WM_event_modal_handler_region_replace",
    "WM_event_ui_handler_region_popup_replace",
    "WM_event_remove_handlers",
    "WM_event_add_dropbox_handler",
    "WM_event_add_mousemove",
    "WM_ndof_deadzone_set",
    "WM_event_handling_break",
    "WM_event_add_notifier_ex",
    "WM_event_add_notifier",
    "WM_main_add_notifier",
    "WM_main_remove_notifier_reference",
    "WM_main_remap_editor_id_reference",
    "WM_report_banner_show",
    "WM_report_banners_cancel",
    "WM_reports_from_reports_move",
    "WM_global_report",
    "WM_global_reportf",
    "WM_event_add",
    "WM_event_timer_add",
    "WM_event_timer_add_notifier",
    "WM_event_timer_free_data",
    "WM_event_timer_remove",
    "WM_event_timer_remove_notifier",
    "WM_event_timer_sleep",
    "WM_operator_properties_generic_select",
    "WM_generic_select_invoke",
    "WM_generic_select_modal",
    "WM_operator_view3d_unit_defaults",
    "WM_operator_smooth_viewtx_get",
    "WM_menu_invoke_ex",
    "WM_menu_invoke",
    "WM_menu_name_call",
    "WM_enum_search_invoke",
    "WM_operator_confirm",
    "WM_operator_confirm_or_exec",
    "WM_operator_IME_insert_maybe",
    "WM_operator_IME_edit_maybe",
    "WM_operator_confirm_ex",
    "WM_operator_filesel",
    "WM_operator_filesel_ensure_ext_imtype",
    "WM_operator_winactive",
    "WM_operator_props_popup_confirm",
    "WM_operator_props_popup_confirm_ex",
    "WM_operator_props_popup_call",
    "WM_operator_props_popup",
    "WM_operator_props_dialog_popup",
    "WM_operator_redo_popup",
    "WM_operator_ui_popup",
    "WM_operator_confirm_message_ex",
    "WM_operator_confirm_message",
    "WM_operator_free",
    "WM_operator_free_all_after",
    "WM_operator_type_set",
    "WM_operator_stack_clear",
    "WM_operator_handlers_clear",
    "WM_operator_poll",
    "WM_operator_poll_context",
    "WM_operator_poll_or_report_error",
    "WM_operator_call_ex",
    "WM_operator_call",
    "WM_operator_call_notest",
    "WM_operator_repeat",
    "WM_operator_repeat_last",
    "WM_operator_repeat_check",
    "WM_operator_is_repeat",
    "WM_operator_name_poll",
    "WM_operator_type_call_ptr_with_reports",
    "WM_operator_name_call_ptr",
    "WM_operator_name_call",
    "WM_operator_name_call_with_properties",
    "WM_operator_call_py",
    "WM_operator_name_call_ptr_with_depends_on_cursor",
    "WM_operator_properties_alloc",
    "WM_operator_properties_sanitize",
    "WM_operator_properties_default",
    "WM_operator_properties_reset",
    "WM_operator_properties_create",
    "WM_operator_properties_create_ptr",
    "WM_operator_properties_clear",
    "WM_operator_properties_free",
    "WM_operator_ui_poll",
    "WM_operator_check_ui_enabled",
    "WM_operator_last_properties_ensure_idprops",
    "WM_operator_last_properties_ensure",
    "WM_operator_last_redo",
    "WM_operator_drop_load_path",
    "WM_operator_last_properties_init",
    "WM_operator_last_properties_store",
    "WM_operator_properties_confirm_or_exec",
    "WM_operator_properties_filesel",
    "WM_operator_properties_id_lookup",
    "WM_operator_properties_id_lookup_from_name_or_session_uid",
    "WM_operator_properties_id_lookup_set_from_id",
    "WM_operator_properties_id_lookup_is_set",
    "WM_operator_properties_use_cursor_init",
    "WM_operator_properties_border",
    "WM_operator_properties_border_to_rcti",
    "WM_operator_properties_border_to_rctf",
    "WM_operator_properties_border_to_bounds",
    "WM_operator_properties_gesture_box_ex",
    "WM_operator_properties_gesture_box",
    "WM_operator_properties_gesture_box_select",
    "WM_operator_properties_gesture_box_zoom",
    "WM_operator_properties_gesture_lasso",
    "WM_operator_properties_gesture_polyline",
    "WM_operator_properties_gesture_straightline",
    "WM_operator_properties_gesture_circle",
    "WM_operator_properties_mouse_select",
    "WM_operator_properties_select_all",
    "WM_operator_properties_select_action",
    "WM_operator_properties_select_action_simple",
    "WM_operator_properties_select_random",
    "WM_operator_properties_select_random_seed_increment_get",
    "WM_operator_properties_select_operation",
    "WM_operator_properties_select_operation_simple",
    "WM_operator_properties_select_walk_direction",
    "WM_operator_properties_checker_interval",
    "WM_operator_properties_checker_interval_from_op",
    "WM_operator_properties_checker_interval_test",
    "WM_operator_pystring",
    "WM_operator_pystring_ex",
    "WM_operator_pystring_abbreviate",
    "WM_prop_pystring_assign",
    "WM_operator_bl_idname",
    "WM_operator_py_idname",
    "WM_operator_py_idname_ok_or_report",
    "WM_operator_idname_ok_or_report",
    "WM_operator_bl_idname_is_valid",
    "WM_context_path_resolve_property_full",
    "WM_context_path_resolve_full",
    "WM_operatortype_find",
    "WM_operatortypes_registered_get",
    "WM_operatortype_append",
    "WM_operatortype_append_ptr",
    "WM_operatortype_append_macro_ptr",
    "WM_operatortype_remove_ptr",
    "WM_operatortype_remove",
    "WM_operatortype_last_properties_clear_all",
    "WM_operatortype_idname_visit_for_search",
    "WM_operatortype_props_advanced_begin",
    "WM_operatortype_props_advanced_end",
    "WM_operatortype_prop_tag",
    "WM_operatortype_append_macro",
    "WM_operatortype_macro_define",
    "WM_operatortype_name",
    "WM_operatortype_description",
    "WM_operatortype_description_or_name",
    "WM_operator_depends_on_cursor",
    "WM_operator_type_modal_from_exec_for_object_edit_coords",
    "WM_uilisttype_init",
    "WM_uilisttype_find",
    "WM_uilisttype_add",
    "WM_uilisttype_remove_ptr",
    "WM_uilisttype_free",
    "WM_uilisttype_list_id_get",
    "WM_uilisttype_to_full_list_id",
    "WM_menutype_init",
    "WM_menutype_find",
    "WM_menutypes_registered_get",
    "WM_menutype_add",
    "WM_menutype_freelink",
    "WM_menutype_free",
    "WM_menutype_poll",
    "WM_menutype_idname_visit_for_search",
    "WM_paneltype_init",
    "WM_paneltype_clear",
    "WM_paneltype_find",
    "WM_paneltype_add",
    "WM_paneltype_remove",
    "WM_paneltype_idname_visit_for_search",
    "WM_gesture_box_invoke",
    "WM_gesture_box_modal",
    "WM_gesture_box_cancel",
    "WM_gesture_circle_invoke",
    "WM_gesture_circle_modal",
    "WM_gesture_circle_cancel",
    "WM_gesture_lines_invoke",
    "WM_gesture_lines_modal",
    "WM_gesture_lines_cancel",
    "WM_gesture_lasso_invoke",
    "WM_gesture_lasso_modal",
    "WM_gesture_lasso_cancel",
    "WM_gesture_polyline_invoke",
    "WM_gesture_polyline_modal",
    "WM_gesture_polyline_cancel",
    "WM_gesture_lasso_path_to_array",
    "WM_gesture_straightline_invoke",
    "WM_gesture_straightline_active_side_invoke",
    "WM_gesture_straightline_modal",
    "WM_gesture_straightline_oneshot_modal",
    "WM_gesture_straightline_cancel",
    "WM_gesture_new",
    "WM_gesture_end",
    "WM_gestures_remove",
    "WM_gestures_free_all",
    "WM_gesture_is_modal_first",
    "WM_event_add_fileselect",
    "WM_event_fileselect_event",
    "WM_event_consecutive_data_get",
    "WM_event_consecutive_data_set",
    "WM_event_consecutive_data_free",
    "WM_operator_region_active_win_set",
    "WM_operator_flag_only_pass_through_on_press",
    "WM_event_start_drag",
    "WM_event_start_prepared_drag",
    "WM_drag_data_create",
    "WM_event_drag_image",
    "WM_event_drag_path_override_poin_data_with_space_file_paths",
    "WM_event_drag_preview_icon",
    "WM_drag_free",
    "WM_drag_data_free",
    "WM_drag_free_list",
    "WM_dropbox_add",
    "WM_drag_global_prefetch_handler_add",
    "WM_dropbox_update_ot",
    "WM_drag_draw_item_name_fn",
    "WM_drag_draw_default_fn",
    "WM_dropboxmap_find",
    "WM_drag_asset_id_import",
    "WM_drag_asset_will_import_linked",
    "WM_drag_asset_will_import_packed",
    "WM_drag_add_local_ID",
    "WM_drag_get_local_ID",
    "WM_drag_get_local_ID_from_event",
    "WM_drag_is_ID_type",
    "WM_drag_create_asset_data",
    "WM_drag_get_asset_data",
    "WM_drag_get_asset_meta_data",
    "WM_drag_free_imported_drag_ID",
    "WM_drag_get_local_ID_or_import_from_asset",
    "WM_drag_get_asset_catalog_data",
    "WM_drag_add_asset_list_item",
    "WM_drag_asset_list_get",
    "WM_drag_get_item_name",
    "WM_drag_create_path_data",
    "WM_drag_get_single_path",
    "WM_drag_get_paths",
    "WM_drag_has_path_file_type",
    "WM_drag_get_path_file_type",
    "WM_drag_get_string",
    "WM_drag_get_string_firstline",
    "WM_jobs_get",
    "WM_jobs_progress_test",
    "WM_jobs_progress",
    "WM_jobs_name",
    "WM_jobs_starttime",
    "WM_jobs_customdata_from_type",
    "WM_jobs_is_running",
    "WM_jobs_is_stopped",
    "WM_jobs_customdata_get",
    "WM_jobs_customdata_set",
    "WM_jobs_timer",
    "WM_jobs_delay_start",
    "WM_jobs_callbacks",
    "WM_jobs_callbacks_ex",
    "WM_jobs_stop",
    "WM_jobs_start",
    "WM_jobs_stop_all_from_owner",
    "WM_jobs_stop_type",
    "WM_jobs_kill_all",
    "WM_jobs_kill_all_except",
    "WM_jobs_kill_all_from_owner",
    "WM_jobs_kill_type",
    "WM_jobs_has_running",
    "WM_job_main_thread_lock_acquire",
    "WM_job_main_thread_lock_release",
    "WM_clipboard_text_get",
    "WM_clipboard_text_get_firstline",
    "WM_clipboard_text_set",
    "WM_clipboard_image_available",
    "WM_clipboard_image_get",
    "WM_clipboard_image_set_byte_buffer",
    "WM_progress_set",
    "WM_progress_clear",
    "WM_draw_cb_activate",
    "WM_draw_cb_exit",
    "WM_redraw_windows",
    "WM_draw_region_viewport_ensure",
    "WM_draw_region_viewport_bind",
    "WM_draw_region_viewport_unbind",
    "WM_draw_region_free",
    "WM_draw_region_get_viewport",
    "WM_draw_region_get_bound_viewport",
    "WM_main_playanim",
    "WM_autosave_is_scheduled",
    "WM_autosave_write",
    "WM_locked_interface_set",
    "WM_locked_interface_set_with_flags",
    "WM_event_tablet_data_default_set",
    "WM_event_add_simulate",
    "WM_window_cursor_keymap_status_get",
    "WM_window_cursor_keymap_status_refresh",
    "WM_window_cursor_keymap_status_free",
    "WM_window_status_area_tag_redraw",
    "WM_window_status_area_find",
    "WM_window_modal_keymap_status_draw",
    "WM_event_print",
    "WM_event_is_modal_drag_exit",
    "WM_event_is_mouse_drag",
    "WM_event_is_mouse_drag_or_press",
    "WM_event_drag_direction",
    "WM_event_utf8_to_ascii",
    "WM_cursor_test_motion_and_update",
    "WM_event_consecutive_gesture_test",
    "WM_event_consecutive_gesture_test_break",
    "WM_event_drag_threshold",
    "WM_event_drag_test",
    "WM_event_drag_test_with_delta",
    "WM_event_drag_start_mval",
    "WM_event_drag_start_mval_fl",
    "WM_event_drag_start_xy",
    "WM_userdef_event_map",
    "WM_userdef_event_type_from_keymap_type",
    "WM_event_ndof_translation_get_for_navigation",
    "WM_event_ndof_rotation_get_for_navigation",
    "WM_event_ndof_rotation_get_axis_angle_for_navigation",
    "WM_event_ndof_translation_get",
    "WM_event_ndof_rotation_get",
    "WM_event_ndof_rotation_get_axis_angle",
    "WM_event_ndof_translation_has_pan",
    "WM_event_ndof_translation_has_zoom",
    "WM_event_is_xr",
    "WM_event_tablet_data",
    "WM_event_is_tablet",
    "WM_event_absolute_delta_x",
    "WM_event_absolute_delta_y",
    "WM_event_is_ime_switch",
    "WM_tooltip_immediate_init",
    "WM_tooltip_timer_init_ex",
    "WM_tooltip_timer_init",
    "WM_tooltip_timer_clear",
    "WM_tooltip_clear",
    "WM_tooltip_init",
    "WM_tooltip_refresh",
    "WM_tooltip_time_closed",
    "WM_generic_callback_steal",
    "WM_generic_callback_free",
    "WM_generic_user_data_free",
    "WM_region_use_viewport",
    "WM_platform_associate_set",
    "WM_xr_session_exists",
    "WM_xr_session_is_ready",
    "WM_xr_session_runtime_name_get",
    "WM_xr_session_state_handle_get",
    "WM_xr_session_state_viewfinder_handle_get",
    "WM_xr_session_context_get",
    "WM_xr_session_context_ensure",
    "WM_xr_session_base_pose_reset",
    "WM_xr_session_state_navigation_reset",
    "WM_xr_session_state_viewfinder_init",
    "WM_xr_session_state_viewfinder_reset",
    "WM_xr_session_state_vignette_activate",
    "WM_xr_session_state_vignette_update",
    "WM_xr_session_state_viewer_pose_location_get",
    "WM_xr_session_state_viewer_pose_rotation_get",
    "WM_xr_session_state_viewer_pose_matrix_info_get",
    "WM_xr_session_state_viewer_scale_get",
    "WM_xr_session_state_controller_grip_location_get",
    "WM_xr_session_state_controller_grip_rotation_get",
    "WM_xr_session_state_controller_aim_location_get",
    "WM_xr_session_state_controller_aim_rotation_get",
    "WM_xr_session_state_nav_location_get",
    "WM_xr_session_state_nav_location_set",
    "WM_xr_session_state_nav_rotation_get",
    "WM_xr_session_state_nav_rotation_set",
    "WM_xr_session_state_nav_scale_get",
    "WM_xr_session_state_nav_scale_set",
    "WM_xr_session_state_viewfinder_location_get",
    "WM_xr_session_state_viewfinder_orientation_get",
    "WM_xr_session_state_viewfinder_trigger_flash",
    "WM_xr_session_state_viewfinder_trigger_focus_indicator",
    "WM_xr_session_state_viewfinder_reset_view_smoothing",
    "WM_xr_session_state_viewfinder_capture_dof_enabled_get",
    "WM_xr_session_state_viewfinder_capture_dof_enabled_set",
    "WM_xr_session_state_viewfinder_capture_lens_focal_get",
    "WM_xr_session_state_viewfinder_capture_lens_focal_set",
    "WM_xr_session_state_viewfinder_capture_dof_distance_get",
    "WM_xr_session_state_viewfinder_capture_dof_distance_set",
    "WM_xr_session_state_viewfinder_capture_dof_fstop_get",
    "WM_xr_session_state_viewfinder_capture_dof_fstop_set",
    "WM_xr_session_state_viewfinder_playback_show_active_capture_in_space_enabled_get",
    "WM_xr_session_state_viewfinder_playback_show_active_capture_in_space_enabled_set",
    "WM_xr_session_state_viewfinder_active_mode_get",
    "WM_xr_session_state_viewfinder_active_mode_set",
    "WM_xr_session_state_viewfinder_active_action_live_get",
    "WM_xr_session_state_viewfinder_active_action_live_set",
    "WM_xr_session_state_viewfinder_active_action_playback_get",
    "WM_xr_session_state_viewfinder_active_action_playback_set",
    "WM_xr_session_state_viewfinder_active_action_confirm_get",
    "WM_xr_session_state_viewfinder_active_action_confirm_set",
    "WM_xr_surface_controller_region_type_get",
    "WM_xr_action_set_create",
    "WM_xr_action_set_destroy",
    "WM_xr_action_create",
    "WM_xr_action_destroy",
    "WM_xr_action_binding_create",
    "WM_xr_action_binding_destroy",
    "WM_xr_active_action_set_set",
    "WM_xr_controller_pose_actions_set",
    "WM_xr_action_state_get",
    "WM_xr_haptic_action_apply",
    "WM_xr_haptic_action_stop",
    "WM_xr_actionmap_new",
    "WM_xr_actionmap_ensure_unique",
    "WM_xr_actionmap_add_copy",
    "WM_xr_actionmap_remove",
    "WM_xr_actionmap_find",
    "WM_xr_actionmap_clear",
    "WM_xr_actionmaps_clear",
    "WM_xr_actionmaps_get",
    "WM_xr_actionmap_active_index_get",
    "WM_xr_actionmap_active_index_set",
    "WM_xr_actionmap_selected_index_get",
    "WM_xr_actionmap_selected_index_set",
    "WM_xr_actionmap_item_new",
    "WM_xr_actionmap_item_ensure_unique",
    "WM_xr_actionmap_item_add_copy",
    "WM_xr_actionmap_item_remove",
    "WM_xr_actionmap_item_find",
    "WM_xr_actionmap_item_properties_update_ot",
    "WM_xr_actionmap_binding_new",
    "WM_xr_actionmap_binding_ensure_unique",
    "WM_xr_actionmap_binding_add_copy",
    "WM_xr_actionmap_binding_remove",
    "WM_xr_actionmap_binding_find"
];

pub fn api_has_function(name: &str) -> bool {
    API_FUNCTIONS.contains(&name)
}

/// Coarse domain of an API function, from its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApiDomain {
    Init,
    Window,
    File,
    Cursor,
    Event,
    Operator,
    MenuPanelUiList,
    Gesture,
    DragDrop,
    Job,
    ClipboardProgress,
    Draw,
    Tooltip,
    Xr,
    Other,
}

pub fn api_domain(name: &str) -> ApiDomain {
    let rest = name.strip_prefix("WM_").unwrap_or(name);
    if rest.starts_with("init") || rest.starts_with("exit") || rest == "main" || rest.starts_with("check") || rest.starts_with("ghost") || rest.starts_with("capabilities") || rest.starts_with("script") || rest.starts_with("project_splash") || rest.starts_with("reinit") {
        ApiDomain::Init
    } else if rest.starts_with("window") || rest.starts_with("windows") || rest.starts_with("desktop") || rest.starts_with("system_gpu") || rest.starts_with("stereo") {
        ApiDomain::Window
    } else if rest.starts_with("file") || rest.starts_with("lib_") || rest.starts_with("autosave") {
        ApiDomain::File
    } else if rest.starts_with("cursor") {
        ApiDomain::Cursor
    } else if rest.starts_with("event") || rest.starts_with("ndof") || rest.starts_with("userdef") {
        ApiDomain::Event
    } else if rest.starts_with("operator") || rest.starts_with("operatortype") || rest.starts_with("prop_") || rest.starts_with("context") || rest.starts_with("enum_search") || rest.starts_with("generic_select") {
        ApiDomain::Operator
    } else if rest.starts_with("menu") || rest.starts_with("menutype") || rest.starts_with("paneltype") || rest.starts_with("uilisttype") {
        ApiDomain::MenuPanelUiList
    } else if rest.starts_with("gesture") {
        ApiDomain::Gesture
    } else if rest.starts_with("drag") || rest.starts_with("dropbox") {
        ApiDomain::DragDrop
    } else if rest.starts_with("job") {
        ApiDomain::Job
    } else if rest.starts_with("clipboard") || rest.starts_with("progress") || rest.starts_with("report") || rest.starts_with("global_report") || rest.starts_with("locked") {
        ApiDomain::ClipboardProgress
    } else if rest.starts_with("draw") || rest.starts_with("redraw") || rest.starts_with("region_use") || rest.starts_with("platform") {
        ApiDomain::Draw
    } else if rest.starts_with("tooltip") || rest.starts_with("generic_callback") || rest.starts_with("generic_user") {
        ApiDomain::Tooltip
    } else if rest.starts_with("xr") {
        ApiDomain::Xr
    } else {
        ApiDomain::Other
    }
}

/// Platform capability bits reported by `WM_capabilities_flag`.
pub mod capability {
    pub const CURSOR_WARP: u32 = 1 << 0;
    pub const WINDOW_POSITION: u32 = 1 << 1;
    pub const CLIPBOARD_PRIMARY: u32 = 1 << 2;
    pub const GPU_FRONT_BUFFER_READ: u32 = 1 << 3;
    pub const CLIPBOARD_IMAGE: u32 = 1 << 4;
    pub const DESKTOP_SAMPLE: u32 = 1 << 5;
    pub const INPUT_IME: u32 = 1 << 6;
    pub const TRACKPAD_PHYSICAL_DIRECTION: u32 = 1 << 7;
    pub const WINDOW_DECORATION_STYLES: u32 = 1 << 8;
    pub const KEYBOARD_HYPER_KEY: u32 = 1 << 9;
    pub const CURSOR_RGBA: u32 = 1 << 10;
    pub const CURSOR_GENERATOR: u32 = 1 << 11;
    pub const MULTIMONITOR_PLACEMENT: u32 = 1 << 12;
    pub const WINDOW_PATH: u32 = 1 << 13;
    pub const WINDOW_DECORATION_SERVER_SIDE: u32 = 1 << 14;
    /// Set once capabilities have been inspected from GHOST.
    pub const INITIALIZED: u32 = 1 << 31;
}

/// Window placement relative to its parent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum WindowAlignment {
    #[default]
    Absolute = 0,
    LocationCenter = 1,
    ParentCenter = 2,
}

/// Window decoration style bits.
pub const WM_WINDOW_DECORATION_STYLE_NONE: u32 = 0;
pub const WM_WINDOW_DECORATION_STYLE_COLORED_TITLEBAR: u32 = 1 << 0;

/// Event-handler flag bits.
pub mod handler_flag {
    pub const BLOCKING: u32 = 1 << 0;
    pub const ACCEPT_DBL_CLICK: u32 = 1 << 1;
    /// Internal: tagged to be freed by the handler loop.
    pub const DO_FREE: u32 = 1 << 7;
}

/// Keymaps resolved for a dynamic keymap handler (at most three).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventHandlerKeymapResult {
    pub keymap_ids: Vec<u64>,
}

impl EventHandlerKeymapResult {
    pub fn push(&mut self, keymap_id: u64) -> bool {
        if self.keymap_ids.len() >= 3 {
            return false;
        }
        self.keymap_ids.push(keymap_id);
        true
    }
}

/// File-select property flag bits.
pub mod filesel_flag {
    pub const RELPATH: u32 = 1 << 0;
    pub const DIRECTORY: u32 = 1 << 1;
    pub const FILENAME: u32 = 1 << 2;
    pub const FILEPATH: u32 = 1 << 3;
    pub const FILES: u32 = 1 << 4;
    pub const SHOW_PROPS: u32 = 1 << 5;
}

/// File-select action.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum FileSelAction {
    #[default]
    OpenFile = 0,
    Save = 1,
}

/// Default logical cursor size before DPI scaling.
pub const WM_CURSOR_DEFAULT_LOGICAL_SIZE: u32 = 24;

/// Preferred logical cursor size; software cursors always report the
/// default, hardware cursors may be post-scaled by the platform.
pub fn cursor_preferred_logical_size(hardware_cursor: bool, platform_size: u32) -> u32 {
    if hardware_cursor && platform_size != 0 {
        platform_size
    } else {
        WM_CURSOR_DEFAULT_LOGICAL_SIZE
    }
}

/// Checker-interval operator parameters: select `nth`, skip `skip`,
/// starting at `offset`. Zero `skip` bypasses the test.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckerIntervalParams {
    pub nth: i32,
    pub skip: i32,
    pub offset: i32,
}

impl CheckerIntervalParams {
    pub fn test(&self, depth: i32) -> bool {
        if self.skip == 0 {
            return true;
        }
        let period = self.skip + self.nth;
        if period == 0 {
            return false;
        }
        (self.offset + depth).rem_euclid(period) >= self.skip
    }
}

/// Job flag bits.
pub mod job_flag {
    pub const PRIORITY: u32 = 1 << 0;
    pub const EXCL_RENDER: u32 = 1 << 1;
    pub const PROGRESS: u32 = 1 << 2;
    pub const BACKGROUND: u32 = 1 << 3;
}

/// Background job kinds, in declaration order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum JobType {
    #[default]
    Any = 0,
    Composite,
    Render,
    RenderPreview,
    LoadPreview,
    ObjectSimOcean,
    ObjectSimFluid,
    ObjectBakeTexture,
    ObjectBake,
    FileselReaddir,
    AssetLibraryLoad,
    AssetLibraryGlobalListingLoad,
    ClipBuildProxy,
    ClipTrackMarkers,
    ClipSolveCamera,
    ClipPrefetch,
    SeqBuildProxy,
    SeqBuildPreview,
    Pointcache,
    DpaintBake,
    AlembicImport,
    AlembicExport,
    UsdImport,
    UsdExport,
    ShaderCompilation,
    Studiolight,
    LightBake,
    FsmenuBookmarkValidate,
    QuadriflowRemesh,
    TraceImage,
    Lineart,
    SeqDrawThumbnail,
    SeqDragDropPreview,
    CalculateSimulationNodes,
    BakeGeometryNodes,
    UvPack,
    GenerateTextureCache,
    SoundMixdown,
}

/// One background job.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmJob {
    pub job_type: JobType,
    pub name: String,
    pub owner_id: u64,
    pub flags: u32,
    pub progress: f32,
    pub start_time: f64,
    pub running: bool,
    pub stopped: bool,
    pub customdata_id: u64,
}

/// Startup window state set from the command line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InitState {
    /// `None` = unset, `Some("")` = explicitly no app template.
    pub app_template: Option<String>,
    pub size: Option<(i32, i32, i32, i32)>,
    pub fullscreen: bool,
    pub maximized: bool,
    pub start_with_console: bool,
    pub window_focus: bool,
    pub window_frame: bool,
    pub native_pixels: bool,
    pub splash_on_startup: bool,
}

impl InitState {
    pub fn set_fullscreen(&mut self) {
        self.fullscreen = true;
        self.maximized = false;
    }
    pub fn set_normal(&mut self) {
        self.fullscreen = false;
        self.maximized = false;
    }
    pub fn set_maximized(&mut self) {
        self.maximized = true;
        self.fullscreen = false;
    }
}

/// Registry entry for operator/menu/panel/ui-list types.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TypeEntry {
    pub idname: String,
    pub name: String,
    pub description: String,
    pub poll_result: bool,
}

/// Window-manager API state with recorded actions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmApi {
    pub init_state: InitState,
    pub capabilities: u32,
    pub ghost_backend: String,
    pub initialized: bool,
    pub script_reload_tagged: bool,
    pub file_modified: bool,
    pub autosave_scheduled: bool,
    pub interface_locked: bool,
    pub cursor: i32,
    pub cursor_modal_stack: Vec<i32>,
    pub clipboard_text: String,
    pub clipboard_image_available: bool,
    pub progress: Option<f32>,
    pub jobs: Vec<WmJob>,
    pub operator_types: BTreeMap<String, TypeEntry>,
    pub menu_types: BTreeMap<String, TypeEntry>,
    pub panel_types: BTreeMap<String, TypeEntry>,
    pub uilist_types: BTreeMap<String, TypeEntry>,
    pub notifiers: Vec<u32>,
    pub reports: Vec<String>,
    pub actions: Vec<String>,
}

impl WmApi {
    /// Dispatch any declared API function by name: validates against
    /// the catalog and records the call. Returns false for names the
    /// header does not declare.
    pub fn call(&mut self, name: &str, args: &str) -> bool {
        if !api_has_function(name) {
            return false;
        }
        self.actions.push(format!("{name}({args})"));
        true
    }

    pub fn init(&mut self, argv: &[&str]) {
        self.initialized = true;
        self.actions.push(format!("WM_init({})", argv.join(" ")));
    }

    pub fn capabilities_flag(&self) -> u32 {
        self.capabilities
    }
    pub fn set_capabilities(&mut self, flags: u32) {
        self.capabilities = flags | capability::INITIALIZED;
    }
    pub fn has_capability(&self, flag: u32) -> bool {
        self.capabilities & capability::INITIALIZED != 0 && self.capabilities & flag != 0
    }

    pub fn script_tag_reload(&mut self) {
        self.script_reload_tagged = true;
    }
    pub fn file_tag_modified(&mut self) {
        self.file_modified = true;
    }

    // Cursor modal stack: set pushes, restore pops.
    pub fn cursor_set(&mut self, cursor: i32) {
        self.cursor = cursor;
    }
    pub fn cursor_modal_set(&mut self, cursor: i32) {
        self.cursor_modal_stack.push(self.cursor);
        self.cursor = cursor;
    }
    pub fn cursor_modal_restore(&mut self) {
        if let Some(prev) = self.cursor_modal_stack.pop() {
            self.cursor = prev;
        }
    }
    pub fn cursor_modal_is_set_ok(&self) -> bool {
        !self.cursor_modal_stack.is_empty()
    }

    // Clipboard.
    pub fn clipboard_text_set(&mut self, text: &str) {
        self.clipboard_text = text.to_string();
    }
    pub fn clipboard_text_get(&self) -> &str {
        &self.clipboard_text
    }
    pub fn clipboard_text_get_firstline(&self) -> &str {
        self.clipboard_text.lines().next().unwrap_or("")
    }

    // Progress.
    pub fn progress_set(&mut self, progress: f32) {
        self.progress = Some(progress.clamp(0.0, 1.0));
    }
    pub fn progress_clear(&mut self) {
        self.progress = None;
    }

    // Notifiers and reports.
    pub fn event_add_notifier(&mut self, packed: u32) {
        self.notifiers.push(packed);
    }
    pub fn global_report(&mut self, message: &str) {
        self.reports.push(message.to_string());
    }

    // Jobs.
    pub fn jobs_start(&mut self, job: WmJob) -> usize {
        self.jobs.push(WmJob { running: true, ..job });
        self.jobs.len() - 1
    }
    pub fn jobs_is_running(&self, job_type: JobType, owner_id: u64) -> bool {
        self.jobs
            .iter()
            .any(|j| j.running && (job_type == JobType::Any || j.job_type == job_type) && (owner_id == 0 || j.owner_id == owner_id))
    }
    pub fn jobs_has_running(&self) -> bool {
        self.jobs.iter().any(|j| j.running)
    }
    pub fn jobs_progress(&self, job_type: JobType) -> f32 {
        self.jobs
            .iter()
            .filter(|j| j.running && j.job_type == job_type)
            .map(|j| j.progress)
            .fold(0.0, f32::max)
    }
    pub fn jobs_stop_type(&mut self, job_type: JobType) {
        for job in &mut self.jobs {
            if job.job_type == job_type {
                job.stopped = true;
                job.running = false;
            }
        }
    }
    pub fn jobs_kill_all(&mut self) {
        for job in &mut self.jobs {
            job.stopped = true;
            job.running = false;
        }
    }
    pub fn jobs_kill_all_except(&mut self, except: JobType) {
        for job in &mut self.jobs {
            if job.job_type != except {
                job.stopped = true;
                job.running = false;
            }
        }
    }
    pub fn jobs_stop_all_from_owner(&mut self, owner_id: u64) {
        for job in &mut self.jobs {
            if job.owner_id == owner_id {
                job.stopped = true;
                job.running = false;
            }
        }
    }

    // Type registries.
    pub fn operatortype_append(&mut self, entry: TypeEntry) -> bool {
        if self.operator_types.contains_key(&entry.idname) {
            return false;
        }
        self.operator_types.insert(entry.idname.clone(), entry);
        true
    }
    pub fn operatortype_find(&self, idname: &str) -> Option<&TypeEntry> {
        self.operator_types.get(idname)
    }
    pub fn operatortype_remove(&mut self, idname: &str) -> bool {
        self.operator_types.remove(idname).is_some()
    }
    pub fn menutype_add(&mut self, entry: TypeEntry) -> bool {
        if self.menu_types.contains_key(&entry.idname) {
            return false;
        }
        self.menu_types.insert(entry.idname.clone(), entry);
        true
    }
    pub fn menutype_find(&self, idname: &str) -> Option<&TypeEntry> {
        self.menu_types.get(idname)
    }
    pub fn paneltype_add(&mut self, entry: TypeEntry) -> bool {
        if self.panel_types.contains_key(&entry.idname) {
            return false;
        }
        self.panel_types.insert(entry.idname.clone(), entry);
        true
    }
    pub fn paneltype_find(&self, idname: &str) -> Option<&TypeEntry> {
        self.panel_types.get(idname)
    }
    pub fn uilisttype_add(&mut self, entry: TypeEntry) -> bool {
        if self.uilist_types.contains_key(&entry.idname) {
            return false;
        }
        self.uilist_types.insert(entry.idname.clone(), entry);
        true
    }
    pub fn uilisttype_find(&self, idname: &str) -> Option<&TypeEntry> {
        self.uilist_types.get(idname)
    }

    pub fn locked_interface_set(&mut self, locked: bool) {
        self.interface_locked = locked;
    }
}

/// Operator idname validity: `category.name` with lowercase/underscore
/// name part, as required for registration.
pub fn operator_bl_idname_is_valid(idname: &str) -> bool {
    let Some((category, name)) = idname.split_once('.') else {
        return false;
    };
    !category.is_empty()
        && !name.is_empty()
        && category.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Python-style operator idname from the bl idname
/// (`OBJECT_OT_add` style is the C name; `object.add` the Python one).
pub fn operator_py_idname(bl_idname: &str) -> Option<String> {
    let (category, rest) = bl_idname.split_once("_OT_")?;
    Some(format!("{}.{}", category.to_lowercase(), rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_and_dispatch() {
        assert!(api_has_function("WM_init"));
        assert!(api_has_function("WM_operator_call"));
        assert!(api_has_function("WM_xr_actionmap_item_find"));
        assert!(!api_has_function("WM_no_such_function"));
        assert_eq!(api_domain("WM_cursor_set"), ApiDomain::Cursor);
        assert_eq!(api_domain("WM_jobs_start"), ApiDomain::Job);
        assert_eq!(api_domain("WM_xr_session_exists"), ApiDomain::Xr);
        let mut api = WmApi::default();
        assert!(api.call("WM_window_open", "title"));
        assert!(!api.call("WM_nope", ""));
        assert_eq!(api.actions.len(), 1);
    }

    #[test]
    fn constants_and_checker() {
        assert_eq!(capability::INITIALIZED, 1 << 31);
        assert_eq!(WM_CURSOR_DEFAULT_LOGICAL_SIZE, 24);
        assert_eq!(cursor_preferred_logical_size(false, 32), 24);
        assert_eq!(cursor_preferred_logical_size(true, 32), 32);
        let params = CheckerIntervalParams { nth: 2, skip: 1, offset: 0 };
        assert!(!params.test(0));
        assert!(params.test(1));
        assert!(params.test(2));
        assert!(!params.test(3));
        assert!(CheckerIntervalParams::default().test(5));
        assert_eq!(JobType::SoundMixdown as u8, 37); // upstream eWM_JobType: Any=0, 38 entries
    }

    #[test]
    fn state_flow() {
        let mut api = WmApi::default();
        api.set_capabilities(capability::CURSOR_WARP);
        assert!(api.has_capability(capability::CURSOR_WARP));
        assert!(!api.has_capability(capability::CLIPBOARD_IMAGE));
        api.cursor_set(1);
        api.cursor_modal_set(2);
        assert!(api.cursor_modal_is_set_ok());
        api.cursor_modal_restore();
        assert_eq!(api.cursor, 1);
        api.clipboard_text_set("one\ntwo");
        assert_eq!(api.clipboard_text_get_firstline(), "one");
        let job = WmJob { job_type: JobType::Render, progress: 0.5, ..Default::default() };
        api.jobs_start(job);
        assert!(api.jobs_is_running(JobType::Render, 0));
        assert_eq!(api.jobs_progress(JobType::Render), 0.5);
        api.jobs_kill_all_except(JobType::Composite);
        assert!(!api.jobs_has_running());
        assert!(operator_bl_idname_is_valid("object.add"));
        assert!(!operator_bl_idname_is_valid("Object.Add"));
        assert_eq!(operator_py_idname("OBJECT_OT_add").as_deref(), Some("object.add"));
    }
}
