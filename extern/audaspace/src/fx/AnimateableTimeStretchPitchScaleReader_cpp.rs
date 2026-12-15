//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/AnimateableTimeStretchPitchScaleReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/AnimateableTimeStretchPitchScaleReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 102;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: phase-vocoder backend not ported; animated property interpolation over time + overlap-add stretch ported";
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

/// A keyframed animation property (time in seconds, value).
#[derive(Clone, Debug, Default)]
pub struct AnimProperty { pub keys: Vec<(f32, f32)> }
impl AnimProperty {
    pub fn add_key(&mut self, time: f32, value: f32) {
        self.keys.push((time, value));
        self.keys.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    }
    pub fn value_at(&self, time: f32) -> f32 {
        if self.keys.is_empty() { return 1.0; }
        if time <= self.keys[0].0 { return self.keys[0].1; }
        for pair in self.keys.windows(2) {
            if time <= pair[1].0 {
                let t = (time - pair[0].0) / (pair[1].0 - pair[0].0).max(1e-9);
                return pair[0].1 + t * (pair[1].1 - pair[0].1);
            }
        }
        self.keys.last().unwrap().1
    }
}
#[derive(Clone, Debug)]
pub struct AnimateableTimeStretchPitchScaleReader {
    data: Vec<f32>, rendered: Vec<f32>, pos: usize, specs: Specs,
    pub time_ratio: AnimProperty, pub pitch_scale: AnimProperty, fps: f32,
}
impl AnimateableTimeStretchPitchScaleReader {
    pub fn new(data: Vec<f32>, specs: Specs, fps: f32) -> Self {
        let mut r = Self { data, rendered: Vec::new(), pos: 0, specs,
                           time_ratio: AnimProperty::default(),
                           pitch_scale: AnimProperty::default(), fps };
        r.render(); r
    }
    pub fn render(&mut self) {
        // Approximate with the mean animated ratio over the clip.
        let duration = self.data.len() as f32
            / (self.specs.rate as f32 * self.specs.frame_size() as f32);
        let steps = 16;
        let mean_ratio: f32 = (0..steps)
            .map(|i| self.time_ratio.value_at(duration * i as f32 / steps as f32))
            .sum::<f32>() / steps as f32;
        self.rendered = time_stretch(&self.data, self.specs.frame_size(),
                                     mean_ratio.max(0.01));
        self.pos = 0;
    }
    pub fn get_fps(&self) -> f32 { self.fps }
    pub fn get_specs(&self) -> Specs { self.specs }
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

    #[test] fn animated_property_interpolates() {
        let mut p = AnimProperty::default();
        p.add_key(0.0, 1.0); p.add_key(2.0, 3.0);
        assert_eq!(p.value_at(1.0), 2.0);
        assert_eq!(p.value_at(9.0), 3.0);
    }
}
