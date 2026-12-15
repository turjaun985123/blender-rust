//! Rust equivalent of upstream `source/blender/draw/engines/workbench/workbench_defines.hh` (write-only conversion, commit 7d892b4e).
//! Workbench binding slots and lighting mode constants.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_defines.hh";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

pub const WB_RESOLVE_GROUP_SIZE: i32 = 8;
pub const WB_MATCAP_SLOT: i32 = 2;
pub const WB_TEXTURE_SLOT: i32 = 3;
pub const WB_TILE_ARRAY_SLOT: i32 = 4;
pub const WB_TILE_DATA_SLOT: i32 = 5;
pub const WB_CURVES_UV_SLOT: i32 = 6;
pub const WB_CURVES_COLOR_SLOT: i32 = 7;
pub const WB_MATERIAL_SLOT: i32 = 0;
pub const WB_WORLD_SLOT: i32 = 1;
pub const WORKBENCH_LIGHTING_STUDIO: i32 = 0;
pub const WORKBENCH_LIGHTING_MATCAP: i32 = 1;
pub const WORKBENCH_LIGHTING_FLAT: i32 = 2;
#[cfg(test)]
mod tests { use super::*;
    #[test] fn defines() {
        assert_eq!(WB_RESOLVE_GROUP_SIZE,8);
        assert_eq!([WB_MATCAP_SLOT,WB_TEXTURE_SLOT,WB_TILE_ARRAY_SLOT,
                    WB_TILE_DATA_SLOT,WB_CURVES_UV_SLOT,WB_CURVES_COLOR_SLOT],
                   [2,3,4,5,6,7]);
        assert_eq!([WB_MATERIAL_SLOT,WB_WORLD_SLOT],[0,1]);
    }
}
