//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_anonymous_attribute_make.hh` (commit 7d892b4e).
//! Generates anonymous attribute names by hashing a descriptive string.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_anonymous_attribute_make.hh";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written-partial: FNV-1a 128-bit stand-in instead of XXH3-128 (no xxhash dependency); name format `.a_{low:x}{high:x}` matches, hash values differ from upstream";

/// Concatenate the string forms of `args`, hash them, and return an
/// anonymous attribute name `.a_<low64 hex><high64 hex>`.
pub fn hash_to_anonymous_attribute_name(args: &[&dyn std::fmt::Display]) -> String {
    let mut long_name = String::new();
    for arg in args { long_name.push_str(&arg.to_string()); }
    let (low, high) = hash128(long_name.as_bytes());
    format!(".a_{low:x}{high:x}")
}

/// Convenience form for a single descriptive string.
pub fn hash_str_to_anonymous_attribute_name(name: &str) -> String {
    let (low, high) = hash128(name.as_bytes());
    format!(".a_{low:x}{high:x}")
}

/// FNV-1a over two independent 64-bit lanes (different offset bases).
fn hash128(bytes: &[u8]) -> (u64, u64) {
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let (mut low, mut high) = (0xcbf2_9ce4_8422_2325u64, 0x8422_2325_cbf2_9ce4u64);
    for &b in bytes {
        low = (low ^ b as u64).wrapping_mul(PRIME);
        high = (high ^ (b as u64).rotate_left(17)).wrapping_mul(PRIME);
    }
    (low, high)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn name_shape_and_stability() {
        let a = hash_to_anonymous_attribute_name(&[&"node", &42]);
        assert!(a.starts_with(".a_"));
        assert_eq!(a, hash_to_anonymous_attribute_name(&[&"node", &42]));
        assert_ne!(a, hash_str_to_anonymous_attribute_name("other"));
    }
}
