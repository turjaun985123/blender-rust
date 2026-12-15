//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_compositor.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Scene compositor effects list, frame cache with ranges/eviction, and
//! viewport-compositor enablement queries.
//! Omissions: node-tree execution, depsgraph relations and GPU viewport
//! drawing; effects hold node-group names and used passes only.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_compositor.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 245;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionMode { FullFrame, Tiled }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameKey { pub frame: i32, pub view: u8 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameRange { pub start: i32, pub end: i32 }
impl FrameRange {
    pub fn contains(&self, frame: i32) -> bool { frame >= self.start && frame <= self.end }
    pub fn len(&self) -> i32 { (self.end - self.start + 1).max(0) }
    pub fn is_empty(&self) -> bool { self.end < self.start }
}

/// Cached compositor frames (`compositor::Cache`): bounded, evicting the
/// frame farthest from the most recently requested one.
#[derive(Clone, Debug)]
pub struct FrameCache<T> {
    frames: HashMap<FrameKey, T>,
    pub capacity: usize,
    last_requested: Option<FrameKey>,
}
impl<T> FrameCache<T> {
    pub fn new(capacity: usize) -> Self {
        Self { frames: HashMap::new(), capacity: capacity.max(1), last_requested: None }
    }
    pub fn size(&self) -> usize { self.frames.len() }
    pub fn is_enabled(&self) -> bool { self.capacity > 0 }
    pub fn get_frame(&mut self, key: FrameKey) -> Option<&T> {
        self.last_requested = Some(key);
        self.frames.get(&key)
    }
    pub fn add_frame(&mut self, key: FrameKey, value: T) {
        self.last_requested = Some(key);
        self.frames.insert(key, value);
        while self.frames.len() > self.capacity { self.evict_frame(); }
    }
    pub fn evict_frame(&mut self) -> Option<FrameKey> {
        let anchor = self.last_requested.map(|k| k.frame).unwrap_or(0);
        let victim = self.frames.keys()
            .max_by_key(|k| (k.frame - anchor).abs()).copied()?;
        self.frames.remove(&victim);
        Some(victim)
    }
    pub fn clear_frames(&mut self) { self.frames.clear(); }
    /// Contiguous cached ranges for one view (`compute_frame_ranges`).
    pub fn compute_frame_ranges(&self, view: u8) -> Vec<FrameRange> {
        let mut frames: Vec<i32> = self.frames.keys()
            .filter(|k| k.view == view).map(|k| k.frame).collect();
        frames.sort_unstable();
        let mut ranges: Vec<FrameRange> = Vec::new();
        for f in frames {
            match ranges.last_mut() {
                Some(r) if f == r.end + 1 => r.end = f,
                _ => ranges.push(FrameRange { start: f, end: f }),
            }
        }
        ranges
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneCompositorEffect {
    pub name: String,
    pub node_group: Option<String>,
    pub enabled: bool,
    pub used_passes: Vec<String>,
}

/// Ordered effect stack on a scene, one optionally active for editing.
#[derive(Clone, Debug, Default)]
pub struct CompositorEffects {
    pub effects: Vec<SceneCompositorEffect>,
    pub active_index: Option<usize>,
}
impl CompositorEffects {
    pub fn new_effect(&mut self, name: &str) -> usize {
        let unique = self.unique_name(name);
        self.effects.push(SceneCompositorEffect {
            name: unique, node_group: None, enabled: true, used_passes: Vec::new() });
        self.active_index = Some(self.effects.len() - 1);
        self.effects.len() - 1
    }
    fn unique_name(&self, name: &str) -> String {
        if !self.effects.iter().any(|e| e.name == name) { return name.into(); }
        for i in 1.. { let c = format!("{name}.{i:03}");
            if !self.effects.iter().any(|e| e.name == c) { return c; } }
        unreachable!()
    }
    pub fn get_effect(&self, name: &str) -> Option<&SceneCompositorEffect> {
        self.effects.iter().find(|e| e.name == name)
    }
    pub fn get_active_effect(&self) -> Option<&SceneCompositorEffect> {
        self.active_index.and_then(|i| self.effects.get(i))
    }
    pub fn set_active_effect(&mut self, index: Option<usize>) -> bool {
        match index {
            None => { self.active_index = None; true }
            Some(i) if i < self.effects.len() => { self.active_index = Some(i); true }
            _ => false,
        }
    }
    pub fn is_effect_enabled(&self, name: &str) -> bool {
        self.get_effect(name).map_or(false, |e| e.enabled)
    }
    pub fn rename_effect(&mut self, index: usize, name: &str) -> bool {
        if index >= self.effects.len() { return false; }
        let unique = self.unique_name(name);
        self.effects[index].name = unique;
        true
    }
    pub fn duplicate_effect(&mut self, index: usize) -> Option<usize> {
        let mut copy = self.effects.get(index)?.clone();
        copy.name = self.unique_name(&copy.name);
        self.effects.insert(index + 1, copy);
        Some(index + 1)
    }
    pub fn remove_effect(&mut self, index: usize) -> bool {
        if index >= self.effects.len() { return false; }
        self.effects.remove(index);
        self.active_index = match self.active_index {
            Some(a) if a == index => None,
            Some(a) if a > index => Some(a - 1),
            other => other,
        };
        true
    }
    pub fn clear_effects(&mut self) { self.effects.clear(); self.active_index = None; }
    pub fn copy_effects(&self) -> Self { self.clone() }
    pub fn get_used_passes(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for e in self.effects.iter().filter(|e| e.enabled) {
            for p in &e.used_passes { if !out.contains(p) { out.push(p.clone()); } }
        }
        out
    }
    pub fn for_each_id_in_effects(&self, mut f: impl FnMut(&str)) {
        for e in &self.effects {
            if let Some(g) = &e.node_group { f(g); }
        }
    }
}

/// Viewport compositor state queries, from the space/scene flags the
/// header's helpers inspect.
#[derive(Clone, Copy, Debug, Default)]
pub struct ViewportCompositorState {
    pub scene_has_effects: bool,
    pub shading_use_compositor: bool,
    pub viewer_node_visible: bool,
    pub node_previews_enabled: bool,
    pub in_node_editor: bool,
}
impl ViewportCompositorState {
    pub fn is_viewport_compositor_enabled(&self) -> bool {
        self.scene_has_effects && self.shading_use_compositor
    }
    pub fn is_viewport_compositor_used(&self) -> bool {
        self.is_viewport_compositor_enabled() || self.viewer_node_visible
    }
    pub fn is_compositor_viewer_visible(&self) -> bool { self.viewer_node_visible }
    pub fn are_node_previews_visible(&self) -> bool {
        self.in_node_editor && self.node_previews_enabled
    }
}

/// Compute-context key for a zone viewer: parent context + zone id hash.
pub fn zone_viewer_compute_context(parent_hash: u64, zone_id: u64) -> u64 {
    // FNV-1a style combine, deterministic like upstream hash mixing.
    let mut h = parent_hash ^ 0xcbf2_9ce4_8422_2325;
    for byte in zone_id.to_le_bytes() {
        h ^= byte as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_and_effects() {
        let mut cache = FrameCache::new(3);
        for f in [1, 2, 3, 10] { cache.add_frame(FrameKey{frame:f,view:0}, f*10); }
        assert_eq!(cache.size(), 3);
        assert_eq!(cache.compute_frame_ranges(0),
            vec![FrameRange{start:2,end:3}, FrameRange{start:10,end:10}]);
        let mut fx = CompositorEffects::default();
        fx.new_effect("Grade"); fx.new_effect("Grade");
        assert_eq!(fx.effects[1].name, "Grade.001");
        fx.effects[0].used_passes = vec!["Combined".into()];
        assert_eq!(fx.get_used_passes(), vec!["Combined".to_string()]);
        assert!(fx.remove_effect(0));
        assert_eq!(fx.active_index, Some(0));
    }
}
