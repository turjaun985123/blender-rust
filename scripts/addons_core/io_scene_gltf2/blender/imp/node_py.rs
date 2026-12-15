//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! VNode to Blender object creation.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/node.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 383;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy object/armature/bone creation omitted (vnode dispatch, object-kind selection, parenting, collection linking, morph and skinning decisions modelled over plain data)";

pub const HOOK_NODE_BEFORE: &str = "gather_import_node_before_hook";
pub const HOOK_NODE_AFTER: &str = "gather_import_node_after_hook";
pub const HOOK_CAMERA_AFTER: &str = "gather_import_camera_after_hook";
pub const HOOK_LIGHT_AFTER: &str = "gather_import_light_after_hook";
pub const INVALID_MESH_NAME: &str = "Invalid Mesh Index";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VNodeKind { Object, Bone, DummyRoot, Inst }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateAction { Object, BonesWithArmature, Skip, DummyRoot }
pub fn create_action(kind: VNodeKind) -> CreateAction {
    match kind {
        VNodeKind::Object | VNodeKind::Inst => CreateAction::Object,
        VNodeKind::Bone => CreateAction::Skip, // created with the armature
        VNodeKind::DummyRoot => CreateAction::DummyRoot,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectKind { Mesh, Camera, Light, Armature, Empty }

/// Priority: mesh (incl. GPU-instanced), camera, light, armature, empty.
pub fn object_kind(kind: VNodeKind, mesh_node: bool, inst_mesh: bool,
                   camera_node: bool, light_node: bool, is_arma: bool) -> ObjectKind {
    if mesh_node || (kind == VNodeKind::Inst && inst_mesh) { ObjectKind::Mesh }
    else if camera_node { ObjectKind::Camera }
    else if light_node { ObjectKind::Light }
    else if is_arma { ObjectKind::Armature }
    else { ObjectKind::Empty }
}

/// Empty display size: 0.4 * smallest distance to self/children
/// translations, floored at 0.001 (default 1 before the floor).
pub fn calc_empty_display_size(translation_lengths: &[f64]) -> f64 {
    let min = translation_lengths.iter().map(|d| d * 0.4)
        .fold(f64::INFINITY, f64::min);
    let min = if min.is_finite() { min } else { 1.0 };
    min.max(0.001)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParentKind { None, Object, Bone }
/// Bone-parented objects shift back by the bone length along local Y
/// (from tip to root).
pub fn bone_parent_offset(parent: ParentKind, bone_length: f64) -> [f64; 3] {
    match parent {
        ParentKind::Bone => [0.0, -bone_length, 0.0],
        _ => [0.0, 0.0, 0.0],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionTarget { Orphan, SceneCollection, BlenderSceneCollection, ActiveCollection }
/// Where an object is linked for one of its scenes.
pub fn collection_target(scene_count: usize, scene_as_collection: bool,
                         total_scenes: usize, is_default_scene: bool)
    -> CollectionTarget {
    if scene_count == 0 { return CollectionTarget::Orphan; }
    if scene_as_collection { CollectionTarget::SceneCollection }
    else if total_scenes == 1 { CollectionTarget::BlenderSceneCollection }
    else if is_default_scene { CollectionTarget::ActiveCollection }
    else { CollectionTarget::BlenderSceneCollection }
}

/// Visibility is applied at creation except for cameras (never) and
/// armatures (after bones exist).
pub fn apply_visibility_now(has_camera: bool, is_arma: bool) -> bool {
    !has_camera && !is_arma
}

/// Point-cloud detection: opt-in POINTS primitives, or all primitives
/// carrying KHR_gaussian_splatting.
pub fn is_point_cloud(import_point_as_pointcloud: bool, prim_modes: &[Option<i64>],
                      prim_gaussian: &[bool]) -> bool {
    if import_point_as_pointcloud {
        prim_modes.iter().all(|m| *m == Some(0))
    } else {
        !prim_gaussian.is_empty() && prim_gaussian.iter().all(|g| *g)
    }
}

/// Mesh cache key: skin alone without shape keys; skin + morph weights
/// with them; no caching when weights are animated.
#[derive(Debug, Clone, PartialEq)]
pub enum MeshCacheKey {
    Skin(Option<usize>),
    SkinWeights(Option<usize>, Vec<f32>),
    NoCache,
}
pub fn mesh_cache_key(has_shapekeys: bool, skin: Option<usize>,
                      weights: Option<&[f32]>, weight_animated: bool) -> MeshCacheKey {
    if !has_shapekeys {
        MeshCacheKey::Skin(skin)
    } else if weight_animated {
        MeshCacheKey::NoCache
    } else {
        MeshCacheKey::SkinWeights(skin, weights.unwrap_or(&[]).to_vec())
    }
}

/// Morph weights to apply: node weights, else mesh weights, else none;
/// slider ranges expand to include each weight.
pub fn morph_weight_plan(node_weights: Option<&[f32]>, mesh_weights: Option<&[f32]>,
                         shapekey_names: &[Option<String>],
                         slider_ranges: &[(f32, f32)])
    -> Vec<(String, f32, f32, f32)> {
    let weights = node_weights.or(mesh_weights).unwrap_or(&[]);
    weights.iter().enumerate().filter_map(|(i, &w)| {
        let name = shapekey_names.get(i)?.as_ref()?;
        let (mut lo, mut hi) = slider_ranges.get(i).copied().unwrap_or((0.0, 1.0));
        if w < lo { lo = w; }
        if w > hi { hi = w; }
        Some((name.clone(), w, lo, hi))
    }).collect()
}

/// Depth-first bone collection under an armature (bones only; the walk
/// stops descending through non-bone children, as in the original).
pub fn collect_bones(children: &[Vec<usize>], kinds: &[VNodeKind],
                     arma_children: &[usize]) -> Vec<usize> {
    fn visit(id: usize, children: &[Vec<usize>], kinds: &[VNodeKind], out: &mut Vec<usize>) {
        if kinds.get(id) != Some(&VNodeKind::Bone) { return; }
        out.push(id);
        for &child in children.get(id).map(|v| &v[..]).unwrap_or(&[]) {
            visit(child, children, kinds, out);
        }
    }
    let mut out = Vec::new();
    for &child in arma_children { visit(child, children, kinds, &mut out); }
    out
}

/// Edit-bone length: divided by the armature's max scale component
/// under the BLENDER bone heuristic.
pub fn edit_bone_length(bone_length: f64, blender_heuristic: bool,
                        arma_scale: [f64; 3]) -> f64 {
    if blender_heuristic {
        bone_length / arma_scale.iter().copied().fold(f64::MIN, f64::max)
    } else { bone_length }
}

/// Custom bone-shape scale: 5% of the armature's smallest unscaled
/// dimension, times the user factor, uniform on all axes.
pub fn bone_shape_scale(dimensions: [f64; 3], scale: [f64; 3], factor: f64) -> f64 {
    let min_dim = (0..3).map(|i| dimensions[i] / scale[i])
        .fold(f64::INFINITY, f64::min);
    min_dim * 0.05 * factor
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_size_floor() {
        assert_eq!(calc_empty_display_size(&[10.0, 1.0]), 0.4);
        assert_eq!(calc_empty_display_size(&[0.0]), 0.001);
        assert_eq!(calc_empty_display_size(&[]), 1.0);
    }
    #[test]
    fn point_cloud_rules() {
        assert!(is_point_cloud(true, &[Some(0), Some(0)], &[false, false]));
        assert!(!is_point_cloud(true, &[Some(0), Some(4)], &[false, false]));
        assert!(is_point_cloud(false, &[Some(0)], &[true]));
        assert!(!is_point_cloud(false, &[Some(0)], &[false]));
    }
    #[test]
    fn cache_key_rules() {
        assert_eq!(mesh_cache_key(false, Some(1), None, false), MeshCacheKey::Skin(Some(1)));
        assert_eq!(mesh_cache_key(true, Some(1), Some(&[0.5]), true), MeshCacheKey::NoCache);
    }
}
