//! Rust equivalent of upstream `source/blender/imbuf/movie/tests/ffmpeg_codecs.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/tests/ffmpeg_codecs.cc";
pub const ORIGINAL_LINES: u32 = 176;
pub const STATUS: &str = "written-partial: encoder probing is a local registry, no libavcodec link";

/// Pixel/sample format names probed by the upstream test, kept as data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PixelFormat { Bgra, Rgb32, Argb, Yuva420p, Rgba, Yuv420p, Yuv420p10le, Yuv420p12le }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleFormat { Fltp, S16, Flt }
#[derive(Clone, Copy, Debug)]
pub struct VideoProbe { pub codec: &'static str, pub by_name: bool, pub format: PixelFormat }
#[derive(Clone, Copy, Debug)]
pub struct AudioProbe { pub codec: &'static str, pub by_name: bool, pub format: SampleFormat }
pub const VIDEO_PROBES: &[VideoProbe] = &[
    VideoProbe{codec:"huffyuv",by_name:false,format:PixelFormat::Bgra},
    VideoProbe{codec:"huffyuv",by_name:false,format:PixelFormat::Rgb32},
    VideoProbe{codec:"ffv1",by_name:false,format:PixelFormat::Rgb32},
    VideoProbe{codec:"qtrle",by_name:false,format:PixelFormat::Argb},
    VideoProbe{codec:"vp9",by_name:false,format:PixelFormat::Yuva420p},
    VideoProbe{codec:"png",by_name:false,format:PixelFormat::Rgba},
    VideoProbe{codec:"h264",by_name:false,format:PixelFormat::Yuv420p},
    VideoProbe{codec:"h264",by_name:false,format:PixelFormat::Yuv420p10le},
    VideoProbe{codec:"h265",by_name:false,format:PixelFormat::Yuv420p},
    VideoProbe{codec:"h265",by_name:false,format:PixelFormat::Yuv420p10le},
    VideoProbe{codec:"h265",by_name:false,format:PixelFormat::Yuv420p12le},
    VideoProbe{codec:"mpeg4",by_name:false,format:PixelFormat::Yuv420p},
    VideoProbe{codec:"theora",by_name:false,format:PixelFormat::Yuv420p},
    VideoProbe{codec:"dvvideo",by_name:false,format:PixelFormat::Yuv420p},
    VideoProbe{codec:"mpeg1video",by_name:false,format:PixelFormat::Yuv420p},
    VideoProbe{codec:"mpeg2video",by_name:false,format:PixelFormat::Yuv420p},
    VideoProbe{codec:"flv1",by_name:false,format:PixelFormat::Yuv420p},
    VideoProbe{codec:"av1",by_name:false,format:PixelFormat::Yuv420p},
    VideoProbe{codec:"libtheora",by_name:true,format:PixelFormat::Yuv420p},
    VideoProbe{codec:"libx264",by_name:true,format:PixelFormat::Yuv420p},
    VideoProbe{codec:"libvpx",by_name:true,format:PixelFormat::Yuv420p},
    VideoProbe{codec:"libopenjpeg",by_name:true,format:PixelFormat::Yuv420p},
    VideoProbe{codec:"libaom-av1",by_name:true,format:PixelFormat::Yuv420p},
];
pub const AUDIO_PROBES: &[AudioProbe] = &[
    AudioProbe{codec:"aac",by_name:false,format:SampleFormat::Fltp},
    AudioProbe{codec:"ac3",by_name:false,format:SampleFormat::Fltp},
    AudioProbe{codec:"flac",by_name:false,format:SampleFormat::S16},
    AudioProbe{codec:"mp2",by_name:false,format:SampleFormat::S16},
    AudioProbe{codec:"mp3",by_name:false,format:SampleFormat::Fltp},
    AudioProbe{codec:"opus",by_name:false,format:SampleFormat::Flt},
    AudioProbe{codec:"pcm_s16le",by_name:false,format:SampleFormat::S16},
    AudioProbe{codec:"vorbis",by_name:false,format:SampleFormat::Fltp},
    AudioProbe{codec:"libvorbis",by_name:true,format:SampleFormat::Fltp},
    AudioProbe{codec:"libopus",by_name:true,format:SampleFormat::Flt},
    AudioProbe{codec:"libmp3lame",by_name:true,format:SampleFormat::Fltp},
];
/// Stand-in encoder context configured exactly like the upstream probe
/// (720x576 @ 25fps video; 48 kHz mono 128 kbit/s audio).
#[derive(Clone, Debug, PartialEq)]
pub struct ProbeContext { pub width: u32, pub height: u32, pub time_base: (u32,u32),
    pub sample_rate: u32, pub channels: u32, pub bit_rate: u32 }
pub fn video_probe_context() -> ProbeContext {
    ProbeContext{width:720,height:576,time_base:(1,25),sample_rate:0,channels:0,bit_rate:0}
}
pub fn audio_probe_context() -> ProbeContext {
    ProbeContext{width:0,height:0,time_base:(0,0),sample_rate:48000,channels:1,bit_rate:128000}
}
/// A registry of encoders present in a build; probing checks membership.
#[derive(Clone, Debug, Default)]
pub struct EncoderRegistry { pub names: Vec<String> }
impl EncoderRegistry {
    pub fn test_video(&self, p: &VideoProbe) -> bool { self.names.iter().any(|n| n == p.codec) }
    pub fn test_audio(&self, p: &AudioProbe) -> bool { self.names.iter().any(|n| n == p.codec) }
    pub fn missing<'a>(&self, probes: &'a [VideoProbe]) -> Vec<&'a str> {
        probes.iter().filter(|p| !self.test_video(p)).map(|p| p.codec).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn probe_tables() {
        assert_eq!(VIDEO_PROBES.len(), 23);
        assert_eq!(AUDIO_PROBES.len(), 11);
        assert!(VIDEO_PROBES.iter().any(|p| p.codec == "libaom-av1" && p.by_name));
    }
    #[test] fn registry_probe() {
        let reg = EncoderRegistry{names: vec!["h264".into(), "aac".into()]};
        assert!(reg.test_video(&VIDEO_PROBES[6]));
        assert!(!reg.test_video(&VIDEO_PROBES[0]));
        assert_eq!(video_probe_context().width, 720);
        assert_eq!(audio_probe_context().sample_rate, 48000);
    }
}
