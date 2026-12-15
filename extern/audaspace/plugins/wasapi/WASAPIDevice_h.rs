//! Rust port of upstream Blender/audaspace file `extern/audaspace/plugins/wasapi/WASAPIDevice.h`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/wasapi/WASAPIDevice.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 114;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: WASAPI COM interfaces (IAudioClient/IMMDevice) not ported; format, endpoint and notification state logic ported";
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

/// WASAPI sharing mode requested from the audio client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShareMode { Shared, Exclusive }
/// Endpoint role used when following the system default device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceRole { Console, Multimedia, Communications }
/// State of an endpoint as reported by device-change notifications.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndpointState { Active, Disabled, NotPresent, Unplugged }
/// Negotiated WASAPI stream description.
#[derive(Clone, Debug)]
pub struct WasapiDevice {
    pub id: String, pub specs: Specs, pub mode: ShareMode, pub role: DeviceRole,
    pub state: EndpointState, pub buffer_frames: usize, pub playing: bool,
}
impl WasapiDevice {
    pub fn new(id: impl Into<String>, specs: Specs, mode: ShareMode) -> Self {
        Self { id: id.into(), specs, mode, role: DeviceRole::Console,
               state: EndpointState::Active, buffer_frames: 0, playing: false }
    }
    /// WASAPI buffer duration in 100-ns units for `frames` at this rate.
    pub fn duration_hns(&self, frames: usize) -> i64 {
        (frames as i64 * 10_000_000) / self.specs.rate as i64
    }
    pub fn frames_for_duration(&self, hns: i64) -> usize {
        ((hns * self.specs.rate as i64) / 10_000_000).max(0) as usize
    }
    pub fn on_state_changed(&mut self, state: EndpointState) {
        self.state = state;
        if state != EndpointState::Active { self.playing = false; }
    }
    pub fn on_default_changed(&mut self, role: DeviceRole, new_id: &str) -> bool {
        if role == self.role && new_id != self.id { self.id = new_id.to_string(); true } else { false }
    }
    pub fn is_usable(&self) -> bool { self.state == EndpointState::Active }
}
/// Factory registered under the name "WASAPI".
#[derive(Clone, Debug, Default)]
pub struct WasapiDeviceFactory { pub endpoints: Vec<WasapiDevice> }
impl WasapiDeviceFactory {
    pub fn name(&self) -> &'static str { "WASAPI" }
    pub fn priority(&self) -> i32 { 20 }
    pub fn default_endpoint(&self) -> Option<&WasapiDevice> {
        self.endpoints.iter().find(|d| d.is_usable())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn duration_round_trip() {
        let d = WasapiDevice::new("id", Specs::new(48000,2), ShareMode::Shared);
        assert_eq!(d.duration_hns(480), 100_000);
        assert_eq!(d.frames_for_duration(100_000), 480);
    }
}
