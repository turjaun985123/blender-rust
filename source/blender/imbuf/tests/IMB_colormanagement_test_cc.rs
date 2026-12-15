//! Rust equivalent of upstream `source/blender/imbuf/tests/IMB_colormanagement_test.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/tests/IMB_colormanagement_test.cc";
pub const ORIGINAL_LINES: u32 = 477;
pub const STATUS: &str = "written-partial: config files/env replaced by in-memory config registry";

use std::collections::HashMap;
#[derive(Clone, Debug, PartialEq)]
pub struct ColorSpaceEntry {
    pub name: String, pub interop_id: String, pub alternate_interop_id: String,
    pub primary: bool, pub inactive: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Config {
    pub active: Vec<ColorSpaceEntry>,
    pub inactive: Vec<ColorSpaceEntry>,
    pub retained: Vec<ColorSpaceEntry>,
    pub roles: HashMap<String, String>,
}
impl Config {
    pub fn num_active(&self) -> usize { self.active.len() }
    pub fn num_all(&self) -> usize { self.active.len() + self.inactive.len() }
    pub fn by_index(&self, index: usize) -> Option<&ColorSpaceEntry> {
        if index < self.active.len() { self.active.get(index) }
        else { self.inactive.get(index - self.active.len()) }
    }
    pub fn get_named(&self, name: &str) -> Option<&ColorSpaceEntry> {
        let resolved = self.roles.get(name).map(|s| s.as_str()).unwrap_or(name);
        self.active.iter().chain(&self.inactive).find(|e| e.name == resolved)
    }
    pub fn from_interop_id(&self, interop_id: &str) -> Option<&ColorSpaceEntry> {
        self.active.iter().chain(&self.inactive)
            .find(|e| e.interop_id == interop_id && e.primary)
            .or_else(|| self.active.iter().chain(&self.inactive)
                .find(|e| e.alternate_interop_id == interop_id && e.primary))
            .or_else(|| self.get_named(interop_id))
    }
    pub fn interop_id_index(&self, name: &str) -> i32 {
        match self.get_named(name) {
            Some(e) if !e.interop_id.is_empty() => {
                // Index among primary interop IDs.
                self.active.iter().chain(&self.inactive)
                    .filter(|x| x.primary && !x.interop_id.is_empty())
                    .position(|x| x.name == e.name)
                    .map(|i| i as i32).unwrap_or(-1)
            }
            _ => -1,
        }
    }
    /// Switch configs, retaining removed spaces for existing buffers.
    pub fn switch_to(&mut self, mut new_config: Config) {
        let mut retained: HashMap<String, ColorSpaceEntry> = HashMap::new();
        for e in self.active.drain(..).chain(self.inactive.drain(..))
            .chain(self.retained.drain(..)) {
            retained.entry(e.name.clone()).or_insert(e);
        }
        for entry in new_config.active.iter_mut().chain(new_config.inactive.iter_mut()) {
            if let Some(old) = retained.remove(&entry.name) {
                let inactive = entry.inactive;
                *entry = old;
                entry.inactive = inactive;
            }
        }
        new_config.retained = retained.into_values().collect();
        *self = new_config;
    }
}
/// Resolve stored (name, interop_id) settings against a config.
/// Returns (resolved name, interop_id to store).
pub fn resolve_stored(config: &Config, name: &str, interop_id: &str)
    -> (String, String)
{
    if !interop_id.is_empty() {
        if let Some(entry) = config.from_interop_id(interop_id) {
            // Keep the stored interop ID when it is the alternate form.
            let stored = if entry.alternate_interop_id == interop_id
                || entry.interop_id == interop_id {
                interop_id.to_string()
            } else { entry.interop_id.clone() };
            return (entry.name.clone(), stored);
        }
    }
    if let Some(entry) = config.get_named(name) {
        return (entry.name.clone(), entry.interop_id.clone());
    }
    (String::new(), String::new())
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigSource { Blender, Environment, Project }
/// Project-config resolution precedence (env overrides, fallback chain).
pub fn choose_config_source(
    project_config: Option<&str>, project_valid: bool,
    blender_ocio_env: Option<&str>, ocio_env: Option<&str>,
    env_valid: bool,
) -> (ConfigSource, Option<String>) {
    if let Some(path) = project_config {
        if project_valid {
            return (ConfigSource::Project, Some(path.to_string()));
        }
        // Broken project config falls back to Blender config.
        return (ConfigSource::Blender, None);
    }
    // BLENDER_OCIO replaces OCIO; empty BLENDER_OCIO hides OCIO.
    let env = match blender_ocio_env {
        Some("") => None,
        Some(v) => Some(v),
        None => ocio_env,
    };
    match env {
        Some(path) if env_valid => (ConfigSource::Environment, Some(path.to_string())),
        _ => (ConfigSource::Blender, None),
    }
}
pub fn expand_project_root(path: &str, project_root: &str) -> String {
    path.replace("{project_root}", project_root) }
#[cfg(test)]
mod tests { use super::*;
    fn entry(name: &str, interop: &str, alternate: &str) -> ColorSpaceEntry {
        ColorSpaceEntry { name: name.into(), interop_id: interop.into(),
            alternate_interop_id: alternate.into(), primary: true, inactive: false } }
    fn blender_config() -> Config {
        let mut c = Config::default();
        c.active = vec![
            entry("Linear Rec.709", "lin_rec709_scene", "lin_rec709_display"),
            entry("sRGB", "srgb_rec709_display", "srgb_rec709_scene"),
            entry("Non-Color", "data", ""),
            entry("ACEScg", "lin_ap1_scene", ""),
            entry("Rec.1886", "g24_rec709_display", ""),
        ];
        c.inactive = vec![ColorSpaceEntry {
            inactive: true, ..entry("ACES2065-1", "lin_ap0_scene", "") }];
        c.roles.insert("scene_linear".into(), "Linear Rec.709".into());
        c
    }
    #[test] fn pointers_survive_switch() {
        let mut c = blender_config();
        let byte_name = c.get_named("sRGB").unwrap().name.clone();
        for _ in 0..3 {
            c.switch_to(blender_config());
            assert_eq!(c.get_named(&byte_name).unwrap().name, "sRGB");
        }
    }
    #[test] fn removed_colorspace_is_retained() {
        let mut c = blender_config();
        let mut extra = blender_config();
        extra.active.push(entry("Extra", "extra_scene", ""));
        c.switch_to(extra);
        assert!(c.get_named("Extra").is_some());
        c.switch_to(blender_config());
        assert!(c.get_named("Extra").is_none());
        assert!(c.retained.iter().any(|e| e.name == "Extra"));
    }
    #[test] fn active_inactive_by_index() {
        let c = blender_config();
        assert!(c.num_all() > c.num_active());
        for i in 0..c.num_all() { assert!(c.by_index(i).is_some()); }
        assert!(c.by_index(c.num_all()).is_none());
    }
    #[test] fn interop_resolution() {
        let c = blender_config();
        assert_eq!(resolve_stored(&c, "sRGB", "lin_rec709_scene").0,
                   "Linear Rec.709");
        assert_eq!(resolve_stored(&c, "sRGB", "unknown_scene").0, "sRGB");
        assert_eq!(resolve_stored(&c, "Unknown", "unknown_scene").0, "");
        assert_eq!(resolve_stored(&c, "Raw", "data"),
                   ("Non-Color".into(), "data".into()));
        assert_eq!(resolve_stored(&c, "sRGB - Texture", "srgb_rec709_scene"),
                   ("sRGB".into(), "srgb_rec709_scene".into()));
        assert_eq!(c.from_interop_id("g24_rec709_display").unwrap().name, "Rec.1886");
        assert_eq!(c.interop_id_index("Unknown"), -1);
        assert_eq!(c.interop_id_index(""), -1);
        assert!(c.interop_id_index("Linear Rec.709") >= 0);
    }
    #[test] fn alternate_interop() {
        let c = blender_config();
        assert_eq!(c.get_named("sRGB").unwrap().alternate_interop_id,
                   "srgb_rec709_scene");
        assert_eq!(c.get_named("ACEScg").unwrap().alternate_interop_id, "");
    }
    #[test] fn project_config_precedence() {
        assert_eq!(choose_config_source(None, false, None, None, false).0,
                   ConfigSource::Blender);
        assert_eq!(choose_config_source(None, false, None, Some("/ocio"), true).0,
                   ConfigSource::Environment);
        assert_eq!(choose_config_source(None, false, Some(""), Some("/ocio"), true).0,
                   ConfigSource::Blender);
        assert_eq!(choose_config_source(None, false, None, Some("/bad"), false).0,
                   ConfigSource::Blender);
        assert_eq!(choose_config_source(Some("ocio://default"), true,
                                        None, None, false).0,
                   ConfigSource::Project);
        assert_eq!(choose_config_source(Some("{project_root}/missing"), false,
                                        None, None, false).0,
                   ConfigSource::Blender);
        assert_eq!(expand_project_root("{project_root}/color/config.ocio", "/proj"),
                   "/proj/color/config.ocio");
    }
}
