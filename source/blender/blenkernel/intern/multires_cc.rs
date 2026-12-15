//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/multires.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 805;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] multires_customdata_delete
// - [ ] multires_mdisps_downsample_hidden
// - [ ] BKE_multires_create_mesh
// - [ ] BKE_multires_create_deformed_base_mesh_vert_coords
// - [ ] find_multires_modifier_before
// - [ ] get_multires_modifier
// - [ ] multires_get_level
// - [ ] multires_set_tot_level
// - [ ] multires_ccg_mark_as_modified
// - [ ] multires_mark_as_modified
// - [ ] multires_flush_sculpt_updates
// - [ ] multires_force_sculpt_rebuild
// - [ ] multires_force_external_reload
// - [ ] get_levels_from_disps
// - [ ] multiresModifier_set_levels_from_disps
// - [ ] multires_set_tot_mdisps
// - [ ] multires_copy_grid
// - [ ] multires_grid_paint_mask_downsample
// - [ ] multires_del_higher
// - [ ] multiresModifier_del_levels
// - [ ] multires_stitch_grids
// - [ ] old_mdisps_bilinear
// - [ ] multiresModifier_sync_levels_ex
// - [ ] multires_sync_levels
// - [ ] multires_apply_uniform_scale
// - [ ] multires_apply_smat
// - [ ] multires_mdisp_corners
// - [ ] multiresModifier_scale_disp
// - [ ] multiresModifier_prepare_join
