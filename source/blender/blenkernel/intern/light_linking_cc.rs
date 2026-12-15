//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/light_linking.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/light_linking.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 592;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] BKE_light_linking_ensure
// - [ ] BKE_light_linking_copy
// - [ ] BKE_light_linking_copy_collection
// - [ ] BKE_light_linking_copy_receiver_collection
// - [ ] BKE_light_linking_copy_blocker_collection
// - [ ] BKE_light_linking_delete
// - [ ] BKE_light_linking_free_if_empty
// - [ ] BKE_light_linking_collection_get
// - [ ] get_default_collection_name
// - [ ] BKE_light_linking_collection_new
// - [ ] BKE_light_linking_collection_assign_only
// - [ ] BKE_light_linking_collection_assign
// - [ ] find_collection_object
// - [ ] find_collection_child
// - [ ] light_linking_collection_add_object
// - [ ] light_linking_collection_add_collection
// - [ ] light_linking_add_receiver_to_collection
// - [ ] BKE_light_linking_add_receiver_to_collection
// - [ ] order_collection_receiver_before
// - [ ] order_collection_receiver_after
// - [ ] order_object_receiver_before
// - [ ] order_object_receiver_after
// - [ ] BKE_light_linking_add_receiver_to_collection_before
// - [ ] BKE_light_linking_add_receiver_to_collection_after
// - [ ] BKE_light_linking_unlink_id_from_collection
// - [ ] BKE_light_linking_link_receiver_to_emitter
// - [ ] BKE_light_linking_select_receivers_of_emitter
