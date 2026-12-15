//! Radix sort: LSD counting-sort passes over integer/float keys.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/radix_sort.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention. The
//! upstream `radixSort` / `stableRadixSort` overload sets (iterator +
//! key functor, signed/unsigned/float selectors) become slice
//! functions keyed by a closure; the algorithm is the same stable
//! least-significant-digit radix sort with 8-bit digits.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/radix_sort.h";
pub const ORIGINAL_LINES: u32 = 487;
pub const STATUS: &str = "written";

/// One stable counting-sort pass on byte `shift` of each key.
fn counting_pass<T: Clone>(src: &[T], dst: &mut [T], keys: &[u64], shift: u32) {
    let mut count = [0usize; 256];
    for &k in keys {
        count[((k >> shift) & 0xff) as usize] += 1;
    }
    let mut offset = [0usize; 256];
    let mut sum = 0usize;
    for i in 0..256 {
        offset[i] = sum;
        sum += count[i];
    }
    for (i, item) in src.iter().enumerate() {
        let digit = ((keys[i] >> shift) & 0xff) as usize;
        dst[offset[digit]] = item.clone();
        offset[digit] += 1;
    }
}

/// Stable radix sort of `data` by a 64-bit unsigned key. Only as many
/// byte passes run as the largest key needs.
pub fn stable_radix_sort_by_key<T: Clone, F: Fn(&T) -> u64>(data: &mut [T], key: F) {
    if data.len() < 2 {
        return;
    }
    let mut keys: Vec<u64> = data.iter().map(&key).collect();
    let max_key = keys.iter().copied().max().unwrap_or(0);
    let passes = (64 - max_key.leading_zeros()).div_ceil(8).max(1);
    let mut buf: Vec<T> = data.to_vec();
    let mut key_buf: Vec<u64> = keys.clone();
    for pass in 0..passes {
        let shift = pass * 8;
        if pass % 2 == 0 {
            counting_pass(data, &mut buf, &keys, shift);
            let old_keys = keys.clone();
            counting_pass(&old_keys, &mut key_buf, &old_keys, shift);
        } else {
            let old_buf = buf.clone();
            counting_pass(&old_buf, data, &key_buf, shift);
            let old_keys = key_buf.clone();
            counting_pass(&old_keys, &mut keys, &old_keys, shift);
        }
    }
    if passes % 2 == 1 {
        data.copy_from_slice(&buf);
    }
}

/// Signed key transform: flip the sign bit so unsigned order matches.
fn signed_key(v: i64) -> u64 {
    (v as u64) ^ (1u64 << 63)
}

/// Float key transform: total order matching `<` for non-NaN values
/// (negative floats get all bits flipped, positive ones the sign bit).
fn float_key(v: f64) -> u64 {
    let bits = v.to_bits();
    if bits >> 63 == 1 {
        !bits
    } else {
        bits | (1u64 << 63)
    }
}

/// `radixSort(first, last)` for signed integers.
pub fn radix_sort(data: &mut [i64]) {
    stable_radix_sort_by_key(data, |&v| signed_key(v));
}

/// `radixSort(first, last)` for unsigned integers.
pub fn radix_sort_unsigned(data: &mut [u64]) {
    stable_radix_sort_by_key(data, |&v| v);
}

/// `radixSort(first, last)` for 32-bit signed integers.
pub fn radix_sort_i32(data: &mut [i32]) {
    stable_radix_sort_by_key(data, |&v| signed_key(v as i64));
}

/// `radixSort(first, last)` for doubles (NaNs sort by bit pattern).
pub fn radix_sort_f64(data: &mut [f64]) {
    stable_radix_sort_by_key(data, |&v| float_key(v));
}

/// `radixSort(first, last, functor)` with a signed key functor.
pub fn radix_sort_by<T: Clone, F: Fn(&T) -> i64>(data: &mut [T], key: F) {
    stable_radix_sort_by_key(data, |v| signed_key(key(v)));
}

/// `stableRadixSort(first, last, functor)`: equal keys keep their
/// original relative order (every pass above is stable).
pub fn stable_radix_sort<T: Clone, F: Fn(&T) -> i64>(data: &mut [T], key: F) {
    radix_sort_by(data, key);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_signed() {
        let mut v: Vec<i64> = (0..500)
            .map(|i| (i * 2_654_435_761i64) % 10007 - 5000)
            .collect();
        let mut expect = v.clone();
        expect.sort();
        radix_sort(&mut v);
        assert_eq!(v, expect);
    }

    #[test]
    fn sorts_unsigned_and_float() {
        let mut u = vec![9u64, 0, u64::MAX, 3, 1 << 40, 3];
        radix_sort_unsigned(&mut u);
        assert_eq!(u, vec![0, 3, 3, 9, 1 << 40, u64::MAX]);

        let mut f = vec![1.5f64, -0.0, 0.0, -3.25, 1e300, -1e-300, 2.0];
        radix_sort_f64(&mut f);
        let mut expect = vec![1.5f64, -0.0, 0.0, -3.25, 1e300, -1e-300, 2.0];
        expect.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(f, expect);
    }

    #[test]
    fn stable_for_equal_keys() {
        let mut v: Vec<(i64, usize)> = (0..100).map(|i| ((i % 5) as i64, i)).collect();
        stable_radix_sort(&mut v, |e| e.0);
        for w in v.windows(2) {
            assert!(w[0].0 <= w[1].0);
            if w[0].0 == w[1].0 {
                assert!(w[0].1 < w[1].1, "stability violated");
            }
        }
    }

    #[test]
    fn empty_and_single() {
        let mut v: Vec<i64> = Vec::new();
        radix_sort(&mut v);
        let mut w = vec![42i64];
        radix_sort(&mut w);
        assert_eq!(w, vec![42]);
        let mut x = vec![5i32, -1, 5, 0];
        radix_sort_i32(&mut x);
        assert_eq!(x, vec![-1, 0, 5, 5]);
    }
}
