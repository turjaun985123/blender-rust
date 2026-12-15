//! Port of upstream Blender file `intern/guardedalloc/MEM_safe_multiply.h`.
//!
//! Overflow-safe multiplication used by the array allocation entry points:
//! a fast path when both operands fit in half the word size, otherwise a
//! divide-back verification. On overflow the result is zeroed and `false`
//! is returned. The signed 64-bit overload additionally rejects negative
//! operands and results above `i64::MAX`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/MEM_safe_multiply.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 65;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Safe multiplication guarding against overflow, fast in the average case.
///
/// Mirrors `MEM_size_safe_multiply(size_t, size_t, size_t *)`: writes the
/// product (or 0 on overflow) into `result` and reports success.
#[must_use]
pub fn mem_size_safe_multiply(a: usize, b: usize, result: &mut usize) -> bool {
    // A `usize` with its high-half bits all set to 1.
    let high_bits: usize = usize::MAX << (core::mem::size_of::<usize>() * 8 / 2);
    let product = a.wrapping_mul(b);
    if product == 0 {
        *result = 0;
        // Zero product is only genuine when an operand was zero.
        return a == 0 || b == 0;
    }
    // If both operands fit in N/2 bits their product fits in N bits without
    // overflow; otherwise verify with a divide.
    if (high_bits & (a | b)) == 0 || product / b == a {
        *result = product;
        return true;
    }
    *result = 0;
    false
}

/// Same as [`mem_size_safe_multiply`] for signed 64-bit integers.
///
/// Negative operands are always an overflow here, because the result is a
/// memory size; so is any product above `i64::MAX`.
#[must_use]
pub fn mem_size_safe_multiply_i64(a: i64, b: i64, result: &mut i64) -> bool {
    // Fast path: both operands below 2^31 in the unsigned view (which also
    // excludes negatives, whose high bits are set).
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

/// Convenience wrapper returning the product directly, `None` on overflow.
#[must_use]
pub fn checked_size_multiply(a: usize, b: usize) -> Option<usize> {
    let mut result = 0usize;
    if mem_size_safe_multiply(a, b, &mut result) {
        Some(result)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usize_cases() {
        let mut r = 123usize;
        assert!(mem_size_safe_multiply(0, usize::MAX, &mut r));
        assert_eq!(r, 0);
        assert!(mem_size_safe_multiply(123, 456, &mut r));
        assert_eq!(r, 123 * 456);
        assert!(mem_size_safe_multiply(1, usize::MAX, &mut r));
        assert_eq!(r, usize::MAX);
        assert!(!mem_size_safe_multiply(usize::MAX, 2, &mut r));
        assert_eq!(r, 0);
        assert!(!mem_size_safe_multiply(usize::MAX / 2 + 1, 2, &mut r));
        assert_eq!(r, 0);
    }

    #[test]
    fn i64_cases() {
        let mut r = 123i64;
        assert!(mem_size_safe_multiply_i64(123, 456, &mut r));
        assert_eq!(r, 123 * 456);
        assert!(!mem_size_safe_multiply_i64(-5, -5, &mut r));
        assert_eq!(r, 0);
        assert!(!mem_size_safe_multiply_i64(i64::MAX, 2, &mut r));
        assert_eq!(r, 0);
        if core::mem::size_of::<usize>() >= core::mem::size_of::<i64>() {
            assert!(mem_size_safe_multiply_i64(1, i64::MAX, &mut r));
            assert_eq!(r, i64::MAX);
        }
    }

    #[test]
    fn agrees_with_checked_mul() {
        for (a, b) in [(0, 0), (3, 7), (usize::MAX, 1), (usize::MAX, 3), (1 << 20, 1 << 20)] {
            assert_eq!(checked_size_multiply(a, b), a.checked_mul(b));
        }
    }
}
