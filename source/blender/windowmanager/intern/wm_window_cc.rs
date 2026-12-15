//! Scaffold stub for upstream Blender file `source/blender/windowmanager/intern/wm_window.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_window.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 3765;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] eWinOverrideFlag
// - [ ] ModSide
// - [ ] wm_get_screensize
// - [ ] wm_get_desktopsize
// - [ ] wm_window_check_size
// - [ ] wm_ghostwindow_destroy
// - [ ] wm_window_free
// - [ ] find_free_winid
// - [ ] wm_window_new
// - [ ] wm_window_copy
// - [ ] wm_window_copy_test
// - [ ] wm_save_file_on_quit_dialog_callback
// - [ ] wm_confirm_quit
// - [ ] wm_quit_with_optional_confirmation_prompt
// - [ ] wm_window_is_last_main_window
// - [ ] wm_window_close_request
// - [ ] wm_window_close
// - [ ] wm_window_title_project_append
// - [ ] wm_window_title_text
// - [ ] wm_window_title_state_refresh
// - [ ] WM_window_title_set
// - [ ] WM_window_title_refresh
// - [ ] WM_window_dpi_set_userdef
// - [ ] WM_window_dpi_get_scale
// - [ ] WM_window_decoration_style_flags_get
// - [ ] WM_window_decoration_style_flags_set
// - [ ] wm_window_titlebar_theme_context_set
// - [ ] wm_window_decoration_style_set_from_theme
// - [ ] WM_window_decoration_style_apply
