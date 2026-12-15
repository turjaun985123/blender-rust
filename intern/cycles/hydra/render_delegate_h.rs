//! Rust port of `intern/cycles/hydra/render_delegate.h`: declaration of
//! the Cycles Hydra render delegate and its render-setting tokens.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/render_delegate.h";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written-partial: HdRenderDelegate base, Hgi and session types are stand-ins";

/// Render-setting tokens: (member name, token string).
pub const RENDER_SETTINGS_TOKENS: &[(&str, &str)] = &[
    ("stageMetersPerUnit", "stageMetersPerUnit"),
    ("device", "cycles:device"),
    ("threads", "cycles:threads"),
    ("timeLimit", "cycles:time_limit"),
    ("samples", "cycles:samples"),
    ("sampleOffset", "cycles:sample_offset"),
];
pub fn setting_token(member: &str) -> Option<&'static str> {
    RENDER_SETTINGS_TOKENS.iter().find(|(m, _)| *m == member).map(|(_, t)| *t)
}
pub const INTEGRATOR_SETTING_PREFIX: &str = "cycles:integrator:";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HdCyclesDelegate {
    pub has_hgi: bool,
    pub hgi_api: String,
    pub has_session: bool,
    pub keep_nodes: bool,
    pub settings_version: u32,
    pub paused: bool,
}
impl HdCyclesDelegate {
    pub fn new(has_session: bool, keep_nodes: bool) -> Self {
        Self { has_session, keep_nodes, ..Default::default() }
    }
    /// Display path needs Windows + display driver + OpenGL Hgi.
    pub fn is_display_supported(&self, windows: bool, display_driver: bool) -> bool {
        windows && display_driver && self.has_hgi && self.hgi_api == "OpenGL"
    }
    pub fn is_pause_supported(&self) -> bool { true }
    pub fn material_binding_purpose(&self) -> &'static str { "full" }
    pub fn material_render_contexts(&self) -> Vec<&'static str> { vec!["cycles"] }
    pub fn interface() -> &'static [&'static str] {
        &["SetDrivers", "IsDisplaySupported", "GetSupportedRprimTypes",
          "GetSupportedSprimTypes", "GetSupportedBprimTypes", "GetRenderParam",
          "GetResourceRegistry", "GetRenderSettingDescriptors", "IsPauseSupported",
          "Pause", "Resume", "CreateRenderPass", "CreateInstancer",
          "DestroyInstancer", "CreateRprim", "DestroyRprim", "CreateSprim",
          "CreateFallbackSprim", "DestroySprim", "CreateBprim",
          "CreateFallbackBprim", "DestroyBprim", "CommitResources",
          "GetMaterialBindingPurpose", "GetMaterialRenderContexts",
          "GetRenderStats", "GetDefaultAovDescriptor", "SetRenderSetting",
          "GetRenderSetting"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tokens_and_display_gate() {
        assert_eq!(setting_token("samples"), Some("cycles:samples"));
        assert_eq!(setting_token("nope"), None);
        let mut d = HdCyclesDelegate::new(true, false);
        d.has_hgi = true; d.hgi_api = "OpenGL".into();
        assert!(d.is_display_supported(true, true));
        assert!(!d.is_display_supported(false, true));
        assert_eq!(d.material_render_contexts(), ["cycles"]);
    }
}
