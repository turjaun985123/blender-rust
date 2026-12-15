//! Rust port of upstream Blender file `extern/audaspace/include/devices/IHandle.h`.
//!
//! Defines the IHandle interface as well as possible states of the handle.
//!
//! Upstream: Audaspace (Blender `extern/audaspace`), commit 7d892b4e.
//! License: Apache License 2.0 (Copyright Jörg Müller and contributors);
//! this is an independent Rust reimplementation of the declared API and
//! semantics, not a verbatim copy of the C++ source.
//!
//! Mapping notes: C++ `shared_ptr<IReader>`/`shared_ptr<ISound>` become
//! `Option<ReaderHandle>`/`Option<SoundHandle>`; `sample_t` is `f32`;
//! interleaved buffers are `&mut [f32]` with frame counts in `length`;
//! deleted copy constructors map to non-`Copy` structs. Types from
//! sibling headers (Specs, Vector3, traits) are defined locally so the
//! file is self-contained.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/devices/IHandle.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 189;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Arc, Mutex};


/// Upstream `enum Status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Invalid,
    Playing,
    Paused,
    Stopped,
}
impl Default for Status { fn default() -> Self { Self::Invalid } }
impl Status {
    pub fn as_i32(&self) -> i32 { *self as i32 }
    pub fn from_i32(value: i32) -> Self { match value {
        0 => Self::Invalid,
        1 => Self::Playing,
        2 => Self::Paused,
        3 => Self::Stopped,
        _ => Self::Invalid,
    } }
}
/// `IHandle` interface (upstream pure-virtual class).
pub trait IHandle: Send {
    fn pause(&mut self) -> bool;
    fn resume(&mut self) -> bool;
    fn stop(&mut self) -> bool;
    fn get_keep(&mut self) -> bool;
    fn set_keep(&mut self, keep: bool) -> bool;
    fn seek(&mut self, position: f64) -> bool;
    fn get_position(&mut self) -> f64;
    fn get_status(&mut self) -> Status;
    fn get_volume(&mut self) -> f32;
    fn set_volume(&mut self, volume: f32) -> bool;
    fn get_pitch(&mut self) -> f32;
    fn set_pitch(&mut self, pitch: f32) -> bool;
    fn get_loop_count(&mut self) -> i32;
    fn set_loop_count(&mut self, count: i32) -> bool;
    fn set_stop_callback(&mut self, callback: Option<fn(usize)>, data: usize) -> bool;
}
pub type HandleHandle = Arc<Mutex<dyn IHandle>>;

/// Concrete handle state machine implementing the full `IHandle` surface.
#[derive(Debug, Clone)]
pub struct HandleState {
    pub status: Status, pub keep: bool, pub position: f64, pub volume: f32,
    pub pitch: f32, pub loop_count: i32, pub stop_callback: Option<fn(usize)>, pub callback_data: usize,
}
impl Default for HandleState {
    fn default() -> Self { Self { status: Status::Playing, keep: false, position: 0.0, volume: 1.0, pitch: 1.0, loop_count: 0, stop_callback: None, callback_data: 0 } }
}
impl IHandle for HandleState {
    fn pause(&mut self) -> bool { if self.status == Status::Playing { self.status = Status::Paused; true } else { false } }
    fn resume(&mut self) -> bool { if self.status == Status::Paused || self.status == Status::Stopped { self.status = Status::Playing; true } else { false } }
    fn stop(&mut self) -> bool {
        self.status = if self.keep { Status::Stopped } else { Status::Invalid };
        self.position = 0.0;
        if let Some(cb) = self.stop_callback { cb(self.callback_data); }
        true
    }
    fn get_keep(&mut self) -> bool { self.keep }
    fn set_keep(&mut self, keep: bool) -> bool { self.keep = keep; true }
    fn seek(&mut self, position: f64) -> bool { if position < 0.0 { return false; } self.position = position; true }
    fn get_position(&mut self) -> f64 { self.position }
    fn get_status(&mut self) -> Status { self.status }
    fn get_volume(&mut self) -> f32 { self.volume }
    fn set_volume(&mut self, volume: f32) -> bool { self.volume = volume.clamp(0.0, 10.0); true }
    fn get_pitch(&mut self) -> f32 { self.pitch }
    fn set_pitch(&mut self, pitch: f32) -> bool { if pitch <= 0.0 { return false; } self.pitch = pitch; true }
    fn get_loop_count(&mut self) -> i32 { self.loop_count }
    fn set_loop_count(&mut self, count: i32) -> bool { if count < -1 { return false; } self.loop_count = count; true }
    fn set_stop_callback(&mut self, callback: Option<fn(usize)>, data: usize) -> bool { self.stop_callback = callback; self.callback_data = data; true }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handle_state_machine() {
        let mut handle = HandleState::default();
        assert_eq!(handle.get_status(), Status::Playing);
        assert!(handle.pause());
        assert_eq!(handle.get_status(), Status::Paused);
        assert!(handle.resume());
        assert!(handle.set_volume(0.5));
        assert!((handle.get_volume() - 0.5).abs() < 1e-6);
        assert!(!handle.set_pitch(0.0));
        assert!(handle.stop());
    }
}
