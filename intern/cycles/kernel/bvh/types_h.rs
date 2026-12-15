//! Rust port of upstream Blender file `intern/cycles/kernel/bvh/types.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/bvh/types.h";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";


/// Bottom-most stack entry marking end of traversal.
pub const ENTRYPOINT_SENTINEL: i32 = 0x7654_3210;
/// 64 object BVH + 64 mesh BVH + 64 object node splitting.
pub const BVH_STACK_SIZE: usize = 192;
pub const BVH_MOTION: u32 = 1;
pub const BVH_HAIR: u32 = 2;
pub const BVH_POINTCLOUD: u32 = 4;
/// Equivalent of the BVH_FEATURE macro for a feature mask.
pub const fn bvh_feature(features: u32, f: u32) -> bool { features & f != 0 }
pub const BVH_FEATURES_NONE: u32 = 0;
pub const BVH_FEATURES_ALL: u32 = BVH_MOTION | BVH_HAIR | BVH_POINTCLOUD;
#[cfg(test)] mod tests { use super::*;
 #[test] fn constants(){ assert_eq!(BVH_STACK_SIZE,192);
  assert!(bvh_feature(BVH_FEATURES_ALL,BVH_HAIR));
  assert!(!bvh_feature(BVH_FEATURES_NONE,BVH_MOTION)); } }
