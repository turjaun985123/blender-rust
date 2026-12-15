//! Rust conversion of upstream Blender file `intern/cycles/util/types_base.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_base.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 105;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type Uchar=u8; pub type Uint=u32; pub type Ushort=u16;
pub type DevicePtr=u64;
pub const DEVICE_PTR_NULL:DevicePtr=0;
pub fn align_up(value:usize,alignment:usize)->usize{
 debug_assert!(alignment.is_power_of_two());
 (value+alignment-1)&!(alignment-1)}
pub fn is_aligned(value:usize,alignment:usize)->bool{value%alignment==0}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert_eq!(align_up(13,8),16);assert!(is_aligned(16,8));}}
