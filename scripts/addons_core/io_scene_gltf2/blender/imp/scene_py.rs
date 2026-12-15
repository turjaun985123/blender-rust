//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Scene creation: vnodes, nodes, animations, selection.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/scene.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 133;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy scene/collection/object selection omitted (creation order, animation restore and active-object selection modelled over plain data)";

pub const HOOK_BEFORE: &str = "gather_import_scene_before_hook";
pub const HOOK_AFTER_NODES: &str = "gather_import_scene_after_nodes_hook";
pub const HOOK_AFTER_ANIMATION: &str = "gather_import_scene_after_animation_hook";
pub const HOOK_ANIMATIONS: &str = "gather_import_animations";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SceneStep {
    BeforeHook, ComputeVNodes, CreateRootVNode, AfterNodesHook,
    CreateAnimations, AfterAnimationHook, EnsureObjectMode,
    SelectImported, SetActive, ExcludeNonDefaultCollections,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SceneOptions {
    pub has_default_scene: bool,
    pub import_scene_extras: bool,
    pub select_created_objects: bool,
    pub scene_as_collection: bool,
}

pub fn scene_plan(opts: SceneOptions) -> Vec<SceneStep> {
    let mut steps = Vec::new();
    if opts.has_default_scene { steps.push(SceneStep::BeforeHook); }
    steps.push(SceneStep::ComputeVNodes);
    steps.push(SceneStep::CreateRootVNode);
    steps.push(SceneStep::AfterNodesHook);
    steps.push(SceneStep::CreateAnimations);
    steps.push(SceneStep::AfterAnimationHook);
    steps.push(SceneStep::EnsureObjectMode);
    if opts.select_created_objects && opts.scene_as_collection {
        steps.push(SceneStep::SelectImported);
        steps.push(SceneStep::SetActive);
    }
    if opts.scene_as_collection && opts.has_default_scene {
        steps.push(SceneStep::ExcludeNonDefaultCollections);
    }
    steps
}

/// Animation creation order: reversed, so the first animation's NLA
/// tracks end up on top; then the first animation is restored.
pub fn animation_creation_order(count: usize) -> Vec<usize> {
    (0..count).rev().collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VNodeKind { Object, Bone, DummyRoot, Inst }

/// First root object of the default scene, else of the first scene with
/// nodes, else the dummy root's first child; bones resolve to armature.
/// `scene_roots` holds each scene's first node id (vnode index) if any.
pub fn pick_active_vnode(default_scene: Option<usize>,
                         scene_roots: &[Option<usize>],
                         root_children: &[usize],
                         kinds: &[VNodeKind],
                         bone_armas: &[Option<usize>]) -> Option<usize> {
    let mut pick = None;
    if let Some(scene) = default_scene {
        pick = scene_roots.get(scene).copied().flatten();
    }
    if pick.is_none() {
        pick = scene_roots.iter().copied().flatten().next();
    }
    if pick.is_none() {
        pick = root_children.first().copied();
    }
    let pick = pick?;
    if kinds.get(pick) == Some(&VNodeKind::Bone) {
        bone_armas.get(pick).copied().flatten().or(Some(pick))
    } else {
        Some(pick)
    }
}

/// Only Object vnodes are selected after import.
pub fn selectable_vnodes(kinds: &[VNodeKind]) -> Vec<usize> {
    kinds.iter().enumerate()
        .filter(|(_, k)| **k == VNodeKind::Object)
        .map(|(i, _)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reversed_animation_order() {
        assert_eq!(animation_creation_order(3), vec![2, 1, 0]);
        assert!(animation_creation_order(0).is_empty());
    }
    #[test]
    fn active_pick_fallbacks() {
        let kinds = [VNodeKind::Object, VNodeKind::Bone];
        let armas = [None, Some(0)];
        assert_eq!(pick_active_vnode(Some(1), &[Some(0), None], &[1], &kinds, &armas), Some(0));
        assert_eq!(pick_active_vnode(None, &[None], &[1], &kinds, &armas), Some(0));
        assert_eq!(pick_active_vnode(None, &[], &[], &kinds, &armas), None);
    }
}
