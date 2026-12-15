//! Rust port of upstream Blender file `source/blender/blenlib/BLI_endian_defines.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_endian_defines.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 26;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Platform endianness constants (historic names kept).

pub const L_ENDIAN: i32 = 1;
pub const B_ENDIAN: i32 = 0;

/// Endianness of the target this was compiled for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Endian { Little, Big }

#[cfg(target_endian = "big")]
pub const ENDIAN_ORDER: i32 = B_ENDIAN;
#[cfg(target_endian = "little")]
pub const ENDIAN_ORDER: i32 = L_ENDIAN;

pub const fn native_endian() -> Endian {
    if ENDIAN_ORDER == L_ENDIAN { Endian::Little } else { Endian::Big }
}
pub const fn is_little_endian() -> bool { ENDIAN_ORDER == L_ENDIAN }
pub const fn is_big_endian() -> bool { ENDIAN_ORDER == B_ENDIAN }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order_matches_cfg() {
        assert_eq!(is_little_endian(), cfg!(target_endian = "little"));
        assert_ne!(L_ENDIAN, B_ENDIAN);
    }
}
