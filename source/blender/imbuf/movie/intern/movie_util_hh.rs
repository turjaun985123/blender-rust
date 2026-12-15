//! Internal movie utility declarations: deinterlacing, stream
//! classification, codec capability queries and hardware-encoder
//! lookup, over plain FFmpeg stand-in records.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/movie_util.hh";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct AvFrame {
    pub width: i32,
    pub height: i32,
    pub format: i32,
    /// Per-plane sample data and row strides.
    pub planes: Vec<Vec<u8>>,
    pub linesizes: Vec<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct AvStream {
    pub index: i32,
    pub codec_id: i32,
    pub codec_type: i32, // 0 = video, 1 = audio (AVMediaType order)
    pub width: i32,
    pub height: i32,
    pub duration: i64,
    pub start_time: i64,
    pub time_base: (i32, i32),
    pub avg_frame_rate: (i32, i32),
    pub attached_pic: bool,
    pub disposition: u32,
}

#[derive(Clone, Debug, Default)]
pub struct AvFormatContext {
    pub filename: String,
    pub duration: i64,
    pub streams: Vec<AvStream>,
}

pub const AVMEDIA_TYPE_VIDEO: i32 = 0;
pub const AVMEDIA_TYPE_AUDIO: i32 = 1;
pub const AV_DISPOSITION_ATTACHED_PIC: u32 = 1 << 10;

#[derive(Clone, Debug, Default)]
pub struct AvCodec {
    pub name: String,
    pub id: i32,
    pub pix_fmts: Vec<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct AvCodecHwConfig {
    pub device_type: i32,
    pub pix_fmt: i32,
    pub methods: u32,
}
pub const AV_CODEC_HW_CONFIG_METHOD_HW_FRAMES_CTX: u32 = 1 << 0;

#[derive(Clone, Debug, Default)]
pub struct FfmpegHardwareEncoder {
    pub codec: Option<AvCodec>,
    pub config: Option<AvCodecHwConfig>,
}
impl FfmpegHardwareEncoder {
    pub fn is_available(&self) -> bool { self.codec.is_some() }
}

#[derive(Clone, Debug, Default)]
pub struct AvCodecContext {
    pub codec_id: i32,
    pub width: i32,
    pub height: i32,
    pub pix_fmt: i32,
    pub hw_frames_ctx: Option<u64>,
}

pub trait MovieUtilInternal {
    /// Deinterlace `src` into `dst` (same pixel format/size).
    /// Returns 0 on success, negative error code otherwise.
    fn deinterlace(&self, dst: &mut AvFrame, src: &AvFrame,
                   pix_fmt: i32, width: i32, height: i32) -> i32;
    /// Attached pictures only count as video when the container has
    /// no real video stream.
    fn stream_counts_as_video(&self, format_ctx: &AvFormatContext,
                              stream: &AvStream) -> bool;
    fn last_error(&self) -> String;
    fn av_codec_id_get(&self, id: i32) -> i32;
    /// Cached hardware device handle for a device type, if creatable.
    fn hw_device_get(&self, device_type: i32) -> Option<u64>;
    fn hw_encoder_find(&self, codec_id: i32, sw_format: i32)
                       -> FfmpegHardwareEncoder;
    fn hw_setup_frames(&self, codec_ctx: &mut AvCodecContext,
                       hw_device_ctx: u64, config: &AvCodecHwConfig,
                       sw_format: i32) -> i32;
    /// NV12 for 8-bit, P010 for 10-bit.
    fn hw_encode_sw_format(&self, depth: i32) -> i32;
    /// Reason hardware encoding cannot be used, or None.
    fn hw_encode_settings_unsupported_reason(
        &self, codec_id: i32, crf: i32, min_rate: i32, bitrate: i32,
        depth: i32, width: i32, height: i32) -> Option<&'static str>;
    fn codec_supports_alpha(&self, codec_id: i32, ffmpeg_profile: i32) -> bool;
    fn codec_supports_crf(&self, codec_id: i32) -> bool;
    fn codec_valid_bit_depths(&self, codec_id: i32) -> i32;
    fn thread_count(&self) -> i32 {
        let n = std::thread::available_parallelism()
            .map(|v| v.get() as i32).unwrap_or(1);
        n.min(16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let enc = FfmpegHardwareEncoder::default();
        assert!(!enc.is_available());
        assert_eq!(AV_DISPOSITION_ATTACHED_PIC, 0x400);
    }
}
