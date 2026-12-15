//! Internal movie reader state: stream/codec records, double-buffered
//! decoded frames, proxy slots and colours-space bookkeeping.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/movie_read.hh";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written";

pub const FILE_MAX: usize = 1024;
pub const PROXY_DIR_MAX: usize = 768;
pub const MAX_COLORSPACE_NAME: usize = 64;
pub const MAX_NAME: usize = 64;
pub const IMB_PROXY_MAX_SLOT: usize = 4;
pub const AV_NOPTS_VALUE: i64 = i64::MIN;

pub mod imbuf_flags {
    pub const ZERO: u32 = 0;
    pub const DEINTERLACE: u32 = 1 << 9;
    pub const POOL_PIXELS: u32 = 1 << 19;
}

#[derive(Clone, Debug, Default)]
pub struct AvFormatContext {
    pub filename: String,
    pub duration: i64,
    pub start_time: i64,
    pub stream_count: usize,
    pub video_stream_index: i32,
    pub audio_stream_index: i32,
    pub container_name: String,
}

#[derive(Clone, Debug, Default)]
pub struct AvCodec {
    pub name: String,
    pub id: i32,
    pub pix_fmts: Vec<i32>,
    pub hw_configs: Vec<(i32, i32)>, // (device type, pix fmt)
}

#[derive(Clone, Debug, Default)]
pub struct AvCodecContext {
    pub codec_id: i32,
    pub width: i32,
    pub height: i32,
    pub pix_fmt: i32,
    pub colorspace: i32,
    pub color_primaries: i32,
    pub color_trc: i32,
    pub color_range: i32,
    pub profile: i32,
    pub thread_count: i32,
    pub hw_device_type: i32,
}

#[derive(Clone, Debug, Default)]
pub struct AvFrame {
    pub pts: i64,
    pub pkt_dts: i64,
    pub duration: i64,
    pub width: i32,
    pub height: i32,
    pub format: i32,
    pub key_frame: bool,
    /// Interleaved RGBA samples when converted, else empty.
    pub data: Vec<f32>,
    pub byte_data: Vec<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct AvPacket {
    pub pts: i64,
    pub dts: i64,
    pub duration: i64,
    pub stream_index: i32,
    pub key_frame: bool,
    pub size: usize,
}

#[derive(Clone, Debug, Default)]
pub struct SwsContext {
    pub id: u64,
    pub src_width: i32,
    pub src_height: i32,
    pub dst_width: i32,
    pub dst_height: i32,
}

#[derive(Clone, Debug, Default)]
pub struct IdProperty {
    pub name: String,
    pub string_value: Option<String>,
    pub children: Vec<IdProperty>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ReaderState {
    #[default]
    Uninitialized,
    Failed,
    Valid,
}

#[derive(Clone, Debug, Default)]
pub struct MovieReader {
    pub ib_flags: u32,
    pub state: ReaderState,
    /// 0 = first frame, 1 = second, ...
    pub cur_frame_index: i32,
    pub duration_in_frames: i32,
    pub frs_sec: i32,
    pub frs_sec_base: f64,
    pub start_offset: f64,
    pub x: i32,
    pub y: i32,
    pub video_rotation: i32,
    pub filepath: String,
    pub streamindex: i32,
    pub keep_original_colorspace: bool,

    pub format_ctx: Option<AvFormatContext>,
    pub codec_ctx: Option<AvCodecContext>,
    pub codec: Option<AvCodec>,
    pub frame_rgb: Option<AvFrame>,
    pub frame_deinterlaced: Option<AvFrame>,
    pub sws_ctx: Option<SwsContext>,
    pub video_stream_index: i32,

    pub frame: Option<AvFrame>,
    pub frame_complete: bool,
    pub frame_backup: Option<AvFrame>,
    pub frame_backup_complete: bool,

    pub frame_sw: Option<AvFrame>,
    pub src_pix_fmt: i32,
    pub cur_pts: i64,
    pub cur_key_frame_pts: i64,
    pub cur_packet: Option<AvPacket>,
    /// (numerator, denominator)
    pub frame_rate: (i32, i32),
    pub is_float: bool,
    /// Workaround for Ogg files whose only video stream is album art:
    /// never seek, decode a single frame.
    pub never_seek_decode_one_frame: bool,

    pub proxy_dir: String,
    pub proxies_tried: i32,
    pub proxy_anim: [Option<Box<MovieReader>>; IMB_PROXY_MAX_SLOT],
    pub colorspace: String,
    pub suffix: String,
    pub metadata: Option<IdProperty>,
}

impl MovieReader {
    pub fn new(filepath: &str, ib_flags: u32, streamindex: i32) -> Self {
        Self {
            ib_flags,
            filepath: filepath.chars().take(FILE_MAX - 1).collect(),
            streamindex,
            cur_pts: -1,
            cur_key_frame_pts: -1,
            frame_rate: (1, 1),
            src_pix_fmt: -1,
            ..Default::default()
        }
    }
    pub fn is_initialized_and_valid(&self) -> bool {
        self.state == ReaderState::Valid
    }
    pub fn fps(&self) -> f32 {
        if self.frs_sec_base != 0.0 {
            self.frs_sec as f32 / self.frs_sec_base as f32
        } else { 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let reader = MovieReader::new("/tmp/a.mp4", 0, 0);
        assert_eq!(reader.state, ReaderState::Uninitialized);
        assert_eq!(reader.cur_pts, -1);
        assert!(!reader.is_initialized_and_valid());
    }
}
