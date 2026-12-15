//! Python HRTF: left/right impulse-response sets indexed by direction.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PyHRTF.cpp` (248 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PyHRTF.cpp";
pub const ORIGINAL_LINES: u32 = 248;
pub const STATUS: &str = "written-partial: CPython object glue (argument parsing, refcounting, NumPy arrays) and underlying audaspace engine object not ported; state and validation logic implemented";

use std::collections::BTreeMap;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Direction { pub azimuth_deg: i32, pub elevation_deg: i32 }
/// Head-related transfer function set: one impulse response per direction
/// and ear, loaded from files sharing a suffix (e.g. ".wav").
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PyHrtf {
    left: BTreeMap<Direction, Vec<f32>>,
    right: BTreeMap<Direction, Vec<f32>>,
    pub left_suffix: Option<String>,
    pub right_suffix: Option<String>,
}
impl PyHrtf {
    pub fn new() -> Self { Self::default() }
    fn check_suffix(suffix: &str, path: &str) -> Result<(), String> {
        if suffix.is_empty() || path.is_empty() { return Err("suffix and path must be non-empty".into()); }
        if !suffix.starts_with('.') { return Err("suffix should start with '.'".into()); }
        Ok(())
    }
    pub fn load_left_hrtf_set(&mut self, suffix: &str, path: &str) -> Result<&mut Self, String> {
        Self::check_suffix(suffix, path)?;
        self.left_suffix = Some(suffix.to_string());
        Ok(self)
    }
    pub fn load_right_hrtf_set(&mut self, suffix: &str, path: &str) -> Result<&mut Self, String> {
        Self::check_suffix(suffix, path)?;
        self.right_suffix = Some(suffix.to_string());
        Ok(self)
    }
    pub fn add_impulse_response(&mut self, left: bool, azimuth: f32, elevation: f32, samples: Vec<f32>) {
        let dir = Direction { azimuth_deg: azimuth.round() as i32, elevation_deg: elevation.round() as i32 };
        if left { self.left.insert(dir, samples); } else { self.right.insert(dir, samples); }
    }
    pub fn direction_count(&self) -> (usize, usize) { (self.left.len(), self.right.len()) }
    /// Nearest stored direction (angular distance, azimuth wrapped).
    pub fn nearest(&self, left: bool, azimuth: f32, elevation: f32) -> Option<(Direction, &Vec<f32>)> {
        let set = if left { &self.left } else { &self.right };
        set.iter().min_by_key(|(d, _)| {
            let mut da = (d.azimuth_deg as f32 - azimuth).abs() % 360.0;
            if da > 180.0 { da = 360.0 - da; }
            let de = d.elevation_deg as f32 - elevation;
            (da * da + de * de) as i64
        }).map(|(d, v)| (*d, v))
    }
    pub fn is_complete(&self) -> bool {
        !self.left.is_empty() && self.left.len() == self.right.len()
            && self.left.keys().all(|k| self.right.contains_key(k))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sets_and_nearest() {
        let mut h = PyHrtf::new();
        assert!(h.load_left_hrtf_set("wav", "/tmp").is_err());
        h.load_left_hrtf_set(".wav", "/tmp").unwrap();
        h.add_impulse_response(true, 0.0, 0.0, vec![1.0]);
        h.add_impulse_response(true, 90.0, 0.0, vec![0.5]);
        h.add_impulse_response(false, 0.0, 0.0, vec![1.0]);
        h.add_impulse_response(false, 90.0, 0.0, vec![0.5]);
        assert!(h.is_complete());
        assert_eq!(h.nearest(true, 80.0, 0.0).unwrap().0.azimuth_deg, 90);
        assert_eq!(h.nearest(true, 350.0, 0.0).unwrap().0.azimuth_deg, 0);
    }
}
