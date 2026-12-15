//! Rust equivalent of upstream OSL template `scripts/templates_osl/noise.osl`.
pub const ORIGINAL_PATH: &str = "scripts/templates_osl/noise.osl";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";


pub const SHADER_NAME: &str = "noise";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs { pub time: f32, pub point: [f32; 3] }
impl Default for Inputs {
    fn default() -> Self { Self { time: 1.0, point: [0.0; 3] } }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outputs {
    pub cell: f32,
    pub perlin: [f32; 3],
    pub uperlin: [f32; 3],
    pub simplex: [f32; 3],
    pub usimplex: [f32; 3],
}

/// Host noise families sampled by the template.
pub trait HostNoise {
    fn cell(&self, point: [f32; 3]) -> f32;
    fn perlin(&self, point: [f32; 3], time: f32) -> [f32; 3];
    fn uperlin(&self, point: [f32; 3], time: f32) -> [f32; 3];
    fn simplex(&self, point: [f32; 3], time: f32) -> [f32; 3];
    fn usimplex(&self, point: [f32; 3], time: f32) -> [f32; 3];
}

pub fn evaluate(input: Inputs, host: &dyn HostNoise) -> Outputs {
    Outputs {
        cell: host.cell(input.point),
        perlin: host.perlin(input.point, input.time),
        uperlin: host.uperlin(input.point, input.time),
        simplex: host.simplex(input.point, input.time),
        usimplex: host.usimplex(input.point, input.time),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fixed;
    impl HostNoise for Fixed {
        fn cell(&self, _p: [f32; 3]) -> f32 { 0.25 }
        fn perlin(&self, _p: [f32; 3], _t: f32) -> [f32; 3] { [0.8; 3] }
        fn uperlin(&self, _p: [f32; 3], _t: f32) -> [f32; 3] { [0.8; 3] }
        fn simplex(&self, _p: [f32; 3], _t: f32) -> [f32; 3] { [0.8; 3] }
        fn usimplex(&self, _p: [f32; 3], _t: f32) -> [f32; 3] { [0.8; 3] }
    }
    #[test]
    fn samples_all_families() {
        let out = evaluate(Inputs::default(), &Fixed);
        assert_eq!(out.cell, 0.25);
        assert_eq!(out.simplex, [0.8; 3]);
    }
}
