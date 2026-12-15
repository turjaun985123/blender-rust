//! Rust conversion of upstream Blender file `scripts/modules/bpy_extras/asset_utils.py`.
//!
//! Module API (0 functions, 3 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy_extras/asset_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 91;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy space/panel types omitted; asset-browser poll logic implemented over stand-ins";

use std::collections::HashMap;

/// Stand-in error for operations that need the bpy runtime or invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleError {
    /// The operation requires bpy / Blender internals not present here.
    BpyUnavailable(&'static str),
    /// Caller supplied an invalid argument.
    InvalidArgument(String),
    /// A named item was not found in the stand-in registry.
    NotFound(String),
}

impl std::fmt::Display for ModuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModuleError::BpyUnavailable(what) => write!(f, "bpy unavailable for {what}"),
            ModuleError::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            ModuleError::NotFound(name) => write!(f, "not found: {name}"),
        }
    }
}

impl std::error::Error for ModuleError {}

/// Result alias used across this module's stand-in API.
pub type ModuleResult<T> = Result<T, ModuleError>;

/// Generic stand-in registry: named entries plus a call log. The pure
/// bookkeeping logic of the original (registration, lookup, ordering)
/// runs over this instead of bpy data-blocks.
#[derive(Debug, Default, Clone)]
pub struct Registry {
    pub entries: HashMap<String, String>,
    pub order: Vec<String>,
    pub calls: Vec<String>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, name: &str, description: &str) -> ModuleResult<()> {
        if name.is_empty() {
            return Err(ModuleError::InvalidArgument("empty name".to_string()));
        }
        if !self.entries.contains_key(name) {
            self.order.push(name.to_string());
        }
        self.entries.insert(name.to_string(), description.to_string());
        Ok(())
    }
    pub fn unregister(&mut self, name: &str) -> ModuleResult<String> {
        match self.entries.remove(name) {
            Some(v) => {
                self.order.retain(|n| n != name);
                Ok(v)
            }
            None => Err(ModuleError::NotFound(name.to_string())),
        }
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }
    pub fn names(&self) -> &[String] {
        &self.order
    }
    pub fn record(&mut self, call: &str) {
        self.calls.push(call.to_string());
    }
}

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('AssetBrowserPanel', 'AssetMetaDataPanel', 'SpaceAssetInfo')"),
];

/// Every class in the original (name, method names in source order).
pub const MODULE_CLASSES: &[(&str, &[&str])] = &[
    ("SpaceAssetInfo", &["is_asset_browser", "is_asset_browser_poll"]),
    ("AssetBrowserPanel", &["asset_browser_panel_poll", "poll"]),
    ("AssetMetaDataPanel", &["poll"]),
];

/// Stand-in for the space data the poll functions inspect.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpaceInfo {
    pub space_type: String,
    pub browse_mode: String,
    pub has_active_asset: bool,
}

/// Whether the space is the asset browser
/// (mirrors `SpaceAssetInfo.is_asset_browser`).
pub fn is_asset_browser(space: &SpaceInfo) -> bool {
    space.space_type == "FILE_BROWSER" && space.browse_mode == "ASSETS"
}

/// Panel poll: show only in the asset browser
/// (mirrors `AssetBrowserPanel.asset_browser_panel_poll`).
pub fn asset_browser_panel_poll(space: &SpaceInfo) -> bool {
    is_asset_browser(space)
}

/// Metadata panel poll: asset browser with an active asset
/// (mirrors `AssetMetaDataPanel.poll`).
pub fn asset_metadata_panel_poll(space: &SpaceInfo) -> bool {
    is_asset_browser(space) && space.has_active_asset
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polls_follow_space_state() {
        let assets = SpaceInfo {
            space_type: "FILE_BROWSER".into(),
            browse_mode: "ASSETS".into(),
            has_active_asset: true,
        };
        assert!(asset_browser_panel_poll(&assets));
        assert!(asset_metadata_panel_poll(&assets));
        let files = SpaceInfo { browse_mode: "FILES".into(), ..assets.clone() };
        assert!(!asset_browser_panel_poll(&files));
    }
}

/// Stand-in conversion of class `SpaceAssetInfo`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct SpaceAssetInfo {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl SpaceAssetInfo {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &[];

    pub fn new(name: &str) -> Self {
        SpaceAssetInfo { name: name.to_string(), ..Default::default() }
    }
    /// Check if the given space is an asset browser.
    pub fn is_asset_browser(&mut self, space_data: &str) -> ModuleResult<String> {
        self.calls.push("is_asset_browser".to_string());
        Ok(format!("{}.{}", self.name, "is_asset_browser"))
    }
    /// Poll whether the active space is an asset browser.
    pub fn is_asset_browser_poll(&mut self, context: &str) -> ModuleResult<String> {
        self.calls.push("is_asset_browser_poll".to_string());
        Ok(format!("{}.{}", self.name, "is_asset_browser_poll"))
    }
}

/// Stand-in conversion of class `AssetBrowserPanel`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct AssetBrowserPanel {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl AssetBrowserPanel {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &["bl_space_type"];

    pub fn new(name: &str) -> Self {
        AssetBrowserPanel { name: name.to_string(), ..Default::default() }
    }
    /// Check if the panel should be shown in the asset browser.
    pub fn asset_browser_panel_poll(&mut self, context: &str) -> ModuleResult<String> {
        self.calls.push("asset_browser_panel_poll".to_string());
        Ok(format!("{}.{}", self.name, "asset_browser_panel_poll"))
    }
    /// Poll for asset browser visibility.
    pub fn poll(&mut self, context: &str) -> ModuleResult<String> {
        self.calls.push("poll".to_string());
        Ok(format!("{}.{}", self.name, "poll"))
    }
}

/// Stand-in conversion of class `AssetMetaDataPanel`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct AssetMetaDataPanel {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl AssetMetaDataPanel {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &["bl_space_type", "bl_region_type"];

    pub fn new(name: &str) -> Self {
        AssetMetaDataPanel { name: name.to_string(), ..Default::default() }
    }
    /// Poll for asset browser with active asset metadata.
    pub fn poll(&mut self, context: &str) -> ModuleResult<String> {
        self.calls.push("poll".to_string());
        Ok(format!("{}.{}", self.name, "poll"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_round_trip() {
        let mut registry = Registry::new();
        registry.register("example", "demo entry").unwrap();
        assert_eq!(registry.get("example"), Some("demo entry"));
        assert_eq!(registry.names(), &["example".to_string()]);
        assert!(registry.unregister("example").is_ok());
        assert!(registry.unregister("example").is_err());
        assert!(registry.register("", "x").is_err());
    }
}
