//! Subsurface module interface: sample table and render plan.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_subsurface.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 91;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: sample placement mirrored; the GPU gather pass is a descriptor";

/// One precomputed SSS sample location: polar offset plus weight.
/// Samples are placed once (not per frame) so the gather pattern is
/// stable and does not shimmer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SubsurfaceSample {
    pub angle: f32,
    /// Normalised radius in [0, 1] of the profile extent.
    pub radius: f32,
    pub weight: f32,
}
impl SubsurfaceSample {
    pub fn offset(&self) -> (f32, f32) {
        (self.angle.cos() * self.radius, self.angle.sin() * self.radius)
    }
}

/// Pass descriptors for the SSS gather, in submission order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubsurfacePass { Setup, Gather, Combine }
pub const SUBSURFACE_PIPELINE: &[SubsurfacePass] =
    &[SubsurfacePass::Setup, SubsurfacePass::Gather, SubsurfacePass::Combine];

/// Module state: the sample table and whether any material needs it.
#[derive(Debug, Default)]
pub struct SubsurfaceModule {
    pub samples: Vec<SubsurfaceSample>,
    pub material_count: usize,
    pub enabled: bool,
}
impl SubsurfaceModule {
    pub fn new(sample_len: usize) -> Self {
        Self { samples: Vec::with_capacity(sample_len), material_count: 0, enabled: false }
    }
    pub fn sample_len(&self) -> usize { self.samples.len() }
    /// End of sync: enable only when a synced material uses SSS.
    pub fn end_sync(&mut self, sss_materials: usize) {
        self.material_count = sss_materials;
        self.enabled = sss_materials > 0 && !self.samples.is_empty();
    }
    /// Render plan: empty when disabled so callers submit nothing.
    pub fn render_plan(&self) -> Vec<SubsurfacePass> {
        if self.enabled { SUBSURFACE_PIPELINE.to_vec() } else { Vec::new() }
    }
    pub fn total_weight(&self) -> f32 { self.samples.iter().map(|s| s.weight).sum() }
    /// Renormalise weights so the gather preserves energy.
    pub fn normalize_weights(&mut self) {
        let total = self.total_weight();
        if total > 0.0 {
            for s in &mut self.samples { s.weight /= total; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disabled_without_materials() {
        let mut m = SubsurfaceModule::new(8);
        m.samples.push(SubsurfaceSample { angle: 0.0, radius: 0.5, weight: 2.0 });
        m.end_sync(0);
        assert!(m.render_plan().is_empty());
        m.end_sync(1);
        assert_eq!(m.render_plan().len(), 3);
        m.normalize_weights();
        assert!((m.total_weight() - 1.0).abs() < 1e-6);
    }
}
