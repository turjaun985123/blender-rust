//! Rust port of `intern/cycles/hydra/plugin.cpp`: plugin construction
//! (path init + optional logging), support query and delegate factory.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/plugin.cpp";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written-partial: Plug registry, env settings and delegate allocation are stand-ins";

pub const LOGGING_ENV: &str = "CYCLES_LOGGING";
pub const LOGGING_LEVEL_ENV: &str = "CYCLES_LOGGING_LEVEL";
pub const DEFAULT_LOGGING: bool = false;
pub const DEFAULT_LOGGING_LEVEL: &str = "warning";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PluginInit {
    pub root_path: String,
    pub logging_enabled: bool,
    pub log_level: Option<String>,
    pub steps: Vec<&'static str>,
}

/// Construction: initialise Cycles paths from the plugin resource path,
/// then enable logging only when the env setting asks for it.
pub fn plugin_init(resource_path: &str, logging: bool, logging_level: &str) -> PluginInit {
    let mut init = PluginInit {
        root_path: absolute_path(resource_path),
        logging_enabled: logging,
        log_level: None,
        steps: vec!["path_init"],
    };
    if logging {
        init.log_level = Some(logging_level.to_string());
        init.steps.push("log_level_set");
    }
    init
}
fn absolute_path(p: &str) -> String {
    if p.starts_with('/') { p.to_string() } else { format!("/{p}") }
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesPlugin {
    pub init: PluginInit,
    pub live_delegates: Vec<u64>,
    next_id: u64,
}
impl HdCyclesPlugin {
    pub fn new(resource_path: &str, logging: bool, logging_level: &str) -> Self {
        Self { init: plugin_init(resource_path, logging, logging_level),
               live_delegates: Vec::new(), next_id: 1 }
    }
    /// Both IsSupported overloads unconditionally report support.
    pub fn is_supported(&self) -> bool { true }
    pub fn is_supported_gpu(&self, _gpu_enabled: bool) -> bool { true }
    pub fn create_render_delegate(&mut self) -> u64 {
        self.create_render_delegate_with_settings(&[])
    }
    pub fn create_render_delegate_with_settings(
        &mut self, _settings: &[(String, String)]) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.live_delegates.push(id);
        id
    }
    pub fn delete_render_delegate(&mut self, id: u64) {
        self.live_delegates.retain(|&d| d != id);
    }
}

/// Type registration performed at load time.
pub const REGISTRATION: &str = "HdRendererPluginRegistry::Define<HdCyclesPlugin>";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_and_delegate_lifecycle() {
        let mut p = HdCyclesPlugin::new("plugins/cycles", false, DEFAULT_LOGGING_LEVEL);
        assert_eq!(p.init.root_path, "/plugins/cycles");
        assert!(p.init.log_level.is_none());
        assert!(p.is_supported() && p.is_supported_gpu(false));
        let a = p.create_render_delegate();
        let b = p.create_render_delegate_with_settings(&[]);
        p.delete_render_delegate(a);
        assert_eq!(p.live_delegates, [b]);
        let logged = HdCyclesPlugin::new("/x", true, "debug");
        assert_eq!(logged.init.log_level.as_deref(), Some("debug"));
    }
}
