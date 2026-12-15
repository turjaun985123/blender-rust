//! Noise.h: Perlin noise declarations (B=0x100, default octaves=4).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/Noise.h";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written";
pub const NOISE_B: usize = 0x100;
pub const TABLE_SIZE: usize = NOISE_B + NOISE_B + 2;
pub const DEFAULT_SEED: i64 = -1;
pub const DEFAULT_OCTAVES: u32 = 4;
pub const MEM_TAG: &str = "Freestyle:Noise";
pub const METHODS: &[&str] = &["turbulence1","turbulence2","turbulence3",
    "smoothNoise1","smoothNoise2","smoothNoise3"];
#[derive(Clone, Debug, PartialEq)]
pub struct Noise { pub p: Vec<i32>, pub g3: Vec<[f32; 3]>,
    pub g2: Vec<[f32; 2]>, pub g1: Vec<f32> }
impl Noise {
    pub fn table_sizes(&self) -> (usize, usize, usize, usize) {
        (self.p.len(), self.g3.len(), self.g2.len(), self.g1.len()) }
    pub fn is_well_formed(&self) -> bool {
        self.table_sizes() == (TABLE_SIZE, TABLE_SIZE, TABLE_SIZE, TABLE_SIZE) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(NOISE_B, 256); assert_eq!(TABLE_SIZE, 514);
        assert_eq!(DEFAULT_OCTAVES, 4); assert_eq!(METHODS.len(), 6); } }
