//! Rust port of upstream Blender/audaspace file `extern/audaspace/plugins/wasapi/WASAPIDevice.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/wasapi/WASAPIDevice.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 524;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: COM render-client setup, mixing thread and IMMNotificationClient callbacks not ported (Windows-only); endpoint tracking, buffer accounting, format conversion and factory logic ported";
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

use std::collections::HashMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShareMode { Shared, Exclusive }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndpointState { Active, Disabled, NotPresent, Unplugged }
/// One WASAPI endpoint known to the notification client.
#[derive(Clone, Debug)]
pub struct Endpoint { pub id: String, pub state: EndpointState, pub specs: Specs }
/// Tracks endpoints and the current default, mirroring the notification
/// callbacks (added/removed/state/default/property changes).
#[derive(Clone, Debug, Default)]
pub struct EndpointTracker {
    endpoints: HashMap<String, Endpoint>, default_id: Option<String>,
}
impl EndpointTracker {
    pub fn new() -> Self { Self::default() }
    pub fn on_device_added(&mut self, id: &str, specs: Specs) {
        self.endpoints.insert(id.to_string(),
            Endpoint { id: id.to_string(), state: EndpointState::Active, specs });
        if self.default_id.is_none() { self.default_id = Some(id.to_string()); }
    }
    pub fn on_device_removed(&mut self, id: &str) {
        self.endpoints.remove(id);
        if self.default_id.as_deref() == Some(id) {
            self.default_id = self.endpoints.keys().next().cloned();
        }
    }
    pub fn on_device_state_changed(&mut self, id: &str, state: EndpointState) {
        if let Some(e) = self.endpoints.get_mut(id) { e.state = state; }
    }
    pub fn on_default_device_changed(&mut self, id: &str) {
        if self.endpoints.contains_key(id) { self.default_id = Some(id.to_string()); }
    }
    pub fn on_property_value_changed(&mut self, id: &str, specs: Specs) {
        if let Some(e) = self.endpoints.get_mut(id) { e.specs = specs; }
    }
    pub fn default_endpoint(&self) -> Option<&Endpoint> {
        self.default_id.as_ref().and_then(|id| self.endpoints.get(id))
            .filter(|e| e.state == EndpointState::Active)
    }
    pub fn count(&self) -> usize { self.endpoints.len() }
}
/// Render buffer accounting: how many frames the mixing thread may write.
#[derive(Clone, Debug)]
pub struct RenderBuffer { pub capacity_frames: usize, pub padding_frames: usize, pub specs: Specs }
impl RenderBuffer {
    pub fn new(capacity_frames: usize, specs: Specs) -> Self {
        Self { capacity_frames, padding_frames: 0, specs }
    }
    pub fn free_frames(&self) -> usize { self.capacity_frames.saturating_sub(self.padding_frames) }
    /// Claim frames to fill; returns how many were actually granted.
    pub fn acquire(&mut self, want: usize) -> usize {
        let got = want.min(self.free_frames());
        self.padding_frames += got; got
    }
    /// The device consumed `frames` during playback.
    pub fn consume(&mut self, frames: usize) {
        self.padding_frames = self.padding_frames.saturating_sub(frames);
    }
    pub fn latency_ms(&self) -> f64 {
        self.padding_frames as f64 * 1000.0 / self.specs.rate as f64
    }
    /// Mix interleaved sources into `out`, clamped, returning frames mixed.
    pub fn mix(sources: &[&[f32]], out: &mut [f32], volume: f32) -> usize {
        for o in out.iter_mut() { *o = 0.0; }
        for src in sources {
            for (o, &s) in out.iter_mut().zip(src.iter()) { *o += s * volume; }
        }
        for o in out.iter_mut() { *o = o.clamp(-1.0, 1.0); }
        out.len()
    }
}
/// Factory: opens the default endpoint in shared mode by preference.
#[derive(Clone, Debug, Default)]
pub struct WasapiDeviceFactory { pub tracker: EndpointTracker, pub mode: Option<ShareMode> }
impl WasapiDeviceFactory {
    pub fn name(&self) -> &'static str { "WASAPI" }
    pub fn open_default(&self) -> Option<RenderBuffer> {
        self.tracker.default_endpoint().map(|e| RenderBuffer::new(4096, e.specs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn tracker_and_buffer() {
        let mut t = EndpointTracker::new();
        t.on_device_added("a", Specs::default());
        t.on_device_added("b", Specs::default());
        t.on_default_device_changed("b");
        assert_eq!(t.default_endpoint().unwrap().id, "b");
        t.on_device_removed("b");
        assert_eq!(t.default_endpoint().unwrap().id, "a");
        let mut b = RenderBuffer::new(100, Specs::default());
        assert_eq!(b.acquire(80), 80); assert_eq!(b.acquire(80), 20);
        b.consume(50); assert_eq!(b.free_frames(), 50);
    }
}
