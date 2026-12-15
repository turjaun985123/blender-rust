//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Shared material helpers: extras gating and material name.
//! Modelled over plain data; `generate_extras` (custom-property
//! harvesting from a bpy datablock) is supplied by the caller.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/material/material_utils.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 15;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Extras category passed to `generate_extras` for materials.
pub const EXTRAS_CATEGORY: &str = "materials";

/// Minimal material view needed by these helpers.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialRef {
    pub name: String,
    pub extras: Option<Vec<(String, String)>>,
}

/// `gather_extras`: extras only when the export enables them.
pub fn gather_extras(
    material: &MaterialRef,
    gltf_extras_enabled: bool,
) -> Option<Vec<(String, String)>> {
    if gltf_extras_enabled {
        material.extras.clone()
    } else {
        None
    }
}

/// `gather_name`: the material name, verbatim.
pub fn gather_name(material: &MaterialRef) -> &str {
    &material.name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extras_gated_by_setting() {
        let m = MaterialRef {
            name: "Steel".into(),
            extras: Some(vec![("k".into(), "v".into())]),
        };
        assert!(gather_extras(&m, true).is_some());
        assert!(gather_extras(&m, false).is_none());
        assert_eq!(gather_name(&m), "Steel");
    }
}
