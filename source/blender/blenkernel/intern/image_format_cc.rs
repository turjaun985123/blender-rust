//! Rust conversion of `image_format.cc`: image format settings —
//! imtype/ftype conversion, channel/depth validity, output path
//! construction, and ImageFormatData <-> ImBuf option translation.
//! Self-contained: format enums and option flags duplicated locally.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/image_format.cc";
pub const ORIGINAL_LINES: u32 = 1187;
pub const STATUS: &str = "written-partial: OCIO color-management settings \
(display/view/colorspace init, copy, role lookup), blend-file IO, FFmpeg \
MOV_validate_output_settings and codec bit-depths, and path-template \
variable substitution are not duplicated; colorspace names are carried as \
plain strings with the linear/data classification supplied by the caller";

// MediaType (DNA_scene_types.h).
pub const MEDIA_TYPE_IMAGE: i8 = 0;
pub const MEDIA_TYPE_MULTI_LAYER_IMAGE: i8 = 1;
pub const MEDIA_TYPE_VIDEO: i8 = 2;

// eMediaType_Legacy imtype values.
pub const R_IMF_IMTYPE_TARGA: i8 = 0;
pub const R_IMF_IMTYPE_IRIS: i8 = 1;
pub const R_IMF_IMTYPE_JPEG90: i8 = 4;
pub const R_IMF_IMTYPE_IRIZ: i8 = 7;
pub const R_IMF_IMTYPE_RAWTGA: i8 = 14;
pub const R_IMF_IMTYPE_PNG: i8 = 17;
pub const R_IMF_IMTYPE_BMP: i8 = 20;
pub const R_IMF_IMTYPE_RADHDR: i8 = 21;
pub const R_IMF_IMTYPE_TIFF: i8 = 22;
pub const R_IMF_IMTYPE_OPENEXR: i8 = 23;
pub const R_IMF_IMTYPE_FFMPEG: i8 = 24;
pub const R_IMF_IMTYPE_CINEON: i8 = 26;
pub const R_IMF_IMTYPE_DPX: i8 = 27;
pub const R_IMF_IMTYPE_MULTILAYER: i8 = 28;
pub const R_IMF_IMTYPE_DDS: i8 = 29;
pub const R_IMF_IMTYPE_JP2: i8 = 30;
pub const R_IMF_IMTYPE_PSD: i8 = 34;
pub const R_IMF_IMTYPE_WEBP: i8 = 35;
pub const R_IMF_IMTYPE_AVIF: i8 = 37;
pub const R_IMF_IMTYPE_INVALID: i8 = -1; // (char)255

// eImageFormatDepth bits.
pub const R_IMF_CHAN_DEPTH_8: i8 = 1 << 1;
pub const R_IMF_CHAN_DEPTH_10: i8 = 1 << 2;
pub const R_IMF_CHAN_DEPTH_12: i8 = 1 << 3;
pub const R_IMF_CHAN_DEPTH_16: i8 = 1 << 4;
pub const R_IMF_CHAN_DEPTH_32: i8 = 1 << 6;

// ImColorMode (DNA_image_enums.h).
pub const IM_COLOR_BW: i8 = 8;
pub const IM_COLOR_BW_A: i8 = 16;
pub const IM_COLOR_RGB: i8 = 24;
pub const IM_COLOR_RGBA: i8 = 32;

// Channel capability flags (BKE_image_format.hh).
pub const IMA_CHAN_FLAG_BW: i8 = 1 << 0;
pub const IMA_CHAN_FLAG_BW_A: i8 = 1 << 1;
pub const IMA_CHAN_FLAG_RGB: i8 = 1 << 2;
pub const IMA_CHAN_FLAG_RGBA: i8 = 1 << 3;

// eImbFileType (IMB_imbuf_enums.h).
pub const IMB_FTYPE_NONE: i8 = 0;
pub const IMB_FTYPE_PNG: i8 = 1;
pub const IMB_FTYPE_TGA: i8 = 2;
pub const IMB_FTYPE_JPG: i8 = 3;
pub const IMB_FTYPE_BMP: i8 = 4;
pub const IMB_FTYPE_OPENEXR: i8 = 5;
pub const IMB_FTYPE_IRIS: i8 = 6;
pub const IMB_FTYPE_PSD: i8 = 7;
pub const IMB_FTYPE_JP2: i8 = 8;
pub const IMB_FTYPE_RADHDR: i8 = 9;
pub const IMB_FTYPE_TIF: i8 = 10;
pub const IMB_FTYPE_CINEON: i8 = 11;
pub const IMB_FTYPE_DPX: i8 = 12;
pub const IMB_FTYPE_DDS: i8 = 13;
pub const IMB_FTYPE_WEBP: i8 = 14;
pub const IMB_FTYPE_AVIF: i8 = 15;

// ImBuf format option flags (IMB_imbuf_types.hh).
pub const OPENEXR_HALF: i32 = 1 << 8;
pub const OPENEXR_MULTIPART: i32 = 1 << 9;
pub const OPENEXR_CODEC_MASK: i32 = 0xF;
pub const PNG_16BIT: i32 = 1 << 10;
pub const RAWTGA: i32 = 1;
pub const TIF_16BIT: i32 = 1 << 8;
pub const TIF_COMPRESS_NONE: i32 = 1 << 7;
pub const TIF_COMPRESS_DEFLATE: i32 = 1 << 6;
pub const TIF_COMPRESS_LZW: i32 = 1 << 5;
pub const TIF_COMPRESS_PACKBITS: i32 = 1 << 4;
pub const CINEON_LOG: i32 = 1 << 8;
pub const CINEON_16BIT: i32 = 1 << 7;
pub const CINEON_12BIT: i32 = 1 << 6;
pub const CINEON_10BIT: i32 = 1 << 5;
pub const JP2_12BIT: i32 = 1 << 9;
pub const JP2_16BIT: i32 = 1 << 8;
pub const JP2_YCC: i32 = 1 << 7;
pub const JP2_CINE: i32 = 1 << 6;
pub const JP2_CINE_48FPS: i32 = 1 << 5;
pub const JP2_JP2: i32 = 1 << 4;
pub const JP2_J2K: i32 = 1 << 3;
pub const AVIF_10BIT: i32 = 1 << 8;
pub const AVIF_12BIT: i32 = 1 << 9;

// Format-specific DNA values.
pub const R_IMF_EXR_CODEC_ZIP: i8 = 2;
pub const R_IMF_EXR_CODEC_B44: i8 = 6;
pub const R_IMF_EXR_CODEC_B44A: i8 = 7;
pub const R_IMF_EXR_CODEC_MAX: i8 = 11;
pub const R_IMF_EXR_FLAG_MULTIPART: i8 = 1 << 0;
pub const R_IMF_JP2_FLAG_YCC: i8 = 1 << 0;
pub const R_IMF_JP2_FLAG_CINE_PRESET: i8 = 1 << 1;
pub const R_IMF_JP2_FLAG_CINE_48: i8 = 1 << 2;
pub const R_IMF_JP2_CODEC_JP2: i8 = 0;
pub const R_IMF_JP2_CODEC_J2K: i8 = 1;
pub const R_IMF_CINEON_FLAG_LOG: i8 = 1 << 0;
pub const R_IMF_TIFF_CODEC_DEFLATE: i8 = 0;
pub const R_IMF_TIFF_CODEC_LZW: i8 = 1;
pub const R_IMF_TIFF_CODEC_PACKBITS: i8 = 2;
pub const R_IMF_TIFF_CODEC_NONE: i8 = 3;
pub const R_IMF_COLOR_MANAGEMENT_FOLLOW_SCENE: i8 = 0;
pub const R_IMF_COLOR_MANAGEMENT_OVERRIDE: i8 = 1;
pub const R_IMF_VIEWS_INDIVIDUAL: i8 = 0;
pub const R_IMF_VIEWS_STEREO_3D: i8 = 1;
pub const R_IMF_VIEWS_MULTIVIEW: i8 = 2;

pub const BKE_IMAGE_PATH_EXT_MAX: usize = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImbFormatOptions {
    pub flag: i32,
    pub quality: i8,
    pub compress: i8,
}

/// Local ImageFormatData (color-management sub-structs reduced to names).
#[derive(Clone, Debug, PartialEq)]
pub struct ImageFormatData {
    pub media_type: i8,
    pub imtype: i8,
    pub depth: i8,
    pub color_mode: i8,
    pub flag: i8,
    pub quality: i8,
    pub compress: i8,
    pub exr_codec: i8,
    pub exr_flag: i8,
    pub jp2_flag: i8,
    pub jp2_codec: i8,
    pub tiff_codec: i8,
    pub cineon_flag: i8,
    pub cineon_white: i16,
    pub cineon_black: i16,
    pub cineon_gamma: f32,
    pub views_format: i8,
    pub color_management: i8,
    pub view_transform: String,
    pub display_device: String,
    pub linear_colorspace: String,
}

impl Default for ImageFormatData {
    fn default() -> Self {
        Self {
            media_type: MEDIA_TYPE_IMAGE,
            imtype: R_IMF_IMTYPE_PNG,
            depth: R_IMF_CHAN_DEPTH_8,
            color_mode: IM_COLOR_RGBA,
            flag: 0,
            quality: 90,
            compress: 15,
            exr_codec: 0,
            exr_flag: R_IMF_EXR_FLAG_MULTIPART,
            jp2_flag: 0,
            jp2_codec: 0,
            tiff_codec: 0,
            cineon_flag: 0,
            cineon_white: 0,
            cineon_black: 0,
            cineon_gamma: 0.0,
            views_format: R_IMF_VIEWS_INDIVIDUAL,
            color_management: R_IMF_COLOR_MANAGEMENT_FOLLOW_SCENE,
            view_transform: "AgX".into(),
            display_device: String::new(),
            linear_colorspace: String::new(),
        }
    }
}

/// Local ImBuf header fields this file reads/writes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImBufHeader {
    pub ftype: i8,
    pub foptions: ImbFormatOptions,
    pub color_mode: i8,
    pub has_float_data: bool,
}

/// `BKE_image_format_init`.
pub fn bke_image_format_init() -> ImageFormatData {
    ImageFormatData::default()
}

/// `BKE_image_format_copy` / `..._free` (plain value semantics).
pub fn bke_image_format_copy(src: &ImageFormatData) -> ImageFormatData {
    src.clone()
}

/// Classification of a colorspace name, supplied by the OCIO layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorspaceKind {
    Data,
    SceneLinear,
    Other,
}

/// `BKE_image_format_update_color_space_for_type`, with the OCIO queries
/// and role defaults passed in.
pub fn bke_image_format_update_color_space_for_type(
    format: &mut ImageFormatData,
    kind: ColorspaceKind,
    default_linear: &str,
    default_byte: &str,
) {
    if kind == ColorspaceKind::Data {
        return;
    }
    let requires_linear = bke_imtype_requires_linear_float(format.imtype);
    let is_linear = kind == ColorspaceKind::SceneLinear;
    if format.linear_colorspace.is_empty() || requires_linear != is_linear {
        format.linear_colorspace = if requires_linear {
            default_linear.to_string()
        } else {
            default_byte.to_string()
        };
    }
}

/// `BKE_image_format_media_type_set`. `owner_is_scene` stands in for the
/// owner ID check; colorspace defaults as above.
pub fn bke_image_format_media_type_set(
    format: &mut ImageFormatData,
    owner_is_scene: bool,
    media_type: i8,
    kind: ColorspaceKind,
    default_linear: &str,
    default_byte: &str,
) {
    format.media_type = media_type;
    match media_type {
        MEDIA_TYPE_IMAGE => {
            if !bke_imtype_is_image(format.imtype) {
                bke_image_format_set(
                    format, owner_is_scene, R_IMF_IMTYPE_PNG, kind,
                    default_linear, default_byte,
                );
            }
        }
        MEDIA_TYPE_MULTI_LAYER_IMAGE => {
            if !bke_imtype_is_multi_layer_image(format.imtype) {
                bke_image_format_set(
                    format, owner_is_scene, R_IMF_IMTYPE_MULTILAYER, kind,
                    default_linear, default_byte,
                );
            }
        }
        MEDIA_TYPE_VIDEO => {
            if !bke_imtype_is_movie(format.imtype) {
                bke_image_format_set(
                    format, owner_is_scene, R_IMF_IMTYPE_FFMPEG, kind,
                    default_linear, default_byte,
                );
            }
        }
        _ => {}
    }
}

/// `BKE_image_format_set`: clamp color mode/depth/views to the new type.
/// (Scene-owner FFmpeg validation is the omitted MOV step.)
pub fn bke_image_format_set(
    format: &mut ImageFormatData,
    owner_is_scene: bool,
    imtype: i8,
    kind: ColorspaceKind,
    default_linear: &str,
    default_byte: &str,
) {
    format.imtype = imtype;
    if bke_imtype_is_image(imtype) {
        format.media_type = MEDIA_TYPE_IMAGE;
    } else if bke_imtype_is_multi_layer_image(imtype) {
        format.media_type = MEDIA_TYPE_MULTI_LAYER_IMAGE;
    } else if bke_imtype_is_movie(imtype) {
        format.media_type = MEDIA_TYPE_VIDEO;
    }
    // Render output may always use BW.
    let chan_flag = bke_imtype_valid_channels(imtype)
        | if owner_is_scene { IMA_CHAN_FLAG_BW } else { 0 };
    if format.color_mode == IM_COLOR_BW && chan_flag & IMA_CHAN_FLAG_BW == 0 {
        format.color_mode = IM_COLOR_RGBA;
    }
    if format.color_mode == IM_COLOR_BW_A && chan_flag & IMA_CHAN_FLAG_BW_A == 0 {
        format.color_mode = if chan_flag & IMA_CHAN_FLAG_RGBA != 0 {
            IM_COLOR_RGBA
        } else if chan_flag & IMA_CHAN_FLAG_BW != 0 {
            IM_COLOR_BW
        } else {
            IM_COLOR_RGB
        };
    }
    if format.color_mode == IM_COLOR_RGBA && chan_flag & IMA_CHAN_FLAG_RGBA == 0 {
        format.color_mode = IM_COLOR_RGB;
    }
    let depth_ok = bke_imtype_valid_depths(imtype);
    if format.depth & depth_ok == 0 {
        format.depth = bke_imtype_first_valid_depth(depth_ok);
    }
    if imtype == R_IMF_IMTYPE_MULTILAYER {
        if format.views_format == R_IMF_VIEWS_STEREO_3D {
            format.views_format = R_IMF_VIEWS_MULTIVIEW;
        }
    } else if imtype != R_IMF_IMTYPE_OPENEXR
        && format.views_format == R_IMF_VIEWS_MULTIVIEW
    {
        format.views_format = R_IMF_VIEWS_INDIVIDUAL;
    }
    bke_image_format_update_color_space_for_type(
        format, kind, default_linear, default_byte,
    );
}

pub fn bke_imtype_to_ftype(imtype: i8) -> (i8, ImbFormatOptions) {
    let mut options = ImbFormatOptions::default();
    let ftype = match imtype {
        R_IMF_IMTYPE_TARGA => IMB_FTYPE_TGA,
        R_IMF_IMTYPE_RAWTGA => {
            options.flag = RAWTGA;
            IMB_FTYPE_TGA
        }
        R_IMF_IMTYPE_IRIS => IMB_FTYPE_IRIS,
        R_IMF_IMTYPE_RADHDR => IMB_FTYPE_RADHDR,
        R_IMF_IMTYPE_PNG => IMB_FTYPE_PNG,
        R_IMF_IMTYPE_DDS => IMB_FTYPE_DDS,
        R_IMF_IMTYPE_BMP => IMB_FTYPE_BMP,
        R_IMF_IMTYPE_TIFF => IMB_FTYPE_TIF,
        R_IMF_IMTYPE_OPENEXR | R_IMF_IMTYPE_MULTILAYER => IMB_FTYPE_OPENEXR,
        R_IMF_IMTYPE_CINEON => IMB_FTYPE_CINEON,
        R_IMF_IMTYPE_DPX => IMB_FTYPE_DPX,
        R_IMF_IMTYPE_JP2 => {
            options.flag |= JP2_JP2;
            IMB_FTYPE_JP2
        }
        R_IMF_IMTYPE_WEBP => IMB_FTYPE_WEBP,
        R_IMF_IMTYPE_AVIF => {
            options.quality = 90;
            IMB_FTYPE_AVIF
        }
        _ => IMB_FTYPE_JPG,
    };
    (ftype, options)
}

pub fn bke_ftype_to_imtype(ftype: i8, options: Option<&ImbFormatOptions>) -> i8 {
    match ftype {
        IMB_FTYPE_NONE => R_IMF_IMTYPE_TARGA,
        IMB_FTYPE_IRIS => R_IMF_IMTYPE_IRIS,
        IMB_FTYPE_RADHDR => R_IMF_IMTYPE_RADHDR,
        IMB_FTYPE_PNG => R_IMF_IMTYPE_PNG,
        IMB_FTYPE_DDS => R_IMF_IMTYPE_DDS,
        IMB_FTYPE_BMP => R_IMF_IMTYPE_BMP,
        IMB_FTYPE_TIF => R_IMF_IMTYPE_TIFF,
        IMB_FTYPE_OPENEXR => R_IMF_IMTYPE_OPENEXR,
        IMB_FTYPE_CINEON => R_IMF_IMTYPE_CINEON,
        IMB_FTYPE_DPX => R_IMF_IMTYPE_DPX,
        IMB_FTYPE_TGA => {
            if options.map(|o| o.flag & RAWTGA != 0).unwrap_or(false) {
                R_IMF_IMTYPE_RAWTGA
            } else {
                R_IMF_IMTYPE_TARGA
            }
        }
        IMB_FTYPE_JP2 => R_IMF_IMTYPE_JP2,
        IMB_FTYPE_WEBP => R_IMF_IMTYPE_WEBP,
        IMB_FTYPE_AVIF => R_IMF_IMTYPE_AVIF,
        _ => R_IMF_IMTYPE_JPEG90,
    }
}

pub fn bke_imtype_is_multi_layer_image(imtype: i8) -> bool {
    imtype == R_IMF_IMTYPE_MULTILAYER
}
pub fn bke_imtype_is_movie(imtype: i8) -> bool {
    imtype == R_IMF_IMTYPE_FFMPEG
}
pub fn bke_imtype_is_image(imtype: i8) -> bool {
    !bke_imtype_is_multi_layer_image(imtype) && !bke_imtype_is_movie(imtype)
}
pub fn bke_imtype_supports_compress(imtype: i8) -> bool {
    imtype == R_IMF_IMTYPE_PNG
}
pub fn bke_imtype_supports_quality(imtype: i8) -> bool {
    matches!(
        imtype,
        R_IMF_IMTYPE_JPEG90 | R_IMF_IMTYPE_JP2 | R_IMF_IMTYPE_WEBP | R_IMF_IMTYPE_AVIF
    )
}
pub fn bke_imtype_requires_linear_float(imtype: i8) -> bool {
    matches!(
        imtype,
        R_IMF_IMTYPE_CINEON
            | R_IMF_IMTYPE_DPX
            | R_IMF_IMTYPE_RADHDR
            | R_IMF_IMTYPE_OPENEXR
            | R_IMF_IMTYPE_MULTILAYER
    )
}

pub fn bke_imtype_valid_channels(imtype: i8) -> i8 {
    let mut chan_flag = IMA_CHAN_FLAG_RGB;
    if matches!(
        imtype,
        R_IMF_IMTYPE_BMP
            | R_IMF_IMTYPE_TARGA
            | R_IMF_IMTYPE_RAWTGA
            | R_IMF_IMTYPE_IRIS
            | R_IMF_IMTYPE_PNG
            | R_IMF_IMTYPE_TIFF
            | R_IMF_IMTYPE_OPENEXR
            | R_IMF_IMTYPE_MULTILAYER
            | R_IMF_IMTYPE_DDS
            | R_IMF_IMTYPE_JP2
            | R_IMF_IMTYPE_DPX
            | R_IMF_IMTYPE_WEBP
            | R_IMF_IMTYPE_AVIF
    ) {
        chan_flag |= IMA_CHAN_FLAG_RGBA;
    }
    if matches!(
        imtype,
        R_IMF_IMTYPE_BMP
            | R_IMF_IMTYPE_PNG
            | R_IMF_IMTYPE_JPEG90
            | R_IMF_IMTYPE_TARGA
            | R_IMF_IMTYPE_RAWTGA
            | R_IMF_IMTYPE_TIFF
            | R_IMF_IMTYPE_IRIS
            | R_IMF_IMTYPE_OPENEXR
            | R_IMF_IMTYPE_JP2
            | R_IMF_IMTYPE_AVIF
    ) {
        chan_flag |= IMA_CHAN_FLAG_BW;
    }
    if matches!(
        imtype,
        R_IMF_IMTYPE_PNG
            | R_IMF_IMTYPE_TARGA
            | R_IMF_IMTYPE_RAWTGA
            | R_IMF_IMTYPE_TIFF
            | R_IMF_IMTYPE_IRIS
            | R_IMF_IMTYPE_JP2
    ) {
        chan_flag |= IMA_CHAN_FLAG_BW_A;
    }
    chan_flag
}

pub fn bke_imtype_valid_depths(imtype: i8) -> i8 {
    match imtype {
        R_IMF_IMTYPE_RADHDR => R_IMF_CHAN_DEPTH_32,
        R_IMF_IMTYPE_TIFF => R_IMF_CHAN_DEPTH_8 | R_IMF_CHAN_DEPTH_16,
        R_IMF_IMTYPE_OPENEXR | R_IMF_IMTYPE_MULTILAYER => {
            R_IMF_CHAN_DEPTH_16 | R_IMF_CHAN_DEPTH_32
        }
        R_IMF_IMTYPE_DPX => {
            R_IMF_CHAN_DEPTH_8
                | R_IMF_CHAN_DEPTH_10
                | R_IMF_CHAN_DEPTH_12
                | R_IMF_CHAN_DEPTH_16
        }
        R_IMF_IMTYPE_CINEON => R_IMF_CHAN_DEPTH_10,
        R_IMF_IMTYPE_JP2 => {
            R_IMF_CHAN_DEPTH_8 | R_IMF_CHAN_DEPTH_12 | R_IMF_CHAN_DEPTH_16
        }
        R_IMF_IMTYPE_PNG => R_IMF_CHAN_DEPTH_8 | R_IMF_CHAN_DEPTH_16,
        R_IMF_IMTYPE_AVIF => {
            R_IMF_CHAN_DEPTH_8 | R_IMF_CHAN_DEPTH_10 | R_IMF_CHAN_DEPTH_12
        }
        _ => R_IMF_CHAN_DEPTH_8,
    }
}

/// `extra_video_depths` is the FFmpeg codec contribution (MOV layer).
pub fn bke_imtype_valid_depths_with_video(
    imtype: i8,
    owner_is_scene: bool,
    extra_video_depths: i8,
) -> i8 {
    let mut depths = bke_imtype_valid_depths(imtype);
    if imtype == R_IMF_IMTYPE_FFMPEG && owner_is_scene {
        depths |= extra_video_depths;
    }
    depths
}

pub fn bke_imtype_first_valid_depth(valid_depths: i8) -> i8 {
    for depth in [
        R_IMF_CHAN_DEPTH_32,
        R_IMF_CHAN_DEPTH_16,
        R_IMF_CHAN_DEPTH_12,
        R_IMF_CHAN_DEPTH_10,
        R_IMF_CHAN_DEPTH_8,
    ] {
        if valid_depths & depth != 0 {
            return depth;
        }
    }
    R_IMF_CHAN_DEPTH_8
}

pub fn bke_imtype_from_arg(arg: &str) -> i8 {
    match arg {
        "TGA" => R_IMF_IMTYPE_TARGA,
        "IRIS" => R_IMF_IMTYPE_IRIS,
        "JPEG" => R_IMF_IMTYPE_JPEG90,
        "RAWTGA" => R_IMF_IMTYPE_RAWTGA,
        "PNG" => R_IMF_IMTYPE_PNG,
        "BMP" => R_IMF_IMTYPE_BMP,
        "HDR" => R_IMF_IMTYPE_RADHDR,
        "TIFF" => R_IMF_IMTYPE_TIFF,
        "OPEN_EXR" | "EXR" => R_IMF_IMTYPE_OPENEXR,
        "OPEN_EXR_MULTILAYER" | "MULTILAYER" => R_IMF_IMTYPE_MULTILAYER,
        "FFMPEG" => R_IMF_IMTYPE_FFMPEG,
        "CINEON" => R_IMF_IMTYPE_CINEON,
        "DPX" => R_IMF_IMTYPE_DPX,
        "JP2" => R_IMF_IMTYPE_JP2,
        "WEBP" => R_IMF_IMTYPE_WEBP,
        "AVIF" => R_IMF_IMTYPE_AVIF,
        _ => R_IMF_IMTYPE_INVALID,
    }
}

fn image_path_ext_impl(imtype: i8, format: Option<&ImageFormatData>) -> Vec<&'static str> {
    match imtype {
        R_IMF_IMTYPE_IRIS | R_IMF_IMTYPE_IRIZ => vec![".rgb"],
        R_IMF_IMTYPE_RADHDR => vec![".hdr"],
        R_IMF_IMTYPE_PNG | R_IMF_IMTYPE_FFMPEG => vec![".png"],
        R_IMF_IMTYPE_DDS => vec![".dds"],
        R_IMF_IMTYPE_TARGA | R_IMF_IMTYPE_RAWTGA => vec![".tga"],
        R_IMF_IMTYPE_BMP => vec![".bmp"],
        R_IMF_IMTYPE_TIFF => vec![".tif", ".tiff"],
        R_IMF_IMTYPE_PSD => vec![".psd"],
        R_IMF_IMTYPE_OPENEXR | R_IMF_IMTYPE_MULTILAYER => vec![".exr"],
        R_IMF_IMTYPE_CINEON => vec![".cin"],
        R_IMF_IMTYPE_DPX => vec![".dpx"],
        R_IMF_IMTYPE_JP2 => match format.map(|f| f.jp2_codec) {
            Some(R_IMF_JP2_CODEC_J2K) => vec![".j2c"],
            _ => vec![".jp2"],
        },
        R_IMF_IMTYPE_WEBP => vec![".webp"],
        R_IMF_IMTYPE_AVIF => vec![".avif"],
        _ => vec![".jpg", ".jpeg"],
    }
}

pub fn bke_image_path_ext_from_imformat(format: &ImageFormatData) -> Vec<&'static str> {
    image_path_ext_impl(format.imtype, Some(format))
}
pub fn bke_image_path_ext_from_imtype(imtype: i8) -> Vec<&'static str> {
    image_path_ext_impl(imtype, None)
}

/// Known image extensions (imb_ext_image).
pub const IMB_EXT_IMAGE: &[&str] = &[
    ".png", ".tga", ".bmp", ".jpg", ".jpeg", ".sgi", ".rgb", ".rgba", ".tif",
    ".tiff", ".tx", ".avif", ".jp2", ".j2c", ".hdr", ".dds", ".dpx", ".cin",
    ".exr", ".psd", ".pdd", ".psb", ".webp",
];

fn path_has_extension(path: &str, exts: &[&str]) -> bool {
    let lower = path.to_ascii_lowercase();
    exts.iter().any(|e| lower.ends_with(e))
}

fn replace_extension(path: &str, ext: &str) -> String {
    // Extension = last '.' in the final path component.
    let comp_start = path.rfind(['/', '\\']).map(|i| i + 1).unwrap_or(0);
    match path[comp_start..].rfind('.') {
        Some(rel) if rel > 0 => format!("{}{}", &path[..comp_start + rel], ext),
        _ => format!("{}{}", path, ext),
    }
}

fn ensure_extension(path: &str, imtype: i8, format: Option<&ImageFormatData>) -> (String, bool) {
    let exts = image_path_ext_impl(imtype, format);
    if !exts.is_empty() && !path_has_extension(path, &exts) {
        if path_has_extension(path, IMB_EXT_IMAGE) {
            return (replace_extension(path, exts[0]), true);
        }
        return (format!("{}{}", path, exts[0]), true);
    }
    (path.to_string(), false)
}

pub fn bke_image_path_ext_from_imformat_ensure(
    path: &str,
    format: &ImageFormatData,
) -> (String, bool) {
    ensure_extension(path, format.imtype, Some(format))
}
pub fn bke_image_path_ext_from_imtype_ensure(path: &str, imtype: i8) -> (String, bool) {
    ensure_extension(path, imtype, None)
}

/// Frame-number substitution: a run of '#' becomes the zero-padded frame,
/// otherwise the padded frame is inserted before the extension.
fn path_frame(path: &str, frame: i32, digits: usize) -> String {
    if let Some(start) = path.find('#') {
        let run = path[start..].chars().take_while(|&c| c == '#').count();
        let width = run.max(digits);
        return format!(
            "{}{:0width$}{}",
            &path[..start],
            frame,
            &path[start + run..],
            width = width
        );
    }
    let comp_start = path.rfind(['/', '\\']).map(|i| i + 1).unwrap_or(0);
    match path[comp_start..].rfind('.') {
        Some(rel) if rel > 0 => format!(
            "{}{:0digits$}{}",
            &path[..comp_start + rel],
            frame,
            &path[comp_start + rel..],
            digits = digits
        ),
        _ => format!("{}{:0digits$}", path, frame, digits = digits),
    }
}

fn path_suffix(path: &str, suffix: &str) -> String {
    let comp_start = path.rfind(['/', '\\']).map(|i| i + 1).unwrap_or(0);
    match path[comp_start..].rfind('.') {
        Some(rel) if rel > 0 => format!(
            "{}{}{}",
            &path[..comp_start + rel],
            suffix,
            &path[comp_start + rel..]
        ),
        _ => format!("{}{}", path, suffix),
    }
}

fn make_absolute(path: &str, relbase: &str) -> String {
    // Blender '//' prefix means relative to the blend file directory.
    if let Some(rest) = path.strip_prefix("//") {
        let base = relbase.trim_end_matches(['/', '\\']);
        return format!("{}/{}", base, rest);
    }
    if path.starts_with('/') || relbase.is_empty() {
        return path.to_string();
    }
    let base = relbase.trim_end_matches(['/', '\\']);
    // Only join when relbase looks like a directory anchor for a relative
    // path that Blender would absolutize against the blend location.
    if path.starts_with("./") || path.starts_with("../") {
        format!("{}/{}", base, path)
    } else {
        path.to_string()
    }
}

/// `do_makepicstring` minus path-template substitution.
pub fn bke_image_path_from_imtype(
    base: &str,
    relbase: &str,
    frame: i32,
    imtype: i8,
    use_ext: bool,
    use_frames: bool,
    suffix: Option<&str>,
) -> String {
    make_pic_string(base, relbase, frame, imtype, None, use_ext, use_frames, suffix)
}

pub fn bke_image_path_from_imformat(
    base: &str,
    relbase: &str,
    frame: i32,
    format: &ImageFormatData,
    use_ext: bool,
    use_frames: bool,
    suffix: Option<&str>,
) -> String {
    make_pic_string(
        base, relbase, frame, format.imtype, Some(format), use_ext, use_frames, suffix,
    )
}

fn make_pic_string(
    base: &str,
    relbase: &str,
    frame: i32,
    imtype: i8,
    format: Option<&ImageFormatData>,
    use_ext: bool,
    use_frames: bool,
    suffix: Option<&str>,
) -> String {
    let mut path = make_absolute(base, relbase);
    if use_frames {
        path = path_frame(&path, frame, 4);
    } else if path.ends_with('/') || path.ends_with('\\') {
        path = path_suffix(&path, "Untitled");
    }
    if let Some(suffix) = suffix {
        path = path_suffix(&path, suffix);
    }
    if use_ext {
        path = ensure_extension(&path, imtype, format).0;
    }
    path
}

/// `BKE_image_format_to_imbuf`: write format into ImBuf header options.
pub fn bke_image_format_to_imbuf(ibuf: &mut ImBufHeader, imf: &ImageFormatData) {
    let imtype = imf.imtype;
    let mut quality = imf.quality;
    ibuf.foptions.flag = 0;
    match imtype {
        R_IMF_IMTYPE_IRIS => ibuf.ftype = IMB_FTYPE_IRIS,
        R_IMF_IMTYPE_RADHDR => ibuf.ftype = IMB_FTYPE_RADHDR,
        R_IMF_IMTYPE_PNG | R_IMF_IMTYPE_FFMPEG => {
            ibuf.ftype = IMB_FTYPE_PNG;
            if imtype == R_IMF_IMTYPE_PNG {
                if imf.depth == R_IMF_CHAN_DEPTH_16 {
                    ibuf.foptions.flag |= PNG_16BIT;
                }
                ibuf.foptions.compress = imf.compress;
            }
        }
        R_IMF_IMTYPE_DDS => ibuf.ftype = IMB_FTYPE_DDS,
        R_IMF_IMTYPE_BMP => ibuf.ftype = IMB_FTYPE_BMP,
        R_IMF_IMTYPE_TIFF => {
            ibuf.ftype = IMB_FTYPE_TIF;
            if imf.depth == R_IMF_CHAN_DEPTH_16 {
                ibuf.foptions.flag |= TIF_16BIT;
            }
            ibuf.foptions.flag |= match imf.tiff_codec {
                R_IMF_TIFF_CODEC_NONE => TIF_COMPRESS_NONE,
                R_IMF_TIFF_CODEC_DEFLATE => TIF_COMPRESS_DEFLATE,
                R_IMF_TIFF_CODEC_LZW => TIF_COMPRESS_LZW,
                R_IMF_TIFF_CODEC_PACKBITS => TIF_COMPRESS_PACKBITS,
                _ => 0,
            };
        }
        R_IMF_IMTYPE_OPENEXR | R_IMF_IMTYPE_MULTILAYER => {
            ibuf.ftype = IMB_FTYPE_OPENEXR;
            if imf.depth == R_IMF_CHAN_DEPTH_16 {
                ibuf.foptions.flag |= OPENEXR_HALF;
            }
            ibuf.foptions.flag |= (imf.exr_codec as i32) & OPENEXR_CODEC_MASK;
            ibuf.foptions.quality = quality;
            if imf.exr_flag & R_IMF_EXR_FLAG_MULTIPART != 0 {
                ibuf.foptions.flag |= OPENEXR_MULTIPART;
            }
        }
        R_IMF_IMTYPE_CINEON | R_IMF_IMTYPE_DPX => {
            ibuf.ftype =
                if imtype == R_IMF_IMTYPE_CINEON { IMB_FTYPE_CINEON } else { IMB_FTYPE_DPX };
            if imf.cineon_flag & R_IMF_CINEON_FLAG_LOG != 0 {
                ibuf.foptions.flag |= CINEON_LOG;
            }
            ibuf.foptions.flag |= match imf.depth {
                R_IMF_CHAN_DEPTH_16 => CINEON_16BIT,
                R_IMF_CHAN_DEPTH_12 => CINEON_12BIT,
                R_IMF_CHAN_DEPTH_10 => CINEON_10BIT,
                _ => 0,
            };
        }
        R_IMF_IMTYPE_TARGA => ibuf.ftype = IMB_FTYPE_TGA,
        R_IMF_IMTYPE_RAWTGA => {
            ibuf.ftype = IMB_FTYPE_TGA;
            ibuf.foptions.flag = RAWTGA;
        }
        R_IMF_IMTYPE_JP2 => {
            if quality < 10 {
                quality = 90;
            }
            ibuf.ftype = IMB_FTYPE_JP2;
            ibuf.foptions.quality = quality;
            if imf.depth == R_IMF_CHAN_DEPTH_16 {
                ibuf.foptions.flag |= JP2_16BIT;
            } else if imf.depth == R_IMF_CHAN_DEPTH_12 {
                ibuf.foptions.flag |= JP2_12BIT;
            }
            if imf.jp2_flag & R_IMF_JP2_FLAG_YCC != 0 {
                ibuf.foptions.flag |= JP2_YCC;
            }
            if imf.jp2_flag & R_IMF_JP2_FLAG_CINE_PRESET != 0 {
                ibuf.foptions.flag |= JP2_CINE;
                if imf.jp2_flag & R_IMF_JP2_FLAG_CINE_48 != 0 {
                    ibuf.foptions.flag |= JP2_CINE_48FPS;
                }
            }
            ibuf.foptions.flag |= match imf.jp2_codec {
                R_IMF_JP2_CODEC_JP2 => JP2_JP2,
                R_IMF_JP2_CODEC_J2K => JP2_J2K,
                _ => 0,
            };
        }
        R_IMF_IMTYPE_WEBP => {
            ibuf.ftype = IMB_FTYPE_WEBP;
            ibuf.foptions.quality = quality;
        }
        R_IMF_IMTYPE_AVIF => {
            ibuf.ftype = IMB_FTYPE_AVIF;
            ibuf.foptions.quality = quality;
            if imf.depth == R_IMF_CHAN_DEPTH_10 {
                ibuf.foptions.flag |= AVIF_10BIT;
            } else if imf.depth == R_IMF_CHAN_DEPTH_12 {
                ibuf.foptions.flag |= AVIF_12BIT;
            }
        }
        _ => {
            if quality < 10 {
                quality = 90;
            }
            ibuf.ftype = IMB_FTYPE_JPG;
            ibuf.foptions.quality = quality;
        }
    }
}

fn imtype_best_depth(has_float_data: bool, imtype: i8) -> i8 {
    let depth_ok = bke_imtype_valid_depths(imtype);
    let order: [i8; 4] = if has_float_data {
        [
            R_IMF_CHAN_DEPTH_32,
            R_IMF_CHAN_DEPTH_16,
            R_IMF_CHAN_DEPTH_12,
            R_IMF_CHAN_DEPTH_8,
        ]
    } else {
        [
            R_IMF_CHAN_DEPTH_8,
            R_IMF_CHAN_DEPTH_12,
            R_IMF_CHAN_DEPTH_16,
            R_IMF_CHAN_DEPTH_32,
        ]
    };
    for depth in order {
        if depth_ok & depth != 0 {
            return depth;
        }
    }
    R_IMF_CHAN_DEPTH_8
}

/// `BKE_image_format_from_imbuf`: read format back from an ImBuf header.
pub fn bke_image_format_from_imbuf(imbuf: &ImBufHeader) -> ImageFormatData {
    let mut format = bke_image_format_init();
    format.media_type = MEDIA_TYPE_IMAGE;
    let flags = imbuf.foptions.flag;
    let mut depth_set = false;
    match imbuf.ftype {
        IMB_FTYPE_IRIS => format.imtype = R_IMF_IMTYPE_IRIS,
        IMB_FTYPE_RADHDR => format.imtype = R_IMF_IMTYPE_RADHDR,
        IMB_FTYPE_PNG => {
            format.imtype = R_IMF_IMTYPE_PNG;
            if flags & PNG_16BIT != 0 {
                format.depth = R_IMF_CHAN_DEPTH_16;
                depth_set = true;
            }
            format.compress = imbuf.foptions.compress;
        }
        IMB_FTYPE_DDS => format.imtype = R_IMF_IMTYPE_DDS,
        IMB_FTYPE_BMP => format.imtype = R_IMF_IMTYPE_BMP,
        IMB_FTYPE_TIF => {
            format.imtype = R_IMF_IMTYPE_TIFF;
            if flags & TIF_16BIT != 0 {
                format.depth = R_IMF_CHAN_DEPTH_16;
                depth_set = true;
            }
            if flags & TIF_COMPRESS_NONE != 0 {
                format.tiff_codec = R_IMF_TIFF_CODEC_NONE;
            }
            if flags & TIF_COMPRESS_DEFLATE != 0 {
                format.tiff_codec = R_IMF_TIFF_CODEC_DEFLATE;
            }
            if flags & TIF_COMPRESS_LZW != 0 {
                format.tiff_codec = R_IMF_TIFF_CODEC_LZW;
            }
            if flags & TIF_COMPRESS_PACKBITS != 0 {
                format.tiff_codec = R_IMF_TIFF_CODEC_PACKBITS;
            }
        }
        IMB_FTYPE_OPENEXR => {
            format.imtype = R_IMF_IMTYPE_OPENEXR;
            let mut exr_codec = (flags & OPENEXR_CODEC_MASK) as i8;
            if flags & OPENEXR_HALF != 0 {
                format.depth = R_IMF_CHAN_DEPTH_16;
                depth_set = true;
            } else if exr_codec == R_IMF_EXR_CODEC_B44
                || exr_codec == R_IMF_EXR_CODEC_B44A
            {
                // B44/B44A need half precision; fall back to ZIP.
                exr_codec = R_IMF_EXR_CODEC_ZIP;
            }
            if exr_codec < R_IMF_EXR_CODEC_MAX {
                format.exr_codec = exr_codec;
            }
            if flags & OPENEXR_MULTIPART != 0 {
                format.exr_flag |= R_IMF_EXR_FLAG_MULTIPART;
            }
        }
        IMB_FTYPE_CINEON => format.imtype = R_IMF_IMTYPE_CINEON,
        IMB_FTYPE_DPX => format.imtype = R_IMF_IMTYPE_DPX,
        IMB_FTYPE_TGA => {
            format.imtype = if flags & RAWTGA != 0 {
                R_IMF_IMTYPE_RAWTGA
            } else {
                R_IMF_IMTYPE_TARGA
            };
        }
        IMB_FTYPE_JP2 => {
            format.imtype = R_IMF_IMTYPE_JP2;
            format.quality = imbuf.foptions.quality;
            if flags & JP2_16BIT != 0 {
                format.depth = R_IMF_CHAN_DEPTH_16;
                depth_set = true;
            } else if flags & JP2_12BIT != 0 {
                format.depth = R_IMF_CHAN_DEPTH_12;
                depth_set = true;
            }
            if flags & JP2_YCC != 0 {
                format.jp2_flag |= R_IMF_JP2_FLAG_YCC;
            }
            if flags & JP2_CINE != 0 {
                format.jp2_flag |= R_IMF_JP2_FLAG_CINE_PRESET;
                if flags & JP2_CINE_48FPS != 0 {
                    format.jp2_flag |= R_IMF_JP2_FLAG_CINE_48;
                }
            }
            if flags & JP2_JP2 != 0 {
                format.jp2_codec = R_IMF_JP2_CODEC_JP2;
            } else if flags & JP2_J2K != 0 {
                format.jp2_codec = R_IMF_JP2_CODEC_J2K;
            }
        }
        IMB_FTYPE_WEBP => {
            format.imtype = R_IMF_IMTYPE_WEBP;
            format.quality = imbuf.foptions.quality;
        }
        IMB_FTYPE_AVIF => {
            format.imtype = R_IMF_IMTYPE_AVIF;
            format.quality = imbuf.foptions.quality;
            if flags & AVIF_10BIT != 0 {
                format.depth = R_IMF_CHAN_DEPTH_10;
                depth_set = true;
            } else if flags & AVIF_12BIT != 0 {
                format.depth = R_IMF_CHAN_DEPTH_12;
                depth_set = true;
            }
        }
        _ => {
            format.imtype = R_IMF_IMTYPE_JPEG90;
            format.quality = imbuf.foptions.quality;
        }
    }
    if !depth_set {
        format.depth = imtype_best_depth(imbuf.has_float_data, format.imtype);
    }
    format.color_mode = imbuf.color_mode;
    format
}

pub fn bke_image_format_is_byte(format: &ImageFormatData) -> bool {
    format.depth == R_IMF_CHAN_DEPTH_8
        && bke_imtype_valid_depths(format.imtype) & format.depth != 0
}

/// Color-management copy (name-level).
pub fn bke_image_format_color_management_copy(
    dst: &mut ImageFormatData,
    src: &ImageFormatData,
) {
    dst.view_transform = src.view_transform.clone();
    dst.display_device = src.display_device.clone();
    dst.linear_colorspace = src.linear_colorspace.clone();
}

/// `BKE_image_format_init_for_write`: pick node override, scene-format
/// override, or scene display settings; video disallowed for image save.
pub fn bke_image_format_init_for_write(
    scene_format: &ImageFormatData,
    scene_view: &str,
    scene_display: &str,
    scene_linear: &str,
    src: Option<&ImageFormatData>,
    allow_video: bool,
    kind: ColorspaceKind,
    default_linear: &str,
    default_byte: &str,
) -> ImageFormatData {
    let mut format = src.cloned().unwrap_or_else(|| scene_format.clone());
    if !allow_video && format.media_type == MEDIA_TYPE_VIDEO {
        bke_image_format_media_type_set(
            &mut format, true, MEDIA_TYPE_IMAGE, kind, default_linear, default_byte,
        );
    }
    if let Some(src) = src {
        if src.color_management == R_IMF_COLOR_MANAGEMENT_OVERRIDE {
            bke_image_format_color_management_copy(&mut format, src);
            return format;
        }
    }
    if scene_format.color_management == R_IMF_COLOR_MANAGEMENT_OVERRIDE {
        bke_image_format_color_management_copy(&mut format, scene_format);
    } else {
        format.view_transform = scene_view.to_string();
        format.display_device = scene_display.to_string();
        format.linear_colorspace = scene_linear.to_string();
    }
    format
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(imtype: i8) -> ImageFormatData {
        let mut f = bke_image_format_init();
        bke_image_format_set(&mut f, false, imtype, ColorspaceKind::Other, "lin", "byte");
        f
    }

    #[test]
    fn ftype_roundtrip() {
        for imtype in [
            R_IMF_IMTYPE_TARGA,
            R_IMF_IMTYPE_RAWTGA,
            R_IMF_IMTYPE_IRIS,
            R_IMF_IMTYPE_RADHDR,
            R_IMF_IMTYPE_PNG,
            R_IMF_IMTYPE_DDS,
            R_IMF_IMTYPE_BMP,
            R_IMF_IMTYPE_TIFF,
            R_IMF_IMTYPE_OPENEXR,
            R_IMF_IMTYPE_CINEON,
            R_IMF_IMTYPE_DPX,
            R_IMF_IMTYPE_JP2,
            R_IMF_IMTYPE_WEBP,
            R_IMF_IMTYPE_AVIF,
            R_IMF_IMTYPE_JPEG90,
        ] {
            let (ftype, options) = bke_imtype_to_ftype(imtype);
            assert_eq!(bke_ftype_to_imtype(ftype, Some(&options)), imtype);
        }
        // Multilayer collapses to plain EXR on the way back.
        let (ftype, _) = bke_imtype_to_ftype(R_IMF_IMTYPE_MULTILAYER);
        assert_eq!(bke_ftype_to_imtype(ftype, None), R_IMF_IMTYPE_OPENEXR);
        assert_eq!(bke_ftype_to_imtype(IMB_FTYPE_NONE, None), R_IMF_IMTYPE_TARGA);
    }

    #[test]
    fn classification() {
        assert!(bke_imtype_is_image(R_IMF_IMTYPE_PNG));
        assert!(!bke_imtype_is_image(R_IMF_IMTYPE_MULTILAYER));
        assert!(bke_imtype_is_movie(R_IMF_IMTYPE_FFMPEG));
        assert!(bke_imtype_supports_compress(R_IMF_IMTYPE_PNG));
        assert!(!bke_imtype_supports_compress(R_IMF_IMTYPE_JPEG90));
        assert!(bke_imtype_supports_quality(R_IMF_IMTYPE_AVIF));
        assert!(bke_imtype_requires_linear_float(R_IMF_IMTYPE_OPENEXR));
        assert!(!bke_imtype_requires_linear_float(R_IMF_IMTYPE_PNG));
        assert_eq!(bke_imtype_from_arg("OPEN_EXR_MULTILAYER"), R_IMF_IMTYPE_MULTILAYER);
        assert_eq!(bke_imtype_from_arg("NOPE"), R_IMF_IMTYPE_INVALID);
    }

    #[test]
    fn channels_and_depths() {
        let png = bke_imtype_valid_channels(R_IMF_IMTYPE_PNG);
        assert_eq!(
            png,
            IMA_CHAN_FLAG_RGB | IMA_CHAN_FLAG_RGBA | IMA_CHAN_FLAG_BW | IMA_CHAN_FLAG_BW_A
        );
        let jpg = bke_imtype_valid_channels(R_IMF_IMTYPE_JPEG90);
        assert_eq!(jpg, IMA_CHAN_FLAG_RGB | IMA_CHAN_FLAG_BW);
        assert_eq!(
            bke_imtype_valid_depths(R_IMF_IMTYPE_OPENEXR),
            R_IMF_CHAN_DEPTH_16 | R_IMF_CHAN_DEPTH_32
        );
        assert_eq!(
            bke_imtype_first_valid_depth(bke_imtype_valid_depths(R_IMF_IMTYPE_OPENEXR)),
            R_IMF_CHAN_DEPTH_32
        );
        assert_eq!(bke_imtype_first_valid_depth(0), R_IMF_CHAN_DEPTH_8);
    }

    #[test]
    fn format_set_clamps() {
        // RGBA -> RGB for JPEG, depth stays 8.
        let f = set(R_IMF_IMTYPE_JPEG90);
        assert_eq!(f.color_mode, IM_COLOR_RGB);
        assert_eq!(f.media_type, MEDIA_TYPE_IMAGE);
        // EXR forces a float depth (first valid = 32).
        let f = set(R_IMF_IMTYPE_OPENEXR);
        assert_eq!(f.depth, R_IMF_CHAN_DEPTH_32);
        assert_eq!(f.linear_colorspace, "lin");
        // Multilayer media type + stereo views become multiview.
        let mut f = bke_image_format_init();
        f.views_format = R_IMF_VIEWS_STEREO_3D;
        bke_image_format_set(
            &mut f, false, R_IMF_IMTYPE_MULTILAYER, ColorspaceKind::Other, "lin", "byte",
        );
        assert_eq!(f.media_type, MEDIA_TYPE_MULTI_LAYER_IMAGE);
        assert_eq!(f.views_format, R_IMF_VIEWS_MULTIVIEW);
        // BW not allowed for EXR-multilayer style formats without BW flag.
        let mut f = bke_image_format_init();
        f.color_mode = IM_COLOR_BW;
        bke_image_format_set(
            &mut f, false, R_IMF_IMTYPE_MULTILAYER, ColorspaceKind::Other, "lin", "byte",
        );
        assert_eq!(f.color_mode, IM_COLOR_RGBA);
    }

    #[test]
    fn media_type_set() {
        let mut f = set(R_IMF_IMTYPE_PNG);
        bke_image_format_media_type_set(
            &mut f, true, MEDIA_TYPE_VIDEO, ColorspaceKind::Other, "lin", "byte",
        );
        assert_eq!(f.imtype, R_IMF_IMTYPE_FFMPEG);
        bke_image_format_media_type_set(
            &mut f, true, MEDIA_TYPE_IMAGE, ColorspaceKind::Other, "lin", "byte",
        );
        assert_eq!(f.imtype, R_IMF_IMTYPE_PNG);
    }

    #[test]
    fn extensions_and_paths() {
        assert_eq!(bke_image_path_ext_from_imtype(R_IMF_IMTYPE_TIFF), vec![".tif", ".tiff"]);
        assert_eq!(
            bke_image_path_ext_from_imtype_ensure("render.png", R_IMF_IMTYPE_JPEG90),
            ("render.jpg".to_string(), true)
        );
        assert_eq!(
            bke_image_path_ext_from_imtype_ensure("render", R_IMF_IMTYPE_PNG),
            ("render.png".to_string(), true)
        );
        assert_eq!(
            bke_image_path_ext_from_imtype_ensure("render.PNG", R_IMF_IMTYPE_PNG),
            ("render.PNG".to_string(), false)
        );
        // User dots are kept when the extension is unknown.
        assert_eq!(
            bke_image_path_ext_from_imtype_ensure("my.render", R_IMF_IMTYPE_PNG),
            ("my.render.png".to_string(), true)
        );
        assert_eq!(
            bke_image_path_from_imtype("/out/frame_####", "", 7, R_IMF_IMTYPE_PNG, true, true, None),
            "/out/frame_0007.png"
        );
        assert_eq!(
            bke_image_path_from_imtype("/out/", "", 1, R_IMF_IMTYPE_PNG, true, false, None),
            "/out/Untitled.png"
        );
        assert_eq!(
            bke_image_path_from_imtype("//rel/img", "/blend", 1, R_IMF_IMTYPE_PNG, true, false, Some("_L")),
            "/blend/rel/img_L.png"
        );
    }

    #[test]
    fn imbuf_translation() {
        let mut f = set(R_IMF_IMTYPE_PNG);
        f.depth = R_IMF_CHAN_DEPTH_16;
        f.compress = 42;
        let mut ibuf = ImBufHeader::default();
        bke_image_format_to_imbuf(&mut ibuf, &f);
        assert_eq!(ibuf.ftype, IMB_FTYPE_PNG);
        assert_ne!(ibuf.foptions.flag & PNG_16BIT, 0);
        assert_eq!(ibuf.foptions.compress, 42);

        ibuf.color_mode = IM_COLOR_RGBA;
        let back = bke_image_format_from_imbuf(&ibuf);
        assert_eq!(back.imtype, R_IMF_IMTYPE_PNG);
        assert_eq!(back.depth, R_IMF_CHAN_DEPTH_16);
        assert!(!bke_image_format_is_byte(&back));

        // EXR half + B44 codec survives; full-float B44 becomes ZIP.
        let exr = ImBufHeader {
            ftype: IMB_FTYPE_OPENEXR,
            foptions: ImbFormatOptions {
                flag: OPENEXR_HALF | R_IMF_EXR_CODEC_B44 as i32,
                ..Default::default()
            },
            color_mode: IM_COLOR_RGBA,
            has_float_data: true,
        };
        let back = bke_image_format_from_imbuf(&exr);
        assert_eq!(back.exr_codec, R_IMF_EXR_CODEC_B44);
        assert_eq!(back.depth, R_IMF_CHAN_DEPTH_16);
        let exr_full = ImBufHeader {
            foptions: ImbFormatOptions {
                flag: R_IMF_EXR_CODEC_B44 as i32,
                ..Default::default()
            },
            ..exr.clone()
        };
        let back = bke_image_format_from_imbuf(&exr_full);
        assert_eq!(back.exr_codec, R_IMF_EXR_CODEC_ZIP);
        assert_eq!(back.depth, R_IMF_CHAN_DEPTH_32);
    }
}
