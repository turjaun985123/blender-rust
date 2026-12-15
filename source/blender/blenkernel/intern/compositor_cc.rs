//! Rust port of upstream `compositor.cc` (Blender, GPL-2.0-or-later).
//! Scene compositor effects: an ordered effect list per scene (one active),
//! a frame cache with a memory limit and distance-based eviction, used-pass
//! discovery over node trees, viewport/viewer visibility queries, depsgraph
//! relation derivation and viewer compute-context chain construction.
//! Self-contained data model: images are sized buffers, node trees are
//! plain node lists, IDs are `u64` session uids.
//! Named omissions: blend-file IO, RNA property ancestor search, animation
//! path fixing on rename (old/new names are returned for the caller),
//! node-group interface syncing into IDProperties, real depsgraph wiring
//! (relations are returned as data).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/compositor.cc";
pub const ORIGINAL_LINES: u32 = 936;
pub const STATUS: &str = "written-partial";

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Mutex;

pub const PASS_COMBINED: &str = "Combined";
pub const PASS_CRYPTOMATTE_OBJECT: &str = "CryptoObject";
pub const PASS_CRYPTOMATTE_ASSET: &str = "CryptoAsset";
pub const PASS_CRYPTOMATTE_MATERIAL: &str = "CryptoMaterial";

/* ------------------------------------------------------------------ */
/* Frame cache                                                         */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug, PartialEq)]
pub struct ImageBuffer {
    pub width: u32,
    pub height: u32,
    pub channels: u32,
    pub bytes_per_channel: u32,
}

impl ImageBuffer {
    pub fn size_in_memory(&self) -> i64 {
        self.width as i64
            * self.height as i64
            * self.channels as i64
            * self.bytes_per_channel as i64
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameKey {
    pub frame_number: i32,
    pub view_identifier: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameRange {
    pub start: i32,
    pub end: i32,
}

/// Thread-safe frame cache (`Cache` upstream, mutex included).
pub struct Cache {
    frames: Mutex<HashMap<FrameKey, ImageBuffer>>,
    /// Memory limit in megabytes, like the user preference upstream.
    pub memcache_limit_mb: usize,
}

impl Cache {
    pub fn new(memcache_limit_mb: usize) -> Self {
        Self { frames: Mutex::new(HashMap::new()), memcache_limit_mb }
    }

    pub fn get_frame(&self, frame_number: i32, view_identifier: i32) -> Option<ImageBuffer> {
        self.frames
            .lock()
            .unwrap()
            .get(&FrameKey { frame_number, view_identifier })
            .cloned()
    }

    pub fn add_frame(&self, frame_number: i32, view_identifier: i32, image: ImageBuffer) {
        let mut frames = self.frames.lock().unwrap();
        let cache_limit = (self.memcache_limit_mb as i64) * 1024 * 1024;
        let image_size = image.size_in_memory();
        // Evict until the new frame fits; usually one out, one in.
        while !frames.is_empty() && Self::size_of(&frames) + image_size > cache_limit {
            Self::evict(&mut frames, frame_number);
        }
        frames.insert(FrameKey { frame_number, view_identifier }, image);
    }

    pub fn clear_frames(&self) {
        self.frames.lock().unwrap().clear();
    }

    pub fn size(&self) -> i64 {
        Self::size_of(&self.frames.lock().unwrap())
    }

    fn size_of(frames: &HashMap<FrameKey, ImageBuffer>) -> i64 {
        frames.values().map(ImageBuffer::size_in_memory).sum()
    }

    /// Contiguous ranges of cached frame numbers, sorted.
    pub fn compute_frame_ranges(&self) -> Vec<FrameRange> {
        let frames = self.frames.lock().unwrap();
        let numbers: BTreeSet<i32> = frames.keys().map(|k| k.frame_number).collect();
        let mut ranges: Vec<FrameRange> = Vec::new();
        for frame in numbers {
            match ranges.last_mut() {
                Some(last) if frame - last.end <= 1 => last.end = frame,
                _ => ranges.push(FrameRange { start: frame, end: frame }),
            }
        }
        ranges
    }

    /// Evict the frame furthest behind the current one; if none is behind,
    /// the furthest ahead.
    fn evict(frames: &mut HashMap<FrameKey, ImageBuffer>, current_frame: i32) {
        let Some(min_key) = frames.keys().min_by_key(|k| k.frame_number).copied() else {
            return;
        };
        let max_key = frames.keys().max_by_key(|k| k.frame_number).copied().unwrap();
        if min_key.frame_number < current_frame {
            frames.remove(&min_key);
        } else {
            frames.remove(&max_key);
        }
    }

    pub fn evict_frame(&self, current_frame_number: i32) {
        Self::evict(&mut self.frames.lock().unwrap(), current_frame_number);
    }
}

/* ------------------------------------------------------------------ */
/* Scene compositor effects                                            */
/* ------------------------------------------------------------------ */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionMode {
    Render,
    Preview,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EffectFlags {
    pub is_active: bool,
    pub enable_for_render: bool,
    pub enable_for_preview: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SceneCompositorEffect {
    pub name: String,
    pub flags: EffectFlags,
    /// Node-group ID; `None` or `missing` disables the effect.
    pub node_group: Option<u64>,
    pub node_group_missing: bool,
    /// System properties as (name, referenced ID) pairs.
    pub system_properties: Vec<(String, Option<u64>)>,
}

impl SceneCompositorEffect {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            flags: EffectFlags {
                is_active: false,
                enable_for_render: true,
                enable_for_preview: true,
            },
            node_group: None,
            node_group_missing: false,
            system_properties: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    /// `R_DOCOMP`: compositing enabled for render.
    pub do_compositing: bool,
    pub effects: Vec<SceneCompositorEffect>,
}

impl Scene {
    pub fn is_enabled(&self, mode: ExecutionMode) -> bool {
        if mode == ExecutionMode::Render && !self.do_compositing {
            return false;
        }
        self.effects.iter().any(|e| is_effect_enabled(e, mode))
    }

    pub fn get_effect(&self, name: &str) -> Option<&SceneCompositorEffect> {
        self.effects.iter().find(|e| e.name == name)
    }

    pub fn get_active_effect(&self) -> Option<&SceneCompositorEffect> {
        self.effects.iter().find(|e| e.flags.is_active)
    }

    pub fn set_active_effect(&mut self, index: usize) {
        for (i, effect) in self.effects.iter_mut().enumerate() {
            effect.flags.is_active = i == index;
        }
    }

    /// Rename with uniquification (`Name`, `Name.001`, ...); returns
    /// (old, new) so the caller can fix animation paths.
    pub fn rename_effect(&mut self, index: usize, new_name: &str) -> (String, String) {
        let old_name = self.effects[index].name.clone();
        let base = if new_name.is_empty() { "Scene Effect" } else { new_name };
        let mut candidate = base.to_string();
        let mut suffix = 1;
        while self
            .effects
            .iter()
            .enumerate()
            .any(|(i, e)| i != index && e.name == candidate)
        {
            candidate = format!("{base}.{suffix:03}");
            suffix += 1;
        }
        self.effects[index].name = candidate.clone();
        (old_name, candidate)
    }

    /// Append a new effect and make it active; returns its index.
    pub fn new_effect(&mut self, name: &str) -> usize {
        self.effects.push(SceneCompositorEffect::new(name));
        let index = self.effects.len() - 1;
        self.rename_effect(index, name);
        self.set_active_effect(index);
        index
    }

    pub fn duplicate_effect(&mut self, source_index: usize) -> usize {
        let copy = self.effects[source_index].clone();
        let name = copy.name.clone();
        self.effects.push(copy);
        let index = self.effects.len() - 1;
        self.rename_effect(index, &name);
        self.set_active_effect(index);
        index
    }

    /// Remove an effect; if it was active, the first remaining effect
    /// becomes active.
    pub fn remove_effect(&mut self, index: usize) -> SceneCompositorEffect {
        let removed = self.effects.remove(index);
        if removed.flags.is_active && !self.effects.is_empty() {
            self.set_active_effect(0);
        }
        removed
    }

    pub fn copy_effects_from(&mut self, source: &Scene) {
        self.effects = source.effects.clone();
    }

    pub fn clear_effects(&mut self) {
        while !self.effects.is_empty() {
            let last = self.effects.len() - 1;
            self.remove_effect(last);
        }
    }

    /// Every ID referenced by effects (node groups + property IDs).
    pub fn for_each_id_in_effects(&self) -> Vec<u64> {
        let mut ids = Vec::new();
        for effect in &self.effects {
            if let Some(id) = effect.node_group {
                ids.push(id);
            }
            for (_, id) in &effect.system_properties {
                if let Some(id) = id {
                    ids.push(*id);
                }
            }
        }
        ids
    }

    /// Find the effect owning a system property by name.
    pub fn get_effect_from_property(&self, property_name: &str) -> Option<&SceneCompositorEffect> {
        self.effects
            .iter()
            .find(|e| e.system_properties.iter().any(|(n, _)| n == property_name))
    }
}

pub fn is_effect_enabled(effect: &SceneCompositorEffect, mode: ExecutionMode) -> bool {
    if effect.node_group.is_none() || effect.node_group_missing {
        return false;
    }
    match mode {
        ExecutionMode::Render => effect.flags.enable_for_render,
        ExecutionMode::Preview => effect.flags.enable_for_preview,
    }
}

/* ------------------------------------------------------------------ */
/* Used passes                                                         */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug, PartialEq)]
pub enum NodeKind {
    Group { tree: usize },
    RenderLayers { outputs: Vec<(String, bool)> }, // (identifier, linked)
    GroupInput { output_count: usize, first_linked: bool },
    Cryptomatte {
        source_is_render: bool,
        layer_name: String,
        scene_layers: Vec<String>,
    },
    Other,
}

#[derive(Clone, Debug, Default)]
pub struct NodeTree {
    pub nodes: Vec<Node>,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub muted: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ViewLayer {
    pub name: String,
    pub cryptomatte_object: bool,
    pub cryptomatte_asset: bool,
    pub cryptomatte_material: bool,
    pub cryptomatte_levels: i32,
}

fn add_passes_render_layer(outputs: &[(String, bool)], used: &mut BTreeSet<String>) {
    for (identifier, linked) in outputs {
        if !linked {
            continue;
        }
        // Image/Alpha are aliases of the combined pass.
        if identifier == "Image" || identifier == "Alpha" {
            used.insert(PASS_COMBINED.to_string());
        } else {
            used.insert(identifier.clone());
        }
    }
}

fn add_passes_group_input(output_count: usize, first_linked: bool, used: &mut BTreeSet<String>) {
    if output_count <= 1 || !first_linked {
        return;
    }
    used.insert(PASS_COMBINED.to_string());
}

fn add_passes_cryptomatte(
    source_is_render: bool,
    layer_name: &str,
    scene_layers: &[String],
    view_layer: &ViewLayer,
    used: &mut BTreeSet<String>,
) {
    if !source_is_render || scene_layers.is_empty() {
        return;
    }
    let layer = if scene_layers.iter().any(|l| l == layer_name) {
        layer_name
    } else {
        &scene_layers[0]
    };
    if !layer.starts_with(&view_layer.name) {
        return;
    }
    let type_name = if layer.ends_with(PASS_CRYPTOMATTE_OBJECT) && view_layer.cryptomatte_object {
        Some(PASS_CRYPTOMATTE_OBJECT)
    } else if layer.ends_with(PASS_CRYPTOMATTE_ASSET) && view_layer.cryptomatte_asset {
        Some(PASS_CRYPTOMATTE_ASSET)
    } else if layer.ends_with(PASS_CRYPTOMATTE_MATERIAL) && view_layer.cryptomatte_material {
        Some(PASS_CRYPTOMATTE_MATERIAL)
    } else {
        None
    };
    let Some(type_name) = type_name else { return };
    // Each layer stores two ranks, so ceiling division by two.
    let count = (view_layer.cryptomatte_levels as f32 / 2.0).ceil() as i32;
    for i in 0..count.max(0) {
        used.insert(format!("{type_name}{i:02}"));
    }
}

fn add_used_passes_recursive(
    trees: &[NodeTree],
    tree_index: usize,
    view_layer: &ViewLayer,
    is_root_of_first_effect: bool,
    searched: &mut HashSet<usize>,
    used: &mut BTreeSet<String>,
) {
    let Some(tree) = trees.get(tree_index) else { return };
    for node in &tree.nodes {
        if node.muted {
            continue;
        }
        match &node.kind {
            NodeKind::Group { tree } => {
                if searched.insert(*tree) {
                    add_used_passes_recursive(trees, *tree, view_layer, false, searched, used);
                }
            }
            NodeKind::RenderLayers { outputs } => add_passes_render_layer(outputs, used),
            NodeKind::GroupInput { output_count, first_linked } => {
                if is_root_of_first_effect {
                    add_passes_group_input(*output_count, *first_linked, used);
                }
            }
            NodeKind::Cryptomatte { source_is_render, layer_name, scene_layers } => {
                add_passes_cryptomatte(
                    *source_is_render,
                    layer_name,
                    scene_layers,
                    view_layer,
                    used,
                );
            }
            NodeKind::Other => {}
        }
    }
}

/// Passes needed by all enabled effects. `effect_trees[i]` is the tree
/// index for effect `i`'s node group.
pub fn get_used_passes(
    scene: &Scene,
    effect_trees: &[Option<usize>],
    trees: &[NodeTree],
    view_layer: &ViewLayer,
    mode: ExecutionMode,
) -> BTreeSet<String> {
    let mut used = BTreeSet::new();
    let mut searched = HashSet::new();
    let mut is_first_effect = true;
    for (i, effect) in scene.effects.iter().enumerate() {
        if !is_effect_enabled(effect, mode) {
            continue;
        }
        if let Some(Some(tree)) = effect_trees.get(i) {
            add_used_passes_recursive(
                trees,
                *tree,
                view_layer,
                is_first_effect,
                &mut searched,
                &mut used,
            );
        }
        is_first_effect = false;
    }
    used
}

/* ------------------------------------------------------------------ */
/* Viewport / viewer queries                                           */
/* ------------------------------------------------------------------ */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadingType {
    Solid,
    Material,
    Texture,
    Rendered,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseCompositor {
    Disabled,
    Camera,
    Always,
}

pub fn is_viewport_compositor_enabled(
    shading: ShadingType,
    use_compositor: UseCompositor,
    perspective_is_camera: bool,
) -> bool {
    if use_compositor == UseCompositor::Disabled {
        return false;
    }
    if !matches!(shading, ShadingType::Material | ShadingType::Texture | ShadingType::Rendered) {
        return false;
    }
    if use_compositor == UseCompositor::Camera && !perspective_is_camera {
        return false;
    }
    true
}

#[derive(Clone, Debug, PartialEq)]
pub enum AreaSpace {
    View3d { shading: ShadingType, use_compositor: UseCompositor, camera_persp: bool },
    NodeEditor {
        tree_idname: String,
        is_scene_compositor: bool,
        backdrop: bool,
        show_previews: bool,
        has_tree: bool,
        active_viewer_matches_path: bool,
    },
    ImageEditor { image_is_compositor_viewer: bool },
    Other,
}

pub fn is_viewport_compositor_used(scene: &Scene, areas: &[AreaSpace]) -> bool {
    if !scene.is_enabled(ExecutionMode::Preview) {
        return false;
    }
    areas.iter().any(|area| match area {
        AreaSpace::View3d { shading, use_compositor, camera_persp } => {
            is_viewport_compositor_enabled(*shading, *use_compositor, *camera_persp)
        }
        _ => false,
    })
}

pub fn is_compositor_viewer_visible(area: &AreaSpace) -> bool {
    match area {
        AreaSpace::NodeEditor { tree_idname, is_scene_compositor, backdrop, .. } => {
            tree_idname == "CompositorNodeTree" && *is_scene_compositor && *backdrop
        }
        AreaSpace::ImageEditor { image_is_compositor_viewer } => *image_is_compositor_viewer,
        _ => false,
    }
}

pub fn are_compositor_node_previews_visible(area: &AreaSpace) -> bool {
    match area {
        AreaSpace::NodeEditor { tree_idname, show_previews, .. } => {
            tree_idname == "CompositorNodeTree" && *show_previews
        }
        _ => false,
    }
}

/// Index of the active compositor node editor: the focused one if it is a
/// compositor editor, else the first whose active viewer matches its path.
pub fn get_active_compositor_node_editor(
    areas: &[AreaSpace],
    focused: Option<usize>,
) -> Option<usize> {
    let is_compositor_editor = |area: &AreaSpace| {
        matches!(area, AreaSpace::NodeEditor { tree_idname, .. } if tree_idname == "CompositorNodeTree")
    };
    if let Some(i) = focused {
        if areas.get(i).is_some_and(is_compositor_editor) {
            return Some(i);
        }
    }
    areas.iter().position(|area| match area {
        AreaSpace::NodeEditor {
            tree_idname,
            has_tree,
            active_viewer_matches_path,
            ..
        } => {
            tree_idname == "CompositorNodeTree" && *has_tree && *active_viewer_matches_path
        }
        _ => false,
    })
}

/* ------------------------------------------------------------------ */
/* Depsgraph relations (as data)                                       */
/* ------------------------------------------------------------------ */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdKind {
    Object { is_camera: bool, is_armature: bool },
    Image,
    Texture,
    Font,
    Other,
}

#[derive(Clone, Debug, Default)]
pub struct EvalDependencies {
    /// (id, kind, needs transform, needs camera params, needs pose)
    pub ids: Vec<(u64, IdKind, bool, bool, bool)>,
    pub needs_active_camera: bool,
    pub needs_scene_render_params: bool,
    pub time_dependent: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    ObjectTransform(u64),
    CameraParameters(u64),
    ArmaturePose(u64),
    Image(u64),
    Texture(u64),
    Font(u64),
    ActiveCameraTransform,
    SceneParameters,
    TimeSource,
}

pub fn add_depsgraph_relations(
    deps: &EvalDependencies,
    property_ids: &[u64],
) -> Vec<Relation> {
    let mut relations = Vec::new();
    let mut seen: HashSet<u64> = HashSet::new();
    for &(id, kind, transform, camera_params, pose) in &deps.ids {
        seen.insert(id);
        match kind {
            IdKind::Object { is_camera, is_armature } => {
                if transform {
                    relations.push(Relation::ObjectTransform(id));
                }
                if is_camera && camera_params {
                    relations.push(Relation::CameraParameters(id));
                }
                if is_armature && pose {
                    relations.push(Relation::ArmaturePose(id));
                }
            }
            IdKind::Image => relations.push(Relation::Image(id)),
            IdKind::Texture => relations.push(Relation::Texture(id)),
            IdKind::Font => relations.push(Relation::Font(id)),
            IdKind::Other => {}
        }
    }
    // Property-referenced IDs get a generic full relation if not covered.
    for &id in property_ids {
        if seen.insert(id) {
            relations.push(Relation::Image(id));
        }
    }
    if deps.needs_active_camera {
        relations.push(Relation::ActiveCameraTransform);
    }
    if deps.needs_active_camera || deps.needs_scene_render_params {
        relations.push(Relation::SceneParameters);
    }
    if deps.time_dependent {
        relations.push(Relation::TimeSource);
    }
    relations
}

/* ------------------------------------------------------------------ */
/* Viewer compute context                                              */
/* ------------------------------------------------------------------ */

/// One step of the viewer compute-context chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewerContextStep {
    DataBlock(u64),
    SceneCompositorEffect(String),
    GroupNode(i32),
    RepeatZone { output_node_id: i32, inspection_index: i32 },
}

#[derive(Clone, Debug)]
pub struct ViewerNode {
    pub identifier: i32,
    pub is_viewer: bool,
    pub is_group: bool,
    pub muted: bool,
    pub do_output: bool,
    /// Child tree index for group nodes.
    pub child_tree: Option<usize>,
    pub child_missing: bool,
    /// Zone the node sits in: (output node id, inspection index) for a
    /// repeat zone; `in_closure_zone` marks unsupported closure viewers.
    pub repeat_zone: Option<(i32, i32)>,
    pub in_closure_zone: bool,
}

fn viewer_context_recursive(
    trees: &[NodeTreeViewer],
    tree_index: usize,
    instance_key: u64,
    active_key: u64,
    chain: &mut Vec<ViewerContextStep>,
) -> bool {
    let Some(tree) = trees.get(tree_index) else { return false };
    if instance_key == active_key {
        for node in &tree.nodes {
            if node.is_viewer && node.do_output && !node.muted {
                if node.in_closure_zone {
                    return false;
                }
                if let Some((output, inspection)) = node.repeat_zone {
                    chain.push(ViewerContextStep::RepeatZone {
                        output_node_id: output,
                        inspection_index: inspection,
                    });
                }
                return true;
            }
        }
        return false;
    }
    for node in &tree.nodes {
        if !node.is_group || node.muted || node.child_missing {
            continue;
        }
        let Some(child) = node.child_tree else { continue };
        if node.in_closure_zone {
            continue;
        }
        let mark = chain.len();
        if let Some((output, inspection)) = node.repeat_zone {
            chain.push(ViewerContextStep::RepeatZone {
                output_node_id: output,
                inspection_index: inspection,
            });
        }
        chain.push(ViewerContextStep::GroupNode(node.identifier));
        // Child instance key mixes parent key and node identifier.
        let child_key = instance_key
            .wrapping_mul(0x9e37_79b9_7f4a_7c15)
            .wrapping_add(node.identifier as i64 as u64);
        if viewer_context_recursive(trees, child, child_key, active_key, chain) {
            return true;
        }
        chain.truncate(mark);
    }
    false
}

#[derive(Clone, Debug, Default)]
pub struct NodeTreeViewer {
    pub nodes: Vec<ViewerNode>,
}

/// Compute-context chain of the active viewer, or `None` when there is no
/// enabled active effect / viewer. Instance keys are caller-computed with
/// the same mixing as `viewer_context_recursive`.
pub fn compute_viewer_compute_context(
    scene: &Scene,
    scene_id: u64,
    root_tree: usize,
    trees: &[NodeTreeViewer],
    active_viewer_key: u64,
) -> Option<Vec<ViewerContextStep>> {
    let effect = scene.get_active_effect()?;
    if !is_effect_enabled(effect, ExecutionMode::Preview) {
        return None;
    }
    let mut chain = vec![
        ViewerContextStep::DataBlock(scene_id),
        ViewerContextStep::SceneCompositorEffect(effect.name.clone()),
    ];
    if viewer_context_recursive(trees, root_tree, 0, active_viewer_key, &mut chain) {
        Some(chain)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn img(mb: u32) -> ImageBuffer {
        ImageBuffer { width: 1024, height: 1024, channels: 4, bytes_per_channel: mb }
    }

    #[test]
    fn cache_eviction_and_ranges() {
        let cache = Cache::new(16); // 16 MB; each frame below is 4 MB
        for frame in [1, 2, 3, 5] {
            cache.add_frame(frame, 0, img(1));
        }
        assert_eq!(
            cache.compute_frame_ranges(),
            vec![FrameRange { start: 1, end: 3 }, FrameRange { start: 5, end: 5 }]
        );
        // Adding frame 6 exceeds the limit: furthest behind (1) goes.
        cache.add_frame(6, 0, img(1));
        assert!(cache.get_frame(1, 0).is_none());
        assert!(cache.get_frame(6, 0).is_some());
        // Evicting relative to frame 0 removes the furthest ahead.
        cache.evict_frame(0);
        assert!(cache.get_frame(6, 0).is_none());
        cache.clear_frames();
        assert_eq!(cache.size(), 0);
    }

    #[test]
    fn effect_lifecycle() {
        let mut scene = Scene { do_compositing: true, ..Default::default() };
        let a = scene.new_effect("Glow");
        let b = scene.new_effect("Glow");
        assert_eq!(scene.effects[b].name, "Glow.001");
        assert_eq!(scene.get_active_effect().unwrap().name, "Glow.001");
        scene.effects[a].node_group = Some(10);
        scene.effects[b].node_group = Some(11);
        assert!(scene.is_enabled(ExecutionMode::Render));
        scene.do_compositing = false;
        assert!(!scene.is_enabled(ExecutionMode::Render));
        assert!(scene.is_enabled(ExecutionMode::Preview));
        let dup = scene.duplicate_effect(a);
        assert_eq!(scene.effects[dup].name, "Glow.002");
        scene.remove_effect(dup);
        // Removing the active effect activates the first remaining.
        assert_eq!(scene.get_active_effect().unwrap().name, "Glow");
        let (old, new) = scene.rename_effect(0, "Blur");
        assert_eq!((old.as_str(), new.as_str()), ("Glow", "Blur"));
    }

    #[test]
    fn used_passes_recursive() {
        let view_layer = ViewLayer {
            name: "ViewLayer".into(),
            cryptomatte_object: true,
            cryptomatte_levels: 3,
            ..Default::default()
        };
        let trees = vec![
            NodeTree {
                nodes: vec![
                    Node {
                        kind: NodeKind::GroupInput { output_count: 2, first_linked: true },
                        muted: false,
                    },
                    Node { kind: NodeKind::Group { tree: 1 }, muted: false },
                    Node { kind: NodeKind::Group { tree: 1 }, muted: false },
                ],
            },
            NodeTree {
                nodes: vec![
                    Node {
                        kind: NodeKind::RenderLayers {
                            outputs: vec![
                                ("Image".into(), true),
                                ("Depth".into(), true),
                                ("Normal".into(), false),
                            ],
                        },
                        muted: false,
                    },
                    Node {
                        kind: NodeKind::Cryptomatte {
                            source_is_render: true,
                            layer_name: "ViewLayer.CryptoObject".into(),
                            scene_layers: vec!["ViewLayer.CryptoObject".into()],
                        },
                        muted: false,
                    },
                    Node {
                        kind: NodeKind::RenderLayers {
                            outputs: vec![("Mist".into(), true)],
                        },
                        muted: true,
                    },
                ],
            },
        ];
        let mut scene = Scene::default();
        let e = scene.new_effect("Fx");
        scene.effects[e].node_group = Some(1);
        let used = get_used_passes(&scene, &[Some(0)], &trees, &view_layer, ExecutionMode::Preview);
        let expected: BTreeSet<String> = ["Combined", "CryptoObject00", "CryptoObject01", "Depth"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(used, expected);
    }

    #[test]
    fn viewport_queries() {
        assert!(is_viewport_compositor_enabled(
            ShadingType::Rendered,
            UseCompositor::Camera,
            true
        ));
        assert!(!is_viewport_compositor_enabled(
            ShadingType::Rendered,
            UseCompositor::Camera,
            false
        ));
        assert!(!is_viewport_compositor_enabled(
            ShadingType::Solid,
            UseCompositor::Always,
            true
        ));
        let editor = AreaSpace::NodeEditor {
            tree_idname: "CompositorNodeTree".into(),
            is_scene_compositor: true,
            backdrop: true,
            show_previews: true,
            has_tree: true,
            active_viewer_matches_path: true,
        };
        assert!(is_compositor_viewer_visible(&editor));
        assert!(are_compositor_node_previews_visible(&editor));
        assert_eq!(get_active_compositor_node_editor(&[AreaSpace::Other, editor], None), Some(1));
    }
}
