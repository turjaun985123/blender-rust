//! Public movie utility interface: global init/exit, movie-file
//! probing, codec capability queries and output-settings validation.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/MOV_util.hh";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written";

/// Codec ids as stored in render settings (subset used by the API).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FfmpegCodecId {
    None = 0,
    Mpeg1Video = 1,
    Mpeg2Video = 2,
    Mpeg4 = 12,
    Flv1 = 21,
    DvVideo = 24,
    Huffyuv = 25,
    H264 = 27,
    Theora = 30,
    Ffv1 = 33,
    Qtrle = 55,
    Png = 61,
    Dnxhd = 99,
    Vp9 = 167,
    H265 = 173,
    Av1 = 226,
    Prores = 147,
    PcmS16Le = 65536,
    Mp2 = 86016,
    Mp3 = 86017,
    Aac = 86018,
    Ac3 = 86019,
    Vorbis = 86021,
    Flac = 86028,
    Opus = 86076,
}

pub mod image_format_depth {
    pub const R_IMF_CHAN_DEPTH_8: i32 = 1 << 1;
    pub const R_IMF_CHAN_DEPTH_10: i32 = 1 << 2;
    pub const R_IMF_CHAN_DEPTH_12: i32 = 1 << 3;
    pub const R_IMF_CHAN_DEPTH_16: i32 = 1 << 4;
    pub const R_IMF_CHAN_DEPTH_32: i32 = 1 << 6;
}

#[derive(Clone, Debug, Default)]
pub struct FfmpegCodecData {
    pub container_type: i32,
    pub codec: i32,
    pub audio_codec: i32,
    pub video_bitrate: i32,
    pub audio_bitrate: i32,
    pub gop_size: i32,
    pub rc_max_rate: i32,
    pub rc_min_rate: i32,
    pub rc_buffer_size: i32,
    pub mux_packet_size: i32,
    pub mux_rate: i32,
    pub constant_rate_factor: i32,
    pub custom_constant_rate_factor: i32,
    pub ffmpeg_preset: i32,
    pub ffmpeg_profile: i32,
}
impl FfmpegCodecData {
    pub fn codec_id(&self) -> i32 { self.codec }
    pub fn audio_codec_id(&self) -> i32 { self.audio_codec }
}

#[derive(Clone, Debug, Default)]
pub struct ImageFormatData {
    pub imtype: i32,
    pub depth: i32,
    pub media_type: i8,
}

#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub ffcodecdata: FfmpegCodecData,
    pub im_format: ImageFormatData,
    pub frs_sec: i32,
    pub frs_sec_base: f32,
    pub size_percentage: i32,
    pub resolution_x: i32,
    pub resolution_y: i32,
}

pub trait MovieUtil {
    fn init(&self);
    fn exit(&self);
    /// Expensive probe: actually opens the file and looks for a
    /// supported video stream, not just an extension check.
    fn is_movie_file(&self, filepath: &str) -> bool;
    fn codec_supports_alpha(&self, codec_id: FfmpegCodecId, ffmpeg_profile: i32) -> bool;
    fn codec_supports_crf(&self, codec_id: FfmpegCodecId) -> bool;
    /// Bitmask of image_format_depth flags.
    fn codec_valid_bit_depths(&self, codec_id: FfmpegCodecId) -> i32;
    /// Best-guess hardware-encoder availability for UI purposes;
    /// actual encoding can still fall back to software.
    fn hardware_encoder_available(&self, rd: &RenderData) -> bool;
    fn validate_output_settings(&self, rd: &mut RenderData, imf: &ImageFormatData);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codec_ids() {
        assert_eq!(FfmpegCodecId::H264 as i32, 27);
        assert_eq!(image_format_depth::R_IMF_CHAN_DEPTH_10, 4);
    }
}
