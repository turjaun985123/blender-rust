//! Rust port of `intern/cycles/hydra/plugin.h`: declaration of the Hydra
//! renderer plugin that creates Cycles render delegates. The class lives
//! in the pxr namespace upstream so USD type registration elides it.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/plugin.h";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written-partial: HdRendererPlugin base and PXR version gates are stand-ins";

pub const PLUGIN_NAME: &str = "HdCyclesPlugin";
pub const PLUGIN_NAMESPACE: &str = "pxr";
/// Registered name as it appears in plugInfo.json.
pub const REGISTERED_NAME: &str = "HdCycles::HdCyclesPlugin";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PxrVersion(pub u32);
impl PxrVersion {
    /// IsSupported(create-args) overload exists from 25.11.
    pub fn has_create_args_is_supported(&self) -> bool { self.0 >= 2511 }
    /// IsSupported(gpu-enabled) overload exists before 26.08.
    pub fn has_gpu_flag_is_supported(&self) -> bool { self.0 < 2608 }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HdCyclesPlugin { pub delegates_created: u64, pub delegates_deleted: u64 }
impl HdCyclesPlugin {
    pub fn new() -> Self { Self::default() }
    pub fn interface() -> &'static [&'static str] {
        &["IsSupported", "CreateRenderDelegate", "DeleteRenderDelegate"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_gates() {
        assert!(PxrVersion(2511).has_create_args_is_supported());
        assert!(!PxrVersion(2500).has_create_args_is_supported());
        assert!(PxrVersion(2605).has_gpu_flag_is_supported());
        assert!(!PxrVersion(2608).has_gpu_flag_is_supported());
    }
}
