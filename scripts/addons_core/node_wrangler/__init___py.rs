//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Node Wrangler add-on registration.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/__init__.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 64;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy property/registration calls omitted (bl_info, scene properties and register/unregister order modelled as data)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlInfo {
    pub name: &'static str,
    pub author: &'static str,
    pub version: (u32, u32, u32),
    pub blender: (u32, u32, u32),
    pub location: &'static str,
    pub description: &'static str,
    pub warning: &'static str,
    pub doc_url: &'static str,
    pub support: &'static str,
    pub category: &'static str,
}
pub const BL_INFO: BlInfo = BlInfo {
    name: "Node Wrangler",
    author: "Blender Foundation",
    version: (4, 1, 0),
    blender: (5, 0, 0),
    location: "Node Editor Toolbar or Shift-W",
    description: "Various tools to enhance and speed up node-based workflow",
    warning: "",
    doc_url: "{BLENDER_MANUAL_URL}/addons/node/node_wrangler.html",
    support: "OFFICIAL",
    category: "Node",
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenePropertyKind { String, Int }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneProperty {
    pub attribute: &'static str,
    pub kind: ScenePropertyKind,
    pub name: &'static str,
    pub default_string: &'static str,
    pub default_int: i64,
    pub description: &'static str,
}
/// Internal Scene properties used by lazy connect / busy drawing.
pub const SCENE_PROPERTIES: &[SceneProperty] = &[
    SceneProperty { attribute: "NWBusyDrawing", kind: ScenePropertyKind::String,
        name: "Busy Drawing!", default_string: "", default_int: 0,
        description: "An internal property used to store only the first mouse position" },
    SceneProperty { attribute: "NWLazySource", kind: ScenePropertyKind::String,
        name: "Lazy Source!", default_string: "x", default_int: 0,
        description: "An internal property used to store the first node in a Lazy Connect operation" },
    SceneProperty { attribute: "NWLazyTarget", kind: ScenePropertyKind::String,
        name: "Lazy Target!", default_string: "x", default_int: 0,
        description: "An internal property used to store the last node in a Lazy Connect operation" },
    SceneProperty { attribute: "NWSourceSocket", kind: ScenePropertyKind::Int,
        name: "Source Socket!", default_string: "", default_int: 0,
        description: "An internal property used to store the source socket in a Lazy Connect operation" },
];

pub const REGISTER_ORDER: &[&str] = &[
    "scene_properties", "operators", "interface", "preferences",
];
pub const UNREGISTER_ORDER: &[&str] = &[
    "preferences", "interface", "operators", "scene_properties",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_is_reversed() {
        let mut reversed = REGISTER_ORDER.to_vec();
        reversed.reverse();
        assert_eq!(reversed, UNREGISTER_ORDER);
        assert_eq!(BL_INFO.version, (4, 1, 0));
        assert_eq!(SCENE_PROPERTIES.len(), 4);
    }
}
