//! Rust port of upstream Blender file `extern/audaspace/include/file/FileWriter.h`.
//!
//! The FileWriter class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/file/FileWriter.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 78;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: non-WAV container/codec encoding in FileWriter.cpp; WAV writing and reader pump ported";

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

/// `FileWriter` (upstream bases: none).
pub struct FileWriter { _private: () }
impl FileWriter {
    pub fn create_writer(filename: &str, specs: DeviceSpecs, format: Container, codec: Codec, bitrate: u32) -> Option<WriterHandle> {
        WavFileOutput.create_writer(filename, specs, format, codec, bitrate)
    }
    pub fn write_reader_reader(reader: Option<ReaderHandle>, writer: Option<WriterHandle>, length: u32, buffersize: u32, nullptr: bool(*callback)(float, void*) =, data: usize) {
        let (Some(reader), Some(writer)) = (reader, writer) else { return };
        let ch = writer.lock().unwrap().get_specs().specs.channel_count().max(1);
        let mut buffer = vec![0.0f32; buffersize.max(1) as usize * ch];
        let mut written = 0u32;
        loop {
            let mut length = buffersize.max(1) as i32;
            let mut eos = false;
            reader.lock().unwrap().read(&mut length, &mut eos, &mut buffer);
            if length <= 0 { break; }
            writer.lock().unwrap().write(length as u32, &mut buffer);
            written += length as u32;
            if let Some(cb) = nullptr { let progress = if length > 0 { written as f32 / length as f32 } else { 0.0 }; if !cb(progress, data) { break; } }
            if eos || (length > 0 && written >= length) { break; }
        }
    }
    pub fn write_reader_reader_6(reader: Option<ReaderHandle>, writers: &mut Vec<Option<WriterHandle>>, length: u32, buffersize: u32, nullptr: bool(*callback)(float, void*) =, data: usize) {
        for writer in writers.iter() {
            Self::write_reader(reader.clone(), writer.clone(), length, buffersize, nullptr, data);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_wav_writer_rejected() {
        assert!(FileWriter::create_writer("/tmp/ext50.mp3", DeviceSpecs::default(), Container::Mp3, Codec::Mp3, 128000).is_none());
        assert!(FileWriter::create_writer("/tmp/ext50_writer.wav", DeviceSpecs::default(), Container::Wav, Codec::Pcm, 0).is_some());
    }
}
