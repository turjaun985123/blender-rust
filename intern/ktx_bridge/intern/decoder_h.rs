//! Rust counterpart of upstream Blender file
//! `intern/ktx_bridge/intern/decoder.h`.
//!
//! The decoder half of the KTX bridge C ABI: load a KTX2 file
//! (transcoding Basis Universal supercompression to raw RGBA8 when
//! needed, so pixel access always returns plain pixels), query its
//! dimensions, read pixels as normalized floats flipped to
//! Blender's bottom-to-top row order, and destroy the texture.
//! Return values are `ktx_error_code_e` codes (0 = success).
//!
//! The declaration surface is a trait over a stand-in texture
//! type; the implementation is in `decoder.cpp`'s counterpart.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ktx_bridge/intern/decoder.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 28;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The exported decoder functions, in declaration order. All are
/// `API(...)` functions: `extern "C"`, dllexport + `__cdecl` under
/// MSVC (see `common.h`'s counterpart).
pub const EXPORTED_FUNCTIONS: &[&str] = &[
    "decodeFromFile",
    "getImageInfo",
    "getImageDataFloat",
    "destroyTexture",
];

/// `ktx_error_code_e` values the bridge returns. Discriminants are
/// the libktx values; only the codes this module produces are
/// modeled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum KtxErrorCode {
    /// `KTX_SUCCESS`
    Success = 0,
    /// `KTX_INVALID_OPERATION`
    InvalidOperation = 10,
    /// `KTX_INVALID_VALUE`
    InvalidValue = 11,
    /// `KTX_UNSUPPORTED_FEATURE`
    UnsupportedFeature = 17,
}

impl KtxErrorCode {
    /// The numeric code returned across the C ABI.
    pub fn code(self) -> i32 {
        self as i32
    }

    /// Whether this is `KTX_SUCCESS`.
    pub fn is_success(self) -> bool {
        self == KtxErrorCode::Success
    }
}

/// Image dimensions and level-0 data size, as written through
/// `getImageInfo`'s out-parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
    pub data_size: usize,
}

/// The decoder C ABI as a trait over a stand-in texture type `T`
/// (the original's opaque `ktxTexture2 *`).
pub trait DecoderApi<T> {
    /// `decodeFromFile`: load a KTX2 file and, if needed (e.g.
    /// Basis Universal supercompression), transcode it to raw
    /// RGBA8. On failure the error code is returned and no texture
    /// is produced (the original nulls the out-parameter).
    fn decode_from_file(&mut self, filename: &str) -> Result<T, KtxErrorCode>;

    /// `getImageInfo`: base width/height and level-0 data size;
    /// `KTX_INVALID_VALUE` for a null texture.
    fn get_image_info(&self, texture: Option<&T>) -> Result<ImageInfo, KtxErrorCode>;

    /// `getImageDataFloat`: normalize each RGBA8 byte to a [0, 1]
    /// float and flip rows so the result is bottom-to-top,
    /// matching Blender's `ImBuf`/`Image.pixels` convention (KTX
    /// stores rows top-to-bottom). `destination_size` is in bytes,
    /// as in the original, and must cover the float data.
    fn get_image_data_float(
        &self,
        texture: Option<&T>,
        destination: &mut [f32],
        destination_size: usize,
    ) -> KtxErrorCode;

    /// `destroyTexture`: destroy a texture; null is accepted.
    fn destroy_texture(&mut self, texture: Option<T>);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_surface() {
        assert_eq!(EXPORTED_FUNCTIONS.len(), 4);
        assert_eq!(EXPORTED_FUNCTIONS[0], "decodeFromFile");
        assert_eq!(EXPORTED_FUNCTIONS[3], "destroyTexture");
    }

    #[test]
    fn error_code_values() {
        assert_eq!(KtxErrorCode::Success.code(), 0);
        assert!(KtxErrorCode::Success.is_success());
        assert_eq!(KtxErrorCode::InvalidOperation.code(), 10);
        assert_eq!(KtxErrorCode::InvalidValue.code(), 11);
        assert_eq!(KtxErrorCode::UnsupportedFeature.code(), 17);
        assert!(!KtxErrorCode::InvalidValue.is_success());
    }
}
