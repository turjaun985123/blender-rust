//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/devices/NULLDevice.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/devices/NULLDevice.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 214;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: realtime clock-driven position advance not ported; handle state, seek/volume/keep logic ported";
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

/// Handle on the null (silent, discarding) device.
#[derive(Clone, Debug)]
pub struct NullHandle {
    status: HandleStatus, position: f64, length: f64,
    volume: f32, pitch: f32, keep: bool, loop_count: i32,
}
impl NullHandle {
    pub fn new(length_seconds: f64) -> Self {
        Self { status: HandleStatus::Playing, position: 0.0, length: length_seconds.max(0.0),
               volume: 1.0, pitch: 1.0, keep: false, loop_count: 0 }
    }
    pub fn pause(&mut self) -> bool {
        if self.status == HandleStatus::Playing { self.status = HandleStatus::Paused; true } else { false }
    }
    pub fn resume(&mut self) -> bool {
        if self.status == HandleStatus::Paused { self.status = HandleStatus::Playing; true } else { false }
    }
    pub fn stop(&mut self) { self.status = HandleStatus::Stopped; }
    pub fn get_keep(&self) -> bool { self.keep }
    pub fn set_keep(&mut self, keep: bool) { self.keep = keep; }
    pub fn seek(&mut self, seconds: f64) -> bool {
        if self.status == HandleStatus::Invalid { return false; }
        self.position = seconds.clamp(0.0, self.length); true
    }
    pub fn get_position(&self) -> f64 { self.position }
    pub fn get_status(&self) -> HandleStatus { self.status }
    pub fn get_volume(&self) -> f32 { self.volume }
    pub fn set_volume(&mut self, v: f32) { self.volume = v.max(0.0); }
    pub fn get_pitch(&self) -> f32 { self.pitch }
    pub fn set_pitch(&mut self, p: f32) { if p > 0.0 { self.pitch = p; } }
    pub fn set_loop_count(&mut self, n: i32) { self.loop_count = n; }
    /// Advance the virtual clock; loops or stops at the end like a real handle.
    pub fn advance(&mut self, dt: f64) {
        if self.status != HandleStatus::Playing { return; }
        self.position += dt * self.pitch as f64;
        while self.length > 0.0 && self.position >= self.length {
            if self.loop_count != 0 {
                if self.loop_count > 0 { self.loop_count -= 1; }
                self.position -= self.length;
            } else {
                self.position = self.length;
                if !self.keep { self.status = HandleStatus::Stopped; }
                break;
            }
        }
    }
}
/// Silent device: accepts handles, discards audio, tracks positions.
#[derive(Clone, Debug, Default)]
pub struct NullDevice { pub specs: Specs, handles: Vec<NullHandle> }
impl NullDevice {
    pub fn new(specs: Specs) -> Self { Self { specs, handles: Vec::new() } }
    pub fn play(&mut self, length_seconds: f64) -> usize {
        self.handles.push(NullHandle::new(length_seconds));
        self.handles.len() - 1
    }
    pub fn handle(&mut self, i: usize) -> Option<&mut NullHandle> { self.handles.get_mut(i) }
    pub fn playing_count(&self) -> usize {
        self.handles.iter().filter(|h| h.get_status() == HandleStatus::Playing).count()
    }
    pub fn advance(&mut self, dt: f64) { for h in &mut self.handles { h.advance(dt); } }
    pub fn stop_all(&mut self) { for h in &mut self.handles { h.stop(); } }
}
/// Factory registered under "NULL" with the lowest priority (fallback).
#[derive(Clone, Debug, Default)]
pub struct NullDeviceFactory;
impl NullDeviceFactory {
    pub fn name(&self) -> &'static str { "NULL" }
    pub fn priority(&self) -> i32 { -100 }
    pub fn open(&self, specs: Specs) -> NullDevice { NullDevice::new(specs) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn null_handle_loops_and_stops() {
        let mut h = NullHandle::new(2.0);
        h.set_loop_count(1); h.advance(3.0);
        assert_eq!(h.get_position(), 1.0);
        h.advance(5.0); assert_eq!(h.get_status(), HandleStatus::Stopped);
        assert!(h.seek(0.5));
    }
}
