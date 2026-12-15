//! Rust port of upstream Blender file `source/blender/blenlib/BLI_utildefines_iter.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_utildefines_iter.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 36;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Looping helpers: evenly spaced sparse range iteration.

/// Iterator over `dst` evenly spaced indices in `0..src`
/// (upstream `BLI_FOREACH_SPARSE_RANGE`). `src` should be >= `dst`;
/// e.g. (19, 4) -> [2, 7, 11, 16], (100, 5) -> [9, 29, 49, 69, 89],
/// (100, 100) -> 0..100. Empty when `dst <= 0` or `src <= 0`.
#[derive(Debug, Clone)]
pub struct SparseRange {
    src: i64,
    dst2: i64,
    error: i64,
    i: i64,
    remaining: i64,
}

pub fn sparse_range(src: i32, dst: i32) -> SparseRange {
    let (src, dst) = (i64::from(src), i64::from(dst));
    SparseRange {
        src,
        dst2: dst * 2,
        error: dst * 2 - src,
        i: 0,
        remaining: if src > 0 { dst } else { 0 },
    }
}

impl Iterator for SparseRange {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        if self.remaining <= 0 || self.dst2 == 0 {
            return None;
        }
        // divide_floor for possibly negative error (dst2 > 0 here).
        let delta = self.error.div_euclid(self.dst2);
        self.i -= delta;
        if self.i >= self.src {
            self.remaining = 0;
            return None;
        }
        let value = self.i;
        self.error -= delta * self.dst2 + self.src * 2;
        self.remaining -= 1;
        Some(value as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn documented_examples() {
        assert_eq!(sparse_range(19, 4).collect::<Vec<_>>(), [2, 7, 11, 16]);
        assert_eq!(sparse_range(100, 5).collect::<Vec<_>>(), [9, 29, 49, 69, 89]);
        assert_eq!(sparse_range(100, 3).collect::<Vec<_>>(), [16, 49, 83]);
        assert_eq!(sparse_range(100, 100).collect::<Vec<_>>(), (0..100).collect::<Vec<_>>());
        assert_eq!(sparse_range(10, 0).count(), 0);
    }
}
