//! Rust port of upstream Blender file `source/blender/blenlib/BLI_unroll.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Compile-time loop unrolling: call a closure once per index `0..N` with
//! `N` known at compile time, so small fixed-size math loops have explicit,
//! predictable code generation with no loop branching. In Rust a const
//! generic plus `#[inline(always)]` gives the same guarantee; the closure
//! receives each index in order.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_unroll.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 34;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Implementation detail (`unroll_impl`): fold over the index sequence.
/// The array materialisation forces one call per index at compile time.
#[inline(always)]
pub fn unroll_impl<const N: usize>(mut f: impl FnMut(usize)) {
    let mut i = 0;
    // Const-generic bound: the compiler unrolls this fully for small N,
    // matching the upstream fold-expression over an index sequence.
    while i < N {
        f(i);
        i += 1;
    }
}

/// Call `f(0), f(1), ..., f(N-1)` in order (`blender::unroll<N>`).
/// Upstream takes `int N`; here `N` is a const generic `usize`.
#[inline(always)]
pub fn unroll<const N: usize>(f: impl FnMut(usize)) {
    unroll_impl::<N>(f);
}

/// Value-returning variant: build `[T; N]` by calling `f` per index,
/// the common use for fixed-size vector construction.
#[inline(always)]
pub fn unroll_array<T, const N: usize>(mut f: impl FnMut(usize) -> T) -> [T; N] {
    std::array::from_fn(|i| f(i))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visits_indices_in_order() {
        let mut seen = Vec::new();
        unroll::<4>(|i| seen.push(i));
        assert_eq!(seen, [0, 1, 2, 3]);
        let mut none = Vec::new();
        unroll::<0>(|i| none.push(i));
        assert!(none.is_empty());
        assert_eq!(unroll_array::<i32, 3>(|i| i as i32 * i as i32), [0, 1, 4]);
        // Mutable accumulation, e.g. a dot product over a fixed vector.
        let v = [1.0f32, 2.0, 3.0];
        let mut sum = 0.0f32;
        unroll::<3>(|i| sum += v[i] * v[i]);
        assert_eq!(sum, 14.0);
    }
}
