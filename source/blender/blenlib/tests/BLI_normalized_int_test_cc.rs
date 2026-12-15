//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_normalized_int_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (normalized-int vector types, with
//! upstream per-component maxima and truncating conversion) below the
//! header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_normalized_int_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 43;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

/// Normalized integer vector: stored integers are `float * max` clamped to
/// `[min, max]` and truncated, as upstream (no rounding).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NormalizedIntVec<const N: usize> {
    ints: [i32; N],
    maxes: [i32; N],
    signed: bool,
}

impl<const N: usize> NormalizedIntVec<N> {
    pub fn from_floats(value: [f32; N], maxes: [i32; N], signed: bool) -> Self {
        let mut ints = [0i32; N];
        for i in 0..N {
            let max = maxes[i] as f32;
            let min = if signed { -max } else { 0.0 };
            ints[i] = (value[i] * max).clamp(min, max) as i32;
        }
        Self { ints, maxes, signed }
    }
    pub fn to_floats(&self) -> [f32; N] {
        let mut result = [0.0f32; N];
        for i in 0..N {
            result[i] = self.ints[i] as f32 / self.maxes[i] as f32;
        }
        result
    }
}

pub type Char4Norm = NormalizedIntVec<4>;
pub type Uchar4Norm = NormalizedIntVec<4>;
pub type Short4Norm = NormalizedIntVec<4>;
pub type Short2Norm = NormalizedIntVec<2>;
pub type Ushort4Norm = NormalizedIntVec<4>;
pub type Int1010102Norm = NormalizedIntVec<4>;
pub type Uint1010102Norm = NormalizedIntVec<4>;

pub fn char4_norm(value: [f32; 4]) -> Char4Norm {
    NormalizedIntVec::from_floats(value, [127, 127, 127, 127], true)
}
pub fn uchar4_norm(value: [f32; 4]) -> Uchar4Norm {
    NormalizedIntVec::from_floats(value, [255, 255, 255, 255], false)
}
pub fn short4_norm(value: [f32; 4]) -> Short4Norm {
    NormalizedIntVec::from_floats(value, [32767, 32767, 32767, 32767], true)
}
pub fn short2_norm(value: [f32; 2]) -> Short2Norm {
    NormalizedIntVec::from_floats(value, [32767, 32767], true)
}
pub fn ushort4_norm(value: [f32; 4]) -> Ushort4Norm {
    NormalizedIntVec::from_floats(value, [65535, 65535, 65535, 65535], false)
}
pub fn int1010102_norm(value: [f32; 4]) -> Int1010102Norm {
    // Signed 10/10/10/2 bits: maxima 511/511/511/1.
    NormalizedIntVec::from_floats(value, [511, 511, 511, 1], true)
}
pub fn uint1010102_norm(value: [f32; 4]) -> Uint1010102Norm {
    // Unsigned 10/10/10/2 bits: maxima 1023/1023/1023/3.
    NormalizedIntVec::from_floats(value, [1023, 1023, 1023, 3], false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        {
            let a: [f32; 4] = [-1.0, 1.0 / 127.0, 64.0 / 127.0, 1.0];
            assert_eq!(char4_norm(a).to_floats(), a);
        }
        {
            let a: [f32; 4] = [0.0, 1.0 / 255.0, 128.0 / 255.0, 1.0];
            assert_eq!(uchar4_norm(a).to_floats(), a);
        }
        {
            let a: [f32; 4] = [-1.0, 1.0 / 32767.0, 128.0 / 32767.0, 1.0];
            assert_eq!(short4_norm(a).to_floats(), a);
        }
        {
            let a: [f32; 2] = [-1.0, 1.0 / 32767.0];
            assert_eq!(short2_norm(a).to_floats(), a);
        }
        {
            let a: [f32; 4] = [0.0, 1.0 / 65535.0, 64.0 / 65535.0, 1.0];
            assert_eq!(ushort4_norm(a).to_floats(), a);
        }
        {
            let a: [f32; 4] = [-1.0, 1.0 / 511.0, 128.0 / 511.0, 1.0];
            assert_eq!(int1010102_norm(a).to_floats(), a);
        }
        {
            let a: [f32; 4] = [0.0, 1.0 / 1023.0, 64.0 / 1023.0, 1.0];
            assert_eq!(uint1010102_norm(a).to_floats(), a);
        }
    }
}
