//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Viewport (non-node) material export: diffuse colour, metallic and
//! roughness straight off the material datablock.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/material/material_viewport.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Viewport properties of a Blender material.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewportMaterial {
    pub name: String,
    pub diffuse_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub extras: Option<Vec<(String, String)>>,
}

/// glTF material produced by the viewport path. Every field the
/// original leaves `None` is absent here by construction.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportedViewportMaterial {
    pub name: String,
    pub base_color_factor: [f32; 4],
    pub metallic_factor: f32,
    pub roughness_factor: f32,
    pub extras: Option<Vec<(String, String)>>,
    /// True when the caller must register this material in the
    /// KHR_animation_pointer extras table (extras + anim-pointer on).
    pub register_anim_pointer_extras: bool,
}

/// `export_viewport_material`.
pub fn export_viewport_material(
    material: &ViewportMaterial,
    gltf_extras: bool,
    gltf_export_anim_pointer: bool,
) -> ExportedViewportMaterial {
    ExportedViewportMaterial {
        name: material.name.clone(),
        base_color_factor: material.diffuse_color,
        metallic_factor: material.metallic,
        roughness_factor: material.roughness,
        extras: if gltf_extras { material.extras.clone() } else { None },
        register_anim_pointer_extras: gltf_extras && gltf_export_anim_pointer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_fields_copied() {
        let m = ViewportMaterial {
            name: "M".into(),
            diffuse_color: [0.8, 0.2, 0.1, 1.0],
            metallic: 0.9,
            roughness: 0.35,
            extras: None,
        };
        let out = export_viewport_material(&m, true, true);
        assert_eq!(out.base_color_factor, [0.8, 0.2, 0.1, 1.0]);
        assert!(out.register_anim_pointer_extras);
        assert!(!export_viewport_material(&m, true, false).register_anim_pointer_extras);
    }
}
