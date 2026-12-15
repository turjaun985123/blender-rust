//! Rust model of upstream Blender file `intern/openvdb/openvdb_capi.cc`.
//!
//! The original is the sole translation unit of the bridge and holds
//! exactly one definition: `OpenVDB_getVersionHex()` returns the
//! OpenVDB library's own `OPENVDB_LIBRARY_VERSION` constant, so C
//! callers learn the version of the library Blender was built and
//! linked against without including any OpenVDB header themselves.
//!
//! That constant's value comes from the installed OpenVDB headers
//! (`openvdb/version.h`, pulled in via `openvdb/openvdb.h`) and is
//! therefore not knowable from this repository alone. Rather than
//! invent a number, this file models the definition over a provider
//! stand-in for the linked library: [`openvdb_get_version_hex`] is
//! the bridge function with the library value injected, and
//! [`linked_library_version_hex`] is the seam where a real binding
//! would read the constant. Until that binding exists it reports
//! [`VERSION_UNKNOWN`] instead of a fabricated version.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/openvdb/openvdb_capi.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 11;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: value of OPENVDB_LIBRARY_VERSION from the linked OpenVDB library and the exported C symbol linkage";

/// Exact C symbol name this translation unit defines.
pub const GET_VERSION_HEX_SYMBOL: &str = "OpenVDB_getVersionHex";

/// Name of the OpenVDB constant the original returns.
pub const LIBRARY_VERSION_CONSTANT: &str = "OPENVDB_LIBRARY_VERSION";

/// Sentinel reported while no real OpenVDB binding supplies the
/// library constant. Zero is not a plausible packed version (major
/// version 0), so callers can distinguish "unknown" from any real
/// answer.
pub const VERSION_UNKNOWN: i32 = 0;

/// Stand-in for the linked OpenVDB library: the one fact this
/// translation unit needs from it.
pub trait OpenVdbLibrary {
    /// The library's `OPENVDB_LIBRARY_VERSION` value, packed as
    /// `major << 24 | minor << 16 | patch << 8`.
    fn library_version_hex(&self) -> i32;
}

/// Blanket stand-in for closures returning the packed version.
impl<F: Fn() -> i32> OpenVdbLibrary for F {
    fn library_version_hex(&self) -> i32 {
        self()
    }
}

/// The bridge definition itself: return the library's version
/// constant unchanged, exactly as the original one-liner does. No
/// masking, clamping or re-packing — callers compare the raw value.
pub fn openvdb_get_version_hex<L: OpenVdbLibrary + ?Sized>(library: &L) -> i32 {
    library.library_version_hex()
}

/// Seam for the real binding. With no linked OpenVDB available to
/// this self-contained conversion, this returns [`VERSION_UNKNOWN`];
/// a future FFI binding replaces this body with a read of
/// `OPENVDB_LIBRARY_VERSION` and nothing else changes.
pub fn linked_library_version_hex() -> i32 {
    VERSION_UNKNOWN
}

/// Whether a value from the version query is a real library answer
/// rather than the unknown sentinel.
pub const fn is_known_version(version_hex: i32) -> bool {
    version_hex != VERSION_UNKNOWN
}

/// Major-version byte of a packed version value, the field most
/// callers gate features on. Returns `None` for the unknown
/// sentinel so an absent library cannot masquerade as version 0.
pub const fn major_version(version_hex: i32) -> Option<u8> {
    if is_known_version(version_hex) {
        Some((version_hex as u32 >> 24) as u8)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_returns_library_constant_unchanged() {
        let library = || 0x0B00_0000;
        assert_eq!(openvdb_get_version_hex(&library), 0x0B00_0000);
        // Even unusual bit patterns pass through untouched.
        let odd = || -1;
        assert_eq!(openvdb_get_version_hex(&odd), -1);
    }

    #[test]
    fn unbound_library_reports_unknown_not_a_fabrication() {
        assert_eq!(linked_library_version_hex(), VERSION_UNKNOWN);
        assert!(!is_known_version(linked_library_version_hex()));
        assert_eq!(major_version(linked_library_version_hex()), None);
    }

    #[test]
    fn major_version_extracts_top_byte() {
        assert_eq!(major_version(0x0A03_0200), Some(10));
        assert!(is_known_version(0x0A03_0200));
    }

    #[test]
    fn symbol_and_constant_names_match_original() {
        assert_eq!(GET_VERSION_HEX_SYMBOL, "OpenVDB_getVersionHex");
        assert_eq!(LIBRARY_VERSION_CONSTANT, "OPENVDB_LIBRARY_VERSION");
    }
}
