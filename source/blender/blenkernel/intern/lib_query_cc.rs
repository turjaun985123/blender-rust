//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/lib_query.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_query.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1189;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] LibraryForeachIDData
// - [ ] IDUsersIter
// - [ ] UnusedIDsData
// - [ ] Status
// - [ ] BKE_lib_query_foreachid_iter_stop
// - [ ] BKE_lib_query_foreachid_process
// - [ ] BKE_lib_query_foreachid_process_flags_get
// - [ ] BKE_lib_query_foreachid_process_main_get
// - [ ] BKE_lib_query_foreachid_process_callback_flag_override
// - [ ] BKE_lib_query_idpropertiesForeachIDLink_callback
// - [ ] BKE_library_foreach_ID_embedded
// - [ ] library_foreach_ID_data_cleanup
// - [ ] library_foreach_ID_link
// - [ ] BKE_library_foreach_ID_link
// - [ ] BKE_library_update_ID_link_user
// - [ ] BKE_library_foreach_subdata_id
// - [ ] BKE_library_id_can_use_filter_id
// - [ ] BKE_library_id_can_use_idtype
// - [ ] foreach_libblock_id_users_callback
// - [ ] BKE_library_ID_use_ID
// - [ ] library_ID_is_used
// - [ ] BKE_library_ID_is_locally_used
// - [ ] BKE_library_ID_is_indirectly_used
// - [ ] BKE_library_ID_test_usages
// - [ ] id_is_enforced_used
// - [ ] id_is_used_dependency_exception
// - [ ] lib_query_unused_ids_find_used_dependencies
// - [ ] lib_query_unused_ids_recursive_tag
// - [ ] lib_query_unused_ids_direct_tag
