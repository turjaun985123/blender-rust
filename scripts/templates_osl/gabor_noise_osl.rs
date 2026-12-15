//! Rust equivalent of upstream OSL template `scripts/templates_osl/gabor_noise.osl`.
pub const ORIGINAL_PATH: &str = "scripts/templates_osl/gabor_noise.osl";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";


pub const SHADER_NAME: &str = "gabor_noise";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    pub point: [f32; 3],
    pub direction: [f32; 3],
    pub anisotropic: i32,
    pub bandwidth: f32,
    pub impulses: f32,
}
impl Default for Inputs {
    fn default() -> Self {
        Self { point: [0.0; 3], direction: [1.0, 0.0, 0.0], anisotropic: 0, bandwidth: 1.0, impulses: 16.0 }
    }
}

/// Host Gabor noise, with the template's fixed filtering enabled.
pub trait HostNoise {
    fn gabor(&self, point: [f32; 3], direction: [f32; 3], anisotropic: i32, do_filter: i32, bandwidth: f32, impulses: f32) -> f32;
}

pub fn evaluate(input: Inputs, host: &dyn HostNoise) -> f32 {
    host.gabor(input.point, input.direction, input.anisotropic, 1, input.bandwidth, input.impulses)
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fixed;
    impl HostNoise for Fixed {
        fn gabor(&self, _p: [f32; 3], _d: [f32; 3], _a: i32, do_filter: i32, _b: f32, _i: f32) -> f32 {
            assert_eq!(do_filter, 1);
            0.8
        }
    }
    #[test]
    fn delegates_with_filtering() { assert_eq!(evaluate(Inputs::default(), &Fixed), 0.8); }
}
