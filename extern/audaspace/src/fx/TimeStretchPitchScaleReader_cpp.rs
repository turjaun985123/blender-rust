//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/TimeStretchPitchScaleReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/TimeStretchPitchScaleReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 205;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: phase-vocoder/SoundTouch stretcher not ported; time-domain overlap-add stretch + resample pitch scale, seek/length logic ported";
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

/// Time-stretch by overlap-add of windowed grains; pitch scale by
/// resampling the stretched result. (Original uses a phase vocoder /
/// SoundTouch-style stretcher; this is a time-domain equivalent.)
pub fn time_stretch(input: &[f32], channels: usize, ratio: f32) -> Vec<f32> {
    if input.is_empty() || ratio <= 0.0 { return Vec::new(); }
    let frames = input.len() / channels;
    let grain = 1024usize.min(frames.max(1));
    let hop_out = grain / 2;
    let hop_in = ((hop_out as f32) / ratio).max(1.0);
    let out_frames = (frames as f32 * ratio) as usize + grain;
    let mut out = vec![0.0f32; out_frames * channels];
    let mut norm = vec![0.0f32; out_frames];
    let mut in_pos = 0.0f32;
    let mut out_pos = 0usize;
    while (in_pos as usize) < frames && out_pos < out_frames {
        for i in 0..grain {
            let src = in_pos as usize + i;
            let dst = out_pos + i;
            if src >= frames || dst >= out_frames { break; }
            let w = 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32
                                 / grain as f32).cos();
            for c in 0..channels {
                out[dst * channels + c] += input[src * channels + c] * w;
            }
            norm[dst] += w;
        }
        in_pos += hop_in;
        out_pos += hop_out;
    }
    for f in 0..out_frames {
        if norm[f] > 1e-6 {
            for c in 0..channels { out[f * channels + c] /= norm[f]; }
        }
    }
    out.truncate(((frames as f32 * ratio) as usize) * channels);
    out
}
pub fn resample_linear(input: &[f32], channels: usize, factor: f32) -> Vec<f32> {
    if input.is_empty() || factor <= 0.0 { return Vec::new(); }
    let frames = input.len() / channels;
    let out_frames = (frames as f32 / factor) as usize;
    let mut out = vec![0.0f32; out_frames * channels];
    for f in 0..out_frames {
        let src = f as f32 * factor;
        let idx = (src as usize).min(frames - 1);
        let frac = src - idx as f32;
        for c in 0..channels {
            let a = input[idx * channels + c];
            let b = if idx + 1 < frames { input[(idx + 1) * channels + c] } else { a };
            out[f * channels + c] = a + (b - a) * frac;
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct TimeStretchPitchScaleReader {
    data: Vec<f32>, rendered: Vec<f32>, pos: usize, specs: Specs,
    time_ratio: f32, pitch_scale: f32,
}
impl TimeStretchPitchScaleReader {
    pub fn new(data: Vec<f32>, specs: Specs, time_ratio: f32, pitch_scale: f32) -> Self {
        let mut r = Self { data, rendered: Vec::new(), pos: 0, specs,
                           time_ratio: time_ratio.max(0.01),
                           pitch_scale: pitch_scale.max(0.01) };
        r.reset(); r
    }
    /// Re-render after parameter changes.
    pub fn reset(&mut self) {
        let ch = self.specs.frame_size();
        // Stretch by ratio*pitch, then resample by pitch: net length ratio,
        // pitch shifted by pitch_scale.
        let stretched = time_stretch(&self.data, ch, self.time_ratio * self.pitch_scale);
        self.rendered = resample_linear(&stretched, ch, self.pitch_scale);
        self.pos = 0;
    }
    pub fn get_time_ratio(&self) -> f32 { self.time_ratio }
    pub fn set_time_ratio(&mut self, r: f32) { self.time_ratio = r.max(0.01); self.reset(); }
    pub fn get_pitch_scale(&self) -> f32 { self.pitch_scale }
    pub fn set_pitch_scale(&mut self, p: f32) { self.pitch_scale = p.max(0.01); self.reset(); }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn get_length(&self) -> usize { self.rendered.len() / self.specs.frame_size() }
    pub fn get_position(&self) -> usize { self.pos / self.specs.frame_size() }
    pub fn seek(&mut self, frame: usize) {
        self.pos = (frame * self.specs.frame_size()).min(self.rendered.len());
    }
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let n = out.len().min(self.rendered.len() - self.pos);
        out[..n].copy_from_slice(&self.rendered[self.pos..self.pos + n]);
        self.pos += n; n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn stretch_doubles_length() {
        let data: Vec<f32> = (0..4800).map(|i| (i as f32 * 0.01).sin()).collect();
        let mut r = TimeStretchPitchScaleReader::new(data, Specs::new(48000,1), 2.0, 1.0);
        assert!((r.get_length() as i64 - 9600).abs() < 100);
        let mut out=[0.0;100]; assert_eq!(r.read(&mut out),100);
    }
}
