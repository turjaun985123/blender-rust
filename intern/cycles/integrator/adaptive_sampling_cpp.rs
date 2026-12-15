//! Rust port of `intern/cycles/integrator/adaptive_sampling.cpp`: the
//! sample-alignment arithmetic for adaptive sampling filtering.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/adaptive_sampling.cpp";
pub const ORIGINAL_LINES: u32 = 57;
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

    /// Align the batch size so rendering stops at the next filter point.
    /// `start_sample` is 0-based and included in the count: a result of 1
    /// renders just [start], 2 renders [start, start+1], and so on. The
    /// batch is clamped by the nearest filtering sample so all devices
    /// filter identically regardless of speed.
    pub fn align_samples(&self, start_sample: i32, num_samples: i32) -> i32 {
        if !self.use_adaptive {
            return num_samples;
        }
        // 0-based index at which filtering first happens.
        let first_filter_sample = (self.min_samples + 1) | (self.adaptive_step - 1);
        // Everything fits before the first filter point.
        if start_sample + num_samples <= first_filter_sample {
            return num_samples;
        }
        let next_filter_sample =
            first_filter_sample.max(start_sample | (self.adaptive_step - 1));
        let num_samples_until_filter = next_filter_sample - start_sample + 1;
        num_samples_until_filter.min(num_samples)
    }

    /// Whether filtering happens at this 0-based sample.
    pub fn need_filter(&self, sample: i32) -> bool {
        if !self.use_adaptive {
            return false;
        }
        if sample <= self.min_samples {
            return false;
        }
        (sample & (self.adaptive_step - 1)) == (self.adaptive_step - 1)
    }

    /// Reference walk the closed form replaces (kept for verification):
    /// count up until a filter sample or the batch end.
    pub fn align_samples_naive(&self, start_sample: i32, num_samples: i32) -> i32 {
        if !self.use_adaptive { return num_samples; }
        let mut count = 1;
        while !self.need_filter(start_sample + count - 1) && count < num_samples {
            count += 1;
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sampler() -> AdaptiveSampling {
        AdaptiveSampling { use_adaptive: true, adaptive_step: 4,
                           min_samples: 4, threshold: 0.01 }
    }
    #[test]
    fn filter_points() {
        let a = sampler();
        // min 4, step 4: first filter at sample 7, then 11, 15, ...
        assert!(!a.need_filter(4));
        assert!(!a.need_filter(6));
        assert!(a.need_filter(7));
        assert!(a.need_filter(11));
        assert!(!a.need_filter(12));
    }
    #[test]
    fn alignment_matches_naive_walk() {
        for (step, min) in [(2, 0), (4, 4), (8, 16), (16, 4), (4, 0)] {
            let a = AdaptiveSampling { use_adaptive: true, adaptive_step: step,
                                       min_samples: min, threshold: 0.0 };
            for start in 0..64 {
                for num in 1..32 {
                    assert_eq!(a.align_samples(start, num),
                               a.align_samples_naive(start, num),
                               "step={step} min={min} start={start} num={num}");
                }
            }
        }
        let off = AdaptiveSampling::new();
        assert_eq!(off.align_samples(3, 10), 10);
        assert!(!off.need_filter(7));
    }
}
