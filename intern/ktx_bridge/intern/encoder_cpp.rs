//! Rust counterpart of upstream Blender file
//! `intern/ktx_bridge/intern/encoder.cpp`.
//!
//! Implements `encodeToFile` from `encoder.h`: validate the pixel
//! buffer, flip its rows from Blender's bottom-to-top order to
//! KTX's top-to-bottom, create a KTX2 texture in the RGB(A)8
//! format matching the channel count and data/color choice,
//! compress it with Basis Universal (UASTC or ETC1S, quality
//! mapped from [0, 100]), fix the color primaries for data
//! textures, optionally layer Zstd supercompression on UASTC, and
//! write the file. Every failure after creation destroys the
//! texture before returning the libktx error code.
//!
//! Omission: the libktx calls themselves — `ktxTexture2_Create`,
//! `ktxTexture_SetImageFromMemory`, `ktxTexture2_CompressBasisEx`,
//! `ktxTexture2_SetPrimaries`, `ktxTexture2_DeflateZstd`,
//! `ktxTexture_WriteToNamedFile`, `ktxTexture_Destroy` — are behind
//! the [`KtxEncodeBackend`] stand-in trait, and the libktx
//! constants `KTX_PACK_UASTC_MAX_LEVEL` and
//! `KTX_ETC1S_DEFAULT_COMPRESSION_LEVEL` are supplied symbolically
//! by the backend instead of as reproduced numeric values. The
//! validation, row flip, format/parameter computation, and
//! call sequencing with its destroy-on-error discipline are real
//! logic; every backend call is recorded as an [`Action`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ktx_bridge/intern/encoder.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 125;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ktxTexture2_Create/SetImageFromMemory/CompressBasisEx/SetPrimaries/DeflateZstd/WriteToNamedFile/Destroy via KtxEncodeBackend stand-in trait, KTX_PACK_UASTC_MAX_LEVEL and KTX_ETC1S_DEFAULT_COMPRESSION_LEVEL supplied symbolically by the backend; validation, row flip, format/quality mapping and destroy-on-error sequencing are real";

/// `VK_FORMAT_R8G8B8_UNORM` from `common.h`.
pub const VK_FORMAT_R8G8B8_UNORM: u32 = 23;

/// `VK_FORMAT_R8G8B8_SRGB` from `common.h`.
pub const VK_FORMAT_R8G8B8_SRGB: u32 = 29;

/// `VK_FORMAT_R8G8B8A8_UNORM` from `common.h`.
pub const VK_FORMAT_R8G8B8A8_UNORM: u32 = 37;

/// `VK_FORMAT_R8G8B8A8_SRGB` from `common.h`.
pub const VK_FORMAT_R8G8B8A8_SRGB: u32 = 43;

/// `ktx_error_code_e` values this file returns itself, as raw
/// codes; backend failures pass their libktx codes through.
pub mod error_code {
    pub const KTX_SUCCESS: i32 = 0;
    pub const KTX_INVALID_VALUE: i32 = 11;
}

/// Color primaries forced for data textures:
/// `KHR_DF_PRIMARIES_UNSPECIFIED`. `ktxTexture2_Create` always
/// writes BT709 primaries regardless of the source `VkFormat`, but
/// KHR_texture_basisu requires UNSPECIFIED for non-color data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Primaries {
    Unspecified,
}

/// Counterpart of `ktxTextureCreateInfo` as the original fills it:
/// a single 2D level/layer/face, no array, no generated mipmaps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureCreateInfo {
    pub vk_format: u32,
    pub base_width: u32,
    pub base_height: u32,
    pub base_depth: u32,
    pub num_dimensions: u32,
    pub num_levels: u32,
    pub num_layers: u32,
    pub num_faces: u32,
    pub is_array: bool,
    pub generate_mipmaps: bool,
}

/// ETC1S compression level: the original always uses libktx's
/// default (`KTX_ETC1S_DEFAULT_COMPRESSION_LEVEL`), kept symbolic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Etc1sCompressionLevel {
    Default,
}

/// Counterpart of `ktxBasisParams` as the original fills it.
/// `struct_size` is `sizeof(params)` in the original, recorded
/// symbolically since the C struct layout is libktx's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BasisParams {
    pub thread_count: u32,
    /// UASTC mode (`params.uastc`).
    pub uastc: bool,
    /// UASTC pack flags level, mapped from quality; meaningful
    /// only when `uastc` is set.
    pub uastc_level: i32,
    /// ETC1S compression level; meaningful only when `uastc` is
    /// not set.
    pub compression_level: Etc1sCompressionLevel,
    /// ETC1S quality level in [1, 255], mapped from quality;
    /// meaningful only when `uastc` is not set.
    pub quality_level: u32,
}

/// Opaque stand-in handle for the `ktxTexture2 *` being encoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KtxTexture2(pub u64);

/// An external call the original makes into libktx, recorded
/// instead of executed, in call order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// `ktxTexture2_Create(&create_info, KTX_TEXTURE_CREATE_ALLOC_STORAGE, &tex)`.
    Create { info: TextureCreateInfo },
    /// `ktxTexture_SetImageFromMemory(tex, 0, 0, 0, flipped, size)`.
    SetImageFromMemory { byte_length: usize },
    /// `ktxTexture2_CompressBasisEx(tex, &params)`.
    CompressBasisEx { params: BasisParams },
    /// `ktxTexture2_SetPrimaries(tex, KHR_DF_PRIMARIES_UNSPECIFIED)`.
    SetPrimaries { primaries: Primaries },
    /// `ktxTexture2_DeflateZstd(tex, level)`.
    DeflateZstd { level: u32 },
    /// `ktxTexture_WriteToNamedFile(tex, filename)`.
    WriteToNamedFile { filename: String },
    /// `ktxTexture_Destroy(tex)`.
    Destroy,
}

/// The libktx entry points the encoder uses, as a stand-in trait.
/// Errors are raw `ktx_error_code_e` codes.
pub trait KtxEncodeBackend {
    /// `KTX_PACK_UASTC_MAX_LEVEL`, the top of the UASTC level range
    /// quality is mapped onto.
    fn uastc_max_level(&self) -> i32;
    fn create(&mut self, info: &TextureCreateInfo) -> Result<KtxTexture2, i32>;
    fn set_image_from_memory(
        &mut self,
        texture: KtxTexture2,
        level: u32,
        layer: u32,
        face_slice: u32,
        data: &[u8],
    ) -> i32;
    fn compress_basis_ex(&mut self, texture: KtxTexture2, params: &BasisParams) -> i32;
    fn set_primaries(&mut self, texture: KtxTexture2, primaries: Primaries);
    fn deflate_zstd(&mut self, texture: KtxTexture2, level: u32) -> i32;
    fn write_to_named_file(&mut self, texture: KtxTexture2, filename: &str) -> i32;
    fn destroy(&mut self, texture: KtxTexture2);
}

/// The `VkFormat` for a channel count and data/color choice, as
/// the original selects it. `channels` is 3 or 4 (validated by the
/// caller); anything else takes the 4-channel branch, matching the
/// original's if/else.
pub fn vk_format_for(channels: u32, is_data: bool) -> u32 {
    if channels == 3 {
        if is_data {
            VK_FORMAT_R8G8B8_UNORM
        } else {
            VK_FORMAT_R8G8B8_SRGB
        }
    } else if is_data {
        VK_FORMAT_R8G8B8A8_UNORM
    } else {
        VK_FORMAT_R8G8B8A8_SRGB
    }
}

/// Map quality [0, 100] to a UASTC level in
/// [0, `uastc_max_level`], rounding to nearest and clamping, as
/// the original computes it.
pub fn uastc_level_for_quality(quality: i32, uastc_max_level: i32) -> i32 {
    let level = (quality as f32 / 100.0 * uastc_max_level as f32 + 0.5) as i32;
    level.clamp(0, uastc_max_level)
}

/// Map quality [0, 100] to an ETC1S quality level in [1, 255],
/// rounding and clamping, as the original computes it.
pub fn etc1s_quality_level(quality: i32) -> u32 {
    let level = (quality as f32 / 100.0 * 254.0 + 1.5) as i32;
    level.clamp(1, 255) as u32
}

/// Worker threads for Basis compression:
/// `max(1, hardware_concurrency)`.
pub fn basis_thread_count() -> u32 {
    std::thread::available_parallelism()
        .map(|count| count.get() as u32)
        .unwrap_or(1)
        .max(1)
}

/// Counterpart of `encodeToFile`. `pixels` is `None` for the
/// original's null pointer. Returns a `ktx_error_code_e` code.
///
/// Validation, in the original's order: null pixels or a channel
/// count other than 3/4, then width/height not multiples of 4
/// (KHR_texture_basisu requirement), each `KTX_INVALID_VALUE`
/// before any libktx call. Zstd supercompression applies only on
/// top of UASTC with `compress > 0`, clamped to [1, 22]: ETC1S
/// already sets its own supercompression scheme, and
/// `ktxTexture2_DeflateZstd` rejects textures whose scheme is not
/// none.
#[allow(clippy::too_many_arguments)]
pub fn encode_to_file(
    backend: &mut impl KtxEncodeBackend,
    filename: &str,
    pixels: Option<&[u8]>,
    width: u32,
    height: u32,
    channels: u32,
    quality: i32,
    is_data: i32,
    use_uastc: i32,
    compress: i32,
    actions: &mut Vec<Action>,
) -> i32 {
    let Some(pixels) = pixels else {
        return error_code::KTX_INVALID_VALUE;
    };
    if channels != 3 && channels != 4 {
        return error_code::KTX_INVALID_VALUE;
    }
    if width % 4 != 0 || height % 4 != 0 {
        return error_code::KTX_INVALID_VALUE;
    }

    // KTX2 stores rows top-to-bottom; `pixels` is bottom-to-top.
    let row_size = width as usize * channels as usize;
    let mut flipped = vec![0u8; row_size * height as usize];
    for y in 0..height as usize {
        let source_row = height as usize - 1 - y;
        let source = &pixels[source_row * row_size..];
        let take = row_size.min(source.len());
        flipped[y * row_size..y * row_size + take].copy_from_slice(&source[..take]);
    }

    let create_info = TextureCreateInfo {
        vk_format: vk_format_for(channels, is_data != 0),
        base_width: width,
        base_height: height,
        base_depth: 1,
        num_dimensions: 2,
        num_levels: 1,
        num_layers: 1,
        num_faces: 1,
        is_array: false,
        generate_mipmaps: false,
    };
    actions.push(Action::Create { info: create_info });
    let texture = match backend.create(&create_info) {
        Ok(texture) => texture,
        Err(code) => return code,
    };

    // From here on, every exit destroys the texture first.
    actions.push(Action::SetImageFromMemory {
        byte_length: flipped.len(),
    });
    let result = backend.set_image_from_memory(texture, 0, 0, 0, &flipped);
    if result != error_code::KTX_SUCCESS {
        actions.push(Action::Destroy);
        backend.destroy(texture);
        return result;
    }

    let params = if use_uastc != 0 {
        BasisParams {
            thread_count: basis_thread_count(),
            uastc: true,
            uastc_level: uastc_level_for_quality(quality, backend.uastc_max_level()),
            compression_level: Etc1sCompressionLevel::Default,
            quality_level: 0,
        }
    } else {
        BasisParams {
            thread_count: basis_thread_count(),
            uastc: false,
            uastc_level: 0,
            compression_level: Etc1sCompressionLevel::Default,
            quality_level: etc1s_quality_level(quality),
        }
    };
    actions.push(Action::CompressBasisEx { params });
    let result = backend.compress_basis_ex(texture, &params);
    if result != error_code::KTX_SUCCESS {
        actions.push(Action::Destroy);
        backend.destroy(texture);
        return result;
    }

    if is_data != 0 {
        actions.push(Action::SetPrimaries {
            primaries: Primaries::Unspecified,
        });
        backend.set_primaries(texture, Primaries::Unspecified);
    }

    if use_uastc != 0 && compress > 0 {
        let zstd_level = compress.clamp(1, 22) as u32;
        actions.push(Action::DeflateZstd { level: zstd_level });
        let result = backend.deflate_zstd(texture, zstd_level);
        if result != error_code::KTX_SUCCESS {
            actions.push(Action::Destroy);
            backend.destroy(texture);
            return result;
        }
    }

    actions.push(Action::WriteToNamedFile {
        filename: filename.to_string(),
    });
    let result = backend.write_to_named_file(texture, filename);
    actions.push(Action::Destroy);
    backend.destroy(texture);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeBackend {
        fail_at: Option<&'static str>,
        destroy_count: usize,
        image_data: Vec<u8>,
    }

    impl FakeBackend {
        fn new() -> Self {
            Self {
                fail_at: None,
                destroy_count: 0,
                image_data: Vec::new(),
            }
        }

        fn result(&self, step: &'static str) -> i32 {
            if self.fail_at == Some(step) {
                13 // KTX_OUT_OF_MEMORY, passed through.
            } else {
                error_code::KTX_SUCCESS
            }
        }
    }

    impl KtxEncodeBackend for FakeBackend {
        fn uastc_max_level(&self) -> i32 {
            3
        }

        fn create(&mut self, _info: &TextureCreateInfo) -> Result<KtxTexture2, i32> {
            if self.fail_at == Some("create") {
                Err(13)
            } else {
                Ok(KtxTexture2(1))
            }
        }

        fn set_image_from_memory(
            &mut self,
            _texture: KtxTexture2,
            _level: u32,
            _layer: u32,
            _face_slice: u32,
            data: &[u8],
        ) -> i32 {
            self.image_data = data.to_vec();
            self.result("set_image")
        }

        fn compress_basis_ex(
            &mut self,
            _texture: KtxTexture2,
            _params: &BasisParams,
        ) -> i32 {
            self.result("compress")
        }

        fn set_primaries(&mut self, _texture: KtxTexture2, _primaries: Primaries) {}

        fn deflate_zstd(&mut self, _texture: KtxTexture2, _level: u32) -> i32 {
            self.result("zstd")
        }

        fn write_to_named_file(&mut self, _texture: KtxTexture2, _filename: &str) -> i32 {
            self.result("write")
        }

        fn destroy(&mut self, _texture: KtxTexture2) {
            self.destroy_count += 1;
        }
    }

    /// 4x4 RGBA with each row filled by its bottom-to-top row index.
    fn pixels_4x4_rgba() -> Vec<u8> {
        let mut pixels = Vec::new();
        for row in 0..4u8 {
            pixels.extend(std::iter::repeat_n(row, 16));
        }
        pixels
    }

    #[test]
    fn validation_rejects_before_any_call() {
        let mut backend = FakeBackend::new();
        let mut actions = Vec::new();
        let pixels = pixels_4x4_rgba();
        // Null pixels.
        assert_eq!(
            encode_to_file(&mut backend, "o.ktx2", None, 4, 4, 4, 50, 0, 0, 0, &mut actions),
            error_code::KTX_INVALID_VALUE
        );
        // Bad channel count.
        assert_eq!(
            encode_to_file(
                &mut backend,
                "o.ktx2",
                Some(&pixels),
                4,
                4,
                2,
                50,
                0,
                0,
                0,
                &mut actions
            ),
            error_code::KTX_INVALID_VALUE
        );
        // Dimensions not multiples of 4.
        assert_eq!(
            encode_to_file(
                &mut backend,
                "o.ktx2",
                Some(&pixels),
                6,
                4,
                4,
                50,
                0,
                0,
                0,
                &mut actions
            ),
            error_code::KTX_INVALID_VALUE
        );
        assert!(actions.is_empty());
        assert_eq!(backend.destroy_count, 0);
    }

    #[test]
    fn format_selection() {
        assert_eq!(vk_format_for(3, true), VK_FORMAT_R8G8B8_UNORM);
        assert_eq!(vk_format_for(3, false), VK_FORMAT_R8G8B8_SRGB);
        assert_eq!(vk_format_for(4, true), VK_FORMAT_R8G8B8A8_UNORM);
        assert_eq!(vk_format_for(4, false), VK_FORMAT_R8G8B8A8_SRGB);
    }

    #[test]
    fn quality_mappings() {
        assert_eq!(uastc_level_for_quality(0, 3), 0);
        assert_eq!(uastc_level_for_quality(50, 3), 2);
        assert_eq!(uastc_level_for_quality(100, 3), 3);
        assert_eq!(uastc_level_for_quality(200, 3), 3);
        assert_eq!(uastc_level_for_quality(-50, 3), 0);
        assert_eq!(etc1s_quality_level(0), 1);
        assert_eq!(etc1s_quality_level(50), 128);
        assert_eq!(etc1s_quality_level(100), 255);
        assert_eq!(etc1s_quality_level(200), 255);
    }

    #[test]
    fn etc1s_color_encode_sequence_and_flip() {
        let mut backend = FakeBackend::new();
        let mut actions = Vec::new();
        let pixels = pixels_4x4_rgba();
        let result = encode_to_file(
            &mut backend,
            "out.ktx2",
            Some(&pixels),
            4,
            4,
            4,
            50,
            0,
            0,
            10, // compress ignored without UASTC.
            &mut actions,
        );
        assert_eq!(result, error_code::KTX_SUCCESS);
        // Rows flipped: top row of the KTX image is input row 3.
        assert_eq!(backend.image_data[0], 3);
        assert_eq!(backend.image_data[48], 0);
        assert_eq!(actions.len(), 5);
        assert!(matches!(actions[0], Action::Create { .. }));
        assert!(matches!(actions[1], Action::SetImageFromMemory { byte_length: 64 }));
        match actions[2] {
            Action::CompressBasisEx { params } => {
                assert!(!params.uastc);
                assert_eq!(params.quality_level, 128);
                assert_eq!(
                    params.compression_level,
                    Etc1sCompressionLevel::Default
                );
                assert!(params.thread_count >= 1);
            }
            ref other => panic!("unexpected action {other:?}"),
        }
        assert_eq!(
            actions[3],
            Action::WriteToNamedFile {
                filename: "out.ktx2".to_string()
            }
        );
        // Written, then destroyed exactly once.
        assert_eq!(actions[4], Action::Destroy);
        assert_eq!(backend.destroy_count, 1);
    }

    #[test]
    fn uastc_data_encode_with_zstd() {
        let mut backend = FakeBackend::new();
        let mut actions = Vec::new();
        let pixels = vec![0u8; 4 * 4 * 3];
        let result = encode_to_file(
            &mut backend,
            "normal.ktx2",
            Some(&pixels),
            4,
            4,
            3,
            100,
            1,
            1,
            30, // Clamped to 22.
            &mut actions,
        );
        assert_eq!(result, error_code::KTX_SUCCESS);
        match actions[0] {
            Action::Create { info } => {
                assert_eq!(info.vk_format, VK_FORMAT_R8G8B8_UNORM);
                assert_eq!(info.num_dimensions, 2);
                assert_eq!(info.num_levels, 1);
                assert!(!info.is_array);
                assert!(!info.generate_mipmaps);
            }
            ref other => panic!("unexpected action {other:?}"),
        }
        match actions[2] {
            Action::CompressBasisEx { params } => {
                assert!(params.uastc);
                assert_eq!(params.uastc_level, 3);
            }
            ref other => panic!("unexpected action {other:?}"),
        }
        assert_eq!(
            actions[3],
            Action::SetPrimaries {
                primaries: Primaries::Unspecified
            }
        );
        assert_eq!(actions[4], Action::DeflateZstd { level: 22 });
        assert_eq!(backend.destroy_count, 1);
    }

    #[test]
    fn failures_destroy_and_pass_code_through() {
        for step in ["set_image", "compress", "zstd", "write"] {
            let mut backend = FakeBackend::new();
            backend.fail_at = Some(step);
            let mut actions = Vec::new();
            let pixels = pixels_4x4_rgba();
            let result = encode_to_file(
                &mut backend,
                "out.ktx2",
                Some(&pixels),
                4,
                4,
                4,
                50,
                0,
                1,
                5,
                &mut actions,
            );
            assert_eq!(result, 13, "step {step}");
            assert_eq!(backend.destroy_count, 1, "step {step}");
            assert_eq!(actions.last(), Some(&Action::Destroy), "step {step}");
        }
        // Create failure: nothing to destroy.
        let mut backend = FakeBackend::new();
        backend.fail_at = Some("create");
        let mut actions = Vec::new();
        let pixels = pixels_4x4_rgba();
        assert_eq!(
            encode_to_file(
                &mut backend,
                "out.ktx2",
                Some(&pixels),
                4,
                4,
                4,
                50,
                0,
                0,
                0,
                &mut actions
            ),
            13
        );
        assert_eq!(backend.destroy_count, 0);
    }
}
