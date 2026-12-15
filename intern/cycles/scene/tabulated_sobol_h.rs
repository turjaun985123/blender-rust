//! Rust equivalent of upstream `intern/cycles/scene/tabulated_sobol.h`.
pub const ORIGINAL_PATH: &str = "intern/cycles/scene/tabulated_sobol.h";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Float4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    pub fn components(&self) -> [f32; 4] { [self.x, self.y, self.z, self.w] }
    pub fn in_unit_hypercube(&self) -> bool { self.components().iter().all(|v| (0.0..1.0).contains(v)) }
}
pub type TabulatedSobolGenerate4d = fn(&mut [Float4], i32);
#[cfg(test)]
mod tests { use super::*;
    #[test] fn unit_check() {
        assert!(Float4::new(0.1,0.2,0.3,0.99).in_unit_hypercube());
        assert!(!Float4::new(1.0,0.0,0.0,0.0).in_unit_hypercube());
    }
}
