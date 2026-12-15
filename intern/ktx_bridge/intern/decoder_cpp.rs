//! Rust counterpart of upstream Blender file
//! `intern/ktx_bridge/intern/decoder.cpp`.
//!
//! Implements the decoder C ABI declared in `decoder.h`: load a
//! KTX2 file with libktx, transcode Basis Universal data to RGBA8
//! when needed (KHR_texture_basisu requires ETC1S or UASTC
//! encoding, so a transcode is always necessary for glTF usage),
//! sanity-check that the result really is RGBA8, and expose the
//! pixels as normalized floats in Blender's bottom-to-top row
//! order.
//!
//! Omission: the libktx calls themselves —
//! `ktxTexture2_CreateFromNamedFile`, `ktxTexture2_NeedsTranscoding`,
//! `ktxTexture2_TranscodeBasis`, `ktxTexture2_Destroy`,
//! `ktxTexture_GetImageSize`, `ktxTexture_GetImageOffset`,
//! `ktxTexture_GetData`, `ktxTexture_GetRowPitch` — are behind the
//! [`KtxDecodeBackend`] stand-in trait and a stand-in texture
//! holding the level-0 bytes. The control flow around them
//! (transcode-or-destroy, format checks, size checks, row flip and
//! normalization) is real logic, and every backend call is recorded
//! as an [`Action`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ktx_bridge/intern/decoder.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 103;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ktxTexture2_CreateFromNamedFile/NeedsTranscoding/TranscodeBasis/Destroy and ktxTexture_GetImageSize/GetImageOffset/GetData/GetRowPitch via KtxDecodeBackend stand-in trait over a stand-in texture; transcode/format/size checks and row-flip normalization are real";

/// `VK_FORMAT_R8G8B8A8_UNORM` from `common.h`.
pub const VK_FORMAT_R8G8B8A8_UNORM: u32 = 37;

/// `VK_FORMAT_R8G8B8A8_SRGB` from `common.h`.
pub const VK_FORMAT_R8G8B8A8_SRGB: u32 = 43;

/// `ktx_error_code_e` values this file returns, as raw codes.
/// Discriminants are the libktx values; the backend may also
/// surface other libktx codes, which pass through unchanged.
pub mod error_code {
    pub const KTX_SUCCESS: i32 = 0;
    pub const KTX_INVALID_OPERATION: i32 = 10;
    pub const KTX_INVALID_VALUE: i32 = 11;
    pub const KTX_UNSUPPORTED_FEATURE: i32 = 17;
}

/// `KTX_TEXTURE_CREATE_LOAD_IMAGE_DATA_BIT`: load image data into
/// memory at creation, the flag `decodeFromFile` passes.
pub const KTX_TEXTURE_CREATE_LOAD_IMAGE_DATA_BIT: u32 = 0x0000_0001;

/// Transcode target format; `KTX_TTF_RGBA32` is what the original
/// transcodes Basis data to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TranscodeFormat {
    /// `KTX_TTF_RGBA32`: unpacked 32-bit RGBA.
    Rgba32,
}

/// Stand-in for `ktxTexture2`: the fields the bridge reads
/// (`vkFormat`, `baseWidth`, `baseHeight`) plus the level-0 image
/// bytes and row pitch libktx would report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KtxTexture2 {
    pub vk_format: u32,
    pub base_width: u32,
    pub base_height: u32,
    /// Level-0 image data, rows top-to-bottom as stored in KTX.
    pub data: Vec<u8>,
    /// Bytes per row at level 0 (`ktxTexture_GetRowPitch`); for
    /// RGBA8 this is `base_width * 4`.
    pub row_pitch: u32,
}

impl KtxTexture2 {
    /// Whether the format is one of the two RGBA8 variants the
    /// bridge accepts after transcoding.
    pub fn is_rgba8(&self) -> bool {
        self.vk_format == VK_FORMAT_R8G8B8A8_UNORM
            || self.vk_format == VK_FORMAT_R8G8B8A8_SRGB
    }

    /// `ktxTexture_GetImageSize(texture, 0)`: level-0 byte size.
    pub fn image_size_level0(&self) -> usize {
        self.data.len()
    }
}

/// An external call the original makes into libktx, recorded
/// instead of executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// `ktxTexture2_CreateFromNamedFile(filename, flags, &tex)`.
    CreateFromNamedFile { filename: String, flags: u32 },
    /// `ktxTexture2_NeedsTranscoding(tex)`.
    NeedsTranscoding,
    /// `ktxTexture2_TranscodeBasis(tex, KTX_TTF_RGBA32, 0)`.
    TranscodeBasis { format: TranscodeFormat, flags: u32 },
    /// `ktxTexture2_Destroy(tex)`.
    Destroy,
}

/// The libktx entry points the decoder uses, as a stand-in trait.
/// Errors are raw `ktx_error_code_e` codes.
pub trait KtxDecodeBackend {
    fn create_from_named_file(
        &mut self,
        filename: &str,
        flags: u32,
    ) -> Result<KtxTexture2, i32>;
    fn needs_transcoding(&mut self, texture: &KtxTexture2) -> bool;
    fn transcode_basis(
        &mut self,
        texture: &mut KtxTexture2,
        format: TranscodeFormat,
        flags: u32,
    ) -> i32;
    fn destroy(&mut self, texture: KtxTexture2);
}

/// Counterpart of `decodeFromFile`: load `filename`, transcode to
/// RGBA8 if the texture needs it, and verify the format. Every
/// failure path after creation destroys the texture and yields no
/// texture (the original nulls the out-parameter), returning the
/// libktx error code — or `KTX_UNSUPPORTED_FEATURE` when the
/// format is not RGBA8, the sanity check for glTF files that do
/// not follow KHR_texture_basisu correctly.
pub fn decode_from_file(
    backend: &mut impl KtxDecodeBackend,
    filename: &str,
    actions: &mut Vec<Action>,
) -> Result<KtxTexture2, i32> {
    actions.push(Action::CreateFromNamedFile {
        filename: filename.to_string(),
        flags: KTX_TEXTURE_CREATE_LOAD_IMAGE_DATA_BIT,
    });
    let mut texture = backend
        .create_from_named_file(filename, KTX_TEXTURE_CREATE_LOAD_IMAGE_DATA_BIT)?;

    actions.push(Action::NeedsTranscoding);
    if backend.needs_transcoding(&texture) {
        actions.push(Action::TranscodeBasis {
            format: TranscodeFormat::Rgba32,
            flags: 0,
        });
        let result = backend.transcode_basis(&mut texture, TranscodeFormat::Rgba32, 0);
        if result != error_code::KTX_SUCCESS {
            actions.push(Action::Destroy);
            backend.destroy(texture);
            return Err(result);
        }
    }

    if !texture.is_rgba8() {
        actions.push(Action::Destroy);
        backend.destroy(texture);
        return Err(error_code::KTX_UNSUPPORTED_FEATURE);
    }

    Ok(texture)
}

/// Counterpart of `getImageInfo`: base dimensions and level-0 data
/// size; `KTX_INVALID_VALUE` for a null texture.
pub fn get_image_info(texture: Option<&KtxTexture2>) -> Result<(u32, u32, usize), i32> {
    let Some(texture) = texture else {
        return Err(error_code::KTX_INVALID_VALUE);
    };
    Ok((
        texture.base_width,
        texture.base_height,
        texture.image_size_level0(),
    ))
}

/// Counterpart of `getImageDataFloat`: normalize each RGBA8 byte
/// to [0, 1] and flip rows to bottom-to-top order.
/// `destination_size` is in bytes and must cover
/// `data_size * sizeof(float)`.
///
/// The original locates level 0 through
/// `ktxTexture_GetImageOffset`/`ktxTexture_GetData` and reports
/// `KTX_INVALID_OPERATION` if the offset lookup fails; the
/// stand-in texture holds the level-0 bytes directly, so that
/// failure is represented by data shorter than
/// `row_pitch * height`. Destination indexing follows the original
/// exactly, including its use of the row pitch as the float row
/// stride.
pub fn get_image_data_float(
    texture: Option<&KtxTexture2>,
    destination: &mut [f32],
    destination_size: usize,
) -> i32 {
    let Some(texture) = texture else {
        return error_code::KTX_INVALID_VALUE;
    };
    if !texture.is_rgba8() {
        return error_code::KTX_UNSUPPORTED_FEATURE;
    }

    let data_size = texture.image_size_level0();
    if destination_size < data_size * std::mem::size_of::<f32>() {
        return error_code::KTX_INVALID_VALUE;
    }

    let row_pitch = texture.row_pitch as usize;
    let height = texture.base_height as usize;
    if texture.data.len() < row_pitch * height
        || destination.len() < row_pitch * height
    {
        return error_code::KTX_INVALID_OPERATION;
    }

    // KTX stores rows top-to-bottom; Blender expects bottom-to-top.
    for y in 0..height {
        let src_row = &texture.data[y * row_pitch..(y + 1) * row_pitch];
        let dst_start = (height - 1 - y) * row_pitch;
        for (x, byte) in src_row.iter().enumerate() {
            destination[dst_start + x] = *byte as f32 / 255.0;
        }
    }

    error_code::KTX_SUCCESS
}

/// Counterpart of `destroyTexture`: destroy through the backend;
/// null (`None`) is accepted and does nothing.
pub fn destroy_texture(
    backend: &mut impl KtxDecodeBackend,
    texture: Option<KtxTexture2>,
    actions: &mut Vec<Action>,
) {
    if let Some(texture) = texture {
        actions.push(Action::Destroy);
        backend.destroy(texture);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeBackend {
        created: Result<KtxTexture2, i32>,
        needs_transcoding: bool,
        transcode_result: i32,
        transcoded_format: Option<u32>,
        destroy_count: usize,
    }

    impl FakeBackend {
        fn new(texture: KtxTexture2) -> Self {
            Self {
                created: Ok(texture),
                needs_transcoding: false,
                transcode_result: error_code::KTX_SUCCESS,
                transcoded_format: None,
                destroy_count: 0,
            }
        }
    }

    impl KtxDecodeBackend for FakeBackend {
        fn create_from_named_file(
            &mut self,
            _filename: &str,
            _flags: u32,
        ) -> Result<KtxTexture2, i32> {
            self.created.clone()
        }

        fn needs_transcoding(&mut self, _texture: &KtxTexture2) -> bool {
            self.needs_transcoding
        }

        fn transcode_basis(
            &mut self,
            texture: &mut KtxTexture2,
            _format: TranscodeFormat,
            _flags: u32,
        ) -> i32 {
            if let Some(format) = self.transcoded_format {
                texture.vk_format = format;
            }
            self.transcode_result
        }

        fn destroy(&mut self, _texture: KtxTexture2) {
            self.destroy_count += 1;
        }
    }

    fn rgba8_texture() -> KtxTexture2 {
        // 2x2 RGBA8: top row red/green, bottom row blue/white.
        KtxTexture2 {
            vk_format: VK_FORMAT_R8G8B8A8_SRGB,
            base_width: 2,
            base_height: 2,
            data: vec![
                255, 0, 0, 255, 0, 255, 0, 255, // top
                0, 0, 255, 255, 255, 255, 255, 255, // bottom
            ],
            row_pitch: 8,
        }
    }

    #[test]
    fn decode_plain_rgba8() {
        let mut backend = FakeBackend::new(rgba8_texture());
        let mut actions = Vec::new();
        let texture = decode_from_file(&mut backend, "tex.ktx2", &mut actions).unwrap();
        assert_eq!(texture.base_width, 2);
        assert_eq!(backend.destroy_count, 0);
        assert_eq!(
            actions,
            vec![
                Action::CreateFromNamedFile {
                    filename: "tex.ktx2".to_string(),
                    flags: KTX_TEXTURE_CREATE_LOAD_IMAGE_DATA_BIT,
                },
                Action::NeedsTranscoding,
            ]
        );
    }

    #[test]
    fn decode_transcodes_basis() {
        let mut compressed = rgba8_texture();
        compressed.vk_format = 0; // Basis: no VkFormat until transcoded.
        let mut backend = FakeBackend::new(compressed);
        backend.needs_transcoding = true;
        backend.transcoded_format = Some(VK_FORMAT_R8G8B8A8_UNORM);
        let mut actions = Vec::new();
        let texture = decode_from_file(&mut backend, "tex.ktx2", &mut actions).unwrap();
        assert_eq!(texture.vk_format, VK_FORMAT_R8G8B8A8_UNORM);
        assert!(actions.contains(&Action::TranscodeBasis {
            format: TranscodeFormat::Rgba32,
            flags: 0,
        }));
        assert_eq!(backend.destroy_count, 0);
    }

    #[test]
    fn decode_transcode_failure_destroys() {
        let mut backend = FakeBackend::new(rgba8_texture());
        backend.needs_transcoding = true;
        backend.transcode_result = 14; // KTX_TRANSCODE_FAILED passes through.
        let mut actions = Vec::new();
        assert_eq!(
            decode_from_file(&mut backend, "tex.ktx2", &mut actions),
            Err(14)
        );
        assert_eq!(backend.destroy_count, 1);
        assert_eq!(actions.last(), Some(&Action::Destroy));
    }

    #[test]
    fn decode_non_rgba8_is_unsupported_and_destroyed() {
        let mut rgb = rgba8_texture();
        rgb.vk_format = 29; // VK_FORMAT_R8G8B8_SRGB: not RGBA8.
        let mut backend = FakeBackend::new(rgb);
        let mut actions = Vec::new();
        assert_eq!(
            decode_from_file(&mut backend, "tex.ktx2", &mut actions),
            Err(error_code::KTX_UNSUPPORTED_FEATURE)
        );
        assert_eq!(backend.destroy_count, 1);
    }

    #[test]
    fn decode_create_failure_passes_through() {
        let mut backend = FakeBackend::new(rgba8_texture());
        backend.created = Err(3); // KTX_FILE_OPEN_FAILED.
        let mut actions = Vec::new();
        assert_eq!(
            decode_from_file(&mut backend, "missing.ktx2", &mut actions),
            Err(3)
        );
        assert_eq!(backend.destroy_count, 0);
        assert_eq!(actions.len(), 1);
    }

    #[test]
    fn image_info() {
        let texture = rgba8_texture();
        assert_eq!(get_image_info(Some(&texture)), Ok((2, 2, 16)));
        assert_eq!(
            get_image_info(None),
            Err(error_code::KTX_INVALID_VALUE)
        );
    }

    #[test]
    fn image_data_float_flips_and_normalizes() {
        let texture = rgba8_texture();
        let mut destination = [0.0f32; 16];
        let result = get_image_data_float(
            Some(&texture),
            &mut destination,
            destination.len() * 4,
        );
        assert_eq!(result, error_code::KTX_SUCCESS);
        // Bottom row first after the flip: blue, white, red, green.
        assert_eq!(
            destination,
            [
                0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, //
                1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0,
            ]
        );
    }

    #[test]
    fn image_data_float_rejections() {
        let texture = rgba8_texture();
        let mut destination = [0.0f32; 16];
        assert_eq!(
            get_image_data_float(None, &mut destination, 64),
            error_code::KTX_INVALID_VALUE
        );
        // Destination too small for data_size * sizeof(float).
        assert_eq!(
            get_image_data_float(Some(&texture), &mut destination, 63),
            error_code::KTX_INVALID_VALUE
        );
        let mut rgb = rgba8_texture();
        rgb.vk_format = 23;
        assert_eq!(
            get_image_data_float(Some(&rgb), &mut destination, 64),
            error_code::KTX_UNSUPPORTED_FEATURE
        );
    }

    #[test]
    fn destroy_accepts_null() {
        let mut backend = FakeBackend::new(rgba8_texture());
        let mut actions = Vec::new();
        destroy_texture(&mut backend, None, &mut actions);
        assert_eq!(backend.destroy_count, 0);
        assert!(actions.is_empty());
        destroy_texture(&mut backend, Some(rgba8_texture()), &mut actions);
        assert_eq!(backend.destroy_count, 1);
        assert_eq!(actions, vec![Action::Destroy]);
    }
}
