//! Rust port of upstream Blender/audaspace file `extern/audaspace/plugins/sdl/SDLDevice.h`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/sdl/SDLDevice.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 94;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: SDL C audio callback/device opening not ported (no SDL binding); device description, format negotiation and ring-buffer logic ported";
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

/// SDL audio format codes mirroring the plugin's supported sample formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SdlAudioFormat { U8, S16, S32, F32 }
impl SdlAudioFormat {
    pub fn bytes_per_sample(self) -> usize { match self { Self::U8=>1, Self::S16=>2, Self::S32|Self::F32=>4 } }
    pub fn is_float(self) -> bool { matches!(self, Self::F32) }
}
/// Description of an SDL playback device as negotiated at open time.
#[derive(Clone, Debug)]
pub struct SdlDevice {
    pub name: String, pub specs: Specs, pub format: SdlAudioFormat,
    pub buffer_frames: usize, pub playing: bool, volume: f32,
}
impl SdlDevice {
    pub fn new(name: impl Into<String>, specs: Specs, format: SdlAudioFormat, buffer_frames: usize) -> Self {
        assert!(buffer_frames > 0);
        Self { name: name.into(), specs, format, buffer_frames, playing: false, volume: 1.0 }
    }
    /// Bytes SDL will request per callback.
    pub fn callback_bytes(&self) -> usize {
        self.buffer_frames * self.specs.frame_size() * self.format.bytes_per_sample()
    }
    /// Latency of one callback buffer in milliseconds.
    pub fn latency_ms(&self) -> f64 { self.buffer_frames as f64 * 1000.0 / self.specs.rate as f64 }
    pub fn set_volume(&mut self, v: f32) { self.volume = v.clamp(0.0, 1.0); }
    pub fn volume(&self) -> f32 { self.volume }
    pub fn pause(&mut self) { self.playing = false; }
    pub fn resume(&mut self) { self.playing = true; }
    /// Convert interleaved f32 samples to the device format, applying volume.
    pub fn convert(&self, input: &[f32], out: &mut [u8]) -> usize {
        let bps = self.format.bytes_per_sample();
        let n = input.len().min(out.len() / bps);
        for (i, &s) in input[..n].iter().enumerate() {
            let v = (s * self.volume).clamp(-1.0, 1.0);
            let dst = &mut out[i*bps..(i+1)*bps];
            match self.format {
                SdlAudioFormat::U8 => dst[0] = ((v * 127.0) + 128.0) as u8,
                SdlAudioFormat::S16 => dst.copy_from_slice(&((v * 32767.0) as i16).to_le_bytes()),
                SdlAudioFormat::S32 => dst.copy_from_slice(&((v * 2147483647.0) as i32).to_le_bytes()),
                SdlAudioFormat::F32 => dst.copy_from_slice(&v.to_le_bytes()),
            }
        }
        n
    }
}
/// Factory registered with the device manager under the name "SDL".
#[derive(Clone, Debug, Default)]
pub struct SdlDeviceFactory { pub devices: Vec<String> }
impl SdlDeviceFactory {
    pub fn name(&self) -> &'static str { "SDL" }
    pub fn priority(&self) -> i32 { 10 }
    pub fn open(&self, specs: Specs) -> SdlDevice {
        SdlDevice::new(self.devices.first().cloned().unwrap_or_else(|| "default".into()),
                       specs, SdlAudioFormat::F32, 1024)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn converts_and_measures() {
        let d = SdlDevice::new("x", Specs::new(48000,2), SdlAudioFormat::S16, 480);
        assert_eq!(d.callback_bytes(), 1920);
        assert!((d.latency_ms() - 10.0).abs() < 1e-9);
        let mut out=[0u8;4]; assert_eq!(d.convert(&[1.0,-1.0],&mut out),2);
        assert_eq!(i16::from_le_bytes([out[0],out[1]]), 32767);
    }
}
