//! Rust port of `intern/cycles/integrator/guiding.h`: path-guiding
//! parameters whose changes trigger guiding-field rebuilds.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/guiding.h";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuidingDistributionType { ParallaxAwareVmm, DirectionalQuadTree, Vmm }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuidingDirectionalSamplingType { ProductMis, Mis, Ris }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuidingParams {
    pub use_guiding: bool,
    pub use_surface_guiding: bool,
    pub use_volume_guiding: bool,
    pub distribution_type: GuidingDistributionType,
    pub sampling_type: GuidingDirectionalSamplingType,
    pub roughness_threshold: f32,
    pub training_samples: i32,
    pub deterministic: bool,
}
impl Default for GuidingParams {
    fn default() -> Self {
        Self {
            use_guiding: false,
            use_surface_guiding: false,
            use_volume_guiding: false,
            distribution_type: GuidingDistributionType::ParallaxAwareVmm,
            sampling_type: GuidingDirectionalSamplingType::ProductMis,
            roughness_threshold: 0.05,
            training_samples: 128,
            deterministic: false,
        }
    }
}
impl GuidingParams {
    /// True when any field that affects the guiding field differs.
    pub fn modified(&self, other: &GuidingParams) -> bool {
        !(self.use_guiding == other.use_guiding
            && self.use_surface_guiding == other.use_surface_guiding
            && self.use_volume_guiding == other.use_volume_guiding
            && self.distribution_type == other.distribution_type
            && self.sampling_type == other.sampling_type
            && self.training_samples == other.training_samples
            && self.roughness_threshold == other.roughness_threshold
            && self.deterministic == other.deterministic)
    }
    pub fn any_guiding(&self) -> bool {
        self.use_guiding && (self.use_surface_guiding || self.use_volume_guiding)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_modified() {
        let a = GuidingParams::default();
        assert_eq!(a.training_samples, 128);
        assert_eq!(a.roughness_threshold, 0.05);
        assert!(!a.modified(&GuidingParams::default()));
        let mut b = a;
        b.use_surface_guiding = true;
        assert!(a.modified(&b));
        b = a;
        b.deterministic = true;
        assert!(a.modified(&b));
        assert!(!a.any_guiding());
    }
}
