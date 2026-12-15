//! Rust port of `intern/cycles/hydra/geometry.cpp`: upstream this is a
//! dummy translation unit that only includes geometry.h + geometry.inl so
//! tooling sees the template. The port records that pairing.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/geometry.cpp";
pub const ORIGINAL_LINES: u32 = 9;
pub const STATUS: &str = "written";

/// Headers the dummy file pulls in, in order.
pub const INCLUDES: &[&str] = &["hydra/geometry.h", "hydra/geometry.inl"];
/// Purpose stated upstream.
pub const PURPOSE: &str = "dummy file to make clangd happy";
/// The file declares no symbols of its own.
pub const DECLARED_SYMBOLS: &[&str] = &[];

pub fn includes_header(name: &str) -> bool { INCLUDES.contains(&name) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dummy_tu_shape() {
        assert_eq!(INCLUDES.len(), 2);
        assert!(includes_header("hydra/geometry.inl"));
        assert!(DECLARED_SYMBOLS.is_empty());
    }
}
