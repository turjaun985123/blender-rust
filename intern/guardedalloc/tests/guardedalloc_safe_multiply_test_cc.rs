//! Port of `intern/guardedalloc/tests/guardedalloc_safe_multiply_test.cc`.
//!
//! `expect_ok` / `expect_overflow` helpers plus the `size_t` and `int64_t`
//! case tables, run against a local copy of the safe-multiply logic (each
//! file in this program is self-contained). Overflow must also zero the
//! result, which the helpers assert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/tests/guardedalloc_safe_multiply_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 84;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Local stand-in for `MEM_size_safe_multiply(size_t, size_t, size_t *)`.
fn mem_size_safe_multiply(a: usize, b: usize, result: &mut usize) -> bool {
    let high_bits: usize = usize::MAX << (core::mem::size_of::<usize>() * 8 / 2);
    let product = a.wrapping_mul(b);
    if product == 0 {
        *result = 0;
        return a == 0 || b == 0;
    }
    if (high_bits & (a | b)) == 0 || product / b == a {
        *result = product;
        return true;
    }
    *result = 0;
    false
}

/// Local stand-in for `MEM_size_safe_multiply(int64_t, int64_t, int64_t *)`.
fn mem_size_safe_multiply_i64(a: i64, b: i64, result: &mut i64) -> bool {
    if ((a as u64) | (b as u64)) >> 31 == 0 {
        *result = a * b;
        return true;
    }
    *result = 0;
    if a < 0 || b < 0 {
        return false;
    }
    if core::mem::size_of::<usize>() < core::mem::size_of::<i64>()
        && ((a as u64) > usize::MAX as u64 || (b as u64) > usize::MAX as u64)
    {
        return false;
    }
    let mut product: usize = 0;
    if !mem_size_safe_multiply(a as usize, b as usize, &mut product)
        || (product as u64) > (i64::MAX as u64)
    {
        return false;
    }
    *result = product as i64;
    true
}

/// `expect_ok<size_t>`: succeeds with exactly the expected product.
pub fn expect_ok_usize(a: usize, b: usize, expected: usize) {
    let mut result = 123usize;
    assert!(mem_size_safe_multiply(a, b, &mut result), "expected ok for {a} * {b}");
    assert_eq!(result, expected, "wrong product for {a} * {b}");
}

/// `expect_overflow<size_t>`: fails and zeroes the result.
pub fn expect_overflow_usize(a: usize, b: usize) {
    let mut result = 123usize;
    assert!(!mem_size_safe_multiply(a, b, &mut result), "expected overflow for {a} * {b}");
    assert_eq!(result, 0, "overflow must zero the result for {a} * {b}");
}

/// `expect_ok<int64_t>`.
pub fn expect_ok_i64(a: i64, b: i64, expected: i64) {
    let mut result = 123i64;
    assert!(mem_size_safe_multiply_i64(a, b, &mut result), "expected ok for {a} * {b}");
    assert_eq!(result, expected, "wrong product for {a} * {b}");
}

/// `expect_overflow<int64_t>`.
pub fn expect_overflow_i64(a: i64, b: i64) {
    let mut result = 123i64;
    assert!(!mem_size_safe_multiply_i64(a, b, &mut result), "expected overflow for {a} * {b}");
    assert_eq!(result, 0, "overflow must zero the result for {a} * {b}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_multiply_size_t() {
        // Value near overflow that should just fit.
        let near_overflow: usize = (1usize << (core::mem::size_of::<usize>() * 8 / 2)) - 1;

        expect_ok_usize(0, 0, 0);
        expect_ok_usize(0, 42, 0);
        expect_ok_usize(42, 0, 0);
        expect_ok_usize(0, usize::MAX, 0);
        expect_ok_usize(usize::MAX, 0, 0);
        expect_ok_usize(1, 1, 1);
        expect_ok_usize(123, 456, 123 * 456);
        expect_ok_usize(1, usize::MAX, usize::MAX);
        expect_ok_usize(usize::MAX, 1, usize::MAX);
        expect_ok_usize(near_overflow, near_overflow, near_overflow * near_overflow);
        expect_ok_usize(near_overflow + 1, 2, (near_overflow + 1) * 2);
        expect_ok_usize(usize::MAX / 2, 2, (usize::MAX / 2) * 2);
        expect_ok_usize(usize::MAX / 1234567, 1234567, (usize::MAX / 1234567) * 1234567);

        expect_overflow_usize(usize::MAX, 2);
        expect_overflow_usize(2, usize::MAX);
        expect_overflow_usize(usize::MAX, usize::MAX);
        expect_overflow_usize(usize::MAX / 2 + 1, 2);
        expect_overflow_usize(usize::MAX, 12345567);
    }

    #[test]
    fn safe_multiply_int64() {
        expect_ok_i64(0, 0, 0);
        expect_ok_i64(0, 42, 0);
        expect_ok_i64(42, 0, 0);
        expect_ok_i64(1, 1, 1);
        expect_ok_i64(123, 456, 123 * 456);
        expect_ok_i64(2147483647, 2147483647, 2147483647i64 * 2147483647);

        if core::mem::size_of::<usize>() >= core::mem::size_of::<i64>() {
            // OK on 64 bit.
            expect_ok_i64(1, i64::MAX, i64::MAX);
            expect_ok_i64(1i64 << 31, 2, 1i64 << 32);
            expect_ok_i64(i64::MAX / 2, 2, (i64::MAX / 2) * 2);
        } else {
            // Overflow on 32 bit.
            expect_overflow_i64(1, i64::MAX);
            expect_overflow_i64(1i64 << 31, 2);
            expect_overflow_i64(i64::MAX / 2, 2);
        }

        expect_overflow_i64(-1, 1);
        expect_overflow_i64(1, -1);
        expect_overflow_i64(-5, -5);
        expect_overflow_i64(i64::MIN, 1);
        expect_overflow_i64(-1000000, 1000000);
        expect_overflow_i64(i64::MAX, 2);
        expect_overflow_i64(2, i64::MAX);
        expect_overflow_i64(i64::MAX, i64::MAX);
        expect_overflow_i64(i64::MAX / 2 + 1, 2);
    }
}
