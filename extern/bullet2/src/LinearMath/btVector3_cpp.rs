//! Rust port of `extern/bullet2/src/LinearMath/btVector3.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btVector3.cpp";
pub const ORIGINAL_LINES: u32 = 1664;
pub const STATUS: &str = "written-partial: per-architecture SIMD kernels (_maxdot_large SSE/NEON/VMX variants) and CPUID probing; scalar large-array kernels implemented";

/// Large-array dot-product extremum kernels. Upstream dispatches to
/// hand-written SIMD variants per architecture; the scalar semantics —
/// index of the extremal dot product plus the dot value — are identical.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BtCpuCapabilities {
    pub sse: bool, pub sse2: bool, pub sse3: bool, pub sse41: bool,
    pub sse42: bool, pub avx: bool, pub fma3: bool, pub neon: bool,
}
impl BtCpuCapabilities {
    pub fn bits(&self) -> u32 {
        (self.sse as u32) | (self.sse2 as u32) << 1 | (self.sse3 as u32) << 2
            | (self.sse41 as u32) << 3 | (self.sse42 as u32) << 4
            | (self.avx as u32) << 5 | (self.fma3 as u32) << 6
            | (self.neon as u32) << 7 }
    pub fn has_simd(&self) -> bool { self.bits() != 0 }
}
/// btGetCpuCapabilities: compile-time target features instead of CPUID.
pub fn bt_get_cpu_capabilities() -> BtCpuCapabilities {
    BtCpuCapabilities {
        sse: cfg!(target_feature = "sse"), sse2: cfg!(target_feature = "sse2"),
        sse3: cfg!(target_feature = "sse3"), sse41: cfg!(target_feature = "sse4.1"),
        sse42: cfg!(target_feature = "sse4.2"), avx: cfg!(target_feature = "avx"),
        fma3: cfg!(target_feature = "fma"), neon: cfg!(target_feature = "neon"),
    }
}
fn dot4(array: &[f32], i: usize, v: &[f32; 4]) -> f32 {
    // Vectors are stored 4-wide; only xyz participate.
    array[i]*v[0] + array[i+1]*v[1] + array[i+2]*v[2]
}
/// _maxdot_large: array is `count` 4-float vectors.
pub fn maxdot_large(array: &[f32], v: &[f32; 4], count: usize) -> (i64, f32) {
    let count = count.min(array.len()/4);
    let mut best_idx: i64 = -1; let mut best = f32::MIN;
    // Unrolled by 4 like the SIMD kernels, with a scalar tail.
    let mut i = 0usize;
    while i + 4 <= count {
        for k in 0..4 {
            let d = dot4(array, (i+k)*4, v);
            if d > best { best = d; best_idx = (i+k) as i64; }
        }
        i += 4;
    }
    while i < count {
        let d = dot4(array, i*4, v);
        if d > best { best = d; best_idx = i as i64; }
        i += 1;
    }
    (best_idx, if best_idx < 0 { 0.0 } else { best })
}
/// _mindot_large.
pub fn mindot_large(array: &[f32], v: &[f32; 4], count: usize) -> (i64, f32) {
    let count = count.min(array.len()/4);
    let mut best_idx: i64 = -1; let mut best = f32::MAX;
    let mut i = 0usize;
    while i + 4 <= count {
        for k in 0..4 {
            let d = dot4(array, (i+k)*4, v);
            if d < best { best = d; best_idx = (i+k) as i64; }
        }
        i += 4;
    }
    while i < count {
        let d = dot4(array, i*4, v);
        if d < best { best = d; best_idx = i as i64; }
        i += 1;
    }
    (best_idx, if best_idx < 0 { 0.0 } else { best })
}
/// Convenience wrappers over typed vectors.
pub fn max_dot_vectors(vectors: &[[f32;4]], v: [f32;4]) -> (i64, f32) {
    let flat: Vec<f32> = vectors.iter().flat_map(|x| x.iter().copied()).collect();
    maxdot_large(&flat, &v, vectors.len())
}
pub fn min_dot_vectors(vectors: &[[f32;4]], v: [f32;4]) -> (i64, f32) {
    let flat: Vec<f32> = vectors.iter().flat_map(|x| x.iter().copied()).collect();
    mindot_large(&flat, &v, vectors.len())
}
/// btAssign128 / cast helpers as value conversions.
pub fn bt_assign128(v: [f32;4]) -> [f32;4] { v }
pub fn bt_cast_i_to_f(v: [i32;4]) -> [f32;4] { v.map(|x| x as f32) }
pub fn bt_cast_f_to_i(v: [f32;4]) -> [i32;4] { v.map(|x| x as i32) }
pub fn bt_unlikely(cond: bool) -> bool { cond }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn extrema() {
        let a = [1.,0.,0.,0., 0.,2.,0.,0., -3.,0.,0.,0.];
        assert_eq!(maxdot_large(&a, &[1.,0.,0.,0.], 3), (0, 1.0));
        assert_eq!(mindot_large(&a, &[1.,0.,0.,0.], 3), (2, -3.0));
        assert_eq!(maxdot_large(&[], &[1.,0.,0.,0.], 0), (-1, 0.0));
        let _ = bt_get_cpu_capabilities().bits();
    } }
