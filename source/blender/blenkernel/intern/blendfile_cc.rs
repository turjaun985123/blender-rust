//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/blendfile.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/blendfile.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2385;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] ReuseOldBMainData
// - [ ] bke
// - [ ] BKE_blendfile_extension_check
// - [ ] BKE_blendfile_library_path_explode
// - [ ] BKE_blendfile_is_readable
// - [ ] foreach_path_clean_cb
// - [ ] clean_paths
// - [ ] wm_scene_is_visible
// - [ ] setup_app_userdef
// - [ ] reuse_bmain_data_remapper_ensure
// - [ ] reuse_bmain_data_remapper_is_id_remapped
// - [ ] reuse_bmain_move_id
// - [ ] reuse_bmain_data_dependencies_new_library_get
// - [ ] reuse_editable_asset_bmain_data_dependencies_process_cb
// - [ ] reuse_editable_asset_needed
// - [ ] reuse_editable_asset_bmain_data_for_blendfile
// - [ ] unpin_file_local_grease_pencil_brush_materials
// - [ ] swap_old_bmain_data_for_blendfile
// - [ ] swap_wm_data_for_blendfile
// - [ ] swap_old_bmain_data_for_blendfile_dependencies_process_cb
// - [ ] swap_old_bmain_data_dependencies_process
// - [ ] reuse_bmain_data_invalid_local_usages_fix_cb
// - [ ] reuse_bmain_data_invalid_local_usages_fix
// - [ ] view3d_data_consistency_ensure
// - [ ] wm_data_consistency_ensure
// - [ ] setup_app_data
// - [ ] setup_app_blend_file_data
// - [ ] handle_subversion_warning
// - [ ] BKE_blendfile_read_setup_readfile
