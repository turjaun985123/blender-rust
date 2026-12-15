//! Scaffold stub for upstream Blender file `source/blender/editors/transform/transform_orientations.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_orientations.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1599;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] BIF_clearTransformOrientation
// - [ ] findOrientationName
// - [ ] uniqueOrientationName
// - [ ] createViewSpace
// - [ ] createObjectSpace
// - [ ] createBoneSpace
// - [ ] createCurveSpace
// - [ ] createMeshSpace
// - [ ] test_rotmode_euler
// - [ ] axis_angle_to_gimbal_axis
// - [ ] gimbal_axis_pose
// - [ ] gimbal_axis_object
// - [ ] transform_orientations_create_from_axis
// - [ ] createSpaceNormal
// - [ ] createSpaceNormalTangent
// - [ ] createSpaceNormalTangent_or_fallback
// - [ ] BIF_createTransformOrientation
// - [ ] addMatrixSpace
// - [ ] BIF_removeTransformOrientation
// - [ ] BIF_removeTransformOrientationIndex
// - [ ] BIF_selectTransformOrientation
// - [ ] BIF_countTransformOrientation
// - [ ] applyTransformOrientation
// - [ ] bone_children_clear_transflag
// - [ ] armature_bone_transflags_update
// - [ ] calc_orientation_from_type
// - [ ] handle_armature_parent_orientation
// - [ ] handle_object_parent_orientation
// - [ ] calc_orientation_from_type_ex
