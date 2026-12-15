//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_constants.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_constants.hh";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written";

pub const M_PI: f64 = std::f64::consts::PI;
pub const M_TAU: f64 = std::f64::consts::TAU;
pub const M_PI_2: f64 = std::f64::consts::FRAC_PI_2;
pub const M_PI_4: f64 = std::f64::consts::FRAC_PI_4;
pub const M_SQRT2: f64 = std::f64::consts::SQRT_2;
pub const M_SQRT1_2: f64 = std::f64::consts::FRAC_1_SQRT_2;
pub const M_SQRT3: f64 = 1.73205080756887729352;
pub const M_SQRT1_3: f64 = 0.57735026918962576450;
pub const M_1_PI: f64 = std::f64::consts::FRAC_1_PI;
pub const M_E: f64 = std::f64::consts::E;
pub const M_LOG2E: f64 = std::f64::consts::LOG2_E;
pub const M_LOG10E: f64 = std::f64::consts::LOG10_E;
pub const M_LN2: f64 = std::f64::consts::LN_2;
pub const M_LN10: f64 = std::f64::consts::LN_10;
pub fn rad2deg(rad: f64) -> f64 { rad * (180.0 / M_PI) }
pub fn deg2rad(deg: f64) -> f64 { deg * (M_PI / 180.0) }
pub fn rad2degf(rad: f32) -> f32 { rad * (180.0 / M_PI) as f32 }
pub fn deg2radf(deg: f32) -> f32 { deg * (M_PI / 180.0) as f32 }
#[cfg(test)] mod tests { use super::*;
 #[test] fn conv() { assert!((deg2rad(180.0)-M_PI).abs()<1e-15); assert!((rad2degf(M_PI as f32)-180.0).abs()<1e-4); } }
