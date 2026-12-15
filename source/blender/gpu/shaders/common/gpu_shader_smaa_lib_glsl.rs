//! Scaffold stub for upstream Blender file `source/blender/gpu/shaders/common/gpu_shader_smaa_lib.glsl`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_smaa_lib.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1472;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] mad
// - [ ] SMAAGatherNeighbors
// - [ ] SMAACalculatePredicatedThreshold
// - [ ] SMAAMovc
// - [ ] SMAAEdgeDetectionVS
// - [ ] SMAABlendingWeightCalculationVS
// - [ ] SMAANeighborhoodBlendingVS
// - [ ] SMAALumaEdgeDetectionPS
// - [ ] SMAAColorEdgeDetectionPS
// - [ ] SMAADepthEdgeDetectionPS
// - [ ] SMAADecodeDiagBilinearAccess
// - [ ] SMAASearchDiag1
// - [ ] SMAASearchDiag2
// - [ ] SMAAAreaDiag
// - [ ] SMAACalculateDiagWeights
// - [ ] SMAASearchLength
// - [ ] SMAASearchXLeft
// - [ ] SMAASearchXRight
// - [ ] SMAASearchYUp
// - [ ] SMAASearchYDown
// - [ ] SMAAArea
// - [ ] SMAADetectHorizontalCornerPattern
// - [ ] SMAADetectVerticalCornerPattern
// - [ ] SMAABlendingWeightCalculationPS
// - [ ] SMAANeighborhoodBlendingPS
// - [ ] SMAAResolvePS
// - [ ] SMAASeparatePS
