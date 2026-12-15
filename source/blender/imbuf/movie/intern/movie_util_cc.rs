// Movie utilities: FFmpeg log capture, stream classification,
// movie-file probing, bottom-field deinterlacing, codec id mapping,
// output presets, codec capability tables, hardware-encoder
// selection and output-settings validation. FFmpeg itself is
// modelled through provider records.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/movie_util.cc";
pub const ORIGINAL_LINES: u32 = 920;
pub const STATUS: &str =
    "written-partial: FFmpeg probing/hardware devices behind provider records";

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

// ---- constants -------------------------------------------------------------

pub const FFMPEG_MPEG2: i32 = 1;
pub const FFMPEG_AVI: i32 = 3;
pub const FFMPEG_OGG: i32 = 10;
pub const FFMPEG_MKV: i32 = 9;
pub const FFMPEG_AV1: i32 = 13;
pub const FFMPEG_PRESET_H264: i32 = 1;
pub const FFMPEG_PRESET_THEORA: i32 = 2;
pub const FFMPEG_PRESET_XVID: i32 = 3;
pub const FFMPEG_PRESET_AV1: i32 = 4;
pub const FFM_PRESET_GOOD: i32 = 10;
pub const FFM_CRF_LOSSLESS: i32 = 0;
pub const FFM_CRF_MEDIUM: i32 = 23;
pub const FFM_CRF_CUSTOM: i32 = 128;
pub const FFM_PRORES_PROFILE_4444: i32 = 4;
pub const FFM_PRORES_PROFILE_4444_XQ: i32 = 5;
pub const R_IMF_IMTYPE_FFMPEG: i32 = 22;

pub mod depth {
    pub const D8: i32 = 1 << 1;
    pub const D10: i32 = 1 << 2;
    pub const D12: i32 = 1 << 3;
    pub const D16: i32 = 1 << 4;
}

/// AVCodecID values (matching the stored FFMPEG_CODEC_ID_* values).
pub mod av_codec {
    pub const NONE: i32 = 0;
    pub const MPEG1VIDEO: i32 = 1;
    pub const MPEG2VIDEO: i32 = 2;
    pub const MPEG4: i32 = 12;
    pub const FLV1: i32 = 21;
    pub const DVVIDEO: i32 = 24;
    pub const HUFFYUV: i32 = 25;
    pub const H264: i32 = 27;
    pub const THEORA: i32 = 30;
    pub const FFV1: i32 = 33;
    pub const QTRLE: i32 = 55;
    pub const PNG: i32 = 61;
    pub const DNXHD: i32 = 99;
    pub const VP9: i32 = 167;
    pub const H265: i32 = 173;
    pub const AV1: i32 = 226;
    pub const PRORES: i32 = 147;
    pub const PCM_S16LE: i32 = 65536;
    pub const MP2: i32 = 86016;
    pub const MP3: i32 = 86017;
    pub const AAC: i32 = 86018;
    pub const AC3: i32 = 86019;
    pub const VORBIS: i32 = 86021;
    pub const FLAC: i32 = 86028;
    pub const OPUS: i32 = 86076;
}

pub mod av_pix_fmt {
    pub const NONE: i32 = -1;
    pub const YUV420P: i32 = 0;
    pub const YUV422P: i32 = 4;
    pub const YUV444P: i32 = 5;
    pub const YUV411P: i32 = 7;
    pub const GRAY8: i32 = 8;
    pub const NV12: i32 = 23;
    pub const YUVJ420P: i32 = 12;
    pub const YUVJ422P: i32 = 13;
    pub const RGBA: i32 = 26;
    pub const P010: i32 = 62;
}

pub mod av_hw_device {
    pub const NONE: i32 = 0;
    pub const VIDEOTOOLBOX: i32 = 6;
    pub const CUDA: i32 = 2;
    pub const AMF: i32 = 11;
}

// ---- records ---------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct AvStream {
    pub codec_type: i32, // 0 video, 1 audio
    pub codec_id: i32,
    pub disposition: u32,
    pub width: i32,
    pub height: i32,
}
pub const AVMEDIA_TYPE_VIDEO: i32 = 0;
pub const AV_DISPOSITION_ATTACHED_PIC: u32 = 1 << 10;

#[derive(Clone, Debug, Default)]
pub struct AvFormatContext {
    pub streams: Vec<AvStream>,
    pub duration: i64,
}

#[derive(Clone, Debug, Default)]
pub struct AvFrame {
    pub planes: Vec<Vec<u8>>,
    pub linesizes: Vec<i32>,
    pub width: i32,
    pub height: i32,
    pub format: i32,
}

#[derive(Clone, Debug, Default)]
pub struct FfmpegCodecData {
    pub container_type: i32,
    pub codec: i32,
    pub video_bitrate: i32,
    pub gop_size: i32,
    pub rc_max_rate: i32,
    pub rc_min_rate: i32,
    pub rc_buffer_size: i32,
    pub mux_packet_size: i32,
    pub mux_rate: i32,
    pub constant_rate_factor: i32,
    pub custom_constant_rate_factor: i32,
    pub ffmpeg_preset: i32,
}

#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub ffcodecdata: FfmpegCodecData,
    pub imtype: i32,
    pub depth: i32,
    pub frs_sec: i32,
    pub resolution_x: i32,
    pub resolution_y: i32,
    pub size_percentage: i32,
}
impl RenderData {
    pub fn render_resolution(&self) -> (i32, i32) {
        let pct = if self.size_percentage == 0 { 100 } else { self.size_percentage };
        (self.resolution_x * pct / 100, self.resolution_y * pct / 100)
    }
}

// ---- log capture -----------------------------------------------------------

pub mod av_log {
    pub const PANIC: i32 = 0;
    pub const FATAL: i32 = 8;
    pub const ERROR: i32 = 16;
    pub const WARNING: i32 = 24;
    pub const INFO: i32 = 32;
    pub const VERBOSE: i32 = 40;
    pub const DEBUG: i32 = 48;
    pub const TRACE: i32 = 56;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel { Error, Info, Debug, Trace }

struct LogState {
    last_error: String,
    buffer: String,
    quiet: bool,
    lines: Vec<(LogLevel, String)>,
}
fn log_state() -> &'static Mutex<LogState> {
    static STATE: OnceLock<Mutex<LogState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(LogState {
        last_error: String::new(), buffer: String::new(),
        quiet: false, lines: Vec::new(),
    }))
}

pub fn ffmpeg_log_set_quiet(quiet: bool) {
    log_state().lock().unwrap().quiet = quiet;
}

/// Log callback: panic/fatal/error are remembered as the last error;
/// messages accumulate until a line ending arrives.
pub fn ffmpeg_log_callback(level: i32, message: &str) {
    let mut state = log_state().lock().unwrap();
    let mut level = level;
    if state.quiet && level <= av_log::INFO {
        level = av_log::DEBUG;
    }
    let clg_level = match level {
        av_log::PANIC | av_log::FATAL => LogLevel::Error,
        av_log::ERROR | av_log::WARNING | av_log::INFO => LogLevel::Info,
        av_log::VERBOSE | av_log::DEBUG => LogLevel::Debug,
        _ => LogLevel::Trace,
    };
    if matches!(level, av_log::PANIC | av_log::FATAL | av_log::ERROR) {
        state.last_error = message.trim_end_matches('\n')
            .chars().take(1023).collect();
    }
    state.buffer.push_str(message);
    if state.buffer.len() >= 1024 || state.buffer.ends_with('\n') {
        let line = state.buffer.trim_end_matches('\n').to_string();
        state.lines.push((clg_level, line));
        state.buffer.clear();
    }
}

pub fn ffmpeg_last_error() -> String {
    log_state().lock().unwrap().last_error.clone()
}

// ---- stream classification / probing ---------------------------------------

fn container_has_real_video(format_ctx: &AvFormatContext) -> bool {
    format_ctx.streams.iter().any(|s| {
        s.codec_type == AVMEDIA_TYPE_VIDEO
            && s.disposition & AV_DISPOSITION_ATTACHED_PIC == 0
    })
}

pub fn ffmpeg_stream_counts_as_video(format_ctx: &AvFormatContext,
                                     stream: &AvStream) -> bool {
    if stream.codec_type != AVMEDIA_TYPE_VIDEO { return false; }
    if stream.disposition & AV_DISPOSITION_ATTACHED_PIC == 0 { return true; }
    !container_has_real_video(format_ctx)
}

/// Extensions that are never movies, rejected before probing.
pub const NON_MOVIE_EXTENSIONS: &[&str] = &[
    ".swf", ".jpg", ".jp2", ".j2c", ".png", ".dds", ".tga", ".bmp",
    ".tif", ".exr", ".cin", ".wav",
];

pub trait MovieProbe {
    /// Open + find stream info; None when either fails.
    fn probe(&self, filepath: &str) -> Option<AvFormatContext>;
    fn decoder_exists(&self, codec_id: i32) -> bool;
}

pub fn is_ffmpeg<P: MovieProbe>(probe: &P, filepath: &str) -> bool {
    let lower = filepath.to_lowercase();
    if NON_MOVIE_EXTENSIONS.iter().any(|ext| lower.ends_with(ext)) {
        return false;
    }
    let Some(format_ctx) = probe.probe(filepath) else { return false };
    let Some(video) = format_ctx.streams.iter()
        .find(|s| s.codec_type == AVMEDIA_TYPE_VIDEO) else { return false };
    probe.decoder_exists(video.codec_id)
}

pub fn mov_is_movie_file<P: MovieProbe>(probe: &P, filepath: &str) -> bool {
    is_ffmpeg(probe, filepath)
}

// ---- deinterlacing ----------------------------------------------------------
// Filter taps [-1, 4, 2, 4, -1] / 8 over five vertically stacked lines;
// the top field is copied, the bottom field is reconstructed.

fn crop(v: i32) -> u8 { v.clamp(0, 255) as u8 }

fn deinterlace_line(dst: &mut [u8], m4: &[u8], m3: &[u8], m2: &[u8],
                    m1: &[u8], cur: &[u8], size: usize) {
    for i in 0..size {
        let sum = -(m4[i] as i32) + ((m3[i] as i32) << 2)
            + ((m2[i] as i32) << 1) + ((m1[i] as i32) << 2) - cur[i] as i32;
        dst[i] = crop((sum + 4) >> 3);
    }
}

fn deinterlace_bottom_field(dst: &mut [u8], dst_wrap: usize, src: &[u8],
                            src_wrap: usize, width: usize, height: usize) {
    fn line<'a>(buf: &'a [u8], row: usize, src_wrap: usize, width: usize)
            -> &'a [u8] {
        &buf[row * src_wrap..row * src_wrap + width]
    }
    let mut y = 0;
    while y + 2 < height {
        dst[y * dst_wrap..y * dst_wrap + width].copy_from_slice(line(src, y, src_wrap, width));
        let m4 = if y == 0 { line(src, 0, src_wrap, width) } else { line(src, y - 1, src_wrap, width) };
        // Rows around the bottom-field line y+1: y-1, y, y+1, y+2, y+3
        // clamped at the edges like the pointer walk upstream.
        let rows = [
            m4.to_vec(),
            line(src, y, src_wrap, width).to_vec(),
            line(src, y + 1, src_wrap, width).to_vec(),
            line(src, (y + 2).min(height - 1), src_wrap, width).to_vec(),
            line(src, (y + 3).min(height - 1), src_wrap, width).to_vec(),
        ];
        let (head, _) = dst.split_at_mut((y + 2) * dst_wrap);
        deinterlace_line(&mut head[(y + 1) * dst_wrap..(y + 1) * dst_wrap + width],
                         &rows[0], &rows[1], &rows[2], &rows[3], &rows[4], width);
        y += 2;
    }
    if height >= 2 {
        let last_top = height - 2;
        dst[last_top * dst_wrap..last_top * dst_wrap + width]
            .copy_from_slice(line(src, last_top, src_wrap, width));
        let rows = [
            line(src, last_top.saturating_sub(1), src_wrap, width).to_vec(),
            line(src, last_top, src_wrap, width).to_vec(),
            line(src, height - 1, src_wrap, width).to_vec(),
        ];
        let (head, _) = dst.split_at_mut(height * dst_wrap);
        deinterlace_line(
            &mut head[(height - 1) * dst_wrap..(height - 1) * dst_wrap + width],
            &rows[0], &rows[1], &rows[2], &rows[2], &rows[2], width);
    }
}

pub fn ffmpeg_deinterlace(dst: &mut AvFrame, src: &AvFrame, pix_fmt: i32,
                          width: i32, height: i32) -> i32 {
    use av_pix_fmt as f;
    if !matches!(pix_fmt, f::YUV420P | f::YUVJ420P | f::YUV422P
                 | f::YUVJ422P | f::YUV444P | f::YUV411P | f::GRAY8) {
        return -1;
    }
    if width & 3 != 0 || height & 3 != 0 { return -1; }
    let (mut w, mut h) = (width as usize, height as usize);
    for i in 0..3 {
        if i == 1 {
            match pix_fmt {
                f::YUVJ420P | f::YUV420P => { w >>= 1; h >>= 1; }
                f::YUV422P | f::YUVJ422P => { w >>= 1; }
                f::YUV411P => { w >>= 2; }
                _ => {}
            }
            if pix_fmt == f::GRAY8 { break; }
        }
        if i >= dst.planes.len() || i >= src.planes.len() { break; }
        let dst_wrap = dst.linesizes.get(i).cloned().unwrap_or(w as i32) as usize;
        let src_wrap = src.linesizes.get(i).cloned().unwrap_or(w as i32) as usize;
        let src_plane = src.planes[i].clone();
        deinterlace_bottom_field(&mut dst.planes[i], dst_wrap,
                                 &src_plane, src_wrap, w, h);
    }
    0
}

// ---- codec mapping / presets / capabilities ---------------------------------

pub fn mov_av_codec_id_get(id: i32) -> i32 {
    use av_codec as c;
    match id {
        c::NONE | c::MPEG1VIDEO | c::MPEG2VIDEO | c::MPEG4 | c::FLV1
        | c::DVVIDEO | c::HUFFYUV | c::H264 | c::THEORA | c::FFV1
        | c::QTRLE | c::PNG | c::DNXHD | c::VP9 | c::H265 | c::AV1
        | c::PRORES | c::PCM_S16LE | c::MP2 | c::MP3 | c::AAC | c::AC3
        | c::VORBIS | c::FLAC | c::OPUS => id,
        _ => c::NONE,
    }
}

fn ffmpeg_preset_set(rd: &mut RenderData, preset: i32) {
    let is_ntsc = rd.frs_sec != 25;
    let data = &mut rd.ffcodecdata;
    match preset {
        FFMPEG_PRESET_H264 => {
            data.container_type = FFMPEG_AVI;
            data.codec = av_codec::H264;
        }
        FFMPEG_PRESET_XVID => {
            data.container_type = FFMPEG_AVI;
            data.codec = av_codec::MPEG4;
        }
        FFMPEG_PRESET_THEORA => {
            data.container_type = FFMPEG_OGG;
            data.codec = av_codec::THEORA;
        }
        FFMPEG_PRESET_AV1 => {
            data.container_type = FFMPEG_AV1;
            data.codec = av_codec::AV1;
        }
        _ => return,
    }
    data.video_bitrate = 6000;
    data.gop_size = if is_ntsc { 18 } else { 15 };
    data.rc_max_rate = 9000;
    data.rc_min_rate = 0;
    data.rc_buffer_size = 224 * 8;
    data.mux_packet_size = 2048;
    data.mux_rate = 10080000;
}

pub fn mov_codec_valid_bit_depths_av(av_codec_id: i32) -> i32 {
    use av_codec as c;
    let mut depths = depth::D8;
    if matches!(av_codec_id, c::H264 | c::H265 | c::AV1 | c::PRORES | c::FFV1) {
        depths |= depth::D10;
    }
    if matches!(av_codec_id, c::H265 | c::AV1 | c::FFV1) {
        depths |= depth::D12;
    }
    if av_codec_id == c::FFV1 {
        depths |= depth::D16;
    }
    depths
}
pub fn mov_codec_valid_bit_depths(codec_id: i32) -> i32 {
    mov_codec_valid_bit_depths_av(mov_av_codec_id_get(codec_id))
}

pub fn mov_codec_supports_alpha_av(av_codec_id: i32, ffmpeg_profile: i32) -> bool {
    use av_codec as c;
    if av_codec_id == c::PRORES {
        return matches!(ffmpeg_profile,
                        FFM_PRORES_PROFILE_4444 | FFM_PRORES_PROFILE_4444_XQ);
    }
    matches!(av_codec_id, c::FFV1 | c::QTRLE | c::PNG | c::VP9 | c::HUFFYUV)
}
pub fn mov_codec_supports_alpha(codec_id: i32, ffmpeg_profile: i32) -> bool {
    mov_codec_supports_alpha_av(mov_av_codec_id_get(codec_id), ffmpeg_profile)
}

pub fn mov_codec_supports_crf_av(av_codec_id: i32) -> bool {
    use av_codec as c;
    matches!(av_codec_id, c::H264 | c::H265 | c::MPEG4 | c::VP9 | c::AV1)
}
pub fn mov_codec_supports_crf(codec_id: i32) -> bool {
    mov_codec_supports_crf_av(mov_av_codec_id_get(codec_id))
}

pub fn mov_thread_count() -> i32 {
    // FFmpeg does not recommend thread counts above 16.
    let n = std::thread::available_parallelism()
        .map(|v| v.get() as i32).unwrap_or(1);
    n.min(16)
}

// ---- hardware encoders --------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct HardwareEncoderDesc {
    pub codec_id: i32,
    pub name: &'static str,
    pub device_type: i32,
}

/// In preference order; unavailable ones are skipped.
pub const HARDWARE_ENCODERS: &[HardwareEncoderDesc] = &[
    HardwareEncoderDesc { codec_id: av_codec::H264,
                          name: "h264_videotoolbox",
                          device_type: av_hw_device::VIDEOTOOLBOX },
    HardwareEncoderDesc { codec_id: av_codec::H265,
                          name: "hevc_videotoolbox",
                          device_type: av_hw_device::VIDEOTOOLBOX },
    HardwareEncoderDesc { codec_id: av_codec::H264, name: "h264_nvenc",
                          device_type: av_hw_device::CUDA },
    HardwareEncoderDesc { codec_id: av_codec::H265, name: "hevc_nvenc",
                          device_type: av_hw_device::CUDA },
    HardwareEncoderDesc { codec_id: av_codec::AV1, name: "av1_nvenc",
                          device_type: av_hw_device::CUDA },
    HardwareEncoderDesc { codec_id: av_codec::H264, name: "h264_amf",
                          device_type: av_hw_device::AMF },
    HardwareEncoderDesc { codec_id: av_codec::H265, name: "hevc_amf",
                          device_type: av_hw_device::AMF },
    HardwareEncoderDesc { codec_id: av_codec::AV1, name: "av1_amf",
                          device_type: av_hw_device::AMF },
];

#[derive(Clone, Debug, Default)]
pub struct HwCodecInfo {
    pub name: String,
    pub pix_fmts: Vec<i32>,
    /// (device_type, pix_fmt) hardware configs with frames-context method.
    pub hw_configs: Vec<(i32, i32)>,
}

pub trait HwProvider {
    fn find_encoder_by_name(&self, name: &str) -> Option<HwCodecInfo>;
    fn create_device(&self, device_type: i32) -> Option<u64>;
    /// Probe at 640x360 / 25fps like upstream.
    fn probe_encoder(&self, codec: &HwCodecInfo, device: u64,
                     config_pix_fmt: i32, sw_format: i32) -> bool;
}

#[derive(Clone, Debug, Default)]
pub struct FfmpegHardwareEncoder {
    pub codec_name: Option<String>,
    pub device_type: i32,
    pub config_pix_fmt: i32,
}

struct HwCache {
    devices: HashMap<i32, Option<u64>>,
    encoders: HashMap<(i32, i32), FfmpegHardwareEncoder>,
}
fn hw_cache() -> &'static Mutex<HwCache> {
    static CACHE: OnceLock<Mutex<HwCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HwCache {
        devices: HashMap::new(), encoders: HashMap::new(),
    }))
}

pub fn ffmpeg_hw_device_get<P: HwProvider>(provider: &P,
                                           device_type: i32) -> Option<u64> {
    let mut cache = hw_cache().lock().unwrap();
    *cache.devices.entry(device_type)
        .or_insert_with(|| provider.create_device(device_type))
}

fn hardware_encoder_config_get(codec: &HwCodecInfo,
                               device_type: i32) -> Option<i32> {
    codec.hw_configs.iter()
        .find(|(dt, _)| *dt == device_type)
        .map(|(_, pix_fmt)| *pix_fmt)
}

pub fn ffmpeg_hw_encoder_find<P: HwProvider>(provider: &P, codec_id: i32,
                                             sw_format: i32)
                                             -> FfmpegHardwareEncoder {
    {
        let cache = hw_cache().lock().unwrap();
        if let Some(found) = cache.encoders.get(&(codec_id, sw_format)) {
            return found.clone();
        }
    }
    let mut result = FfmpegHardwareEncoder::default();
    for desc in HARDWARE_ENCODERS.iter().filter(|d| d.codec_id == codec_id) {
        let Some(codec) = provider.find_encoder_by_name(desc.name) else { continue };
        if !codec.pix_fmts.is_empty() && !codec.pix_fmts.contains(&sw_format) {
            continue;
        }
        let Some(config_pix_fmt) =
            hardware_encoder_config_get(&codec, desc.device_type) else { continue };
        let Some(device) = ffmpeg_hw_device_get(provider, desc.device_type)
            else { continue };
        if !provider.probe_encoder(&codec, device, config_pix_fmt, sw_format) {
            continue;
        }
        result = FfmpegHardwareEncoder {
            codec_name: Some(desc.name.to_string()),
            device_type: desc.device_type,
            config_pix_fmt,
        };
        break;
    }
    hw_cache().lock().unwrap().encoders
        .insert((codec_id, sw_format), result.clone());
    result
}

#[derive(Clone, Debug, Default)]
pub struct AvCodecContext {
    pub width: i32,
    pub height: i32,
    pub pix_fmt: i32,
    pub hw_frames_ctx: Option<u64>,
    pub hw_sw_format: i32,
}

pub fn ffmpeg_hw_setup_frames(codec_ctx: &mut AvCodecContext,
                              hw_device_ctx: u64, config_pix_fmt: i32,
                              sw_format: i32) -> i32 {
    if hw_device_ctx == 0 { return -12; } // AVERROR(ENOMEM)-style failure
    codec_ctx.hw_frames_ctx = Some(hw_device_ctx);
    codec_ctx.hw_sw_format = sw_format;
    codec_ctx.pix_fmt = config_pix_fmt;
    0
}

pub fn ffmpeg_hw_encode_sw_format(depth_value: i32) -> i32 {
    if depth_value == depth::D10 { av_pix_fmt::P010 } else { av_pix_fmt::NV12 }
}

pub fn ffmpeg_hw_encode_settings_unsupported_reason(
    codec_id: i32, crf: i32, min_rate: i32, bitrate: i32, depth_value: i32,
    width: i32, height: i32) -> Option<&'static str> {
    if !matches!(codec_id, av_codec::H264 | av_codec::H265 | av_codec::AV1) {
        return Some("the codec is not supported");
    }
    if crf == FFM_CRF_LOSSLESS {
        return Some("lossless output is not supported");
    }
    if crf < 0 && min_rate > 0 && min_rate != bitrate {
        return Some("a minimum bitrate is not supported");
    }
    if !matches!(depth_value, depth::D8 | depth::D10)
        || width % 2 != 0 || height % 2 != 0 {
        return Some("8-bit or 10-bit output with even dimensions is required");
    }
    None
}

pub fn mov_hardware_encoder_available<P: HwProvider>(provider: &P,
                                                     rd: &RenderData) -> bool {
    let codec_id = mov_av_codec_id_get(rd.ffcodecdata.codec);
    let crf = if rd.ffcodecdata.constant_rate_factor == FFM_CRF_CUSTOM {
        rd.ffcodecdata.custom_constant_rate_factor.max(0)
    } else {
        rd.ffcodecdata.constant_rate_factor
    };
    let (width, height) = rd.render_resolution();
    if ffmpeg_hw_encode_settings_unsupported_reason(
        codec_id, crf, rd.ffcodecdata.rc_min_rate,
        rd.ffcodecdata.video_bitrate, rd.depth, width, height).is_some() {
        return false;
    }
    ffmpeg_hw_encoder_find(provider, codec_id,
                           ffmpeg_hw_encode_sw_format(rd.depth))
        .codec_name.is_some()
}

// ---- init / exit / validate ---------------------------------------------------

pub fn mov_init() {
    log_state().lock().unwrap().last_error.clear();
}

pub fn mov_exit() {
    // Encoder cache first, then devices (lock order upstream).
    let mut cache = hw_cache().lock().unwrap();
    cache.encoders.clear();
    cache.devices.clear();
}

pub fn mov_validate_output_settings(rd: &mut RenderData, imtype: i32) {
    if imtype == R_IMF_IMTYPE_FFMPEG {
        if rd.ffcodecdata.container_type <= 0 || rd.ffcodecdata.codec <= 0
            || rd.ffcodecdata.video_bitrate <= 1 {
            ffmpeg_preset_set(rd, FFMPEG_PRESET_H264);
            rd.ffcodecdata.constant_rate_factor = FFM_CRF_MEDIUM;
            rd.ffcodecdata.ffmpeg_preset = FFM_PRESET_GOOD;
            rd.ffcodecdata.container_type = FFMPEG_MKV;
        }
        if rd.ffcodecdata.container_type == FFMPEG_OGG {
            rd.ffcodecdata.container_type = FFMPEG_MPEG2;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capabilities() {
        assert!(mov_codec_supports_crf(av_codec::H264));
        assert!(!mov_codec_supports_crf(av_codec::MPEG2VIDEO));
        assert!(mov_codec_supports_alpha(av_codec::PRORES, FFM_PRORES_PROFILE_4444));
        assert!(!mov_codec_supports_alpha(av_codec::PRORES, 0));
        assert_eq!(mov_codec_valid_bit_depths(av_codec::FFV1),
                   depth::D8 | depth::D10 | depth::D12 | depth::D16);
    }
    #[test]
    fn preset_and_validate() {
        let mut rd = RenderData { frs_sec: 25, ..Default::default() };
        mov_validate_output_settings(&mut rd, R_IMF_IMTYPE_FFMPEG);
        assert_eq!(rd.ffcodecdata.codec, av_codec::H264);
        assert_eq!(rd.ffcodecdata.gop_size, 15);
        assert_eq!(rd.ffcodecdata.container_type, FFMPEG_MKV);
    }
    #[test]
    fn deinterlace_flat_field() {
        let plane = vec![100u8; 8 * 8];
        let src = AvFrame { planes: vec![plane.clone(), plane.clone(), plane],
                            linesizes: vec![8, 8, 8], width: 8, height: 8,
                            format: av_pix_fmt::YUV444P };
        let mut dst = src.clone();
        assert_eq!(ffmpeg_deinterlace(&mut dst, &src, av_pix_fmt::YUV444P, 8, 8), 0);
        assert!(dst.planes[0].iter().all(|&v| v == 100));
        assert_eq!(ffmpeg_deinterlace(&mut dst, &src, av_pix_fmt::RGBA, 8, 8), -1);
    }
    #[test]
    fn attached_pic_counts_only_without_real_video() {
        let pic = AvStream { codec_type: 0,
                             disposition: AV_DISPOSITION_ATTACHED_PIC,
                             ..Default::default() };
        let only_pic = AvFormatContext { streams: vec![pic.clone()],
                                         duration: 0 };
        assert!(ffmpeg_stream_counts_as_video(&only_pic, &pic));
        let with_video = AvFormatContext {
            streams: vec![pic.clone(), AvStream::default()], duration: 0 };
        assert!(!ffmpeg_stream_counts_as_video(&with_video, &pic));
    }
}
