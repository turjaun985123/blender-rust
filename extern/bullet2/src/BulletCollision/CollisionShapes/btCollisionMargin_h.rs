//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionShapes/btCollisionMargin.h` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btCollisionMargin.h";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";

/// CONVEX_DISTANCE_MARGIN: default margin for convex shapes derived from
/// btConvexInternalShape.
pub const CONVEX_DISTANCE_MARGIN:f32=0.04;
/// Shapes clamp their margin to at most this fraction of the smallest
/// half extent so implicit dimensions stay positive.
pub fn clamped_margin(requested:f32,smallest_half_extent:f32)->f32{
 requested.max(0.0).min(smallest_half_extent.max(0.0))}
#[cfg(test)]mod tests{use super::*;
 #[test]fn margin_value(){assert_eq!(CONVEX_DISTANCE_MARGIN,0.04);
  assert_eq!(clamped_margin(0.04,0.01),0.01);assert_eq!(clamped_margin(-1.0,1.0),0.0);}}
