//! Shared UBO/SSBO slot and work-group size defines.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_defines.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_defines.hh";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written";


// UBO slots (hardware target: at least 12, GL 4.3 guarantee).
pub const DRW_VIEW_UBO_SLOT:u32=11;
pub const DRW_VIEW_CULLING_UBO_SLOT:u32=10;
pub const DRW_OBJ_DATA_INFO_UBO_SLOT:u32=9;
pub const DRW_LAYER_ATTR_UBO_SLOT:u32=8;
pub const DRW_VOLUME_UBO_SLOT:u32=7;
pub const DRW_OBJ_INFOS_UBO_SLOT:u32=6; // legacy
pub const DRW_CLIPPING_UBO_SLOT:u32=5;
// SSBO slots.
pub const DRW_RESOURCE_ID_SLOT:u32=11;
pub const DRW_OBJ_MAT_SLOT:u32=10;
pub const DRW_OBJ_INFOS_SLOT:u32=9;
pub const DRW_OBJ_ATTR_SLOT:u32=8;
pub const DRW_DEBUG_DRAW_SLOT:u32=14;
pub const DRW_DEBUG_DRAW_FEEDBACK_SLOT:u32=15;
// Compute group sizes.
pub const DRW_COMMAND_GROUP_SIZE:u32=64;
pub const DRW_FINALIZE_GROUP_SIZE:u32=64;
pub const DRW_VISIBILITY_GROUP_SIZE:u32=32; // multiple of 32
pub const DRW_GSPLAT_GROUP_SIZE:u32=128;
pub const DRW_MESH_TO_CORNER_GROUP_SIZE:u32=128;
pub const DRW_MESH_COMPRESS_GROUP_SIZE:u32=128;
// GSplat texture slots (only during gsplat/deferred draws).
pub const DRW_GSPLAT_SHAPE_DATA_TEX_SLOT:u32=17;
pub const DRW_GSPLAT_ELLIPSE_COMP_TEX_SLOT:u32=18;
pub const DRW_GSPLAT_RADIANCE_COMP_TEX_SLOT:u32=19;
pub const DRW_VIEW_MAX:i32=64;
pub const DRW_POINTCLOUD_STRIP_TILE_SIZE:u32=8;
pub const DRW_GSPLAT_STRIP_TILE_SIZE:u32=5;
pub const OVERLAY_GLOBALS_SLOT:u32=7;
pub fn groups_for(count:u32, group_size:u32)->u32{ if group_size==0{0}else{count.div_ceil(group_size)} }
pub const UBO_SLOTS:&[(&str,u32)]=&[("view",DRW_VIEW_UBO_SLOT),("view_culling",DRW_VIEW_CULLING_UBO_SLOT),
 ("obj_data_info",DRW_OBJ_DATA_INFO_UBO_SLOT),("layer_attr",DRW_LAYER_ATTR_UBO_SLOT),("volume",DRW_VOLUME_UBO_SLOT)];
#[cfg(test)] mod tests{ use super::*; #[test] fn defines(){ assert_eq!(DRW_VIEW_MAX,64); assert_eq!(groups_for(65,DRW_COMMAND_GROUP_SIZE),2); assert!(DRW_VISIBILITY_GROUP_SIZE%32==0);} }

