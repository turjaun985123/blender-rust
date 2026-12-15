//! Audio side of movie writing: allocating the audio stream (channel
//! layout, per-codec bitrate caps, sample-format/rate negotiation),
//! opening the mixdown, and writing audio frames as video time
//! advances. Encoding/mixdown sit behind a provider trait.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/movie_write_audio.cc";
pub const ORIGINAL_LINES: u32 = 489;
pub const STATUS: &str =
    "written-partial: FFmpeg audio encode and Audaspace mixdown behind provider trait";

pub const SOUND_ANIMATION_FRAMES_AHEAD: i64 = 3;

pub mod av_codec {
    pub const AAC: i32 = 86018;
    pub const AC3: i32 = 86019;
    pub const VORBIS: i32 = 86021;
    pub const MP2: i32 = 86016;
    pub const MP3: i32 = 86017;
    pub const OPUS: i32 = 86076;
    pub const FLAC: i32 = 86028;
    pub const PCM_S16LE: i32 = 65536;
}

pub mod av_sample_fmt {
    pub const NONE: i32 = -1;
    pub const U8: i32 = 0;
    pub const S16: i32 = 1;
    pub const S32: i32 = 2;
    pub const FLT: i32 = 3;
    pub const DBL: i32 = 4;
    pub const U8P: i32 = 5;
    pub const S16P: i32 = 6;
    pub const S32P: i32 = 7;
    pub const FLTP: i32 = 8;
    pub const DBLP: i32 = 9;
}

pub fn packed_sample_fmt(fmt: i32) -> i32 {
    use av_sample_fmt as f;
    match fmt {
        f::U8P => f::U8,
        f::S16P => f::S16,
        f::S32P => f::S32,
        f::FLTP => f::FLT,
        f::DBLP => f::DBL,
        other => other,
    }
}
pub fn sample_fmt_is_planar(fmt: i32) -> bool {
    matches!(fmt, av_sample_fmt::U8P | av_sample_fmt::S16P
             | av_sample_fmt::S32P | av_sample_fmt::FLTP | av_sample_fmt::DBLP)
}
pub fn bytes_per_sample(fmt: i32) -> i32 {
    match packed_sample_fmt(fmt) {
        av_sample_fmt::U8 => 1,
        av_sample_fmt::S16 => 2,
        av_sample_fmt::S32 | av_sample_fmt::FLT => 4,
        av_sample_fmt::DBL => 8,
        _ => 0,
    }
}

pub const AV_CODEC_CAP_VARIABLE_FRAME_SIZE: u32 = 1 << 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudFormat { U8, S16, S32, Float32, Float64 }

#[derive(Clone, Debug, Default)]
pub struct AudioCodecInfo {
    pub sample_fmts: Vec<i32>,
    pub sample_rates: Vec<i32>,
    pub capabilities: u32,
    pub frame_size: i32,
}

#[derive(Clone, Debug, Default)]
pub struct MovieWriter {
    pub audio_stream: bool,
    pub audio_codec_id: i32,
    pub sample_rate: i32,
    pub sample_fmt: i32,
    pub channel_count: i32,
    pub channel_layout_mask: u64,
    pub ffmpeg_audio_bitrate: i32, // kbit/s
    pub audio_input_samples: i32,
    pub audio_deinterleave: bool,
    pub audio_sample_size: i32,
    pub audio_input_buffer: Vec<u8>,
    pub audio_start_frame: i32,
    pub audio_mixdown_fps: f64,
    pub audio_mixdown_rate: i32,
    pub audio_mixdown_sample: i64,
    pub audio_time: f64,
    pub audio_time_total: f64,
    pub audio_recording_open: bool,
    pub reports: Vec<String>,
    pub packets_written: i64,
}

pub trait AudioProvider {
    fn find_encoder(&self, codec_id: i32) -> Option<AudioCodecInfo>;
    fn open_encoder(&self, writer: &MovieWriter) -> bool;
    /// Read mixed-down samples for one frame into the input buffer.
    fn read_mixdown(&self, writer: &mut MovieWriter, state_frame: i32) -> bool;
    /// Encode + mux one frame; false stops writing.
    fn encode_frame(&self, writer: &mut MovieWriter, pts: i64) -> bool;
    fn references_recorded(&self, writer: &MovieWriter, time_seconds: f64) -> bool;
}

/// AAC/AC3/Vorbis prefer float sample buffers when supported.
pub fn request_float_audio_buffer(codec_id: i32) -> bool {
    matches!(codec_id, av_codec::AAC | av_codec::AC3 | av_codec::VORBIS)
}

pub fn channel_layout(audio_channels: i32) -> Option<(u64, i32)> {
    // AV_CH_LAYOUT_* masks.
    Some(match audio_channels {
        1 => (0x4, 1),              // MONO (front center)
        2 => (0x3, 2),              // STEREO
        4 => (0x33, 4),             // QUAD
        6 => (0x3F, 6),             // 5POINT1_BACK (approx mask)
        8 => (0x63F, 8),            // 7POINT1 (approx mask)
        _ => return None,
    })
}

/// Clamp bitrate to the codec maximum, reporting when clamped.
pub fn clamp_audio_bitrate(codec_id: i32, bitrate_kbps: i32,
                           channel_count: i32) -> (i32, Option<String>) {
    let (max, name) = match codec_id {
        av_codec::MP2 => (384, "MP2"),
        av_codec::MP3 => (320, "MP3"),
        av_codec::AAC => (250 * channel_count, "AAC"),
        av_codec::AC3 => (640, "AC3"),
        av_codec::OPUS => (256 * channel_count, "Opus"),
        av_codec::VORBIS => (240 * channel_count, "Vorbis"),
        _ => return (bitrate_kbps, None),
    };
    if bitrate_kbps > max {
        (max, Some(format!(
            "The audio is rendered with a bitrate of {max}kbit/s, \
             the maximum bitrate {name} supports.")))
    } else {
        (bitrate_kbps, None)
    }
}

pub fn alloc_audio_stream<P: AudioProvider>(
    provider: &P, writer: &mut MovieWriter, audio_mixrate: i32,
    audio_channels: i32, codec_id: i32) -> bool {
    let Some(codec) = provider.find_encoder(codec_id) else {
        writer.audio_stream = false;
        return false;
    };
    let Some((layout_mask, channel_count)) = channel_layout(audio_channels)
        else {
            writer.audio_stream = false;
            return false;
        };
    let (bitrate, report) =
        clamp_audio_bitrate(codec_id, writer.ffmpeg_audio_bitrate, channel_count);
    writer.ffmpeg_audio_bitrate = bitrate;
    if let Some(report) = report {
        writer.reports.push(report);
    }
    writer.audio_codec_id = codec_id;
    writer.sample_rate = audio_mixrate;
    writer.channel_count = channel_count;
    writer.channel_layout_mask = layout_mask;
    writer.sample_fmt = av_sample_fmt::S16;
    if request_float_audio_buffer(codec_id) {
        writer.sample_fmt = av_sample_fmt::FLT;
    }
    if !codec.sample_fmts.is_empty()
        && !codec.sample_fmts.contains(&writer.sample_fmt) {
        // Preferred format unsupported: fall back to the first listed.
        writer.sample_fmt = codec.sample_fmts[0];
    }
    if !codec.sample_rates.is_empty() {
        // Closest supported sample rate.
        let mut best = codec.sample_rates[0];
        let mut best_dist = (writer.sample_rate - best).abs();
        for &rate in &codec.sample_rates[1..] {
            let dist = (writer.sample_rate - rate).abs();
            if dist < best_dist {
                best = rate;
                best_dist = dist;
            }
        }
        writer.sample_rate = best;
    }
    if !provider.open_encoder(writer) {
        writer.audio_stream = false;
        return false;
    }
    writer.audio_input_samples =
        if codec.capabilities & AV_CODEC_CAP_VARIABLE_FRAME_SIZE != 0 {
            1024
        } else {
            codec.frame_size
        };
    writer.audio_deinterleave = sample_fmt_is_planar(writer.sample_fmt);
    writer.audio_sample_size = bytes_per_sample(writer.sample_fmt);
    writer.audio_input_buffer = vec![
        0u8;
        (writer.audio_input_samples * audio_channels
            * writer.audio_sample_size).max(0) as usize
    ];
    writer.audio_stream = true;
    true
}

pub fn movie_audio_open(writer: &mut MovieWriter, scene_fps: f64,
                        start_frame: i32, mixrate: i32, _volume: f32) -> bool {
    if !writer.audio_stream {
        return true;
    }
    let format = match packed_sample_fmt(writer.sample_fmt) {
        av_sample_fmt::U8 => AudFormat::U8,
        av_sample_fmt::S16 => AudFormat::S16,
        av_sample_fmt::S32 => AudFormat::S32,
        av_sample_fmt::FLT => AudFormat::Float32,
        av_sample_fmt::DBL => AudFormat::Float64,
        _ => {
            writer.reports.push("Audio sample format unsupported".to_string());
            return false;
        }
    };
    let _ = format;
    writer.audio_start_frame = start_frame;
    writer.audio_mixdown_fps = scene_fps;
    writer.audio_mixdown_rate = mixrate;
    writer.audio_mixdown_sample =
        ((start_frame as f64 / scene_fps * mixrate as f64) as i64).max(0);
    writer.audio_recording_open = true;
    true
}

pub fn movie_audio_close(writer: &mut MovieWriter, is_autosplit: bool) {
    if !is_autosplit && writer.audio_recording_open {
        writer.audio_recording_open = false;
    }
}

/// Deinterleave interleaved samples into planar layout in place
/// (per channel blocks), as needed for planar sample formats.
pub fn deinterleave_samples(buffer: &mut [u8], channels: usize,
                            samples: usize, sample_size: usize) {
    if channels <= 1 { return; }
    let src = buffer.to_vec();
    for channel in 0..channels {
        for i in 0..samples {
            let s = (i * channels + channel) * sample_size;
            let d = (channel * samples + i) * sample_size;
            buffer[d..d + sample_size].copy_from_slice(&src[s..s + sample_size]);
        }
    }
}

fn write_audio_frame<P: AudioProvider>(provider: &P, writer: &mut MovieWriter,
                                       state_frame: i32) -> bool {
    if !provider.read_mixdown(writer, state_frame) {
        return false;
    }
    if writer.audio_deinterleave {
        let channels = writer.channel_count as usize;
        let samples = writer.audio_input_samples as usize;
        let size = writer.audio_sample_size as usize;
        deinterleave_samples(&mut writer.audio_input_buffer,
                             channels, samples, size);
    }
    // Frame PTS in stream time base (1/sample_rate).
    let pts = (writer.audio_time * writer.sample_rate as f64) as i64;
    if provider.encode_frame(writer, pts) {
        writer.packets_written += 1;
        true
    } else {
        false
    }
}

fn audio_frame_is_final<P: AudioProvider>(provider: &P, writer: &MovieWriter,
                                          frame_final: i32) -> bool {
    if frame_final == i32::MAX {
        return true;
    }
    let last_sample =
        writer.audio_mixdown_sample + writer.audio_input_samples as i64 - 1;
    let last_frame = last_sample as f64 / writer.audio_mixdown_rate as f64
        * writer.audio_mixdown_fps;
    last_frame.ceil() as i64 + SOUND_ANIMATION_FRAMES_AHEAD <= frame_final as i64
        && provider.references_recorded(
            writer, (last_sample + 1) as f64 / writer.audio_mixdown_rate as f64)
}

fn audio_frame_state_frame(writer: &MovieWriter) -> i32 {
    let fps = writer.audio_mixdown_fps;
    let mut frame = ((writer.audio_time_total * fps) as i64 - 1).max(0);
    while writer.audio_time_total >= (frame + 1) as f64 / fps {
        frame += 1;
    }
    (writer.audio_start_frame as i64 + frame).min(i32::MAX as i64) as i32
}

pub fn write_audio_frames<P: AudioProvider>(provider: &P,
                                            writer: &mut MovieWriter,
                                            to_pts: f64, frame_final: i32) {
    while writer.audio_stream {
        if writer.audio_time_total >= to_pts {
            break;
        }
        if !audio_frame_is_final(provider, writer, frame_final)
            || !write_audio_frame(provider, writer,
                                  audio_frame_state_frame(writer)) {
            break;
        }
        writer.audio_mixdown_sample += writer.audio_input_samples as i64;
        let delta = writer.audio_input_samples as f64
            / writer.sample_rate as f64;
        writer.audio_time_total += delta;
        writer.audio_time += delta;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake;
    impl AudioProvider for Fake {
        fn find_encoder(&self, _id: i32) -> Option<AudioCodecInfo> {
            Some(AudioCodecInfo {
                sample_fmts: vec![av_sample_fmt::FLTP],
                sample_rates: vec![44100, 48000],
                capabilities: 0,
                frame_size: 1024,
            })
        }
        fn open_encoder(&self, _w: &MovieWriter) -> bool { true }
        fn read_mixdown(&self, _w: &mut MovieWriter, _f: i32) -> bool { true }
        fn encode_frame(&self, _w: &mut MovieWriter, _pts: i64) -> bool { true }
        fn references_recorded(&self, _w: &MovieWriter, _t: f64) -> bool { true }
    }
    #[test]
    fn alloc_and_write() {
        let mut writer = MovieWriter { ffmpeg_audio_bitrate: 999,
                                       ..Default::default() };
        assert!(alloc_audio_stream(&Fake, &mut writer, 48000, 2, av_codec::AAC));
        assert_eq!(writer.ffmpeg_audio_bitrate, 500); // 250k per channel
        assert_eq!(writer.sample_fmt, av_sample_fmt::FLTP);
        assert!(writer.audio_deinterleave);
        assert!(movie_audio_open(&mut writer, 25.0, 1, 48000, 1.0));
        write_audio_frames(&Fake, &mut writer, 0.1, i32::MAX);
        assert!(writer.packets_written >= 4);
        movie_audio_close(&mut writer, false);
        assert!(!writer.audio_recording_open);
    }
    #[test]
    fn bitrate_caps() {
        assert_eq!(clamp_audio_bitrate(av_codec::MP3, 999, 2).0, 320);
        assert_eq!(clamp_audio_bitrate(av_codec::FLAC, 999, 2).0, 999);
        assert!(request_float_audio_buffer(av_codec::VORBIS));
        assert!(!request_float_audio_buffer(av_codec::MP3));
    }
}
