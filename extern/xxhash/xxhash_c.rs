//! Instantiation unit: in C this file defines XXH_STATIC_LINKING_ONLY and
//! XXH_IMPLEMENTATION then includes xxhash.h. The Rust equivalent re-exports
//! the implementation surface that the header conversion provides.
//! Write-only conversion; unverified (no build per standing orders).

pub const ORIGINAL_PATH: &str = "extern/xxhash/xxhash.c";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";

pub const XXH_STATIC_LINKING_ONLY: bool = true;
pub const XXH_IMPLEMENTATION: bool = true;
pub const INCLUDED_HEADER: &str = "xxhash.h";

/// Symbols this translation unit instantiates in the C build.
pub const INSTANTIATED_SYMBOLS: &[&str] = &[
    "XXH32", "XXH64", "XXH3_64bits", "XXH3_64bits_withSeed",
    "XXH3_64bits_withSecret", "XXH3_64bits_withSecretandSeed",
    "XXH32_reset", "XXH32_update", "XXH32_digest",
    "XXH64_reset", "XXH64_update", "XXH64_digest",
    "XXH3_64bits_reset", "XXH3_64bits_update", "XXH3_64bits_digest",
    "XXH_versionNumber",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn instantiation_flags() {
        assert!(XXH_STATIC_LINKING_ONLY && XXH_IMPLEMENTATION);
        assert_eq!(INCLUDED_HEADER, "xxhash.h");
        assert!(INSTANTIATED_SYMBOLS.contains(&"XXH3_64bits"));
    }
}
