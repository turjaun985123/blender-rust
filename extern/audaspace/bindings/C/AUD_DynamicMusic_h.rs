//! Rust counterpart of audaspace C-binding header `AUD_DynamicMusic.h`.
//! Audaspace © Jörg Müller, Apache-2.0.
//!
//! Dynamic music: a set of looping *scenes* (sounds) with optional
//! *transition* sounds played when switching between specific scene
//! pairs, and a cross-fade time for switches without a transition.
//! The C API works on an opaque `AUD_DynamicMusic*`, returns `int`
//! success flags (1/0) from most calls, and — famously — spells one
//! function `AUD_DynamicMusic_setSecene`. That typo is part of the
//! ABI; it is noted on [`DynamicMusic::set_scene`].

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_DynamicMusic.h";
pub const ORIGINAL_LINES: u32 = 145;
pub const STATUS: &str = "written";

/// Opaque sound/device handles (`AUD_Sound*` / `AUD_Device*` in C).
pub trait SoundRef {}
pub trait DeviceRef {}

/// Playback status, mirroring `AUD_Status` from `AUD_Handle.h`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Status {
    Invalid = 0,
    Playing = 1,
    Paused = 2,
    Stopped = 3,
}

/// The full `AUD_DynamicMusic_*` surface. Methods returning `bool`
/// correspond to C `int` results where non-zero means success.
pub trait DynamicMusic {
    type Sound: SoundRef;
    type Device: DeviceRef;

    /// `AUD_DynamicMusic_create` — bound to a device for playback.
    fn create(device: &Self::Device) -> Self
    where
        Self: Sized;

    /// `AUD_DynamicMusic_addScene` — returns the new scene index,
    /// or `None` on failure (C: negative).
    fn add_scene(&mut self, scene: Self::Sound) -> Option<i32>;

    /// `AUD_DynamicMusic_setSecene` (sic — upstream typo, kept in the
    /// C ABI). Switches the active scene, playing a registered
    /// transition or cross-fading over the fade time.
    fn set_scene(&mut self, scene: i32) -> bool;

    /// `AUD_DynamicMusic_getScene` — active scene index, -1 if none.
    fn scene(&self) -> i32;

    /// `AUD_DynamicMusic_addTransition` — sound played when switching
    /// from scene `from` to scene `to` (`ini`/`end` in C).
    fn add_transition(&mut self, from: i32, to: i32, transition: Self::Sound) -> bool;

    /// `AUD_DynamicMusic_setFadeTime` / `getFadeTime` (seconds).
    fn set_fade_time(&mut self, seconds: f32);
    fn fade_time(&self) -> f32;

    fn resume(&mut self) -> bool;
    fn pause(&mut self) -> bool;
    /// Seek within the active scene, seconds.
    fn seek(&mut self, position: f64) -> bool;
    fn position(&self) -> f64;
    fn volume(&self) -> f32;
    fn set_volume(&mut self, volume: f32) -> bool;
    fn status(&self) -> Status;
    fn stop(&mut self) -> bool;
}

/// Fade times are clamped to a sane range: negative means "instant"
/// in effect, and absurd values would stall scene switches forever.
pub fn clamp_fade_time(seconds: f32) -> f32 {
    if seconds.is_finite() {
        seconds.clamp(0.0, 60.0)
    } else {
        0.0
    }
}

/// Volumes follow the handle convention: finite, non-negative;
/// values above 1 amplify.
pub fn valid_volume(volume: f32) -> bool {
    volume.is_finite() && volume >= 0.0
}

/// Equal-power cross-fade gains at progress `t` in `[0, 1]`:
/// `(outgoing, incoming)`. Equal-power (sin/cos) keeps perceived
/// loudness roughly constant for uncorrelated scene material, unlike
/// a linear ramp which dips in the middle.
pub fn crossfade_gains(t: f32) -> (f32, f32) {
    let t = if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 };
    let angle = t * std::f32::consts::FRAC_PI_2;
    (angle.cos(), angle.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_time_clamping() {
        assert_eq!(clamp_fade_time(-1.0), 0.0);
        assert_eq!(clamp_fade_time(2.5), 2.5);
        assert_eq!(clamp_fade_time(1e9), 60.0);
        assert_eq!(clamp_fade_time(f32::NAN), 0.0);
    }

    #[test]
    fn crossfade_is_equal_power() {
        for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let (out, inc) = crossfade_gains(t);
            assert!((out * out + inc * inc - 1.0).abs() < 1e-6, "t={t}");
        }
        assert_eq!(crossfade_gains(0.0), (1.0, 0.0));
        let (out, inc) = crossfade_gains(1.0);
        assert!(out.abs() < 1e-6 && (inc - 1.0).abs() < 1e-6);
    }
}
