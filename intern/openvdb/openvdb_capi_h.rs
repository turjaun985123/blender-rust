//! Rust model of upstream Blender file `intern/openvdb/openvdb_capi.h`.
//!
//! The original is the C interface of the OpenVDB bridge: a single
//! `extern "C"` declaration, `int OpenVDB_getVersionHex(void)`,
//! wrapped in an include guard so plain C translation units can query
//! the linked OpenVDB version without pulling in any C++ headers.
//! This file mirrors that contract: the symbol name and signature as
//! data, a function-pointer type with the same shape, a trait for
//! providers of the query, and helpers for decoding the packed
//! version integer the query returns.
//!
//! Version packing follows the OpenVDB convention the symbol name
//! advertises: the value is `major << 24 | minor << 16 | patch << 8`
//! style hex packing (`0xMMmmpp00`-shaped, e.g. version 11.0.0 packs
//! as `0x0B000000`). The decode helpers below accept that layout; the
//! low byte is preserved separately so no information is lost even if
//! a future library uses it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/openvdb/openvdb_capi.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 18;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Include-guard macro name used by the original header.
pub const INCLUDE_GUARD: &str = "__OPENVDB_CAPI_H__";

/// Exact C symbol name of the single declared function.
pub const GET_VERSION_HEX_SYMBOL: &str = "OpenVDB_getVersionHex";

/// Signature of `OpenVDB_getVersionHex`: no arguments, returns the
/// packed library version as a C `int`. Safe `extern "C"` function
/// pointer type; obtaining one from a real linked library is the
/// caller's (unsafe) FFI concern and is not done here.
pub type OpenVdbGetVersionHexFn = extern "C" fn() -> i32;

/// A provider of the version query, standing in for the linked
/// OpenVDB library behind the C ABI.
pub trait OpenVdbVersionProvider {
    /// Packed version integer, as `OpenVDB_getVersionHex` returns.
    fn version_hex(&self) -> i32;
}

/// Blanket provider for any closure with the query's shape, so tests
/// and stubs can stand in for the library without FFI.
impl<F: Fn() -> i32> OpenVdbVersionProvider for F {
    fn version_hex(&self) -> i32 {
        self()
    }
}

/// Decoded form of a packed OpenVDB version integer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OpenVdbVersion {
    /// Major version (most significant byte).
    pub major: u8,
    /// Minor version (second byte).
    pub minor: u8,
    /// Patch version (third byte).
    pub patch: u8,
    /// Low byte, unused by the classic packing but preserved.
    pub low: u8,
}

impl OpenVdbVersion {
    /// Decode a packed version integer as returned by the C query.
    /// The bit pattern is reinterpreted unsigned, so values with the
    /// top bit set still decode byte-wise.
    pub const fn from_hex_packed(packed: i32) -> Self {
        let bits = packed as u32;
        Self {
            major: (bits >> 24) as u8,
            minor: (bits >> 16) as u8,
            patch: (bits >> 8) as u8,
            low: bits as u8,
        }
    }

    /// Pack back into the integer form; exact inverse of
    /// [`OpenVdbVersion::from_hex_packed`].
    pub const fn to_hex_packed(self) -> i32 {
        (((self.major as u32) << 24)
            | ((self.minor as u32) << 16)
            | ((self.patch as u32) << 8)
            | self.low as u32) as i32
    }

    /// Whether this version is at least `major.minor.patch`,
    /// ignoring the low byte. The usual feature-gate check callers
    /// perform on the query result.
    pub const fn is_at_least(self, major: u8, minor: u8, patch: u8) -> bool {
        self.major > major
            || (self.major == major
                && (self.minor > minor || (self.minor == minor && self.patch >= patch)))
    }
}

impl core::fmt::Display for OpenVdbVersion {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Query a provider and decode the result in one step — the Rust
/// analogue of calling the declared C function and interpreting its
/// return value.
pub fn query_version<P: OpenVdbVersionProvider + ?Sized>(provider: &P) -> OpenVdbVersion {
    OpenVdbVersion::from_hex_packed(provider.version_hex())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbol_and_guard_match_original() {
        assert_eq!(GET_VERSION_HEX_SYMBOL, "OpenVDB_getVersionHex");
        assert_eq!(INCLUDE_GUARD, "__OPENVDB_CAPI_H__");
    }

    #[test]
    fn packing_round_trips() {
        let v = OpenVdbVersion { major: 11, minor: 0, patch: 0, low: 0 };
        assert_eq!(v.to_hex_packed(), 0x0B00_0000);
        assert_eq!(OpenVdbVersion::from_hex_packed(0x0B00_0000), v);
        assert_eq!(v.to_string(), "11.0.0");
    }

    #[test]
    fn decode_preserves_every_byte() {
        let v = OpenVdbVersion::from_hex_packed(0x0A03_0201);
        assert_eq!((v.major, v.minor, v.patch, v.low), (10, 3, 2, 1));
        assert_eq!(v.to_hex_packed(), 0x0A03_0201);
    }

    #[test]
    fn at_least_compares_lexicographically() {
        let v = OpenVdbVersion::from_hex_packed(0x0B00_0000);
        assert!(v.is_at_least(11, 0, 0));
        assert!(v.is_at_least(10, 9, 9));
        assert!(!v.is_at_least(11, 0, 1));
        assert!(!v.is_at_least(12, 0, 0));
    }

    #[test]
    fn closure_provider_stands_in_for_library() {
        let stub = || 0x0A00_0000;
        assert_eq!(query_version(&stub).major, 10);
    }
}
