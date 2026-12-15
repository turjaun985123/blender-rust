//! Special C helpers: waveform extraction, envelope following, mixdown driving, device lifecycle.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/C/AUD_Special.cpp` (430 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_Special.cpp";
pub const ORIGINAL_LINES: u32 = 430;
pub const STATUS: &str = "written-partial: FFmpeg/JACK device backends, file decoding and writer codecs not ported; signal processing, mixdown planning and device registry implemented";

use std::collections::BTreeMap;
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoundInfo { pub rate: f64, pub channels: u32, pub length: f32 }
pub fn get_info(rate: f64, channels: u32, frames: u64) -> SoundInfo {
    SoundInfo { rate, channels, length: if rate > 0.0 { frames as f32 / rate as f32 } else { 0.0 } }
}
/// Envelope follower behind AUD_readSoundBuffer: rectify, attack/release
/// smoothing, optional squaring, threshold gating, accumulate/additive modes,
/// then linear resampling to `samplerate` values per second.
#[derive(Debug, Clone, Copy)]
pub struct EnvelopeParams {
    pub attack: f32, pub release: f32, pub threshold: f32,
    pub accumulate: bool, pub additive: bool, pub square: bool,
    pub sthreshold: f32, pub samplerate: f64,
}
pub fn read_sound_buffer(samples: &[f32], source_rate: f64, p: &EnvelopeParams) -> Vec<f32> {
    if samples.is_empty() || source_rate <= 0.0 || p.samplerate <= 0.0 { return Vec::new(); }
    let coeff = |t: f32| if t <= 0.0 { 1.0 } else { 1.0 - (-1.0 / (t as f64 * source_rate)).exp() as f32 };
    let (ca, cr) = (coeff(p.attack), coeff(p.release));
    let mut env = 0.0f32; let mut acc = 0.0f32;
    let mut followed = Vec::with_capacity(samples.len());
    for &s in samples {
        let mut v = s.abs();
        if p.square { v *= v; }
        if v < p.sthreshold { v = 0.0; }
        let c = if v > env { ca } else { cr };
        env += c * (v - env);
        let mut out = if env < p.threshold { 0.0 } else { env };
        if p.accumulate { acc += out; out = acc; }
        if p.additive { out += v; }
        followed.push(out);
    }
    let out_len = ((samples.len() as f64 / source_rate) * p.samplerate).ceil() as usize;
    (0..out_len).map(|i| {
        let pos = i as f64 * source_rate / p.samplerate;
        let i0 = (pos.floor() as usize).min(followed.len() - 1);
        let i1 = (i0 + 1).min(followed.len() - 1);
        let frac = (pos - pos.floor()) as f32;
        followed[i0] * (1.0 - frac) + followed[i1] * frac
    }).collect()
}
/// AUD_readSound: per output sample writes (min, max, mean) triples, honoring
/// the interrupt flag between samples. Returns samples actually written.
pub fn read_sound(samples: &[f32], length: usize, samples_per_second: usize,
                  interrupt: &dyn Fn() -> bool) -> (Vec<[f32; 3]>, usize) {
    if samples_per_second == 0 || samples.is_empty() { return (Vec::new(), 0); }
    let step = (samples.len() / length.max(1)).max(1);
    let mut out = Vec::new();
    let mut i = 0;
    while out.len() < length && i < samples.len() {
        if interrupt() { break; }
        let end = (i + step).min(samples.len());
        let chunk = &samples[i..end];
        let min = chunk.iter().copied().fold(f32::INFINITY, f32::min);
        let max = chunk.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let mean = chunk.iter().sum::<f32>() / chunk.len() as f32;
        out.push([min, max, mean]);
        i = end;
    }
    let n = out.len();
    (out, n)
}
/// A handle scheduled to pause after a delay (AUD_pauseAfter's silence handle).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PauseAfter { pub handle: u64, pub pause_at: f64, pub fired: bool }
impl PauseAfter {
    pub fn new(handle: u64, now: f64, seconds: f64) -> Self {
        Self { handle, pause_at: now + seconds.max(0.0), fired: false }
    }
    pub fn poll(&mut self, now: f64) -> bool {
        if !self.fired && now >= self.pause_at { self.fired = true; true } else { false }
    }
}
/// Drive a mixdown: pull chunks from `render`, hand them to `write`, report
/// progress; a callback returning false cancels (returns false).
pub fn mixdown(length: u32, buffersize: u32,
               render: &mut dyn FnMut(u32) -> Vec<f32>,
               write: &mut dyn FnMut(&[f32]) -> bool,
               callback: &mut dyn FnMut(f32) -> bool) -> bool {
    if buffersize == 0 { return false; }
    let mut done = 0u32;
    while done < length {
        let n = buffersize.min(length - done);
        let chunk = render(n);
        if !write(&chunk) { return false; }
        done += n;
        if !callback(done as f32 / length.max(1) as f32) { return false; }
    }
    true
}
/// Device registry behind AUD_initOnce/AUD_init/AUD_exit/AUD_getDeviceNames.
#[derive(Debug, Default)]
pub struct DeviceRegistry {
    initialized: bool,
    devices: BTreeMap<u64, String>,
    next_id: u64,
    pub available: Vec<String>,
}
impl DeviceRegistry {
    pub fn init_once(&mut self) { self.initialized = true; }
    pub fn exit_once(&mut self) { self.initialized = false; self.devices.clear(); }
    pub fn init(&mut self, device: &str, _buffersize: i32, _name: &str) -> Option<u64> {
        if !self.initialized { self.init_once(); }
        if !device.is_empty() && !self.available.iter().any(|d| d == device) { return None; }
        self.next_id += 1;
        self.devices.insert(self.next_id, device.to_string());
        Some(self.next_id)
    }
    pub fn exit(&mut self, id: u64) -> bool { self.devices.remove(&id).is_some() }
    pub fn device_names(&self) -> Vec<String> { self.available.clone() }
    pub fn open_count(&self) -> usize { self.devices.len() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn envelope_and_read() {
        let p = EnvelopeParams{attack:0.0,release:0.0,threshold:0.0,accumulate:false,
            additive:false,square:false,sthreshold:0.0,samplerate:2.0};
        assert_eq!(read_sound_buffer(&[0.5,-1.0,0.25,0.0], 4.0, &p).len(), 2);
        let (triples, n) = read_sound(&[0.0, 1.0, -1.0, 0.5], 2, 2, &|| false);
        assert_eq!(n, 2); assert_eq!(triples[0], [0.0, 1.0, 0.5]);
        let (_, n) = read_sound(&[0.0; 8], 4, 4, &|| true);
        assert_eq!(n, 0);
    }
    #[test] fn mixdown_cancel_and_registry() {
        let mut seen = Vec::new();
        let ok = mixdown(2500, 1000, &mut |n| vec![0.0; n as usize],
            &mut |_| true, &mut |f| { seen.push(f); f < 0.5 });
        assert!(!ok && seen.len() == 2);
        let mut r = DeviceRegistry { available: vec!["null".into()], ..Default::default() };
        let id = r.init("null", 1024, "test").unwrap();
        assert!(r.init("nope", 1, "").is_none());
        assert!(r.exit(id));
    }
}
