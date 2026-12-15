//! Scaffold stub for upstream Blender file `extern/curve_fit_nd/intern/curve_fit_cubic_refit.c`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/curve_fit_nd/intern/curve_fit_cubic_refit.c";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1756;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] PointData
// - [ ] Knot
// - [ ] KnotRemoveState
// - [ ] KnotAdjacentParams
// - [ ] KnotRefitState
// - [ ] KnotCornerState
// - [ ] KnotRemove_Params
// - [ ] ElemPool_KnotRemoveState
// - [ ] KnotRefit_Params
// - [ ] ElemPool_KnotRefitState
// - [ ] KnotCorner_Params
// - [ ] ElemPool_KnotCornerState
// - [ ] knot_span_length
// - [ ] knot_find_split_point
// - [ ] knot_find_split_point_on_axis
// - [ ] knot_find_split_point_sign_change
// - [ ] knot_find_split_point_max_distance
// - [ ] knot_find_split_point_inflection
// - [ ] knot_remove_error_value
// - [ ] knot_calc_curve_error_value
// - [ ] knot_calc_curve_error_value_and_index
// - [ ] knot_remove_error_recalculate
// - [ ] curve_incremental_simplify
// - [ ] knot_refit_index_refine
// - [ ] knot_refit_error_recalculate
// - [ ] curve_incremental_simplify_refit
// - [ ] knot_corner_error_recalculate
// - [ ] curve_incremental_simplify_corners
// - [ ] curve_fit_cubic_to_points_refit_db
// - [ ] curve_fit_cubic_to_points_refit_fl
