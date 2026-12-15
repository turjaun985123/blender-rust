//! Rust port of upstream Blender file `extern/audaspace/include/fx/ImpulseResponse.h`.
//!
//! The ImpulseResponse class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/ImpulseResponse.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 108;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: FFT partitioning of the impulse response in ImpulseResponse.cpp; time-domain storage ported";

use std::sync::{Arc, Mutex};
use std::collections::VecDeque;


/// Channel layout (Specification.h `Channels`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channels { Invalid, Mono, Stereo, StereoLfe, Surround4, Surround5, Surround51, Surround61, Surround71 }
impl Channels {
    pub fn count(&self) -> usize { match self { Self::Invalid => 0, Self::Mono => 1, Self::Stereo => 2, Self::StereoLfe => 3, Self::Surround4 => 4, Self::Surround5 => 5, Self::Surround51 => 6, Self::Surround61 => 7, Self::Surround71 => 8 } }
    pub fn from_count(n: usize) -> Self { match n { 1 => Self::Mono, 2 => Self::Stereo, 3 => Self::StereoLfe, 4 => Self::Surround4, 5 => Self::Surround5, 6 => Self::Surround51, 7 => Self::Surround61, 8 => Self::Surround71, _ => Self::Invalid } }
}


/// Sample rate + channel count of a stream (Specification.h `Specs`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Specs { pub rate: f64, pub channels: Channels }
impl Default for Specs { fn default() -> Self { Self { rate: 48000.0, channels: Channels::Stereo } } }
impl Specs {
    pub fn new(rate: f64, channels: Channels) -> Self { Self { rate: if rate > 0.0 { rate } else { 48000.0 }, channels } }
    pub fn channel_count(&self) -> usize { self.channels.count() }
    pub fn frames_for_seconds(&self, seconds: f64) -> i64 { (seconds.max(0.0) * self.rate) as i64 }
    pub fn seconds_for_frames(&self, frames: i64) -> f64 { if self.rate > 0.0 { frames as f64 / self.rate } else { 0.0 } }
}

/// Sound source stream (IReader.h).
pub trait IReader: Send {
    fn is_seekable(&self) -> bool;
    fn seek(&mut self, position: i32);
    fn get_length(&self) -> i32;
    fn get_position(&self) -> i32;
    fn get_specs(&self) -> Specs;
    /// Fill `buffer` (interleaved frames); sets `length` to frames read and `eos`.
    fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]);
}
pub type ReaderHandle = Arc<Mutex<dyn IReader>>;


/// Complex FFT bin (`std::complex<sample_t>` / `fftwf_complex`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ComplexSample { pub re: f32, pub im: f32 }
impl ComplexSample {
    pub fn new(re: f32, im: f32) -> Self { Self { re, im } }
    pub fn magnitude(&self) -> f32 { (self.re*self.re + self.im*self.im).sqrt() }
    pub fn mul(&self, o: &Self) -> Self { Self::new(self.re*o.re - self.im*o.im, self.re*o.im + self.im*o.re) }
    pub fn add(&self, o: &Self) -> Self { Self::new(self.re + o.re, self.im + o.im) }
}


/// FFT plan descriptor (util/FFTPlan.h); size is a power of two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FFTPlan { pub size: usize }
impl Default for FFTPlan { fn default() -> Self { Self { size: 1024 } } }
impl FFTPlan { pub fn new(size: usize) -> Self { Self { size: size.max(2).next_power_of_two() } } }


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `ImpulseResponse` (upstream bases: none).
#[derive(Clone)]
pub struct ImpulseResponse {
    pub processed_ir: Vec<Option<Arc<Vec<Option<Arc<Vec<ComplexSample>>>>>>>,
    pub specs: Specs,
    pub length: i64,
    pub impulse_response: Option<Arc<VecDeque<f32>>>,
    pub plan: Option<Arc<FFTPlan>>,
}
impl ImpulseResponse {
    pub fn new(impulse_response: Option<Arc<VecDeque<f32>>>, plan: Option<Arc<FFTPlan>>) -> Self {
        Self {
                    processed_ir: impulse_response.as_ref().map(|s| vec![Some(Arc::new(vec![Some(Arc::new(s.iter().map(|v| ComplexSample::new(*v, 0.0)).collect::<Vec<_>>()))]))]).unwrap_or_default(),
                    specs: Specs::default(),
                    length: impulse_response.as_ref().map(|s| s.len() as i32).unwrap_or(0),
                    impulse_response: None,
                    plan: plan,
                }
    }
    pub fn new_with_impulse_response(impulse_response: Option<Arc<VecDeque<f32>>>) -> Self {
        Self {
                    processed_ir: impulse_response.as_ref().map(|s| vec![Some(Arc::new(vec![Some(Arc::new(s.iter().map(|v| ComplexSample::new(*v, 0.0)).collect::<Vec<_>>()))]))]).unwrap_or_default(),
                    specs: Specs::default(),
                    length: impulse_response.as_ref().map(|s| s.len() as i32).unwrap_or(0),
                    impulse_response: None,
                    plan: None,
                }
    }
    pub fn get_specs(&mut self) -> Specs {
        self.specs
    }
    pub fn get_length(&mut self) -> i32 {
        self.length as i32
    }
    pub fn get_channel(&mut self, n: i32) -> Option<Arc<Vec<Option<Arc<Vec<ComplexSample>>>>>> {
        self.processed_ir.get(n.max(0) as usize).cloned().flatten()
    }
    pub fn process_impulse_response(&mut self, reader: Option<ReaderHandle>, plan: Option<Arc<FFTPlan>>) {
        if let Some(reader) = reader {
            let specs = reader.lock().unwrap().get_specs();
            self.specs = specs;
            let ch = specs.channel_count().max(1);
            let mut buffer = vec![0.0f32; 4096 * ch];
            let mut samples = Vec::new();
            loop {
                let mut length = 4096i32;
                let mut eos = false;
                reader.lock().unwrap().read(&mut length, &mut eos, &mut buffer);
                if length <= 0 { break; }
                samples.extend_from_slice(&buffer[..length as usize * ch]);
                if eos { break; }
            }
            self.length = (samples.len() / ch) as i32;
            let complex: Vec<ComplexSample> = samples.iter().map(|s| ComplexSample::new(*s, 0.0)).collect();
            self.processed_ir = vec![Some(Arc::new(vec![Some(Arc::new(complex))]))];
        }
        let _ = plan;
    }
}
impl Default for ImpulseResponse {
    fn default() -> Self {
        Self {
            processed_ir: Vec::new(),
            specs: Specs::default(),
            length: -1,
            impulse_response: None,
            plan: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = ImpulseResponse::new(None, None);
    }
}
