//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/lib_remap.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_remap.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 952;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] IDRemap
// - [ ] RelinkToNewIDData
// - [ ] BKE_library_callback_free_notifier_reference_set
// - [ ] BKE_library_callback_remap_editor_id_reference_set
// - [ ] foreach_libblock_remap_callback_skip
// - [ ] foreach_libblock_remap_callback_apply
// - [ ] foreach_libblock_remap_callback
// - [ ] libblock_remap_data_preprocess_ob
// - [ ] libblock_remap_data_preprocess
// - [ ] libblock_remap_data_postprocess_object_update
// - [ ] libblock_remap_data_postprocess_collection_update
// - [ ] libblock_remap_data_postprocess_obdata_relink
// - [ ] libblock_remap_data_postprocess_nodetree_update
// - [ ] libblock_remap_data_update_tags
// - [ ] libblock_remap_reset_remapping_status_fn
// - [ ] libblock_remap_data
// - [ ] libblock_remap_foreach_idpair
// - [ ] BKE_libblock_remap_multiple_locked
// - [ ] BKE_libblock_remap_multiple_raw
// - [ ] BKE_libblock_remap_locked
// - [ ] BKE_libblock_remap
// - [ ] BKE_libblock_remap_multiple
// - [ ] BKE_libblock_unlink
// - [ ] libblock_relink_foreach_idpair
// - [ ] BKE_libblock_relink_multiple
// - [ ] BKE_libblock_relink_ex
// - [ ] id_relink_to_newid_looper
// - [ ] libblock_relink_to_newid_prepare_data
// - [ ] BKE_libblock_relink_to_newid
