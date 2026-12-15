//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Animation dispatch: node/weight channels for every vnode, then KHR_animation_pointer targets.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/animation.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 246;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy action/NLA/scene-track mutation and BlenderNodeAnim/BlenderPointerAnim execution omitted (dispatch plan modelled over plain data)";

pub const HOOK_BEFORE: &str = "gather_import_animation_before_hook";
pub const HOOK_AFTER: &str = "gather_import_animation_after_hook";
pub const POINTER_EXTENSION: &str = "KHR_animation_pointer";
pub const SCENE_TRACKS_PROP: &str = "gltf2_animation_tracks";
pub const EXTRAS_ANIM_KEY: &str = "gltf_tmp_data_animations";

/// Material extension objects animated through the pointer extension, in
/// the order the original visits them.
pub const MATERIAL_EXT_ANIMATED: &[&str] = &[
    "KHR_materials_emissive_strength", "KHR_materials_iridescence",
    "KHR_materials_volume", "KHR_materials_ior",
    "KHR_materials_transmission", "KHR_materials_clearcoat",
    "KHR_materials_sheen", "KHR_materials_specular",
    "KHR_materials_anisotropy", "KHR_materials_dispersion",
];
/// (extension, texture key) pairs whose KHR_texture_transform may animate.
pub const MATERIAL_EXT_TEXTURES: &[(&str, &str)] = &[
    ("KHR_materials_volume", "thicknessTexture"),
    ("KHR_materials_transmission", "transmissionTexture"),
    ("KHR_materials_specular", "specularTexture"),
    ("KHR_materials_specular", "specularColorTexture"),
    ("KHR_materials_sheen", "sheenColorTexture"),
    ("KHR_materials_sheen", "sheenRoughnessTexture"),
    ("KHR_materials_clearcoat", "clearcoatTexture"),
    ("KHR_materials_clearcoat", "clearcoatRoughnessTexture"),
    ("KHR_materials_clearcoat", "clearcoatNormalTexture"),
    ("KHR_materials_anisotropy", "anisotropyTexture"),
    ("KHR_materials_iridescence", "iridescenceTexture"),
    ("KHR_materials_iridescence", "iridescenceThicknessTexture"),
];
/// Core material texture slots checked for animated texture transforms.
pub const MATERIAL_TEXTURE_SLOTS: &[&str] = &[
    "emissiveTexture", "normalTexture", "occlusionTexture",
    "baseColorTexture", "metallicRoughnessTexture",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerTargetKind { Camera, Light, Material, MaterialPbr, TexTransform, Ext, Extras }
impl PointerTargetKind {
    pub fn identifier(self) -> &'static str {
        match self {
            Self::Camera => "CAMERA", Self::Light => "LIGHT",
            Self::Material => "MATERIAL", Self::MaterialPbr => "MATERIAL_PBR",
            Self::TexTransform => "TEX_TRANSFORM", Self::Ext => "EXT",
            Self::Extras => "EXTRAS",
        }
    }
}

/// One unit of animation work for a single glTF animation index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnimStep {
    /// Integer vnodes get node TRS animation; every vnode gets weight anim.
    Node { vnode_id: i64 },
    Weight { vnode_id: String },
    Pointer { kind: PointerTargetKind, index: usize, name: Option<String>,
              is_unlit: bool, target_id_type: Option<&'static str> },
    /// Push (object, action, slot) triples onto locked/muted NLA tracks.
    StashAll,
    /// Register the track name on the scene, moved to the front (animations
    /// are created in reverse so NLA order ends up source order).
    RegisterSceneTrack,
}

#[derive(Debug, Clone, Default)]
pub struct MaterialAnimInfo {
    pub used_in_blender: bool,
    pub has_animations: bool,
    pub normal_texture_animated: bool,
    pub occlusion_texture_animated: bool,
    pub pbr_animated: bool,
    pub is_unlit: bool,
    /// Texture slots (from MATERIAL_TEXTURE_SLOTS) carrying an animated
    /// KHR_texture_transform.
    pub tex_transform_slots: Vec<&'static str>,
    /// (extension, texture key) from MATERIAL_EXT_TEXTURES with transform.
    pub ext_tex_transforms: Vec<(&'static str, &'static str)>,
    /// Extensions present, intersected with MATERIAL_EXT_ANIMATED by caller.
    pub extensions_present: Vec<&'static str>,
    pub extras_animated: bool,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct AnimDispatchInput {
    /// VNode ids in iteration order; `Some(i)` for glTF node ids.
    pub vnode_ids: Vec<Option<i64>>,
    pub vnode_keys: Vec<String>,
    pub pointer_extension_used: bool,
    pub camera_animated: Vec<bool>,
    pub light_animated: Vec<bool>,
    pub materials: Vec<MaterialAnimInfo>,
    pub node_extras_animated: Vec<bool>,
    pub mesh_extras_animated: Vec<bool>,
    pub light_extras_animated: Vec<bool>,
    pub camera_extras_animated: Vec<bool>,
}

/// Build the full dispatch plan for one animation, mirroring the original
/// visitation order exactly (it determines NLA/action creation order).
pub fn dispatch_plan(input: &AnimDispatchInput) -> Vec<AnimStep> {
    let mut steps = Vec::new();
    for (key, id) in input.vnode_keys.iter().zip(&input.vnode_ids) {
        if let Some(i) = id { steps.push(AnimStep::Node { vnode_id: *i }); }
        steps.push(AnimStep::Weight { vnode_id: key.clone() });
    }
    if input.pointer_extension_used {
        for (i, &animated) in input.camera_animated.iter().enumerate() {
            if animated { steps.push(ptr(PointerTargetKind::Camera, i, None, false, None)); }
        }
        for (i, &animated) in input.light_animated.iter().enumerate() {
            if animated { steps.push(ptr(PointerTargetKind::Light, i, None, false, None)); }
        }
        for (i, mat) in input.materials.iter().enumerate() {
            if !mat.used_in_blender { continue; }
            let name = mat.name.clone();
            if mat.has_animations {
                steps.push(ptr(PointerTargetKind::Material, i, name.clone(), false, None));
            }
            if mat.normal_texture_animated || mat.occlusion_texture_animated {
                // Each animated texture is a separate call in the original.
                if mat.normal_texture_animated {
                    steps.push(ptr(PointerTargetKind::MaterialPbr, i, name.clone(), false, None));
                }
                if mat.occlusion_texture_animated {
                    steps.push(ptr(PointerTargetKind::MaterialPbr, i, name.clone(), false, None));
                }
            }
            if mat.pbr_animated {
                steps.push(ptr(PointerTargetKind::MaterialPbr, i, name.clone(), mat.is_unlit, None));
            }
            for _slot in &mat.tex_transform_slots {
                steps.push(ptr(PointerTargetKind::TexTransform, i, name.clone(), mat.is_unlit, None));
            }
            for _pair in &mat.ext_tex_transforms {
                steps.push(ptr(PointerTargetKind::TexTransform, i, name.clone(), false, None));
            }
            for ext in MATERIAL_EXT_ANIMATED {
                if mat.extensions_present.contains(ext) {
                    steps.push(ptr(PointerTargetKind::Ext, i, name.clone(), false, None));
                }
            }
        }
        // Extras animation, in node/mesh/material/light/camera order.
        for (flags, id_type) in [
            (&input.node_extras_animated, "OBJECT"),
            (&input.mesh_extras_animated, "MESH"),
        ] {
            for (i, &animated) in flags.iter().enumerate() {
                if animated { steps.push(ptr(PointerTargetKind::Extras, i, None, false, Some(id_type))); }
            }
        }
        for (i, mat) in input.materials.iter().enumerate() {
            if mat.extras_animated {
                steps.push(ptr(PointerTargetKind::Extras, i, mat.name.clone(), false, Some("MATERIAL")));
            }
        }
        for (i, &animated) in input.light_extras_animated.iter().enumerate() {
            if animated { steps.push(ptr(PointerTargetKind::Extras, i, None, false, Some("LIGHT"))); }
        }
        for (i, &animated) in input.camera_extras_animated.iter().enumerate() {
            if animated { steps.push(ptr(PointerTargetKind::Extras, i, None, false, Some("CAMERA"))); }
        }
    }
    steps.push(AnimStep::StashAll);
    steps.push(AnimStep::RegisterSceneTrack);
    steps
}

fn ptr(kind: PointerTargetKind, index: usize, name: Option<String>,
       is_unlit: bool, target_id_type: Option<&'static str>) -> AnimStep {
    AnimStep::Pointer { kind, index, name, is_unlit, target_id_type }
}

/// Objects whose animation is restored for `restore_animation`: bone
/// vnodes resolve to their armature object, object vnodes to themselves,
/// everything else is skipped; shape keys are restored alongside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VNodeKind { Object, Bone, DummyRoot, Inst }
pub fn restore_targets(kinds: &[VNodeKind], bone_armas: &[Option<usize>]) -> Vec<usize> {
    kinds.iter().enumerate().filter_map(|(i, kind)| match kind {
        VNodeKind::Object => Some(i),
        VNodeKind::Bone => bone_armas.get(i).copied().flatten(),
        _ => None,
    }).collect()
}

/// Scene track registry: append if new, then move last to front.
pub fn register_track(tracks: &mut Vec<String>, track_name: &str) {
    if !tracks.iter().any(|t| t == track_name) {
        tracks.push(track_name.to_string());
    }
    if let Some(last) = tracks.pop() { tracks.insert(0, last); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn integer_vnodes_get_node_and_weight() {
        let input = AnimDispatchInput {
            vnode_ids: vec![Some(0), None],
            vnode_keys: vec!["0".into(), "root".into()],
            ..Default::default()
        };
        let plan = dispatch_plan(&input);
        assert_eq!(plan[0], AnimStep::Node { vnode_id: 0 });
        assert!(matches!(plan[1], AnimStep::Weight { .. }));
        assert!(matches!(plan[2], AnimStep::Weight { .. }));
        assert_eq!(plan.last(), Some(&AnimStep::RegisterSceneTrack));
    }
    #[test]
    fn unused_material_skipped() {
        let input = AnimDispatchInput {
            pointer_extension_used: true,
            materials: vec![MaterialAnimInfo { has_animations: true, ..Default::default() }],
            ..Default::default()
        };
        assert!(!dispatch_plan(&input).iter().any(|s| matches!(s, AnimStep::Pointer { .. })));
    }
    #[test]
    fn track_moves_to_front() {
        let mut t = vec!["a".to_string()];
        register_track(&mut t, "b");
        assert_eq!(t, vec!["b", "a"]);
    }
}
