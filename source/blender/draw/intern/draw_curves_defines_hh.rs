//! Shared slot defines for curves evaluation shaders.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_curves_defines.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_curves_defines.hh";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";


pub const CURVES_PER_THREADGROUP:u32=64;
pub const POINTS_BY_CURVES_SLOT:u32=0;
pub const CURVE_TYPE_SLOT:u32=1;
pub const CURVE_RESOLUTION_SLOT:u32=2;
pub const EVALUATED_POINT_SLOT:u32=3;
pub const CURVE_CYCLIC_SLOT:u32=4;
pub const HANDLES_POS_LEFT_SLOT:u32=5;
pub const HANDLES_POS_RIGHT_SLOT:u32=6;
pub const BEZIER_OFFSETS_SLOT:u32=7;
// NURBS aliases reuse the same slots.
pub const CURVES_ORDER_SLOT:u32=CURVE_RESOLUTION_SLOT;
pub const BASIS_CACHE_SLOT:u32=HANDLES_POS_LEFT_SLOT;
pub const CONTROL_WEIGHTS_SLOT:u32=HANDLES_POS_RIGHT_SLOT;
pub const BASIS_CACHE_OFFSET_SLOT:u32=BEZIER_OFFSETS_SLOT;
// Position evaluation.
pub const POINT_POSITIONS_SLOT:u32=8;
pub const POINT_RADII_SLOT:u32=9;
pub const EVALUATED_POS_RAD_SLOT:u32=10;
// Attribute evaluation.
pub const POINT_ATTR_SLOT:u32=8;
pub const EVALUATED_ATTR_SLOT:u32=9;
// Intercept evaluation.
pub const EVALUATED_TIME_SLOT:u32=8;
pub const CURVES_LENGTH_SLOT:u32=9;
/// Work-groups needed for `curve_count` curves at CURVES_PER_THREADGROUP each.
pub fn threadgroups_for(curve_count:u32)->u32{ curve_count.div_ceil(CURVES_PER_THREADGROUP) }
/// All (name, slot) pairs, for shader-create-info descriptor generation.
pub const SLOT_TABLE:&[(&str,u32)]=&[
 ("POINTS_BY_CURVES_SLOT",POINTS_BY_CURVES_SLOT),("CURVE_TYPE_SLOT",CURVE_TYPE_SLOT),
 ("CURVE_RESOLUTION_SLOT",CURVE_RESOLUTION_SLOT),("EVALUATED_POINT_SLOT",EVALUATED_POINT_SLOT),
 ("CURVE_CYCLIC_SLOT",CURVE_CYCLIC_SLOT),("HANDLES_POS_LEFT_SLOT",HANDLES_POS_LEFT_SLOT),
 ("HANDLES_POS_RIGHT_SLOT",HANDLES_POS_RIGHT_SLOT),("BEZIER_OFFSETS_SLOT",BEZIER_OFFSETS_SLOT),
 ("POINT_POSITIONS_SLOT",POINT_POSITIONS_SLOT),("POINT_RADII_SLOT",POINT_RADII_SLOT),
 ("EVALUATED_POS_RAD_SLOT",EVALUATED_POS_RAD_SLOT)];
#[cfg(test)] mod tests{ use super::*; #[test] fn slots(){ assert_eq!(CURVES_ORDER_SLOT,2); assert_eq!(threadgroups_for(65),2); assert_eq!(threadgroups_for(0),0);} }

