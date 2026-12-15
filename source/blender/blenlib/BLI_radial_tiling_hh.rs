//! Rust port of upstream Blender file `source/blender/blenlib/BLI_radial_tiling.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Radial tiling (rounded n-gon) node math: declarations for the output
//! variables and the segment id. Upstream definitions live in
//! `intern/radial_tiling_shared.hh`, shared with GPU/OSL/SVM.
//! Omission: `calculate_out_variables` (the full rounded-polygon parameter
//! field, ~1000 lines of shared code) is not ported in this batch; its
//! signature and input type are provided and it returns `None` to mark
//! "not yet ported" rather than a fabricated value.
//! `calculate_out_segment_id` is fully implemented.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_radial_tiling.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 24;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// 2-component float vector (upstream `float2`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 {
    pub x: f32,
    pub y: f32,
}
/// 4-component float vector (upstream `float4`, the output variables).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

/// Inputs of `calculate_out_variables`, grouped (upstream passes them
/// positionally): which output fields to compute, the r-gon side count
/// and roundness, and the 2D coordinate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadialTilingInputs {
    pub calculate_r_gon_parameter_field: bool,
    pub calculate_max_unit_parameter: bool,
    pub normalize_r_gon_parameter: bool,
    pub r_gon_sides: f32,
    pub r_gon_roundness: f32,
    pub coord: Float2,
}

/// Rounded-polygon output variables (`calculate_out_variables`).
/// Not yet ported from the shared implementation: returns `None`.
/// See the omission note at the top of this file.
pub fn calculate_out_variables(_inputs: RadialTilingInputs) -> Option<Float4> {
    None
}

/// Segment (sector) id of `coord` for an `r_gon_sides`-sided r-gon:
/// equal angular sectors from +x, counter-clockwise from 0
/// (`calculate_out_segment_id`, fully implemented).
pub fn calculate_out_segment_id(r_gon_sides: f32, coord: Float2) -> f32 {
    let turns = coord.y.atan2(coord.x) / std::f32::consts::TAU
        + if coord.y < 0.0 { 1.0 } else { 0.0 };
    (r_gon_sides * turns).floor()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn segment_id_and_unported_marker() {
        assert_eq!(calculate_out_segment_id(6.0, Float2 { x: 1.0, y: 0.0 }), 0.0);
        assert_eq!(calculate_out_segment_id(6.0, Float2 { x: 0.0, y: -1.0 }), 4.0);
        let inputs = RadialTilingInputs {
            calculate_r_gon_parameter_field: true,
            calculate_max_unit_parameter: false,
            normalize_r_gon_parameter: false,
            r_gon_sides: 6.0,
            r_gon_roundness: 0.5,
            coord: Float2 { x: 0.25, y: 0.5 },
        };
        assert_eq!(calculate_out_variables(inputs), None);
    }
}
