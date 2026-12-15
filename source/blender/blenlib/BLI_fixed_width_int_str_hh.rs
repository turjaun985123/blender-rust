//! Rust port of upstream Blender file `source/blender/blenlib/BLI_fixed_width_int_str.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_fixed_width_int_str.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 79;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! String conversion for fixed-width integers (upstream uses GMP;
//! this is a self-contained base conversion over u32 limbs,
//! little-endian, matching the `fixed_width_int` port's layout).

/// Parse `text` in `base` (2..=36) into little-endian u32 limbs.
/// Overflow wraps, as upstream's fixed-size extraction does.
/// Returns `None` on an empty string or invalid digit.
pub fn uint_limbs_from_str<const S: usize>(text: &str, base: u32) -> Option<[u32; S]> {
    if text.is_empty() || !(2..=36).contains(&base) {
        return None;
    }
    let mut v = [0u32; S];
    for ch in text.chars() {
        let digit = ch.to_digit(base)?;
        let mut carry = u64::from(digit);
        for limb in &mut v {
            let cur = u64::from(*limb) * u64::from(base) + carry;
            *limb = cur as u32;
            carry = cur >> 32;
        }
    }
    Some(v)
}

/// Format little-endian u32 limbs in `base` (2..=36), lower-case.
pub fn uint_limbs_to_string(limbs: &[u32], base: u32) -> String {
    assert!((2..=36).contains(&base));
    let mut work: Vec<u32> = limbs.to_vec();
    while work.len() > 1 && *work.last().unwrap() == 0 {
        work.pop();
    }
    if work.iter().all(|&x| x == 0) {
        return "0".to_string();
    }
    let mut digits = Vec::new();
    while work.iter().any(|&x| x != 0) {
        let mut rem = 0u64;
        for limb in work.iter_mut().rev() {
            let cur = (rem << 32) | u64::from(*limb);
            *limb = (cur / u64::from(base)) as u32;
            rem = cur % u64::from(base);
        }
        digits.push(char::from_digit(rem as u32, base).unwrap());
    }
    digits.iter().rev().collect()
}

/// Signed parse: optional leading `-`, two's-complement result.
pub fn int_limbs_from_str<const S: usize>(text: &str, base: u32) -> Option<[u32; S]> {
    if let Some(rest) = text.strip_prefix('-') {
        let mut v = uint_limbs_from_str::<S>(rest, base)?;
        // Negate: invert and add one.
        let mut carry = 1u64;
        for limb in &mut v {
            let cur = u64::from(!*limb) + carry;
            *limb = cur as u32;
            carry = cur >> 32;
        }
        Some(v)
    } else {
        uint_limbs_from_str::<S>(text, base)
    }
}

/// Signed format: `-` prefix when the top bit is set.
pub fn int_limbs_to_string(limbs: &[u32], base: u32) -> String {
    let negative = limbs.last().is_some_and(|top| top & (1u32 << 31) != 0);
    if !negative {
        return uint_limbs_to_string(limbs, base);
    }
    let mut v: Vec<u32> = limbs.iter().map(|x| !x).collect();
    let mut carry = 1u64;
    for limb in &mut v {
        let cur = u64::from(*limb) + carry;
        *limb = cur as u32;
        carry = cur >> 32;
    }
    format!("-{}", uint_limbs_to_string(&v, base))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let v = uint_limbs_from_str::<4>("340282366920938463463374607431768211455", 10).unwrap();
        assert_eq!(v, [u32::MAX; 4]);
        assert_eq!(uint_limbs_to_string(&v, 10),
                   "340282366920938463463374607431768211455");
        assert_eq!(uint_limbs_to_string(&[255], 16), "ff");
        assert_eq!(uint_limbs_from_str::<2>("zz", 10), None);
        let neg = int_limbs_from_str::<4>("-12345", 10).unwrap();
        assert_eq!(int_limbs_to_string(&neg, 10), "-12345");
        assert_eq!(int_limbs_to_string(&[0, 0], 10), "0");
    }
}
