//! Rust counterpart of upstream Blender file
//! `intern/ktx_bridge/intern/encoder.h`.
//!
//! The encoder half of the KTX bridge C ABI: one function that
//! encodes a tightly packed RGB(A)8 pixel buffer as a Basis
//! Universal KTX2 file for glTF `KHR_texture_basisu`. The
//! parameter semantics documented in the original header are
//! captured in [`EncodeToFileParams`]; the implementation is in
//! `encoder.cpp`'s counterpart.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ktx_bridge/intern/encoder.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 29;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The exported encoder function. It is an `API(...)` function:
/// `extern "C"`, dllexport + `__cdecl` under MSVC (see
/// `common.h`'s counterpart).
pub const EXPORTED_FUNCTIONS: &[&str] = &["encodeToFile"];

/// Parameters of `encodeToFile`, in the original's order. The
/// pixel buffer itself is passed separately as a slice (the
/// original's `const unsigned char *pixels`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodeToFileParams<'a> {
    /// Output KTX2 file path.
    pub filename: &'a str,
    pub width: u32,
    pub height: u32,
    /// 3 or 4; rows are bottom-to-top, matching Blender's
    /// `Image.pixels` convention.
    pub channels: u32,
    /// Quality in [0, 100].
    pub quality: i32,
    /// Nonzero selects a UNORM `VkFormat` instead of sRGB, for data
    /// textures (normal maps, roughness, etc.) that must not be
    /// gamma-encoded.
    pub is_data: i32,
    /// Nonzero selects UASTC (higher quality, larger output)
    /// instead of ETC1S (smaller, lower quality, faster).
    pub use_uastc: i32,
    /// Additional Zstandard supercompression on top of UASTC, as a
    /// raw Zstd level in [0, 22] (0 disables it, 1 = fastest/lowest
    /// ratio, 22 = slowest/highest ratio). Ignored when `use_uastc`
    /// is false, since ETC1S cannot be Zstd-compressed.
    pub compress: i32,
}

/// The encoder C ABI as a trait. The return value is a
/// `ktx_error_code_e` code (0 = success), returned as `i32` to
/// match the original exactly, since libktx can produce codes
/// beyond the ones the bridge itself checks for.
pub trait EncoderApi {
    /// `encodeToFile`: encode `pixels` (tightly packed, bottom-to-
    /// top rows) as a Basis Universal KTX2 file at
    /// `params.filename`.
    fn encode_to_file(&mut self, pixels: Option<&[u8]>, params: &EncodeToFileParams) -> i32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_surface() {
        assert_eq!(EXPORTED_FUNCTIONS, &["encodeToFile"]);
    }

    #[test]
    fn params_fields() {
        let params = EncodeToFileParams {
            filename: "out.ktx2",
            width: 64,
            height: 64,
            channels: 4,
            quality: 80,
            is_data: 0,
            use_uastc: 1,
            compress: 3,
        };
        assert_eq!(params.filename, "out.ktx2");
        assert_eq!(params.channels, 4);
        assert_eq!(params.compress, 3);
    }
}
