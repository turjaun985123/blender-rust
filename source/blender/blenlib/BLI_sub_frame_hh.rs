//! Rust port of upstream Blender file `source/blender/blenlib/BLI_sub_frame.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_sub_frame.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 94;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Integer frame number plus a subframe fraction in [0, 1), so frame
//! times keep precision that a single float would lose at large frames.

use std::cmp::Ordering;
use std::hash::{Hash, Hasher};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubFrame {
    frame: i32,
    subframe: f32,
}

impl Default for SubFrame {
    fn default() -> Self {
        Self { frame: 0, subframe: 0.0 }
    }
}

impl SubFrame {
    pub fn new(frame: i32, subframe: f32) -> Self {
        debug_assert!(subframe >= 0.0 && subframe < 1.0);
        Self { frame, subframe }
    }
    /// Split a float frame time into frame + fraction (`fractf`).
    pub fn from_float(frame: f32) -> Self {
        Self { frame: frame.floor() as i32, subframe: frame - frame.floor() }
    }
    pub fn frame(&self) -> i32 {
        self.frame
    }
    pub fn subframe(&self) -> f32 {
        self.subframe
    }
    pub fn to_float(&self) -> f32 {
        self.frame as f32 + self.subframe
    }
    pub fn to_double(&self) -> f64 {
        self.frame as f64 + self.subframe as f64
    }
    pub fn min() -> Self {
        Self { frame: i32::MIN, subframe: 0.0 }
    }
    pub fn max() -> Self {
        // nexttowardf(1.0, 0.0): largest f32 below 1.
        Self { frame: i32::MAX, subframe: f32::from_bits(1.0f32.to_bits() - 1) }
    }
    /// Combined hash of frame and subframe (`get_default_hash`).
    pub fn hash(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.frame.hash(&mut hasher);
        self.subframe.to_bits().hash(&mut hasher);
        hasher.finish()
    }
}

impl From<f32> for SubFrame {
    fn from(frame: f32) -> Self {
        Self::from_float(frame)
    }
}
impl From<SubFrame> for f32 {
    fn from(v: SubFrame) -> f32 {
        v.to_float()
    }
}
impl From<SubFrame> for f64 {
    fn from(v: SubFrame) -> f64 {
        v.to_double()
    }
}
impl PartialOrd for SubFrame {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Eq for SubFrame {}
impl Ord for SubFrame {
    fn cmp(&self, other: &Self) -> Ordering {
        self.frame
            .cmp(&other.frame)
            .then_with(|| self.subframe.total_cmp(&other.subframe))
    }
}
impl Hash for SubFrame {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.frame.hash(state);
        self.subframe.to_bits().hash(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_and_compare() {
        let a = SubFrame::from_float(3.25);
        assert_eq!((a.frame(), a.subframe()), (3, 0.25));
        assert_eq!(a.to_float(), 3.25);
        let neg = SubFrame::from_float(-1.5);
        assert_eq!((neg.frame(), neg.subframe()), (-2, 0.5));
        assert!(SubFrame::new(3, 0.5) > a);
        assert!(SubFrame::new(4, 0.0) > SubFrame::new(3, 0.99));
        assert!(SubFrame::min() < SubFrame::default());
        assert!(SubFrame::max().subframe() < 1.0);
        assert_eq!(a.hash(), SubFrame::new(3, 0.25).hash());
    }
}
