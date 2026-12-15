//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/file/FileWriter.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/file/FileWriter.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 117;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: codec encoders not ported; WAV (PCM16/float) writing and reader-draining logic ported";
/// Interleaved sample format: sample rate in Hz and channel count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Specs { pub rate: u32, pub channels: u32 }
impl Specs {
    pub fn new(rate: u32, channels: u32) -> Self {
        assert!(rate > 0, "sample rate must be positive");
        assert!(channels > 0, "channel count must be positive");
        Self { rate, channels }
    }
    pub fn frame_size(&self) -> usize { self.channels as usize }
}
impl Default for Specs { fn default() -> Self { Self { rate: 48_000, channels: 2 } } }

/// Container/codec chosen for writing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriterFormat { WavPcm16, WavFloat }
/// Writes interleaved f32 audio to an in-memory WAV file.
#[derive(Clone, Debug)]
pub struct FileWriter { pub specs: Specs, pub format: WriterFormat, samples: Vec<f32> }
impl FileWriter {
    pub fn new(specs: Specs, format: WriterFormat) -> Self {
        Self { specs, format, samples: Vec::new() }
    }
    pub fn write(&mut self, input: &[f32]) { self.samples.extend_from_slice(input); }
    /// Drain a reader callback until it returns 0, in fixed-size chunks.
    pub fn write_reader(&mut self, mut read: impl FnMut(&mut [f32]) -> usize) -> usize {
        let mut chunk = vec![0.0f32; 4096];
        let mut total = 0;
        loop {
            let n = read(&mut chunk);
            if n == 0 { break; }
            self.write(&chunk[..n]);
            total += n;
            if n < chunk.len() { break; }
        }
        total
    }
    pub fn frames_written(&self) -> usize { self.samples.len() / self.specs.frame_size() }
    /// Serialise as a complete RIFF/WAVE byte vector.
    pub fn finish(&self) -> Vec<u8> {
        let (audio_format, bits): (u16, u16) = match self.format {
            WriterFormat::WavPcm16 => (1, 16), WriterFormat::WavFloat => (3, 32),
        };
        let bytes_per_sample = (bits / 8) as usize;
        let data_len = self.samples.len() * bytes_per_sample;
        let mut out = Vec::with_capacity(44 + data_len);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&audio_format.to_le_bytes());
        out.extend_from_slice(&(self.specs.channels as u16).to_le_bytes());
        out.extend_from_slice(&self.specs.rate.to_le_bytes());
        let byte_rate = self.specs.rate * self.specs.channels * bytes_per_sample as u32;
        out.extend_from_slice(&byte_rate.to_le_bytes());
        out.extend_from_slice(&((self.specs.channels as u16) * (bits / 8)).to_le_bytes());
        out.extend_from_slice(&bits.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&(data_len as u32).to_le_bytes());
        for &s in &self.samples {
            match self.format {
                WriterFormat::WavPcm16 =>
                    out.extend_from_slice(&((s.clamp(-1.0,1.0) * 32767.0) as i16).to_le_bytes()),
                WriterFormat::WavFloat => out.extend_from_slice(&s.to_le_bytes()),
            }
        }
        out
    }
}
/// Pick a writer for a path by extension; only WAV is built in.
pub fn create_writer(path: &str, specs: Specs) -> Option<FileWriter> {
    if path.to_ascii_lowercase().ends_with(".wav") {
        Some(FileWriter::new(specs, WriterFormat::WavPcm16))
    } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn writes_wav_header_and_data() {
        let mut w = create_writer("out.wav", Specs::new(48000,1)).unwrap();
        let mut src = vec![0.0f32, 1.0].into_iter();
        w.write_reader(|buf| { let mut n=0; for b in buf.iter_mut() {
            match src.next() { Some(v) => { *b=v; n+=1; } None => break } } n });
        let bytes = w.finish();
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(bytes.len(), 44 + 4);
        assert!(create_writer("out.mp3", Specs::default()).is_none());
    }
}
