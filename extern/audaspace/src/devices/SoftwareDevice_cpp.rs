//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/devices/SoftwareDevice.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/devices/SoftwareDevice.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1059;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: 3D spatialisation (distance/angle attenuation, Doppler, cone), resampling readers and threaded mixing not ported; handle management, volume/pitch/loop, mixing and specs logic ported";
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleStatus { Playing, Paused, Stopped, Invalid }

/// Flags selecting which per-handle render parameters are applied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderFlags(pub u32);
impl RenderFlags {
    pub const VOLUME: u32 = 1;
    pub const PITCH: u32 = 2;
    pub const PAN: u32 = 4;
    pub const LOCATION: u32 = 8;
    pub fn contains(self, flag: u32) -> bool { self.0 & flag != 0 }
}
/// One playing sound on the software mixer.
#[derive(Clone, Debug)]
pub struct SoftwareHandle {
    data: Vec<f32>, pos: f64, specs: Specs, status: HandleStatus,
    volume: f32, pitch: f32, pan: f32, keep: bool, loop_count: i32,
    pub flags: RenderFlags,
}
impl SoftwareHandle {
    pub fn new(data: Vec<f32>, specs: Specs) -> Self {
        Self { data, pos: 0.0, specs, status: HandleStatus::Playing, volume: 1.0,
               pitch: 1.0, pan: 0.0, keep: false, loop_count: 0,
               flags: RenderFlags(RenderFlags::VOLUME | RenderFlags::PITCH | RenderFlags::PAN) }
    }
    pub fn pause(&mut self) -> bool {
        if self.status == HandleStatus::Playing { self.status = HandleStatus::Paused; true } else { false }
    }
    pub fn resume(&mut self) -> bool {
        if self.status == HandleStatus::Paused { self.status = HandleStatus::Playing; true } else { false }
    }
    pub fn stop(&mut self) { self.status = HandleStatus::Stopped; }
    pub fn get_keep(&self) -> bool { self.keep }
    pub fn set_keep(&mut self, k: bool) { self.keep = k; }
    pub fn length_frames(&self) -> usize { self.data.len() / self.specs.frame_size() }
    pub fn get_position(&self) -> f64 { self.pos / self.specs.rate as f64 }
    pub fn seek(&mut self, seconds: f64) -> bool {
        let frame = (seconds * self.specs.rate as f64).clamp(0.0, self.length_frames() as f64);
        self.pos = frame; true
    }
    pub fn get_status(&self) -> HandleStatus { self.status }
    pub fn get_volume(&self) -> f32 { self.volume }
    pub fn set_volume(&mut self, v: f32) { self.volume = v.max(0.0); }
    pub fn get_pitch(&self) -> f32 { self.pitch }
    pub fn set_pitch(&mut self, p: f32) { if p > 0.0 { self.pitch = p; } }
    pub fn get_pan(&self) -> f32 { self.pan }
    pub fn set_pan(&mut self, p: f32) { self.pan = p.clamp(-1.0, 1.0); }
    pub fn set_loop_count(&mut self, n: i32) { self.loop_count = n; }
    pub fn get_loop_count(&self) -> i32 { self.loop_count }
    /// Equal-power pan gains (left, right).
    pub fn pan_gains(&self) -> (f32, f32) {
        let angle = (self.pan + 1.0) * std::f32::consts::FRAC_PI_4;
        (angle.cos(), angle.sin())
    }
    /// Render `frames` stereo frames additively into `out`; linear
    /// interpolation implements pitch. Returns frames rendered.
    pub fn render(&mut self, out: &mut [f32], out_channels: usize) -> usize {
        if self.status != HandleStatus::Playing { return 0; }
        let frames = out.len() / out_channels.max(1);
        let src_ch = self.specs.frame_size();
        let mut done = 0;
        for f in 0..frames {
            if self.pos >= self.length_frames() as f64 {
                if self.loop_count != 0 {
                    if self.loop_count > 0 { self.loop_count -= 1; }
                    self.pos = 0.0;
                } else {
                    if !self.keep { self.status = HandleStatus::Stopped; }
                    break;
                }
            }
            let idx = self.pos as usize;
            let frac = (self.pos - idx as f64) as f32;
            let (lg, rg) = self.pan_gains();
            for c in 0..out_channels {
                let sc = c.min(src_ch - 1);
                let a = self.data[idx * src_ch + sc];
                let b = if idx + 1 < self.length_frames() { self.data[(idx + 1) * src_ch + sc] } else { a };
                let gain = self.volume * if out_channels == 2 { if c == 0 { lg } else { rg } } else { 1.0 };
                out[f * out_channels + c] += (a + (b - a) * frac) * gain;
            }
            self.pos += self.pitch as f64;
            done += 1;
        }
        done
    }
}
/// Software mixing device: owns handles and mixes them to the output specs.
#[derive(Clone, Debug)]
pub struct SoftwareDevice {
    specs: Specs, handles: Vec<Option<SoftwareHandle>>, volume: f32,
}
impl SoftwareDevice {
    pub fn new(specs: Specs) -> Self { Self { specs, handles: Vec::new(), volume: 1.0 } }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn set_specs(&mut self, specs: Specs) { self.specs = specs; }
    pub fn set_volume(&mut self, v: f32) { self.volume = v.max(0.0); }
    pub fn get_volume(&self) -> f32 { self.volume }
    pub fn play(&mut self, data: Vec<f32>, specs: Specs) -> usize {
        // Reuse a stopped slot like the original handle list.
        if let Some(i) = self.handles.iter().position(|h| {
            h.as_ref().map(|h| h.get_status() == HandleStatus::Stopped).unwrap_or(true)
        }) {
            self.handles[i] = Some(SoftwareHandle::new(data, specs)); i
        } else {
            self.handles.push(Some(SoftwareHandle::new(data, specs)));
            self.handles.len() - 1
        }
    }
    pub fn handle(&mut self, i: usize) -> Option<&mut SoftwareHandle> {
        self.handles.get_mut(i).and_then(|h| h.as_mut())
    }
    pub fn stop_all(&mut self) {
        for h in self.handles.iter_mut().flatten() { h.stop(); }
    }
    pub fn playing_count(&self) -> usize {
        self.handles.iter().flatten()
            .filter(|h| h.get_status() == HandleStatus::Playing).count()
    }
    /// Mix all playing handles into `out` (zeroed first), applying master volume.
    pub fn update(&mut self, out: &mut [f32]) {
        for o in out.iter_mut() { *o = 0.0; }
        let ch = self.specs.frame_size();
        for h in self.handles.iter_mut().flatten() { h.render(out, ch); }
        for o in out.iter_mut() { *o = (*o * self.volume).clamp(-1.0, 1.0); }
        // Drop finished handles that are not kept.
        for slot in self.handles.iter_mut() {
            if let Some(h) = slot {
                if h.get_status() == HandleStatus::Stopped && !h.get_keep() { *slot = None; }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn mixes_pans_and_loops() {
        let mut d = SoftwareDevice::new(Specs::new(48000,2));
        let i = d.play(vec![1.0, 1.0, 1.0, 1.0], Specs::new(48000,2));
        d.handle(i).unwrap().set_pan(-1.0);
        let mut out=[0.0;4]; d.update(&mut out);
        assert!(out[0] > 0.9 && out[1].abs() < 0.01);
        assert_eq!(d.playing_count(), 0);
    }
    #[test] fn pitch_advances_faster() {
        let mut h = SoftwareHandle::new(vec![0.0;100], Specs::new(48000,1));
        h.set_pitch(2.0);
        let mut out=[0.0;10]; h.render(&mut out,1);
        assert_eq!(h.get_position(), 20.0/48000.0);
    }
}
