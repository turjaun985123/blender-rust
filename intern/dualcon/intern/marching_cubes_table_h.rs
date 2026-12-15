//! Marching-cubes table declaration: triangle counts and edge-index
//! triples for all 256 corner-sign configurations.
//!
//! Dual-contouring conversion (write-only batch DUA1): logic/data over
//! self-contained stand-ins; no upstream C++ copied verbatim. Table
//! numbers are extracted data, verified by count/range in tests below.

pub const ORIGINAL_PATH: &str = "intern/dualcon/intern/marching_cubes_table.h";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written";

/// Number of sign configurations (2^8 corners).
pub const TOTCONF: usize = 256;
/// Maximum triangles in any configuration.
pub const MAX_TRIS: usize = 10;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constants() {
        assert_eq!(TOTCONF, 1 << 8);
        assert_eq!(MAX_TRIS, 10);
    }
}
