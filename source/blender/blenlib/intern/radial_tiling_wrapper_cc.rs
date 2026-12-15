//! Rust port of upstream Blender file `source/blender/blenlib/intern/radial_tiling_wrapper.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Upstream this translation unit only defines the
//! `ADAPT_TO_GEOMETRY_NODES` macro flag and includes
//! `radial_tiling_shared.hh` (the rounded-polygon / radial-tiling math,
//! shared verbatim with the GPU/OSL/SVM implementations), then undefines
//! the flag. There is no code of its own.
//! Omission: the shared implementation (~1189 lines, not part of this
//! batch) is not ported here; only the adaptation flag and the one
//! self-contained entry point (`calculate_out_segment_id`, an angle-sector
//! computation) are provided. `calculate_out_variables` remains to be
//! ported from the shared file.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/radial_tiling_wrapper.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 25;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// Code-adaptation flag this wrapper defines for the shared implementation:
/// geometry-nodes flavour (math functions from `blender::math`, specialised
/// fast paths enabled). In Rust this is plain data for the future port.
pub const ADAPT_TO_GEOMETRY_NODES: bool = true;

/// 2-component float vector (upstream `float2`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 {
    pub x: f32,
    pub y: f32,
}

/// Segment (sector) id of `coord` for an `r_gon_sides`-sided rounded
/// polygon: the circle is split into `r_gon_sides` equal angular sectors
/// starting at +x, numbered counter-clockwise from 0.
/// This is the one entry point of the shared file that does not depend on
/// the rest of its machinery.
pub fn calculate_out_segment_id(r_gon_sides: f32, coord: Float2) -> f32 {
    let turns = coord.y.atan2(coord.x) / std::f32::consts::TAU
        + if coord.y < 0.0 { 1.0 } else { 0.0 };
    (r_gon_sides * turns).floor()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn segment_ids() {
        assert!(ADAPT_TO_GEOMETRY_NODES);
        // 4 sides: quadrants.
        assert_eq!(calculate_out_segment_id(4.0, Float2 { x: 1.0, y: 0.0 }), 0.0);
        assert_eq!(calculate_out_segment_id(4.0, Float2 { x: 0.0, y: 1.0 }), 1.0);
        assert_eq!(calculate_out_segment_id(4.0, Float2 { x: -1.0, y: 0.0 }), 2.0);
        assert_eq!(calculate_out_segment_id(4.0, Float2 { x: 0.0, y: -1.0 }), 3.0);
    }
}
