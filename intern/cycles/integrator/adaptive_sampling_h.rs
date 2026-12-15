//! Rust port of `intern/cycles/integrator/adaptive_sampling.h`:
//! parameters and interface for adaptive-sampling filter alignment.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/adaptive_sampling.h";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptiveSampling {
    pub use_adaptive: bool,
    pub adaptive_step: i32,
    pub min_samples: i32,
    pub threshold: f32,
}
impl Default for AdaptiveSampling {
    fn default() -> Self {
        Self { use_adaptive: false, adaptive_step: 0, min_samples: 0, threshold: 0.0 }
    }
}
impl AdaptiveSampling {
    pub fn new() -> Self { Self::default() }
    /// Whether the filter runs at this 0-based sample index. Filtering
    /// happens on step boundaries past the minimum sample count.
    pub fn need_filter(&self, sample: i32) -> bool {
        if !self.use_adaptive { return false; }
        if sample <= self.min_samples { return false; }
        if self.adaptive_step <= 0 { return false; }
        (sample & (self.adaptive_step - 1)) == (self.adaptive_step - 1)
    }
    /// Clamp a sample batch so it ends exactly at the next filter point,
    /// keeping every device on the same filtering schedule.
    pub fn align_samples(&self, start_sample: i32, num_samples: i32) -> i32 {
        if !self.use_adaptive { return num_samples; }
        if self.adaptive_step <= 0 { return num_samples; }
        let first_filter_sample = (self.min_samples + 1) | (self.adaptive_step - 1);
        if start_sample + num_samples <= first_filter_sample {
            return num_samples;
        }
        let next_filter_sample =
            first_filter_sample.max(start_sample | (self.adaptive_step - 1));
        let until_filter = next_filter_sample - start_sample + 1;
        until_filter.min(num_samples)
    }
    pub fn is_valid(&self) -> bool {
        !self.use_adaptive
            || (self.adaptive_step > 0 && self.adaptive_step.is_power_of_two()
                && self.min_samples >= 0 && self.threshold >= 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_are_off() {
        let a = AdaptiveSampling::new();
        assert!(!a.need_filter(100));
        assert_eq!(a.align_samples(0, 16), 16);
        assert!(a.is_valid());
    }
}
