//! Hydra Storm render engine add-on entry point: `bl_info` as data and the
//! register/unregister ordering across the engine, properties and ui
//! sub-modules.
//! SPDX-License-Identifier: Apache-2.0
pub const ORIGINAL_PATH: &str = "scripts/addons_core/hydra_storm/__init__.py";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written-partial: bpy class registration execution is a caller responsibility; ordering and metadata are data/logic here";

pub struct BlInfo {
    pub name: &'static str, pub author: &'static str,
    pub version: (u32, u32, u32), pub blender: (u32, u32, u32),
    pub description: &'static str, pub tracker_url: &'static str,
    pub doc_url: &'static str, pub community: &'static str,
    pub downloads: &'static str, pub main_web: &'static str,
    pub support: &'static str, pub category: &'static str,
}
pub const BL_INFO: BlInfo = BlInfo {
    name: "Hydra Storm render engine",
    author: "Blender Foundation, AMD",
    version: (1, 0, 0), blender: (4, 0, 0),
    description: "USD's high performance rasterizing renderer",
    tracker_url: "", doc_url: "", community: "", downloads: "", main_web: "",
    support: "OFFICIAL", category: "Render",
};

/// Sub-modules imported by the package, in import order.
pub const SUBMODULES: &[&str] = &["engine", "properties", "ui"];

/// `register()` calls engine, then properties, then ui.
pub const REGISTER_ORDER: &[&str] = &["engine", "properties", "ui"];
/// `unregister()` unwinds in the exact reverse order.
pub const UNREGISTER_ORDER: &[&str] = &["ui", "properties", "engine"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registration {
    pub active: Vec<&'static str>,
}
impl Registration {
    pub fn register(&mut self) -> Vec<&'static str> {
        for m in REGISTER_ORDER { if !self.active.contains(m) { self.active.push(m); } }
        REGISTER_ORDER.to_vec()
    }
    pub fn unregister(&mut self) -> Vec<&'static str> {
        for m in UNREGISTER_ORDER { self.active.retain(|a| a != m); }
        UNREGISTER_ORDER.to_vec()
    }
    pub fn is_registered(&self) -> bool { self.active.len() == REGISTER_ORDER.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order_is_reversed_on_unregister() {
        let mut r = Registration::default();
        assert_eq!(r.register(), vec!["engine", "properties", "ui"]);
        assert!(r.is_registered());
        assert_eq!(r.unregister(), vec!["ui", "properties", "engine"]);
        assert!(r.active.is_empty());
        assert_eq!(BL_INFO.name, "Hydra Storm render engine");
    }
}
