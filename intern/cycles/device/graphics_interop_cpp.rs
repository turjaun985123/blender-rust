//! Rust port of `intern/cycles/device/graphics_interop.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/graphics_interop.cpp";
pub const ORIGINAL_LINES: u32 = 9;
pub const STATUS: &str = "written";

/// This translation unit intentionally defines nothing: it only pulls
/// in the graphics-interop header so the interface is compiled as
/// part of the device library. The descriptor below records that.
pub const DEFINES_SYMBOLS: bool = false;
pub const INCLUDED_HEADER: &str = "device/graphics_interop.h";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_translation_unit() {
        assert!(!DEFINES_SYMBOLS);
        assert_eq!(INCLUDED_HEADER, "device/graphics_interop.h");
    }
}
