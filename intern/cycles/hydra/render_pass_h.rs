//! Rust port of `intern/cycles/hydra/render_pass.h`: declaration of the
//! render pass driving the Cycles session from Hydra.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/render_pass.h";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written-partial: HdRenderPass base and session pointer are stand-ins";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HdCyclesRenderPass {
    pub collection: String,
    pub has_session: bool,
    pub last_settings_version: u32,
    pub cancelled_on_drop: bool,
}
impl HdCyclesRenderPass {
    pub fn new(collection: impl Into<String>, has_session: bool) -> Self {
        Self { collection: collection.into(), has_session,
               last_settings_version: 0, cancelled_on_drop: false }
    }
    /// Converged when every bound buffer reports convergence (vacuously
    /// true with no bindings).
    pub fn is_converged(buffers_converged: &[Option<bool>]) -> bool {
        buffers_converged.iter().all(|b| b.unwrap_or(true))
    }
    pub fn interface() -> &'static [&'static str] {
        &["IsConverged", "ResetConverged", "_Execute", "_MarkCollectionDirty"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn convergence_rules() {
        assert!(HdCyclesRenderPass::is_converged(&[]));
        assert!(HdCyclesRenderPass::is_converged(&[Some(true), None]));
        assert!(!HdCyclesRenderPass::is_converged(&[Some(true), Some(false)]));
    }
}
