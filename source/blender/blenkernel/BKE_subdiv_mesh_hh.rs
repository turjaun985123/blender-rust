//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_subdiv_mesh.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Subdivision-to-mesh conversion settings. Omissions: OpenSubdiv
//! mesh generation; limit-position calculation plumbing ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_subdiv_mesh.hh";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written-partial";


pub type Vec3 = [f32; 3];
#[derive(Clone, Copy, Debug)]
pub struct ToMeshSettings { pub resolution: i32, pub use_optimal_display: bool }
impl Default for ToMeshSettings {
    fn default() -> Self { Self { resolution: -1, use_optimal_display: false } }
}
impl ToMeshSettings {
    /// Effective resolution: -1 means derive from subdivision level.
    pub fn effective_resolution(&self, level: i32) -> i32 {
        if self.resolution >= 0 { self.resolution } else { (1 << level.max(0)) + 1 }
    }
}
/// calculate_limit_positions: fill limit positions via evaluator.
pub fn calculate_limit_positions<F: Fn(usize, Vec3) -> Vec3>(
    positions: &[Vec3], eval: F) -> Vec<Vec3> {
    positions.iter().enumerate().map(|(i, p)| eval(i, *p)).collect()
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn resolution_default() {
        assert_eq!(ToMeshSettings::default().effective_resolution(2), 5);
        assert_eq!(calculate_limit_positions(&[[1.0,0.0,0.0]], |_, p| p)[0], [1.0,0.0,0.0]);
    }
}
