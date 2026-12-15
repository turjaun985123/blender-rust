//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_image_format.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Image format data: imtype classification, extensions, channels/depths and filepath construction.
//! Omissions: ImBuf/OCIO and path-template engine; formats are a local table, templates support frame number substitution only.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_image_format.hh";
pub const ORIGINAL_LINES: u32 = 152;
pub const STATUS: &str = "written-partial";

pub const BKE_IMAGE_PATH_EXT_MAX: usize = 3;
pub const IMA_CHAN_FLAG_BW: u8 = 1 << 0;
pub const IMA_CHAN_FLAG_BW_A: u8 = 1 << 1;
pub const IMA_CHAN_FLAG_RGB: u8 = 1 << 2;
pub const IMA_CHAN_FLAG_RGBA: u8 = 1 << 3;

pub const R_IMF_IMTYPE_TARGA: i8 = 0;
pub const R_IMF_IMTYPE_IRIS: i8 = 1;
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
pub const R_IMF_IMTYPE_PSD: i8 = 34;
pub const R_IMF_IMTYPE_WEBP: i8 = 35;
pub const R_IMF_IMTYPE_AVIF: i8 = 37;
pub const R_IMF_IMTYPE_INVALID: i8 = -1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImbFileType { None, Png, Jpeg, Tiff, OpenExr, Bmp, Targa, Webp, Avif, Ffmpeg, Dpx, Cineon, RadianceHdr, Dds, Psd, Iris }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImbFormatOptions { pub quality: i32, pub compress: i32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaType { Image, Movie, MultilayerImage }

#[derive(Clone, Debug, PartialEq)]
pub struct ImageFormatData {
    pub imtype: i8,
    pub depth: i8,
    pub planes: u8,
    pub quality: i8,
    pub compress: i8,
    pub colorspace: String,
    pub view_transform: String,
    pub look: String,
    pub exposure: f32,
    pub gamma: f32,
}
impl Default for ImageFormatData {
    fn default() -> Self {
        Self { imtype: R_IMF_IMTYPE_PNG, depth: 8, planes: IMA_CHAN_FLAG_RGBA,
            quality: 90, compress: 15, colorspace: "sRGB".into(),
            view_transform: String::new(), look: String::new(), exposure: 0.0, gamma: 1.0 }
    }
}
pub fn bke_image_format_init(imf: &mut ImageFormatData) { *imf = ImageFormatData::default(); }
pub fn bke_image_format_copy(dst: &mut ImageFormatData, src: &ImageFormatData) { *dst = src.clone(); }
pub fn bke_image_format_free(imf: &mut ImageFormatData) { imf.colorspace.clear(); }
pub fn bke_image_format_is_byte(imf: &ImageFormatData) -> bool { imf.depth <= 8 }
pub fn bke_image_format_update_color_space_for_type(imf: &mut ImageFormatData) {
    if bke_imtype_requires_linear_float(imf.imtype) {
        imf.colorspace = "Linear Rec.709".into();
    } else if imf.colorspace.is_empty() {
        imf.colorspace = "sRGB".into();
    }
}
pub fn bke_image_format_media_type_set(imf: &mut ImageFormatData, media_type: MediaType) {
    imf.imtype = match media_type {
        MediaType::Movie => R_IMF_IMTYPE_FFMPEG,
        MediaType::MultilayerImage => R_IMF_IMTYPE_MULTILAYER,
        MediaType::Image => R_IMF_IMTYPE_PNG,
    };
}
pub fn bke_image_format_set(imf: &mut ImageFormatData, imtype: i8) {
    imf.imtype = imtype;
    imf.depth = bke_imtype_first_valid_depth(bke_imtype_valid_depths(imtype));
    imf.planes &= bke_imtype_valid_channels(imtype);
    if imf.planes == 0 { imf.planes = IMA_CHAN_FLAG_RGB; }
    bke_image_format_update_color_space_for_type(imf);
}
pub fn bke_image_format_color_management_copy(dst: &mut ImageFormatData, src: &ImageFormatData) {
    dst.colorspace = src.colorspace.clone();
    dst.view_transform = src.view_transform.clone();
    dst.look = src.look.clone();
    dst.exposure = src.exposure;
    dst.gamma = src.gamma;
}

struct FormatInfo {
    imtype: i8, ftype: ImbFileType, extensions: &'static [&'static str],
    channels: u8, depths: &'static [i8], movie: bool, multilayer: bool,
    compress: bool, quality: bool, linear_float: bool, arg: &'static str,
}
const FORMATS: &[FormatInfo] = &[
    FormatInfo { imtype: R_IMF_IMTYPE_PNG, ftype: ImbFileType::Png, extensions: &[".png"],
        channels: IMA_CHAN_FLAG_BW | IMA_CHAN_FLAG_RGB | IMA_CHAN_FLAG_RGBA,
        depths: &[8, 16], movie: false, multilayer: false, compress: true, quality: false,
        linear_float: false, arg: "PNG" },
    FormatInfo { imtype: R_IMF_IMTYPE_TARGA, ftype: ImbFileType::Targa, extensions: &[".tga"],
        channels: IMA_CHAN_FLAG_RGB | IMA_CHAN_FLAG_RGBA, depths: &[8], movie: false,
        multilayer: false, compress: false, quality: false, linear_float: false, arg: "TARGA" },
    FormatInfo { imtype: R_IMF_IMTYPE_BMP, ftype: ImbFileType::Bmp, extensions: &[".bmp"],
        channels: IMA_CHAN_FLAG_RGB, depths: &[8], movie: false, multilayer: false,
        compress: false, quality: false, linear_float: false, arg: "BMP" },
    FormatInfo { imtype: R_IMF_IMTYPE_TIFF, ftype: ImbFileType::Tiff,
        extensions: &[".tif", ".tiff"],
        channels: IMA_CHAN_FLAG_BW | IMA_CHAN_FLAG_RGB | IMA_CHAN_FLAG_RGBA,
        depths: &[8, 16, 32], movie: false, multilayer: false, compress: true, quality: false,
        linear_float: false, arg: "TIFF" },
    FormatInfo { imtype: R_IMF_IMTYPE_OPENEXR, ftype: ImbFileType::OpenExr, extensions: &[".exr"],
        channels: IMA_CHAN_FLAG_BW | IMA_CHAN_FLAG_RGB | IMA_CHAN_FLAG_RGBA,
        depths: &[16, 32], movie: false, multilayer: false, compress: true, quality: false,
        linear_float: true, arg: "OPEN_EXR" },
    FormatInfo { imtype: R_IMF_IMTYPE_MULTILAYER, ftype: ImbFileType::OpenExr, extensions: &[".exr"],
        channels: IMA_CHAN_FLAG_RGBA, depths: &[16, 32], movie: false, multilayer: true,
        compress: true, quality: false, linear_float: true, arg: "OPEN_EXR_MULTILAYER" },
    FormatInfo { imtype: R_IMF_IMTYPE_FFMPEG, ftype: ImbFileType::Ffmpeg,
        extensions: &[".mp4", ".mov", ".mkv"], channels: IMA_CHAN_FLAG_RGB, depths: &[8],
        movie: true, multilayer: false, compress: false, quality: true,
        linear_float: false, arg: "FFMPEG" },
    FormatInfo { imtype: R_IMF_IMTYPE_WEBP, ftype: ImbFileType::Webp, extensions: &[".webp"],
        channels: IMA_CHAN_FLAG_RGB | IMA_CHAN_FLAG_RGBA, depths: &[8], movie: false,
        multilayer: false, compress: false, quality: true, linear_float: false, arg: "WEBP" },
    FormatInfo { imtype: R_IMF_IMTYPE_AVIF, ftype: ImbFileType::Avif, extensions: &[".avif"],
        channels: IMA_CHAN_FLAG_RGB | IMA_CHAN_FLAG_RGBA, depths: &[8, 10, 12], movie: false,
        multilayer: false, compress: false, quality: true, linear_float: false, arg: "AVIF" },
    FormatInfo { imtype: R_IMF_IMTYPE_DPX, ftype: ImbFileType::Dpx, extensions: &[".dpx"],
        channels: IMA_CHAN_FLAG_RGB | IMA_CHAN_FLAG_RGBA, depths: &[8, 10, 12, 16],
        movie: false, multilayer: false, compress: false, quality: false,
        linear_float: false, arg: "DPX" },
    FormatInfo { imtype: R_IMF_IMTYPE_CINEON, ftype: ImbFileType::Cineon, extensions: &[".cin"],
        channels: IMA_CHAN_FLAG_RGB, depths: &[10], movie: false, multilayer: false,
        compress: false, quality: false, linear_float: false, arg: "CINEON" },
    FormatInfo { imtype: R_IMF_IMTYPE_RADHDR, ftype: ImbFileType::RadianceHdr, extensions: &[".hdr"],
        channels: IMA_CHAN_FLAG_RGB, depths: &[32], movie: false, multilayer: false,
        compress: false, quality: false, linear_float: true, arg: "HDR" },
];
fn info(imtype: i8) -> Option<&'static FormatInfo> { FORMATS.iter().find(|f| f.imtype == imtype) }

pub fn bke_ftype_to_imtype(ftype: ImbFileType) -> i8 {
    FORMATS.iter().find(|f| f.ftype == ftype).map(|f| f.imtype).unwrap_or(R_IMF_IMTYPE_INVALID)
}
pub fn bke_imtype_to_ftype(imtype: i8) -> ImbFileType {
    info(imtype).map(|f| f.ftype).unwrap_or(ImbFileType::None)
}
pub fn bke_imtype_is_image(imtype: i8) -> bool { info(imtype).map(|f| !f.movie).unwrap_or(false) }
pub fn bke_imtype_is_multi_layer_image(imtype: i8) -> bool {
    info(imtype).map(|f| f.multilayer).unwrap_or(false)
}
pub fn bke_imtype_is_movie(imtype: i8) -> bool { info(imtype).map(|f| f.movie).unwrap_or(false) }
pub fn bke_imtype_supports_compress(imtype: i8) -> bool {
    info(imtype).map(|f| f.compress).unwrap_or(false)
}
pub fn bke_imtype_supports_quality(imtype: i8) -> bool {
    info(imtype).map(|f| f.quality).unwrap_or(false)
}
pub fn bke_imtype_requires_linear_float(imtype: i8) -> bool {
    info(imtype).map(|f| f.linear_float).unwrap_or(false)
}
pub fn bke_imtype_valid_channels(imtype: i8) -> u8 {
    info(imtype).map(|f| f.channels).unwrap_or(IMA_CHAN_FLAG_RGB)
}
/// Depth bitmask: bit `depth` set for each valid depth.
pub fn bke_imtype_valid_depths(imtype: i8) -> u64 {
    info(imtype).map(|f| f.depths.iter().fold(0u64, |acc, d| acc | (1u64 << d))).unwrap_or(1 << 8)
}
pub fn bke_imtype_first_valid_depth(valid_depths: u64) -> i8 {
    (0..64).find(|d| valid_depths & (1u64 << d) != 0).unwrap_or(8) as i8
}
pub fn bke_imtype_from_arg(arg: &str) -> i8 {
    FORMATS.iter().find(|f| f.arg.eq_ignore_ascii_case(arg))
        .map(|f| f.imtype).unwrap_or(R_IMF_IMTYPE_INVALID)
}
pub fn bke_image_path_ext_from_imtype(imtype: i8) -> Vec<&'static str> {
    info(imtype).map(|f| f.extensions.iter().take(BKE_IMAGE_PATH_EXT_MAX).copied().collect())
        .unwrap_or_default()
}
pub fn bke_image_path_ext_from_imformat(imf: &ImageFormatData) -> Vec<&'static str> {
    bke_image_path_ext_from_imtype(imf.imtype)
}
/// Ensure the filepath ends with a valid extension for the type; returns
/// the length change.
pub fn bke_image_path_ext_from_imtype_ensure(filepath: &mut String, imtype: i8) -> i32 {
    let extensions = bke_image_path_ext_from_imtype(imtype);
    let Some(first) = extensions.first() else { return 0 };
    if extensions.iter().any(|ext| filepath.to_lowercase().ends_with(ext)) { return 0; }
    let old_len = filepath.len() as i32;
    if let Some(dot) = filepath.rfind('.') {
        if !filepath[dot..].contains('/') { filepath.truncate(dot); }
    }
    filepath.push_str(first);
    filepath.len() as i32 - old_len
}
/// Build an output filepath from base, frame and format.
pub fn bke_image_path_from_imtype(
    base: &str, frame: i32, imtype: i8, use_ext: bool, use_frames: bool, suffix: &str,
) -> String {
    let mut path = base.to_string();
    if use_frames { path.push_str(&format!("{frame:04}")); }
    path.push_str(suffix);
    if use_ext {
        if let Some(ext) = bke_image_path_ext_from_imtype(imtype).first() {
            path.push_str(ext);
        }
    }
    path
}
pub fn bke_image_path_from_imformat(
    base: &str, frame: i32, imf: &ImageFormatData, use_ext: bool, use_frames: bool, suffix: &str,
) -> String {
    bke_image_path_from_imtype(base, frame, imf.imtype, use_ext, use_frames, suffix)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn format_table() {
        assert!(bke_imtype_is_image(R_IMF_IMTYPE_PNG));
        assert!(bke_imtype_is_movie(R_IMF_IMTYPE_FFMPEG));
        assert!(bke_imtype_requires_linear_float(R_IMF_IMTYPE_OPENEXR));
        assert_eq!(bke_imtype_from_arg("png"), R_IMF_IMTYPE_PNG);
        let mut path = "render.exr".to_string();
        bke_image_path_ext_from_imtype_ensure(&mut path, R_IMF_IMTYPE_PNG);
        assert_eq!(path, "render.png");
        assert_eq!(bke_image_path_from_imtype("frame_", 7, R_IMF_IMTYPE_PNG, true, true, ""),
            "frame_0007.png");
    }
}
