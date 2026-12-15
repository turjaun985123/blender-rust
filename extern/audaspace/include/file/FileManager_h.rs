//! Rust port of upstream Blender file `extern/audaspace/include/file/FileManager.h`.
//!
//! The FileManager class.
//!
//! Upstream: Audaspace (Blender `extern/audaspace`), commit 7d892b4e.
//! License: Apache License 2.0 (Copyright Jörg Müller and contributors);
//! this is an independent Rust reimplementation of the declared API and
//! semantics, not a verbatim copy of the C++ source.
//!
//! Mapping notes: C++ `shared_ptr<IReader>`/`shared_ptr<ISound>` become
//! `Option<ReaderHandle>`/`Option<SoundHandle>`; `sample_t` is `f32`;
//! interleaved buffers are `&mut [f32]` with frame counts in `length`;
//! deleted copy constructors map to non-`Copy` structs. Types from
//! sibling headers (Specs, Vector3, traits) are defined locally so the
//! file is self-contained.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/file/FileManager.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 116;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: codec plugin inputs/outputs (ffmpeg/sndfile etc.) behind the registry; WAV path ported";

use std::sync::{Arc, Mutex};


/// Channel layout (Specification.h `Channels`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channels { Invalid, Mono, Stereo, StereoLfe, Surround4, Surround5, Surround51, Surround61, Surround71 }
impl Channels {
    pub fn count(&self) -> usize { match self { Self::Invalid => 0, Self::Mono => 1, Self::Stereo => 2, Self::StereoLfe => 3, Self::Surround4 => 4, Self::Surround5 => 5, Self::Surround51 => 6, Self::Surround61 => 7, Self::Surround71 => 8 } }
    pub fn from_count(n: usize) -> Self { match n { 1 => Self::Mono, 2 => Self::Stereo, 3 => Self::StereoLfe, 4 => Self::Surround4, 5 => Self::Surround5, 6 => Self::Surround51, 7 => Self::Surround61, 8 => Self::Surround71, _ => Self::Invalid } }
}


/// Sample rate + channel count of a stream (Specification.h `Specs`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Specs { pub rate: f64, pub channels: Channels }
impl Default for Specs { fn default() -> Self { Self { rate: 48000.0, channels: Channels::Stereo } } }
impl Specs {
    pub fn new(rate: f64, channels: Channels) -> Self { Self { rate: if rate > 0.0 { rate } else { 48000.0 }, channels } }
    pub fn channel_count(&self) -> usize { self.channels.count() }
    pub fn frames_for_seconds(&self, seconds: f64) -> i64 { (seconds.max(0.0) * self.rate) as i64 }
    pub fn seconds_for_frames(&self, frames: i64) -> f64 { if self.rate > 0.0 { frames as f64 / self.rate } else { 0.0 } }
}

/// Sound source stream (IReader.h).
pub trait IReader: Send {
    fn is_seekable(&self) -> bool;
    fn seek(&mut self, position: i32);
    fn get_length(&self) -> i32;
    fn get_position(&self) -> i32;
    fn get_specs(&self) -> Specs;
    /// Fill `buffer` (interleaved frames); sets `length` to frames read and `eos`.
    fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]);
}
pub type ReaderHandle = Arc<Mutex<dyn IReader>>;


/// Sample format; low nibble of the upstream value is the byte size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleFormat { Invalid, U8, S16, S24, S32, Float32, Float64 }
impl SampleFormat {
    pub fn byte_size(&self) -> usize { match self { Self::Invalid => 0, Self::U8 => 1, Self::S16 => 2, Self::S24 => 3, Self::S32 | Self::Float32 => 4, Self::Float64 => 8 } }
    pub fn is_float(&self) -> bool { matches!(self, Self::Float32 | Self::Float64) }
}


/// Device format + stream specification (Specification.h `DeviceSpecs`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeviceSpecs { pub format: SampleFormat, pub specs: Specs }
impl Default for DeviceSpecs { fn default() -> Self { Self { format: SampleFormat::Float32, specs: Specs::default() } } }
impl DeviceSpecs {
    pub fn new(format: SampleFormat, rate: f64, channels: Channels) -> Self { Self { format, specs: Specs::new(rate, channels) } }
    pub fn rate(&self) -> f64 { self.specs.rate }
    pub fn channels(&self) -> Channels { self.specs.channels }
    pub fn bytes_per_frame(&self) -> usize { self.format.byte_size() * self.specs.channel_count() }
}


/// Stream description (file/FileInfo.h `StreamInfo`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StreamInfo { pub start: f64, pub duration: f64, pub specs: DeviceSpecs }
impl Default for StreamInfo { fn default() -> Self { Self { start: 0.0, duration: 0.0, specs: DeviceSpecs::default() } } }

/// File input plugin (file/IFileInput.h).
pub trait IFileInput: Send + Sync {
    fn create_reader(&self, filename: &str, stream: i32) -> Option<ReaderHandle>;
    fn query_streams(&self, filename: &str) -> Vec<StreamInfo>;
}
pub type FileInputHandle = Arc<dyn IFileInput>;

/// File writer (file/IWriter.h).
pub trait IWriter: Send {
    fn get_position(&self) -> i32;
    fn get_specs(&self) -> DeviceSpecs;
    fn write(&mut self, length: u32, buffer: &mut [f32]);
}
pub type WriterHandle = Arc<Mutex<dyn IWriter>>;

/// Upstream `enum Container`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Container {
    Invalid,
    Ac3,
    Flac,
    Matroska,
    Mp2,
    Mp3,
    Ogg,
    Wav,
    Aac,
}
impl Default for Container { fn default() -> Self { Self::Invalid } }
impl Container {
    pub fn as_i32(&self) -> i32 { *self as i32 }
    pub fn from_i32(value: i32) -> Self { match value {
        0 => Self::Invalid,
        1 => Self::Ac3,
        2 => Self::Flac,
        3 => Self::Matroska,
        4 => Self::Mp2,
        5 => Self::Mp3,
        6 => Self::Ogg,
        7 => Self::Wav,
        8 => Self::Aac,
        _ => Self::Invalid,
    } }
}
/// Upstream `enum Codec`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    Invalid,
    Aac,
    Ac3,
    Flac,
    Mp2,
    Mp3,
    Pcm,
    Vorbis,
    Opus,
}
impl Default for Codec { fn default() -> Self { Self::Invalid } }
impl Codec {
    pub fn as_i32(&self) -> i32 { *self as i32 }
    pub fn from_i32(value: i32) -> Self { match value {
        0 => Self::Invalid,
        1 => Self::Aac,
        2 => Self::Ac3,
        3 => Self::Flac,
        4 => Self::Mp2,
        5 => Self::Mp3,
        6 => Self::Pcm,
        7 => Self::Vorbis,
        8 => Self::Opus,
        _ => Self::Invalid,
    } }
}
/// File output plugin (file/IFileOutput.h).
pub trait IFileOutput: Send + Sync {
    fn create_writer(&self, filename: &str, specs: DeviceSpecs, format: Container, codec: Codec, bitrate: u32) -> Option<WriterHandle>;
}
pub type FileOutputHandle = Arc<dyn IFileOutput>;


/// Parse a RIFF/WAVE PCM16 or float32 file into interleaved samples.
pub fn wav_parse(bytes: &[u8]) -> Option<(Vec<f32>, DeviceSpecs)> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" { return None; }
    let mut pos = 12usize;
    let (mut channels, mut rate, mut bits, mut audio_format) = (2u16, 48000u32, 16u16, 1u16);
    let mut data: Option<&[u8]> = None;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos+4];
        let size = u32::from_le_bytes(bytes[pos+4..pos+8].try_into().ok()?) as usize;
        let start = pos + 8;
        if start + size > bytes.len() { break; }
        match id {
            b"fmt " if size >= 16 => {
                audio_format = u16::from_le_bytes(bytes[start..start+2].try_into().ok()?);
                channels = u16::from_le_bytes(bytes[start+2..start+4].try_into().ok()?);
                rate = u32::from_le_bytes(bytes[start+4..start+8].try_into().ok()?);
                bits = u16::from_le_bytes(bytes[start+14..start+16].try_into().ok()?);
            }
            b"data" => data = Some(&bytes[start..start+size]),
            _ => {}
        }
        pos = start + size + (size % 2);
    }
    let data = data?;
    let mut samples = Vec::new();
    if audio_format == 3 && bits == 32 {
        for c in data.chunks_exact(4) { samples.push(f32::from_le_bytes(c.try_into().ok()?)); }
    } else if bits == 16 {
        for c in data.chunks_exact(2) { samples.push(i16::from_le_bytes(c.try_into().ok()?) as f32 / 32768.0); }
    } else if bits == 8 {
        for &b in data { samples.push((b as f32 - 128.0) / 128.0); }
    } else { return None; }
    let format = if audio_format == 3 { SampleFormat::Float32 } else if bits == 8 { SampleFormat::U8 } else { SampleFormat::S16 };
    Some((samples, DeviceSpecs::new(format, rate as f64, Channels::from_count(channels as usize))))
}


/// In-memory reader over interleaved samples.
#[derive(Debug, Clone)]
pub struct BufferReader { pub samples: Vec<f32>, pub position: i64, pub specs: Specs }
impl BufferReader {
    pub fn new(samples: Vec<f32>, specs: Specs) -> Self { Self { samples, position: 0, specs } }
    pub fn silence(frames: usize, specs: Specs) -> Self { Self::new(vec![0.0; frames * specs.channel_count().max(1)], specs) }
    pub fn frames(&self) -> i64 { (self.samples.len() / self.specs.channel_count().max(1)) as i64 }
}
impl IReader for BufferReader {
    fn is_seekable(&self) -> bool { true }
    fn seek(&mut self, position: i32) { self.position = (position as i64).clamp(0, self.frames()); }
    fn get_length(&self) -> i32 { self.frames() as i32 }
    fn get_position(&self) -> i32 { self.position as i32 }
    fn get_specs(&self) -> Specs { self.specs }
    fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) {
        let ch = self.specs.channel_count().max(1);
        let want = (*length).max(0) as usize;
        let avail = (self.frames() - self.position).max(0) as usize;
        let frames = want.min(avail).min(buffer.len() / ch);
        let start = self.position as usize * ch;
        buffer[..frames*ch].copy_from_slice(&self.samples[start..start+frames*ch]);
        for s in buffer[frames*ch..want.min(buffer.len()/ch)*ch].iter_mut() { *s = 0.0; }
        self.position += frames as i64;
        *length = frames as i32;
        *eos = self.position >= self.frames();
    }
}


/// WAV file input plugin (file/IFileInput.h).
#[derive(Debug, Clone, Copy, Default)] pub struct WavFileInput;
impl WavFileInput {
    pub fn create_reader_buffer(&self, buffer: Option<Arc<Vec<f32>>>, _stream: i32) -> Option<ReaderHandle> {
        let buf = buffer?;
        let bytes: Vec<u8> = buf.iter().map(|v| *v as u8).collect();
        let (samples, specs) = wav_parse(&bytes)?;
        Some(Arc::new(Mutex::new(BufferReader::new(samples, specs.specs))))
    }
    pub fn query_streams_buffer(&self, buffer: Option<Arc<Vec<f32>>>) -> Vec<StreamInfo> {
        let Some(buf) = buffer else { return Vec::new() };
        let bytes: Vec<u8> = buf.iter().map(|v| *v as u8).collect();
        match wav_parse(&bytes) { Some((samples, specs)) => vec![StreamInfo { start: 0.0, duration: samples.len() as f64 / specs.specs.channel_count().max(1) as f64 / specs.specs.rate, specs }], None => Vec::new() }
    }
}
impl IFileInput for WavFileInput {
    fn create_reader(&self, filename: &str, _stream: i32) -> Option<ReaderHandle> {
        let bytes = std::fs::read(filename).ok()?;
        let (samples, specs) = wav_parse(&bytes)?;
        Some(Arc::new(Mutex::new(BufferReader::new(samples, specs.specs))))
    }
    fn query_streams(&self, filename: &str) -> Vec<StreamInfo> {
        let Ok(bytes) = std::fs::read(filename) else { return Vec::new() };
        match wav_parse(&bytes) { Some((samples, specs)) => vec![StreamInfo { start: 0.0, duration: samples.len() as f64 / specs.specs.channel_count().max(1) as f64 / specs.specs.rate, specs }], None => Vec::new() }
    }
}


/// WAV (PCM16) file writer; rewrites header+data on each write so the
/// file is valid at any point. Other containers/codecs are not encoded.
pub struct WavWriter { pub filename: String, pub specs: DeviceSpecs, pub samples: Vec<f32> }
impl WavWriter {
    pub fn new(filename: String, specs: DeviceSpecs) -> Self { Self { filename, specs, samples: Vec::new() } }
    fn flush(&self) {
        let ch = self.specs.specs.channel_count().max(1) as u16;
        let rate = self.specs.specs.rate as u32;
        let data_len = (self.samples.len() * 2) as u32;
        let mut out: Vec<u8> = Vec::with_capacity(44 + data_len as usize);
        out.extend_from_slice(b"RIFF"); out.extend_from_slice(&(36 + data_len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt "); out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes()); out.extend_from_slice(&ch.to_le_bytes());
        out.extend_from_slice(&rate.to_le_bytes()); out.extend_from_slice(&(rate * ch as u32 * 2).to_le_bytes());
        out.extend_from_slice(&(ch * 2).to_le_bytes()); out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data"); out.extend_from_slice(&data_len.to_le_bytes());
        for s in &self.samples { out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()); }
        let _ = std::fs::write(&self.filename, out);
    }
}
impl IWriter for WavWriter {
    fn get_position(&self) -> i32 { (self.samples.len() / self.specs.specs.channel_count().max(1)) as i32 }
    fn get_specs(&self) -> DeviceSpecs { self.specs }
    fn write(&mut self, length: u32, buffer: &mut [f32]) {
        let ch = self.specs.specs.channel_count().max(1);
        let n = (length as usize * ch).min(buffer.len());
        self.samples.extend_from_slice(&buffer[..n]);
        self.flush();
    }
}


/// WAV file output plugin (file/IFileOutput.h).
#[derive(Debug, Clone, Copy, Default)] pub struct WavFileOutput;
impl IFileOutput for WavFileOutput {
    fn create_writer(&self, filename: &str, specs: DeviceSpecs, format: Container, codec: Codec, _bitrate: u32) -> Option<WriterHandle> {
        if format != Container::Wav || codec != Codec::Pcm { return None; }
        Some(Arc::new(Mutex::new(WavWriter::new(filename.to_string(), specs))))
    }
}


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `FileManager` (upstream bases: none).
pub struct FileManager { _private: () }
impl FileManager {
    pub fn inputs() -> &'static Mutex<Vec<Option<FileInputHandle>>> {
        file_inputs()
    }
    pub fn outputs() -> &'static Mutex<Vec<Option<FileOutputHandle>>> {
        file_outputs()
    }
    pub fn register_input(input: Option<FileInputHandle>) {
        file_inputs().lock().unwrap().push(input);
    }
    pub fn register_output(output: Option<FileOutputHandle>) {
        file_outputs().lock().unwrap().push(output);
    }
    pub fn create_reader_filename(filename: &str, stream: i32) -> Option<ReaderHandle> {
        for input in file_inputs().lock().unwrap().iter().flatten() {
            if let Some(reader) = input.create_reader(filename, stream) { return Some(reader); }
        }
        WavFileInput.create_reader(filename, stream)
    }
    pub fn create_reader_buffer(buffer: Option<Arc<Vec<f32>>>, stream: i32) -> Option<ReaderHandle> {
        WavFileInput.create_reader_buffer(buffer, stream)
    }
    pub fn query_streams_filename(filename: &str) -> Vec<StreamInfo> {
        let streams = WavFileInput.query_streams(filename); if !streams.is_empty() { return streams; } file_inputs().lock().unwrap().iter().flatten().flat_map(|i| i.query_streams(filename)).collect()
    }
    pub fn query_streams_buffer(buffer: Option<Arc<Vec<f32>>>) -> Vec<StreamInfo> {
        WavFileInput.query_streams_buffer(buffer)
    }
    pub fn create_writer(filename: &str, specs: DeviceSpecs, format: Container, codec: Codec, bitrate: u32) -> Option<WriterHandle> {
        for output in file_outputs().lock().unwrap().iter().flatten() {
            if let Some(writer) = output.create_writer(filename, specs, format, codec, bitrate) { return Some(writer); }
        }
        WavFileOutput.create_writer(filename, specs, format, codec, bitrate)
    }
}


fn file_inputs() -> &'static Mutex<Vec<Option<FileInputHandle>>> {
    static REG: std::sync::OnceLock<Mutex<Vec<Option<FileInputHandle>>>> = std::sync::OnceLock::new();
    REG.get_or_init(|| Mutex::new(Vec::new()))
}
fn file_outputs() -> &'static Mutex<Vec<Option<FileOutputHandle>>> {
    static REG: std::sync::OnceLock<Mutex<Vec<Option<FileOutputHandle>>>> = std::sync::OnceLock::new();
    REG.get_or_init(|| Mutex::new(Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_has_no_streams() {
        assert!(FileManager::query_streams_filename("/nonexistent/ext50.wav").is_empty());
        assert!(FileManager::create_reader_filename("/nonexistent/ext50.wav", 0).is_none());
    }
}
