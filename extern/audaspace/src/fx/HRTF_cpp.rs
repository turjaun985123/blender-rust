//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/HRTF.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/HRTF.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 122;

/// Conversion status of this file.
pub const STATUS: &str = "written";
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

/// Head-related transfer functions: impulse responses per direction.
#[derive(Clone, Debug, Default)]
pub struct Hrtf {
    pub specs: Specs,
    responses: Vec<(f32, f32, Vec<f32>, Vec<f32>)>, // azimuth, elevation, left, right
}
impl Hrtf {
    pub fn new(specs: Specs) -> Self { Self { specs, responses: Vec::new() } }
    pub fn add_impulse_response(&mut self, azimuth: f32, elevation: f32,
                                left: Vec<f32>, right: Vec<f32>) {
        self.responses.push((azimuth, elevation, left, right));
    }
    pub fn is_empty(&self) -> bool { self.responses.is_empty() }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn len(&self) -> usize { self.responses.len() }
    /// Nearest stored response to a direction (angular distance).
    pub fn get_impulse_response(&self, azimuth: f32, elevation: f32)
        -> Option<(&[f32], &[f32])> {
        self.responses.iter().min_by(|a, b| {
            let da = (a.0 - azimuth).powi(2) + (a.1 - elevation).powi(2);
            let db = (b.0 - azimuth).powi(2) + (b.1 - elevation).powi(2);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        }).map(|r| (r.2.as_slice(), r.3.as_slice()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn nearest_hrtf() {
        let mut h = Hrtf::new(Specs::default());
        assert!(h.is_empty());
        h.add_impulse_response(0.0, 0.0, vec![1.0], vec![0.5]);
        h.add_impulse_response(90.0, 0.0, vec![0.2], vec![1.0]);
        let (l, _) = h.get_impulse_response(80.0, 0.0).unwrap();
        assert_eq!(l, &[0.2]);
    }
}
