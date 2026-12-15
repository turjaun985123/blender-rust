//! Rust port of upstream Blender file `source/blender/blenlib/intern/bit_ref.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/bit_ref.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 25;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Bit reference formatting: `1` or `0`.
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitRef(pub bool);
impl From<MutableBitRef> for BitRef { fn from(v: MutableBitRef) -> Self { Self(v.0) } }
impl fmt::Display for BitRef {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", if self.0 { '1' } else { '0' })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MutableBitRef(pub bool);
impl fmt::Display for MutableBitRef {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", BitRef::from(*self))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn display() {
        assert_eq!(format!("{}", BitRef(true)), "1");
        assert_eq!(format!("{}", MutableBitRef(false)), "0");
    }
}
