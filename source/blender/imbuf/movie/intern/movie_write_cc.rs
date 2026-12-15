// Rust equivalent of upstream `source/blender/imbuf/movie/intern/movie_write.cc` (write-only conversion).
// Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/movie_write.cc";
pub const ORIGINAL_LINES: u32 = 2395;
pub const STATUS: &str = "written-partial: FFmpeg encode/mux/hw-encode replaced by validated plan + packet sink; audio mixing delegated";

use std::collections::HashMap;
pub const AUTOSPLIT_SIZE: i64 = 2_000_000_000;
pub mod format {
    pub const MPEG1: i32 = 0; pub const MPEG2: i32 = 1; pub const MPEG4: i32 = 2;
    pub const AVI: i32 = 3; pub const MOV: i32 = 4; pub const DV: i32 = 5;
    pub const H264: i32 = 6; pub const XVID: i32 = 7; pub const FLV: i32 = 8;
    pub const MKV: i32 = 9; pub const OGG: i32 = 10; pub const INVALID: i32 = 11;
    pub const WEBM: i32 = 12; pub const AV1: i32 = 13;
}
pub mod codec {
    pub const NONE: i32 = 0; pub const MPEG1VIDEO: i32 = 1;
    pub const MPEG2VIDEO: i32 = 2; pub const MPEG4: i32 = 12;
    pub const FLV1: i32 = 21; pub const DVVIDEO: i32 = 24;
    pub const HUFFYUV: i32 = 25; pub const H264: i32 = 27;
    pub const THEORA: i32 = 30; pub const FFV1: i32 = 33;
    pub const QTRLE: i32 = 55; pub const PNG: i32 = 61;
    pub const DNXHD: i32 = 99; pub const PRORES: i32 = 147;
    pub const VP9: i32 = 167; pub const H265: i32 = 173; pub const AV1: i32 = 226;
    pub const PCM_S16LE: i32 = 65536; pub const AAC: i32 = 86018;
}
pub mod crf {
    pub const NONE: i32 = -1; pub const LOSSLESS: i32 = 0;
    pub const PERC_LOSSLESS: i32 = 17; pub const HIGH: i32 = 20;
    pub const MEDIUM: i32 = 23; pub const LOW: i32 = 26;
    pub const VERYLOW: i32 = 29; pub const LOWEST: i32 = 32;
    pub const CUSTOM: i32 = 128;
}
pub mod preset {
    pub const NONE: i32 = 0; pub const GOOD: i32 = 10;
    pub const BEST: i32 = 11; pub const REALTIME: i32 = 12;
}
pub fn file_extensions(format: i32) -> Option<&'static [&'static str]> {
    match format {
        format::DV => Some(&[".dv"]),
        format::MPEG1 => Some(&[".mpg", ".mpeg"]),
        format::MPEG2 => Some(&[".dvd", ".vob", ".mpg", ".mpeg"]),
        format::MPEG4 => Some(&[".mp4", ".mpg", ".mpeg"]),
        format::AVI | format::H264 | format::XVID => Some(&[".avi"]),
        format::MOV => Some(&[".mov"]),
        format::FLV => Some(&[".flv"]),
        format::MKV => Some(&[".mkv"]),
        format::OGG => Some(&[".ogv", ".ogg"]),
        format::WEBM => Some(&[".webm"]),
        format::AV1 => Some(&[".mp4", ".mkv"]),
        _ => None,
    }
}
/// Codec forced by container type, if any.
pub fn forced_video_codec(format: i32, requested: i32) -> i32 {
    match format {
        format::OGG => codec::THEORA,
        format::DV => codec::DVVIDEO,
        format::MPEG1 => codec::MPEG1VIDEO,
        format::MPEG2 => codec::MPEG2VIDEO,
        format::H264 => codec::H264,
        format::XVID => codec::MPEG4,
        format::FLV => codec::FLV1,
        format::AV1 => codec::AV1,
        _ => requested,
    }
}
pub fn clamp_custom_crf(codec_id: i32, value: i32) -> i32 {
    match codec_id {
        codec::AV1 | codec::H264 | codec::H265 => value.clamp(0, 51),
        codec::VP9 => value.clamp(0, 63),
        codec::MPEG4 => value.clamp(1, 31),
        _ => value,
    }
}
pub fn codec_supports_crf(codec_id: i32) -> bool {
    matches!(codec_id, codec::H264 | codec::H265 | codec::VP9
             | codec::AV1 | codec::MPEG4 | codec::THEORA)
}
pub fn codec_supports_alpha(codec_id: i32, profile: i32) -> bool {
    match codec_id {
        codec::QTRLE | codec::PNG | codec::HUFFYUV | codec::FFV1 | codec::VP9 => true,
        codec::PRORES => profile >= 4,
        _ => false,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorMode { Bw, Rgb, Rgba }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PixelFormat {
    Yuv420p, Yuv420p10le, Yuv420p12le, Yuv422p, Yuv422p10le, Yuv444p,
    Yuv444p10le, Yuv444p12le, Yuva420p, Yuva444p10le, Bgra, Rgb32, Argb,
    Rgb24, Rgba, Gray8, Gray10, Gray12, Gray16, Gbrp10, Gbrp12, Gbrp16,
    Gbrap10, Gbrap12, Gbrap16, Gbrpf32le, Gbrapf32le, P010,
}
/// Pixel format selection for a codec/depth/color-mode combination.
pub fn choose_pixel_format(codec_id: i32, depth: i32, mode: ColorMode,
                           crf_value: i32, profile: i32,
                           format_type: i32) -> PixelFormat {
    if format_type == format::XVID { return PixelFormat::Yuv420p; }
    match codec_id {
        codec::HUFFYUV => {
            if mode == ColorMode::Rgba { PixelFormat::Bgra } else { PixelFormat::Rgb32 }
        }
        codec::FFV1 => match (mode, depth) {
            (ColorMode::Bw, 10) => PixelFormat::Gray10,
            (ColorMode::Bw, 12) => PixelFormat::Gray12,
            (ColorMode::Bw, 16) => PixelFormat::Gray16,
            (ColorMode::Bw, _) => PixelFormat::Gray8,
            (ColorMode::Rgba, 10) => PixelFormat::Gbrap10,
            (ColorMode::Rgba, 12) => PixelFormat::Gbrap12,
            (ColorMode::Rgba, 16) => PixelFormat::Gbrap16,
            (ColorMode::Rgba, _) => PixelFormat::Rgb32,
            (_, 10) => PixelFormat::Gbrp10,
            (_, 12) => PixelFormat::Gbrp12,
            (_, 16) => PixelFormat::Gbrp16,
            _ => PixelFormat::Rgb32,
        },
        codec::QTRLE => match mode {
            ColorMode::Bw => PixelFormat::Gray8,
            ColorMode::Rgba => PixelFormat::Argb,
            ColorMode::Rgb => PixelFormat::Rgb24,
        },
        codec::VP9 if mode == ColorMode::Rgba => PixelFormat::Yuva420p,
        codec::PNG => match mode {
            ColorMode::Bw => PixelFormat::Gray8,
            ColorMode::Rgba => PixelFormat::Rgba,
            ColorMode::Rgb => PixelFormat::Rgb24,
        },
        codec::PRORES => {
            if (0..=3).contains(&profile) {
                PixelFormat::Yuv422p10le
            } else if mode == ColorMode::Rgba {
                PixelFormat::Yuva444p10le
            } else {
                PixelFormat::Yuv444p10le
            }
        }
        codec::H264 | codec::H265 | codec::VP9 | codec::AV1 if crf_value == 0 => {
            match depth {
                10 => PixelFormat::Yuv444p10le,
                12 => PixelFormat::Yuv444p12le,
                _ => PixelFormat::Yuv444p,
            }
        }
        _ => match depth {
            10 => PixelFormat::Yuv420p10le,
            12 => PixelFormat::Yuv420p12le,
            _ => PixelFormat::Yuv420p,
        },
    }
}
pub fn codec_tag(codec_id: i32, format_type: i32) -> Option<u32> {
    if format_type == format::XVID {
        Some((b'D' as u32) << 24 | (b'I' as u32) << 16
             | (b'V' as u32) << 8 | b'X' as u32)
    } else if codec_id == codec::H265 {
        Some((b'h' as u32) << 24 | (b'v' as u32) << 16
             | (b'c' as u32) << 8 | b'1' as u32)
    } else { None }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rational { pub num: i32, pub den: i32 }
/// Time base from fps fraction, scaling by 10 while fractional.
pub fn calc_time_base(mut den: u32, mut num: f64, codec_id: i32) -> Rational {
    let denum_max: u32 = if codec_id == codec::MPEG4 {
        (1 << 16) - 1 } else { (1u32 << 31) - 1 };
    let mut eps = f32::EPSILON;
    if num > 1.0 {
        let bits = (num as u32).ilog2();
        eps = (1u32 << bits) as f32 * f32::EPSILON;
    }
    let max_num_shift = eps.log10().abs() as i32;
    let max_den_shift = (denum_max as f32).log10() as i32 - (den as f32).log10() as i32;
    let max_iter = max_num_shift.min(max_den_shift);
    let mut i = 0;
    while i < max_iter && (num - num.round()).abs() > eps as f64 {
        num *= 10.0;
        den *= 10;
        eps *= 10.0;
        i += 1;
    }
    Rational { num: num as i32, den: den as i32 }
}
pub fn remap_crf_to_libaom(crf_value: i32) -> i32 {
    match crf_value {
        crf::PERC_LOSSLESS => 15, crf::HIGH => 21, crf::MEDIUM => 27,
        crf::LOW => 33, crf::VERYLOW => 38, crf::LOWEST => 44,
        other => other,
    }
}
pub fn remap_crf_to_svt(crf_value: i32) -> i32 {
    match crf_value {
        crf::PERC_LOSSLESS => 17, crf::HIGH => 25, crf::MEDIUM => 31,
        crf::LOW => 36, crf::VERYLOW => 42, crf::LOWEST => 49,
        other => other,
    }
}
/// AV1 encoder choice: libaom required for 12-bit or lossless.
pub fn av1_encoder_name(depth: i32, crf_value: i32) -> &'static str {
    if depth == 12 || crf_value == crf::LOSSLESS { "libaom-av1" } else { "libsvtav1" }
}
pub fn av1_encoder_options(encoder: &str, preset_value: i32)
    -> Vec<(String, String)>
{
    let mut opts = Vec::new();
    if encoder == "libsvtav1" {
        opts.push(("svtav1-params".into(), "tune=0".into()));
        let p = match preset_value {
            preset::REALTIME => 8, preset::BEST => 3, _ => 5 };
        opts.push(("preset".into(), p.to_string()));
    } else if encoder == "libaom-av1" {
        opts.push(("tune".into(), "ssim".into()));
        opts.push(("aom-params".into(), "auto-tiles=1".into()));
        opts.push(("row-mt".into(), "1".into()));
        let p = match preset_value {
            preset::REALTIME => 8, preset::BEST => 4, _ => 6 };
        opts.push(("cpu-used".into(), p.to_string()));
    }
    opts
}
pub fn prores_encoder_name(mode: ColorMode, width: usize, height: usize) -> &'static str {
    if mode == ColorMode::Rgba && width * height > 3840 * 2160 {
        "prores_ks"
    } else { "prores_aw" }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QualityOptions {
    pub bit_rate: i64, pub rc_max_rate: i64, pub rc_min_rate: i64,
    pub rc_buffer_size: i64, pub dict: Vec<(String, String)>,
}
#[allow(clippy::too_many_arguments)]
pub fn quality_rate_options(codec_id: i32, encoder_name: &str, crf_value: i32,
                            custom_crf: bool, depth: i32,
                            video_bitrate_kbps: i32, rc_max_kbps: i32,
                            rc_min_kbps: i32, rc_buffer_kb: i32) -> QualityOptions {
    if !codec_supports_crf(codec_id) || crf_value < 0 {
        return QualityOptions {
            bit_rate: video_bitrate_kbps as i64 * 1000,
            rc_max_rate: rc_max_kbps as i64 * 1000,
            rc_min_rate: rc_min_kbps as i64 * 1000,
            rc_buffer_size: rc_buffer_kb as i64 * 1024,
            dict: Vec::new(),
        };
    }
    let mut opts = QualityOptions::default();
    let is_10bpp = depth == 10;
    let svt = codec_id == codec::AV1 && encoder_name == "libsvtav1";
    let aom = codec_id == codec::AV1 && encoder_name == "libaom-av1";
    if crf_value == crf::LOSSLESS {
        if codec_id == codec::VP9 {
            opts.dict.push(("lossless".into(), "1".into()));
        } else if codec_id == codec::H264 && is_10bpp {
            opts.dict.push(("qp".into(), "0".into()));
        } else if codec_id == codec::H265 {
            opts.dict.push(("x265-params".into(), "log-level=1:lossless=1".into()));
        } else if svt {
            opts.dict.push(("qp".into(), "0".into()));
        } else {
            opts.dict.push(("crf".into(), "0".into()));
        }
        return opts;
    }
    let mut value = crf_value;
    if !custom_crf {
        if aom { value = remap_crf_to_libaom(value); }
        else if svt { value = remap_crf_to_svt(value); }
    }
    if codec_id == codec::H265 {
        opts.dict.push(("x265-params".into(), "log-level=1".into()));
    }
    opts.dict.push(("crf".into(), value.to_string()));
    opts
}
/// Preset name mapping, with hardware-encoder variants.
pub fn preset_name(preset_value: i32, encoder_name: &str) -> Option<&'static str> {
    let base = match preset_value {
        preset::GOOD => "medium",
        preset::BEST => "slower",
        preset::REALTIME => "superfast",
        _ => return None,
    };
    if encoder_name.ends_with("_nvenc") {
        Some(match preset_value {
            preset::BEST => "p7", preset::REALTIME => "p1", _ => "p4" })
    } else if encoder_name.ends_with("_amf") {
        Some(match preset_value {
            preset::BEST => "quality", preset::REALTIME => "speed",
            _ => "balanced" })
    } else if encoder_name.ends_with("_videotoolbox") {
        None
    } else {
        Some(base)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct HdrMasteringMetadata {
    pub primaries: [[Rational; 2]; 3], pub white_point: [Rational; 2],
    pub min_luminance: Rational, pub max_luminance: Rational,
}
/// Rec.2020 mastering-display metadata, when primaries/transfer allow.
pub fn hdr_mastering_metadata(is_bt2020: bool, transfer: &str,
                              view_max_nits: i32) -> Option<HdrMasteringMetadata> {
    if !is_bt2020 { return None; }
    let mut max_luminance = view_max_nits;
    match transfer {
        "hlg" => max_luminance = if max_luminance == 0 {
            1000 } else { max_luminance.min(1000) },
        "pq" => max_luminance = max_luminance.min(10000),
        _ => {}
    }
    if max_luminance == 0 { return None; }
    let q = |n: i32| Rational { num: n, den: 50000 };
    Some(HdrMasteringMetadata {
        primaries: [[q(34000), q(16000)], [q(13250), q(34500)], [q(7500), q(3000)]],
        white_point: [q(15635), q(16450)],
        min_luminance: Rational { num: 1, den: 10000 },
        max_luminance: Rational { num: max_luminance, den: 1 },
    })
}
pub mod stereo {
    pub const DISPLAY_ANAGLYPH: i32 = 0; pub const DISPLAY_INTERLACE: i32 = 1;
    pub const DISPLAY_PAGEFLIP: i32 = 2; pub const DISPLAY_SIDEBYSIDE: i32 = 3;
    pub const DISPLAY_TOPBOTTOM: i32 = 4;
    pub const FLAG_INTERLACE_SWAP: i32 = 1 << 0;
    pub const FLAG_SIDEBYSIDE_CROSSEYED: i32 = 1 << 1;
    pub const INTERLACE_ROW: i32 = 0; pub const INTERLACE_COLUMN: i32 = 1;
    pub const INTERLACE_CHECKERBOARD: i32 = 2;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stereo3dType { Lines, Columns, Checkerboard, SideBySide, TopBottom }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stereo3dMetadata { pub kind: Stereo3dType, pub invert: bool }
pub fn stereo3d_metadata(is_stereo3d: bool, views_stereo_3d: bool,
                         display_mode: i32, interlace_type: i32, flag: i32)
    -> Option<Stereo3dMetadata>
{
    if !is_stereo3d || !views_stereo_3d { return None; }
    if display_mode == stereo::DISPLAY_ANAGLYPH
        || display_mode == stereo::DISPLAY_PAGEFLIP { return None; }
    let interlace = match interlace_type {
        stereo::INTERLACE_COLUMN => Stereo3dType::Columns,
        stereo::INTERLACE_CHECKERBOARD => Stereo3dType::Checkerboard,
        _ => Stereo3dType::Lines,
    };
    match display_mode {
        stereo::DISPLAY_SIDEBYSIDE => Some(Stereo3dMetadata {
            kind: Stereo3dType::SideBySide,
            invert: flag & stereo::FLAG_SIDEBYSIDE_CROSSEYED != 0 }),
        stereo::DISPLAY_TOPBOTTOM => Some(Stereo3dMetadata {
            kind: Stereo3dType::TopBottom, invert: false }),
        stereo::DISPLAY_INTERLACE => Some(Stereo3dMetadata {
            kind: interlace,
            invert: flag & stereo::FLAG_INTERLACE_SWAP != 0 }),
        _ => None,
    }
}
/// Full equirectangular panorama check for spherical metadata.
pub fn spherical_metadata_applies(is_pano_camera: bool, equirectangular: bool,
                                  lat_min: f32, lat_max: f32,
                                  lon_min: f32, lon_max: f32) -> bool {
    if !is_pano_camera || !equirectangular { return false; }
    let close = |a: f32, b: f32| (a - b).abs() < 1e-6;
    close(lat_min, -std::f32::consts::FRAC_PI_2)
        && close(lat_max, std::f32::consts::FRAC_PI_2)
        && close(lon_min, -std::f32::consts::PI)
        && close(lon_max, std::f32::consts::PI)
}
/// Convert interleaved float RGBA to planar G/B/R(/A), flipping vertically
/// and un-premultiplying when alpha is present.
pub fn float_interleaved_to_planar(pixels: &[f32], width: usize, height: usize,
                                   use_alpha: bool) -> Vec<Vec<f32>> {
    let planes = if use_alpha { 4 } else { 3 };
    let mut out = vec![vec![0.0f32; width * height]; planes];
    for y in 0..height {
        let dst_y = height - y - 1;
        for x in 0..width {
            let src = (y * width + x) * 4;
            let mut rgba = [pixels[src], pixels[src + 1],
                            pixels[src + 2], pixels[src + 3]];
            if use_alpha && rgba[3] != 0.0 && rgba[3] != 1.0 {
                let alpha = rgba[3];
                for c in &mut rgba[..3] { *c /= alpha; }
            }
            let dst = dst_y * width + x;
            out[0][dst] = rgba[1];
            out[1][dst] = rgba[2];
            out[2][dst] = rgba[0];
            if use_alpha { out[3][dst] = rgba[3]; }
        }
    }
    out
}
/// Byte RGBA rows flipped vertically (direct-copy path).
pub fn flip_rows_rgba(pixels: &[u8], width: usize, height: usize) -> Vec<u8> {
    let row = width * 4;
    let mut out = vec![0u8; row * height];
    for y in 0..height {
        let src = y * row;
        let dst = (height - y - 1) * row;
        out[dst..dst + row].copy_from_slice(&pixels[src..src + row]);
    }
    out
}
/// Byte buffer to float buffer (alloc_imbuf_for_colorspace_transform).
pub fn byte_to_float(pixels: &[u8]) -> Vec<f32> {
    pixels.iter().map(|b| *b as f32 / 255.0).collect() }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WriterSettings {
    pub format_type: i32, pub video_codec: i32, pub audio_codec: i32,
    pub video_bitrate: i32, pub audio_bitrate: i32, pub gop_size: i32,
    pub max_b_frames: i32, pub use_max_b_frames: bool,
    pub autosplit: bool, pub crf: i32, pub custom_crf: bool,
    pub preset: i32, pub profile: i32, pub width: i32, pub height: i32,
    pub fps_num: u32, pub fps_den: f64, pub depth: i32,
    pub color_mode: ColorMode, pub audio_mixrate: i32, pub audio_channels: i32,
    pub preview: bool,
}
impl Default for ColorMode { fn default() -> Self { ColorMode::Rgba } }
#[derive(Clone, Debug, PartialEq)]
pub struct EncoderPlan {
    pub format_type: i32, pub video_codec: i32, pub audio_codec: i32,
    pub pixel_format: PixelFormat, pub time_base: Rational,
    pub gop_size: i32, pub max_b_frames: Option<i32>, pub crf: i32,
    pub quality: QualityOptions, pub preset: Option<String>,
    pub codec_tag: Option<u32>, pub extension: &'static str,
}
/// Validate settings and build the encoder plan (start_ffmpeg_impl core).
pub fn plan_encoder(settings: &WriterSettings, encoder_name: &str)
    -> Result<EncoderPlan, String>
{
    let extensions = file_extensions(settings.format_type)
        .ok_or_else(|| "No valid formats found".to_string())?;
    let video_codec = forced_video_codec(settings.format_type, settings.video_codec);
    let mut crf_value = settings.crf;
    if settings.custom_crf {
        crf_value = clamp_custom_crf(video_codec, crf_value);
    }
    if video_codec == codec::DVVIDEO {
        if settings.width != 720 {
            return Err("Render width has to be 720 pixels for DV!".into());
        }
        if settings.fps_num != 25 && settings.height != 480 {
            return Err("Render height has to be 480 pixels for DV-NTSC!".into());
        }
        if settings.fps_num == 25 && settings.height != 576 {
            return Err("Render height has to be 576 pixels for DV-PAL!".into());
        }
    }
    let mut audio_codec = settings.audio_codec;
    if settings.format_type == format::DV {
        audio_codec = codec::PCM_S16LE;
        if settings.audio_codec != codec::NONE
            && settings.audio_mixrate != 48000
            && settings.audio_channels != 2 {
            return Err("FFmpeg only supports 48khz / stereo audio for DV!".into());
        }
    }
    let time_base = if settings.format_type == format::DV && settings.fps_num != 25 {
        Rational { num: 100, den: 2997 }
    } else if settings.fps_den == settings.fps_den.trunc() {
        Rational { num: settings.fps_den as i32, den: settings.fps_num as i32 }
    } else {
        calc_time_base(settings.fps_num, settings.fps_den, video_codec)
    };
    Ok(EncoderPlan {
        format_type: settings.format_type,
        video_codec, audio_codec,
        pixel_format: choose_pixel_format(video_codec, settings.depth,
            settings.color_mode, crf_value, settings.profile,
            settings.format_type),
        time_base,
        gop_size: settings.gop_size,
        max_b_frames: if settings.use_max_b_frames {
            Some(settings.max_b_frames) } else { None },
        crf: crf_value,
        quality: quality_rate_options(video_codec, encoder_name, crf_value,
            settings.custom_crf, settings.depth, settings.video_bitrate,
            0, 0, 0),
        preset: preset_name(settings.preset, encoder_name).map(|s| s.to_string()),
        codec_tag: codec_tag(video_codec, settings.format_type),
        extension: extensions[0],
    })
}
/// Output filepath: extension fix-up, autosplit suffix, frame range, suffix.
pub fn movie_filepath(base: &str, format_type: i32, autosplit_count: Option<i32>,
                      frame_range: Option<(i32, i32)>, suffix: &str) -> Option<String> {
    let extensions = file_extensions(format_type)?;
    let autosplit = autosplit_count
        .map(|c| format!("_{c:03}")).unwrap_or_default();
    let lower = base.to_ascii_lowercase();
    let matched = extensions.iter()
        .find(|ext| lower.ends_with(&ext.to_ascii_lowercase()));
    let mut path = match matched {
        Some(ext) => {
            let stem = &base[..base.len() - ext.len()];
            format!("{stem}{autosplit}{ext}")
        }
        None => {
            let mut p = base.to_string();
            if let Some((start, end)) = frame_range {
                p.push_str(&format!("{start:04}-{end:04}"));
            }
            p.push_str(&autosplit);
            p.push_str(extensions[0]);
            p
        }
    };
    if !suffix.is_empty() {
        // Insert suffix before the extension.
        if let Some(pos) = path.rfind('.') {
            path.insert_str(pos, suffix);
        } else {
            path.push_str(suffix);
        }
    }
    Some(path)
}
#[derive(Clone, Debug, Default)]
pub struct MovieWriter {
    pub settings: WriterSettings,
    pub plan: Option<EncoderPlan>,
    pub video_time: i32,
    pub video_time_end: f64,
    pub audio_time_total: f64,
    pub autosplit_count: i32,
    pub bytes_written: i64,
    pub metadata: HashMap<String, String>,
    pub packets: Vec<Vec<u8>>,
    pub open: bool,
}
impl MovieWriter {
    pub fn begin(settings: WriterSettings, encoder_name: &str)
        -> Result<Self, String>
    {
        let plan = plan_encoder(&settings, encoder_name)?;
        Ok(Self { settings, plan: Some(plan), open: true, ..Default::default() })
    }
    /// Append one frame; returns whether an autosplit rollover is due.
    pub fn append_frame(&mut self, frame: i32, start_frame: i32,
                        packet: Vec<u8>) -> bool {
        self.bytes_written += packet.len() as i64;
        self.packets.push(packet);
        self.video_time += 1;
        let fps = if self.settings.fps_den != 0.0 {
            self.settings.fps_num as f64 / self.settings.fps_den } else { 0.0 };
        if fps > 0.0 {
            self.video_time_end = (frame - start_frame + 1) as f64 / fps;
        }
        self.settings.autosplit && self.bytes_written > AUTOSPLIT_SIZE
    }
    pub fn autosplit_rollover(&mut self) {
        self.autosplit_count += 1;
        self.bytes_written = 0;
        self.video_time = 0;
    }
    pub fn end(&mut self) {
        self.audio_time_total = self.video_time_end;
        self.open = false;
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn extensions_and_forced_codec() {
        assert_eq!(file_extensions(format::MPEG2).unwrap()[0], ".dvd");
        assert!(file_extensions(format::INVALID).is_none());
        assert_eq!(forced_video_codec(format::OGG, codec::H264), codec::THEORA);
        assert_eq!(forced_video_codec(format::MKV, codec::H264), codec::H264);
    }
    #[test] fn crf_remap_and_clamp() {
        assert_eq!(remap_crf_to_libaom(crf::MEDIUM), 27);
        assert_eq!(remap_crf_to_svt(crf::MEDIUM), 31);
        assert_eq!(clamp_custom_crf(codec::VP9, 100), 63);
        assert_eq!(clamp_custom_crf(codec::MPEG4, 0), 1);
    }
    #[test] fn time_base() {
        assert_eq!(calc_time_base(24, 1.0, codec::H264),
                   Rational { num: 1, den: 24 });
        let tb = calc_time_base(30000, 1001.0, codec::H264);
        assert_eq!(tb.den, 30000);
    }
    #[test] fn pixel_formats() {
        assert_eq!(choose_pixel_format(codec::HUFFYUV, 8, ColorMode::Rgba,
                                       23, 0, format::AVI), PixelFormat::Bgra);
        assert_eq!(choose_pixel_format(codec::FFV1, 12, ColorMode::Rgba,
                                       23, 0, format::MKV), PixelFormat::Gbrap12);
        assert_eq!(choose_pixel_format(codec::H264, 10, ColorMode::Rgb,
                                       0, 0, format::MPEG4), PixelFormat::Yuv444p10le);
    }
    #[test] fn dv_validation() {
        let mut s = WriterSettings { format_type: format::DV, width: 640,
            height: 480, fps_num: 30, fps_den: 1.0, ..Default::default() };
        assert!(plan_encoder(&s, "dvvideo").is_err());
        s.width = 720;
        assert!(plan_encoder(&s, "dvvideo").is_ok());
    }
    #[test] fn filepath() {
        assert_eq!(movie_filepath("/tmp/out", format::MPEG4, None,
                                  Some((1, 250)), "").as_deref(),
                   Some("/tmp/out0001-0250.mp4"));
        assert_eq!(movie_filepath("/tmp/out.mp4", format::MPEG4, Some(2),
                                  None, "").as_deref(),
                   Some("/tmp/out_002.mp4"));
    }
    #[test] fn planar_flip() {
        let pixels = vec![1.0, 2.0, 3.0, 1.0, 4.0, 5.0, 6.0, 1.0];
        let planes = float_interleaved_to_planar(&pixels, 1, 2, false);
        assert_eq!(planes[0], vec![5.0, 2.0]); // G plane, flipped
        assert_eq!(planes[2], vec![4.0, 1.0]); // R plane
    }
    #[test] fn hdr_and_stereo_metadata() {
        assert!(hdr_mastering_metadata(true, "pq", 4000).is_some());
        assert!(hdr_mastering_metadata(false, "pq", 4000).is_none());
        assert!(hdr_mastering_metadata(true, "srgb", 0).is_none());
        let m = stereo3d_metadata(true, true, stereo::DISPLAY_SIDEBYSIDE,
                                  stereo::INTERLACE_ROW,
                                  stereo::FLAG_SIDEBYSIDE_CROSSEYED).unwrap();
        assert!(m.invert);
        assert!(stereo3d_metadata(true, true, stereo::DISPLAY_ANAGLYPH,
                                  0, 0).is_none());
    }
}
