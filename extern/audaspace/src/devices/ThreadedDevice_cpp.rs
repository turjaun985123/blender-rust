//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/devices/ThreadedDevice.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/devices/ThreadedDevice.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 65;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OS thread creation not ported; start/stop/playing lifecycle logic ported";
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

/// Lifecycle state of a threaded playback device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreadState { Stopped, Running, Stopping }
/// Device whose mixing runs on a dedicated thread (modelled synchronously).
#[derive(Clone, Debug)]
pub struct ThreadedDevice {
    pub specs: Specs, state: ThreadState, playing_handles: usize, mix_count: u64,
}
impl ThreadedDevice {
    pub fn new(specs: Specs) -> Self {
        Self { specs, state: ThreadState::Stopped, playing_handles: 0, mix_count: 0 }
    }
    /// Start the mixing thread; starting twice is a no-op.
    pub fn start(&mut self) -> bool {
        if self.state == ThreadState::Running { return false; }
        self.state = ThreadState::Running; true
    }
    pub fn stop_mixing_thread(&mut self) {
        if self.state == ThreadState::Running { self.state = ThreadState::Stopping; }
        self.state = ThreadState::Stopped;
    }
    pub fn state(&self) -> ThreadState { self.state }
    pub fn playing(&self) -> bool { self.playing_handles > 0 }
    pub fn add_handle(&mut self) { self.playing_handles += 1; if !self.playing() { self.start(); } }
    pub fn remove_handle(&mut self) {
        self.playing_handles = self.playing_handles.saturating_sub(1);
    }
    /// One mixing iteration; only runs while the thread is up.
    pub fn mix_once(&mut self, out: &mut [f32]) -> bool {
        if self.state != ThreadState::Running { return false; }
        for o in out.iter_mut() { *o = 0.0; }
        self.mix_count += 1; true
    }
    pub fn mix_count(&self) -> u64 { self.mix_count }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn lifecycle() {
        let mut d = ThreadedDevice::new(Specs::default());
        assert!(d.start()); assert!(!d.start());
        let mut out=[1.0;2]; assert!(d.mix_once(&mut out)); assert_eq!(out,[0.0,0.0]);
        d.stop_mixing_thread(); assert!(!d.mix_once(&mut out));
    }
}
