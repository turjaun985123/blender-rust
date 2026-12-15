//! Python AnimateableProperty: per-frame float vectors with interpolation.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PyAnimateableProperty.cpp` (404 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PyAnimateableProperty.cpp";
pub const ORIGINAL_LINES: u32 = 404;
pub const STATUS: &str = "written-partial: CPython object glue (argument parsing, refcounting, NumPy arrays) and underlying audaspace engine object not ported; state and validation logic implemented";

use std::collections::BTreeMap;
/// Animated property: `count` floats per frame, keyed by frame position.
/// Unwritten frames read back as the constant default until animated.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimateableProperty {
    count: usize,
    default: Vec<f32>,
    frames: BTreeMap<i64, Vec<f32>>,
    animated: bool,
}
impl AnimateableProperty {
    pub fn new(count: i32, value: f32) -> Result<Self, String> {
        if count < 1 { return Err("count must be >= 1".into()); }
        Ok(Self { count: count as usize, default: vec![value; count as usize],
                  frames: BTreeMap::new(), animated: false })
    }
    pub fn count(&self) -> usize { self.count }
    pub fn animated(&self) -> bool { self.animated }
    fn check(&self, data: &[f32]) -> Result<(), String> {
        if data.len() != self.count {
            return Err(format!("input length {} does not match property count {}", data.len(), self.count));
        }
        Ok(())
    }
    /// write(data[, position]): without position sets the constant value;
    /// with position writes one or more frames (flat length multiple of count,
    /// or rows of `count`) and marks the property animated.
    pub fn write(&mut self, data: &[f32], position: Option<i64>) -> Result<(), String> {
        match position {
            None => { self.check(data)?; self.default = data.to_vec(); Ok(()) }
            Some(pos) => {
                if data.is_empty() || data.len() % self.count != 0 {
                    return Err("array shape invalid: length must be a multiple of property count".into());
                }
                for (i, row) in data.chunks(self.count).enumerate() {
                    self.frames.insert(pos + i as i64, row.to_vec());
                }
                self.animated = true;
                Ok(())
            }
        }
    }
    pub fn write_constant_range(&mut self, data: &[f32], start: i64, end: i64) -> Result<(), String> {
        self.check(data)?;
        if end < start { return Err("position_end before position_start".into()); }
        for pos in start..=end { self.frames.insert(pos, data.to_vec()); }
        self.animated = true;
        Ok(())
    }
    /// read(position): interpolated values at a (fractional) frame position.
    pub fn read(&self, position: f64) -> Vec<f32> {
        if !self.animated || self.frames.is_empty() { return self.default.clone(); }
        let lo = position.floor() as i64;
        let before = self.frames.range(..=lo).next_back();
        let after = self.frames.range(lo + 1..).next();
        match (before, after) {
            (Some((&p0, v0)), Some((&p1, v1))) => {
                let t = ((position - p0 as f64) / (p1 - p0) as f64) as f32;
                v0.iter().zip(v1).map(|(a, b)| a + (b - a) * t).collect()
            }
            (Some((_, v)), None) => v.clone(),
            (None, Some((_, v))) => v.clone(),
            (None, None) => self.default.clone(),
        }
    }
    pub fn read_single(&self, position: f64) -> f32 { self.read(position)[0] }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn write_read_interpolate() {
        let mut p = AnimateableProperty::new(2, 0.5).unwrap();
        assert_eq!(p.read(10.0), vec![0.5, 0.5]);
        assert!(!p.animated());
        p.write(&[0.0, 1.0, 2.0, 3.0], Some(0)).unwrap();
        assert!(p.animated());
        assert_eq!(p.read(0.5), vec![1.0, 2.0]);
        assert_eq!(p.read_single(99.0), 2.0);
        assert!(p.write(&[1.0], Some(0)).is_err());
        p.write_constant_range(&[9.0, 9.0], 5, 7).unwrap();
        assert_eq!(p.read(6.0), vec![9.0, 9.0]);
        assert!(AnimateableProperty::new(0, 0.0).is_err());
    }
}
