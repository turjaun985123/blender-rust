//! Rust port of upstream Blender file `intern/cycles/test/integrator_adaptive_sampling_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/integrator_adaptive_sampling_test.cpp";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written";

//! AdaptiveSampling align/need_filter logic (integrator/adaptive_sampling.cpp).
#[derive(Clone, Copy, Debug, Default)]
pub struct AdaptiveSampling {
    pub use_: bool, pub adaptive_step: i32, pub min_samples: i32, pub threshold: f32,
}
impl AdaptiveSampling {
    pub fn align_samples(&self, start_sample: i32, num_samples: i32) -> i32 {
        if !self.use_ { return num_samples; }
        let first_filter_sample = (self.min_samples + 1) | (self.adaptive_step - 1);
        if start_sample + num_samples <= first_filter_sample { return num_samples; }
        let next_filter_sample = first_filter_sample.max(start_sample | (self.adaptive_step - 1));
        (next_filter_sample - start_sample + 1).min(num_samples)
    }
    pub fn need_filter(&self, sample: i32) -> bool {
        if !self.use_ || sample <= self.min_samples { return false; }
        (sample & (self.adaptive_step - 1)) == (self.adaptive_step - 1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn make(min_samples: i32) -> AdaptiveSampling {
        AdaptiveSampling { use_: true, min_samples, adaptive_step: 4, threshold: 0.0 }
    }
    #[test] fn schedule_samples() {
        let a = make(0);
        for sample in 2..32 {
            for num in 8..32 {
                let aligned = a.align_samples(sample, num);
                assert!(a.need_filter(sample + aligned - 1));
            }
        }
    }
    #[test] fn align_samples() {
        let a = make(11);
        for (s, n, want) in [
            (0,4,4),(0,7,7),(0,15,15),(0,16,16),(0,17,16),(0,20,16),(0,60,16),
            (9,8,7),(9,20,7),(9,60,7),(12,6,4),(12,20,4),(12,60,4),
            (15,4,1),(15,6,1),(15,10,1),(58,2,2),
            (16,3,3),(16,4,4),(16,5,4),(16,10,4),
            (15,2,1),(16,2,2),(17,2,2),(18,2,2),
        ] { assert_eq!(a.align_samples(s, n), want, "{s} {n}"); }
    }
    #[test] fn need_filter() {
        let a = make(11);
        let actual: Vec<i32> = (0..60).filter(|&s| a.need_filter(s)).collect();
        assert_eq!(actual, [15,19,23,27,31,35,39,43,47,51,55,59]);
    }
}
