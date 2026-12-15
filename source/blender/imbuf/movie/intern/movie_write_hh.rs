//! Rust equivalent of upstream `source/blender/imbuf/movie/intern/movie_write.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/movie_write.hh";
pub const ORIGINAL_LINES: u32 = 136;
pub const STATUS: &str = "written-partial: FFmpeg/Audaspace handles are opaque local stand-ins";

/// Codec identifiers use the file-compatible values from DNA_scene_types.h.
pub mod codec_id {
    pub const NONE: i32 = 0; pub const MPEG1VIDEO: i32 = 1; pub const MPEG2VIDEO: i32 = 2;
    pub const MPEG4: i32 = 12; pub const FLV1: i32 = 21; pub const DVVIDEO: i32 = 24;
    pub const HUFFYUV: i32 = 25; pub const H264: i32 = 27; pub const THEORA: i32 = 30;
    pub const FFV1: i32 = 33; pub const QTRLE: i32 = 55; pub const PNG: i32 = 61;
    pub const DNXHD: i32 = 99; pub const PRORES: i32 = 147; pub const VP9: i32 = 167;
    pub const H265: i32 = 173; pub const AV1: i32 = 226;
    pub const PCM_S16LE: i32 = 65536; pub const MP2: i32 = 86016; pub const MP3: i32 = 86017;
    pub const AAC: i32 = 86018; pub const AC3: i32 = 86019; pub const VORBIS: i32 = 86021;
    pub const FLAC: i32 = 86028; pub const OPUS: i32 = 86076;
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StampData { pub entries: Vec<(String, String)> }
#[derive(Clone, Debug, Default)]
pub struct SoundRecording { pub samples: Vec<f32>, pub sample_rate: i32 }
#[derive(Clone, Debug, Default)]
pub struct ReportList { pub errors: Vec<String> }
impl ReportList { pub fn error(&mut self, msg: impl Into<String>) { self.errors.push(msg.into()); } }
#[derive(Clone, Debug, Default)]
pub struct SceneInfo { pub start_frame: i32, pub fps_num: u32, pub fps_den: f64 }

/// Opaque stand-in for an FFmpeg stream/codec/frame handle (presence only).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AvHandle(pub u64);
impl AvHandle { pub fn is_null(self) -> bool { self.0 == 0 } }

#[derive(Clone, Debug, Default)]
pub struct MovieWriter {
    pub ffmpeg_type: i32,
    pub ffmpeg_codec: i32,
    pub ffmpeg_audio_codec: i32,
    pub ffmpeg_video_bitrate: i32,
    pub ffmpeg_audio_bitrate: i32,
    pub ffmpeg_gop_size: i32,
    pub ffmpeg_max_b_frames: i32,
    pub ffmpeg_autosplit_count: i32,
    pub ffmpeg_autosplit: bool,
    pub ffmpeg_preview: bool,
    pub ffmpeg_crf: i32,
    pub custom_crf: bool,
    pub ffmpeg_preset: i32,
    pub ffmpeg_profile: i32,
    pub hw_device_ctx: Option<AvHandle>,
    pub outfile: Option<AvHandle>,
    pub video_codec: Option<AvHandle>,
    pub audio_codec: Option<AvHandle>,
    pub video_stream: Option<AvHandle>,
    pub audio_stream: Option<AvHandle>,
    pub current_sw_frame: Option<AvHandle>,
    pub current_hw_frame: Option<AvHandle>,
    pub video_time: i32,
    pub img_convert_frame: Option<AvHandle>,
    pub sws_ctx: Option<AvHandle>,
    pub audio_input_buffer: Vec<u8>,
    pub audio_deinterleave_buffer: Vec<u8>,
    pub audio_input_samples: i32,
    pub audio_time: f64,
    pub audio_time_total: f64,
    pub audio_deinterleave: bool,
    pub audio_sample_size: i32,
    pub audio_mixdown_sample: i64,
    pub audio_mixdown_rate: i32,
    pub audio_mixdown_fps: f64,
    pub audio_start_frame: i32,
    pub video_time_end: f64,
    pub autosplit_previous: Option<Box<MovieWriter>>,
    pub stamp_data: Option<StampData>,
    pub audio_recording: Option<std::sync::Arc<SoundRecording>>,
}
impl MovieWriter {
    pub fn new() -> Self { Self::default() }
    pub fn has_audio(&self) -> bool { self.audio_stream.is_some() }
    /// Seconds of video written so far at `fps`.
    pub fn video_seconds(&self, fps: f64) -> f64 {
        if fps > 0.0 { self.video_time as f64 / fps } else { 0.0 }
    }
}
pub fn movie_audio_open(ctx: &mut MovieWriter, scene: &SceneInfo, start_frame: i32,
                        mixrate: i32, _volume: f32, reports: &mut ReportList) -> bool {
    if mixrate <= 0 { reports.error("invalid audio mixrate"); return false; }
    ctx.audio_start_frame = start_frame;
    ctx.audio_mixdown_rate = mixrate;
    ctx.audio_mixdown_fps = if scene.fps_den != 0.0 { scene.fps_num as f64 / scene.fps_den } else { 0.0 };
    ctx.audio_time = 0.0;
    true
}
pub fn movie_audio_close(ctx: &mut MovieWriter, _is_autosplit: bool) {
    ctx.audio_input_buffer.clear();
    ctx.audio_deinterleave_buffer.clear();
    ctx.audio_input_samples = 0;
}
/// Returns a stream handle, or None with `error` filled (mirrors alloc_audio_stream).
pub fn alloc_audio_stream(ctx: &mut MovieWriter, mixrate: i32, channels: i32, codec: i32,
                          error: &mut String, reports: &mut ReportList) -> Option<AvHandle> {
    if codec == codec_id::NONE || mixrate <= 0 || channels <= 0 {
        *error = "invalid audio stream parameters".into();
        reports.error(error.clone());
        return None;
    }
    ctx.audio_sample_size = channels * 2;
    let h = AvHandle(0xA0D10);
    ctx.audio_stream = Some(h);
    Some(h)
}
/// Advance audio bookkeeping up to presentation time `to_pts`.
pub fn write_audio_frames(ctx: &mut MovieWriter, to_pts: f64, _frame_final: i32) {
    if to_pts > ctx.audio_time_total {
        let rate = ctx.audio_mixdown_rate.max(0) as f64;
        ctx.audio_mixdown_sample += ((to_pts - ctx.audio_time_total) * rate) as i64;
        ctx.audio_time_total = to_pts;
        ctx.audio_time = to_pts;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn audio_open_close() {
        let mut w = MovieWriter::new(); let mut r = ReportList::default();
        let s = SceneInfo { start_frame: 1, fps_num: 24, fps_den: 1.0 };
        assert!(movie_audio_open(&mut w, &s, 1, 48000, 1.0, &mut r));
        write_audio_frames(&mut w, 2.0, 48);
        assert_eq!(w.audio_mixdown_sample, 96000);
        movie_audio_close(&mut w, false);
        assert_eq!(w.audio_input_samples, 0);
    }
    #[test] fn alloc_rejects_none() {
        let mut w = MovieWriter::new(); let mut e = String::new(); let mut r = ReportList::default();
        assert!(alloc_audio_stream(&mut w, 48000, 2, codec_id::NONE, &mut e, &mut r).is_none());
        assert!(alloc_audio_stream(&mut w, 48000, 2, codec_id::AAC, &mut e, &mut r).is_some());
    }
}
