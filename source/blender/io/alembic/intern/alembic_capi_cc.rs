//! Scaffold stub for upstream Blender file `source/blender/io/alembic/intern/alembic_capi.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/alembic_capi.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 997;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] AlembicArchiveData
// - [ ] ImportJobData
// - [ ] archive_from_handle
// - [ ] handle_from_archive
// - [ ] add_object_path
// - [ ] gather_objects_paths
// - [ ] ABC_create_handle
// - [ ] ABC_free_handle
// - [ ] ABC_get_version
// - [ ] find_iobject
// - [ ] visit_object
// - [ ] report_job_duration
// - [ ] sort_readers
// - [ ] import_file
// - [ ] set_frame_range
// - [ ] import_startjob
// - [ ] import_endjob
// - [ ] import_freejob
// - [ ] ABC_import
// - [ ] ABC_get_transform
// - [ ] get_abc_reader
// - [ ] sample_selector_for_time
// - [ ] ABC_read_geometry
// - [ ] ABC_mesh_topology_changed
// - [ ] ABC_CacheReader_free
// - [ ] CacheReader_open_alembic_object
