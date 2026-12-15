//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/devices/MixingThreadDevice.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/devices/MixingThreadDevice.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 102;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OS mixing thread spawn/join not ported; ring buffer, notify flag and playing-state logic ported";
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

/// Ring buffer fed by the mixing thread and drained by the device callback.
#[derive(Clone, Debug)]
pub struct RingBuffer { buf: Vec<f32>, read: usize, write: usize, filled: usize }
impl RingBuffer {
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0);
        Self { buf: vec![0.0; capacity], read: 0, write: 0, filled: 0 }
    }
    pub fn capacity(&self) -> usize { self.buf.len() }
    pub fn available(&self) -> usize { self.filled }
    pub fn free(&self) -> usize { self.buf.len() - self.filled }
    pub fn push(&mut self, input: &[f32]) -> usize {
        let n = input.len().min(self.free());
        for &s in &input[..n] {
            self.buf[self.write] = s;
            self.write = (self.write + 1) % self.buf.len();
        }
        self.filled += n; n
    }
    pub fn pop(&mut self, out: &mut [f32]) -> usize {
        let n = out.len().min(self.filled);
        for o in &mut out[..n] {
            *o = self.buf[self.read];
            self.read = (self.read + 1) % self.buf.len();
        }
        self.filled -= n; n
    }
}
/// Device that mixes into a ring buffer ahead of playback.
#[derive(Clone, Debug)]
pub struct MixingThreadDevice {
    pub specs: Specs, ring: RingBuffer, playing: bool,
    thread_running: bool, notify_pending: bool,
}
impl MixingThreadDevice {
    pub fn new(specs: Specs, buffer_frames: usize) -> Self {
        Self { specs, ring: RingBuffer::new(buffer_frames * specs.frame_size()),
               playing: false, thread_running: false, notify_pending: false }
    }
    pub fn start_mixing_thread(&mut self) { self.thread_running = true; }
    pub fn stop_mixing_thread(&mut self) { self.thread_running = false; self.notify_pending = false; }
    pub fn notify_mixing_thread(&mut self) { if self.thread_running { self.notify_pending = true; } }
    pub fn playing(&self) -> bool { self.playing }
    pub fn set_playing(&mut self, p: bool) { self.playing = p; if p { self.notify_mixing_thread(); } }
    /// Pre-mixing work hook: returns true when a notify was consumed.
    pub fn pre_mixing_work(&mut self) -> bool {
        let was = self.notify_pending; self.notify_pending = false; was
    }
    /// Top up the ring buffer from `source` (the mixing thread's job).
    pub fn update_ring_buffer(&mut self, source: &[f32]) -> usize {
        if !self.thread_running { return 0; }
        self.ring.push(source)
    }
    /// Device callback: drain into `out`, zero-filling any underrun.
    pub fn callback(&mut self, out: &mut [f32]) -> usize {
        let n = self.ring.pop(out);
        for o in &mut out[n..] { *o = 0.0; }
        if n < out.len() { self.notify_mixing_thread(); }
        n
    }
    pub fn buffered_frames(&self) -> usize { self.ring.available() / self.specs.frame_size() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn ring_wraps_and_underruns() {
        let mut d = MixingThreadDevice::new(Specs::new(48000,1), 4);
        d.start_mixing_thread();
        assert_eq!(d.update_ring_buffer(&[1.0,2.0,3.0]), 3);
        let mut out=[9.0;4]; assert_eq!(d.callback(&mut out), 3);
        assert_eq!(out, [1.0,2.0,3.0,0.0]);
        assert!(d.pre_mixing_work());
    }
}
