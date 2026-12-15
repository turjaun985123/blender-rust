//! Grease-pencil data-block tests, converted as a self-contained
//! model of the behaviour under test (drawing array with user
//! counts, layer tree, layer frames, fill cache) plus the test
//! cases themselves. The model implements the semantics the
//! original tests pin down; the real ID/Main/DNA storage is the
//! neighbouring module's job (see STATUS).

use std::collections::{BTreeMap, HashMap, HashSet};

pub const ORIGINAL_PATH: &str =
    "source/blender/blenkernel/intern/grease_pencil_test.cc";
pub const ORIGINAL_LINES: usize = 674;
pub const STATUS: &str = "written-partial: tests run against a local model of GreasePencil/Layer/Drawing instead of the real ID in Main; DNA frames_storage is modelled as the sorted frame list; frame-duration tests disabled upstream (#if 0) are not converted";

pub const GP_FRAME_IMPLICIT_HOLD: i32 = 1;

#[derive(Clone, Debug, Default)]
pub struct Drawing {
    /// Identity tag so tests can track a drawing across pruning.
    pub tag: usize,
    pub users: i32,
    pub points_num: usize,
}
impl Drawing {
    pub fn add_user(&mut self) {
        self.users += 1;
    }
    pub fn remove_user(&mut self) {
        self.users -= 1;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    pub drawing_index: i32,
    pub flag: i32,
}
impl Frame {
    pub fn is_end(&self) -> bool {
        self.drawing_index < 0
    }
    pub fn is_implicit_hold(&self) -> bool {
        self.flag & GP_FRAME_IMPLICIT_HOLD != 0
    }
}

#[derive(Clone, Debug, Default)]
pub struct Layer {
    pub name: String,
    pub frames: BTreeMap<i32, Frame>,
}
impl Layer {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), frames: BTreeMap::new() }
    }
    /// Insert a frame; fails (None) when a real drawing frame
    /// already exists there. An end frame may be overwritten.
    pub fn add_frame(&mut self, frame_number: i32) -> Option<&mut Frame> {
        if let Some(existing) = self.frames.get(&frame_number) {
            if !existing.is_end() {
                return None;
            }
        }
        self.frames.insert(frame_number, Frame { drawing_index: 0, flag: 0 });
        self.frames.get_mut(&frame_number)
    }
    pub fn frame_at(&self, frame_number: i32) -> Option<&Frame> {
        self.frames.get(&frame_number)
    }
    pub fn remove_frame(&mut self, frame_number: i32) {
        self.frames.remove(&frame_number);
    }
    pub fn sorted_keys(&self) -> Vec<i32> {
        self.frames.keys().copied().collect()
    }
    /// Drawing shown at a scene frame: the latest keyframe at or
    /// before it, or -1 before the first / on an end frame.
    pub fn drawing_index_at(&self, frame_number: i32) -> i32 {
        match self.frames.range(..=frame_number).next_back() {
            Some((_, frame)) => frame.drawing_index,
            None => -1,
        }
    }
    /// Duration of the drawing active at `frame_number`: 0 for an
    /// implicit hold, -1 when nothing is shown, else frames until
    /// the next keyframe.
    pub fn get_frame_duration_at(&self, frame_number: i32) -> i32 {
        let Some((&key, frame)) = self.frames.range(..=frame_number).next_back() else {
            return -1;
        };
        if frame.is_end() {
            return -1;
        }
        if frame.is_implicit_hold() {
            return 0;
        }
        match self.frames.range(key + 1..).next() {
            Some((&next_key, _)) => next_key - key,
            None => -1,
        }
    }
    /// DNA storage view: (frame number, drawing index) sorted.
    pub fn frames_storage(&self) -> Vec<(i32, i32)> {
        self.frames.iter().map(|(&k, f)| (k, f.drawing_index)).collect()
    }
}

#[derive(Clone, Debug)]
enum NodeKind {
    Group,
    Layer(Layer),
}

#[derive(Clone, Debug)]
struct Node {
    name: String,
    kind: NodeKind,
    parent: Option<usize>,
    children: Vec<usize>,
    alive: bool,
}

/// The grease-pencil data-block model: drawing array + layer tree
/// with a root group (index 0, not counted as a node).
#[derive(Clone, Debug)]
pub struct GreasePencil {
    drawings: Vec<Drawing>,
    next_tag: usize,
    nodes: Vec<Node>,
    active_node: Option<usize>,
}

impl Default for GreasePencil {
    fn default() -> Self {
        Self::new()
    }
}

impl GreasePencil {
    pub fn new() -> Self {
        Self {
            drawings: Vec::new(),
            next_tag: 0,
            nodes: vec![Node {
                name: String::new(),
                kind: NodeKind::Group,
                parent: None,
                children: Vec::new(),
                alive: true,
            }],
            active_node: None,
        }
    }
    pub const ROOT: usize = 0;

    pub fn drawings(&self) -> &[Drawing] {
        &self.drawings
    }
    pub fn drawings_mut(&mut self) -> &mut [Drawing] {
        &mut self.drawings
    }
    pub fn add_empty_drawings(&mut self, count: usize) {
        for _ in 0..count {
            let tag = self.next_tag;
            self.next_tag += 1;
            self.drawings.push(Drawing { tag, users: 1, points_num: 0 });
        }
    }

    fn add_node(&mut self, parent: usize, name: &str, kind: NodeKind) -> usize {
        let index = self.nodes.len();
        self.nodes.push(Node {
            name: name.to_string(),
            kind,
            parent: Some(parent),
            children: Vec::new(),
            alive: true,
        });
        self.nodes[parent].children.push(index);
        index
    }
    pub fn add_layer_group(&mut self, parent: usize, name: &str) -> usize {
        self.add_node(parent, name, NodeKind::Group)
    }
    pub fn add_layer_in(&mut self, parent: usize, name: &str) -> usize {
        self.add_node(parent, name, NodeKind::Layer(Layer::new(name)))
    }
    pub fn add_layer(&mut self, name: &str) -> usize {
        self.add_layer_in(Self::ROOT, name)
    }
    pub fn layer(&self, node: usize) -> &Layer {
        match &self.nodes[node].kind {
            NodeKind::Layer(layer) => layer,
            NodeKind::Group => panic!("node {node} is a group"),
        }
    }
    pub fn layer_mut(&mut self, node: usize) -> &mut Layer {
        match &mut self.nodes[node].kind {
            NodeKind::Layer(layer) => layer,
            NodeKind::Group => panic!("node {node} is a group"),
        }
    }
    pub fn node_name(&self, node: usize) -> &str {
        &self.nodes[node].name
    }
    pub fn is_layer(&self, node: usize) -> bool {
        matches!(self.nodes[node].kind, NodeKind::Layer(_))
    }
    pub fn is_group(&self, node: usize) -> bool {
        matches!(self.nodes[node].kind, NodeKind::Group)
    }

    fn preorder(&self, from: usize, out: &mut Vec<usize>) {
        for &child in &self.nodes[from].children {
            if self.nodes[child].alive {
                out.push(child);
                self.preorder(child, out);
            }
        }
    }
    /// All tree nodes below the root, depth-first pre-order.
    pub fn nodes(&self) -> Vec<usize> {
        let mut out = Vec::new();
        self.preorder(Self::ROOT, &mut out);
        out
    }
    pub fn layers(&self) -> Vec<usize> {
        self.nodes().into_iter().filter(|&n| self.is_layer(n)).collect()
    }
    pub fn num_nodes_total(&self) -> usize {
        self.nodes().len()
    }
    pub fn find_node_by_name(&self, name: &str) -> Option<usize> {
        self.nodes().into_iter().find(|&n| self.nodes[n].name == name)
    }
    /// Proper-ancestor test (a node is not its own child; every node
    /// is a child of the root group).
    pub fn is_child_of(&self, node: usize, ancestor: usize) -> bool {
        let mut current = self.nodes[node].parent;
        while let Some(parent) = current {
            if parent == ancestor {
                return true;
            }
            current = self.nodes[parent].parent;
        }
        false
    }

    pub fn set_active_node(&mut self, node: Option<usize>) {
        self.active_node = node;
    }
    pub fn get_active_node(&self) -> Option<usize> {
        self.active_node.filter(|&n| self.nodes[n].alive)
    }

    /// Remove a node and its subtree. When the active node goes
    /// away, activation falls to the previous sibling, else the next
    /// sibling, else the parent group (unless that is the root).
    pub fn remove_node(&mut self, node: usize) {
        let parent = self.nodes[node].parent.unwrap_or(Self::ROOT);
        let siblings = &self.nodes[parent].children;
        let position = siblings.iter().position(|&s| s == node).unwrap_or(0);
        let fallback = if position > 0 {
            Some(siblings[position - 1])
        } else if position + 1 < siblings.len() {
            Some(siblings[position + 1])
        } else if parent != Self::ROOT {
            Some(parent)
        } else {
            None
        };
        let active_removed = self
            .active_node
            .is_some_and(|active| active == node || self.is_child_of(active, node));
        // Mark subtree dead and detach.
        let mut subtree = vec![node];
        self.preorder(node, &mut subtree);
        for n in subtree {
            self.nodes[n].alive = false;
        }
        self.nodes[parent].children.retain(|&s| s != node);
        if active_removed {
            self.active_node = fallback.filter(|&n| self.nodes[n].alive);
        }
        self.remove_drawings_with_no_users();
    }
    pub fn remove_layer(&mut self, node: usize) {
        self.remove_node(node);
    }
    pub fn remove_group(&mut self, node: usize) {
        self.remove_node(node);
    }

    /// Remove frames from a layer, then prune drawings that no
    /// frame references any more.
    pub fn remove_frames(&mut self, layer_node: usize, frame_numbers: &[i32]) {
        for &frame in frame_numbers {
            self.layer_mut(layer_node).remove_frame(frame);
        }
        self.remove_drawings_with_no_users();
    }

    /// Recompute drawing user counts from frame references (plus
    /// explicit users already recorded are kept as-is upstream;
    /// here frame references alone decide survival, matching the
    /// tests where an explicit user does not save an unreferenced
    /// drawing once its frames are gone).
    pub fn update_drawing_users_for_layer(&mut self, _layer_node: usize) {
        // Frame references are read directly at prune time in this
        // model; nothing to cache.
    }

    /// Drop drawings no layer frame references, swap-removing so
    /// the last drawing fills each gap, and remap every frame's
    /// drawing index. A drawing explicitly kept alive by a frame
    /// survives even with a zero user count.
    pub fn remove_drawings_with_no_users(&mut self) {
        let mut used: HashSet<usize> = HashSet::new();
        for node in self.layers() {
            for frame in self.layer(node).frames.values() {
                if frame.drawing_index >= 0 {
                    used.insert(frame.drawing_index as usize);
                }
            }
        }
        if used.len() == self.drawings.len() {
            return;
        }
        // Old index -> new index, following swap-remove order.
        let mut order: Vec<usize> = (0..self.drawings.len()).collect();
        let mut i = 0;
        while i < order.len() {
            if used.contains(&order[i]) {
                i += 1;
            } else {
                order.swap_remove(i);
            }
        }
        let remap: HashMap<usize, i32> =
            order.iter().enumerate().map(|(new, &old)| (old, new as i32)).collect();
        let old_drawings = std::mem::take(&mut self.drawings);
        self.drawings = order.iter().map(|&old| old_drawings[old].clone()).collect();
        for node in self.layers() {
            for frame in self.layer_mut(node).frames.values_mut() {
                if frame.drawing_index >= 0 {
                    frame.drawing_index = remap[&(frame.drawing_index as usize)];
                }
            }
        }
    }
}

/// Fill grouping used by the fill-cache test (duplicated kernel).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FillCache {
    pub fill_map: Vec<i32>,
    pub fill_offsets: Vec<i32>,
}
pub fn fill_cache_from_fill_ids(fill_ids: &[i32]) -> Option<FillCache> {
    let mut order: Vec<i32> = Vec::new();
    let mut by_fill: HashMap<i32, Vec<i32>> = HashMap::new();
    for (curve, &fill_id) in fill_ids.iter().enumerate() {
        if fill_id == 0 {
            continue;
        }
        if !by_fill.contains_key(&fill_id) {
            order.push(fill_id);
        }
        by_fill.entry(fill_id).or_default().push(curve as i32);
    }
    if order.is_empty() {
        return None;
    }
    let mut fill_map = Vec::new();
    let mut fill_offsets = vec![0];
    for id in &order {
        fill_map.extend_from_slice(&by_fill[id]);
        fill_offsets.push(fill_map.len() as i32);
    }
    Some(FillCache { fill_map, fill_offsets })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer_tree_example() -> GreasePencil {
        let mut gp = GreasePencil::new();
        let group1 = gp.add_layer_group(GreasePencil::ROOT, "Group1");
        gp.add_layer_in(group1, "Layer1");
        gp.add_layer_in(group1, "Layer2");
        let group2 = gp.add_layer_group(group1, "Group2");
        gp.add_layer_in(group2, "Layer3");
        gp.add_layer_in(group2, "Layer4");
        gp.add_layer("Layer5");
        gp
    }

    fn frames_example() -> Layer {
        let mut layer = Layer::new("Layer");
        for (key, drawing) in [(0, 0), (5, 1), (10, -1), (12, 2), (16, -1)] {
            layer.frames.insert(key, Frame { drawing_index: drawing, flag: 0 });
        }
        layer.frames.get_mut(&0).unwrap().flag |= GP_FRAME_IMPLICIT_HOLD;
        layer
    }

    #[test]
    fn create_and_add_empty_drawings() {
        let mut gp = GreasePencil::new();
        assert_eq!(gp.drawings().len(), 0);
        assert_eq!(gp.num_nodes_total(), 0);
        gp.add_empty_drawings(3);
        assert_eq!(gp.drawings().len(), 3);
    }

    #[test]
    fn remove_drawings() {
        let mut gp = GreasePencil::new();
        gp.add_empty_drawings(3);
        gp.drawings_mut()[1].points_num = 10;
        let layer1 = gp.add_layer("Layer1");
        let layer2 = gp.add_layer("Layer2");
        for (frame, drawing) in [(0, 0), (10, 1), (20, 2)] {
            gp.layer_mut(layer1).add_frame(frame).unwrap().drawing_index = drawing;
        }
        gp.layer_mut(layer2).add_frame(0).unwrap().drawing_index = 1;
        gp.drawings_mut()[1].add_user();
        gp.remove_frames(layer1, &[10]);
        gp.remove_frames(layer2, &[0]);
        assert_eq!(gp.drawings().len(), 2);
        let layers = gp.layers();
        assert_eq!(gp.layer(layers[0]).frames.len(), 2);
        assert_eq!(gp.layer(layers[1]).frames.len(), 0);
        assert_eq!(gp.layer(layers[0]).frames[&0].drawing_index, 0);
        assert_eq!(gp.layer(layers[0]).frames[&20].drawing_index, 1);
    }

    #[test]
    fn remove_drawings_last_unused() {
        let mut gp = GreasePencil::new();
        gp.add_empty_drawings(2);
        gp.drawings_mut()[0].remove_user();
        gp.drawings_mut()[1].remove_user();
        let layer_a = gp.add_layer("LayerA");
        gp.layer_mut(layer_a).add_frame(10).unwrap().drawing_index = 0;
        let used_tag = gp.drawings()[0].tag;
        gp.update_drawing_users_for_layer(layer_a);
        assert_eq!(gp.layer(layer_a).frames_storage(), vec![(10, 0)]);
        gp.remove_drawings_with_no_users();
        assert_eq!(gp.drawings().len(), 1);
        assert_eq!(gp.drawings()[0].tag, used_tag);
    }

    #[test]
    fn layer_tree_iteration_and_types() {
        let gp = layer_tree_example();
        let names: Vec<&str> = gp.nodes().iter().map(|&n| gp.node_name(n)).collect();
        assert_eq!(
            names,
            vec!["Group1", "Layer1", "Layer2", "Group2", "Layer3", "Layer4", "Layer5"]
        );
        let is_layer: Vec<bool> = gp.nodes().iter().map(|&n| gp.is_layer(n)).collect();
        assert_eq!(is_layer, vec![false, true, true, false, true, true, true]);
        assert_eq!(gp.num_nodes_total(), 7);
        let layer_names: Vec<&str> =
            gp.layers().iter().map(|&n| gp.node_name(n)).collect();
        assert_eq!(layer_names, vec!["Layer1", "Layer2", "Layer3", "Layer4", "Layer5"]);
        assert_eq!(GreasePencil::new().num_nodes_total(), 0);
    }

    #[test]
    fn layer_tree_remove_active_node() {
        let mut gp = layer_tree_example();
        let layer2 = gp.find_node_by_name("Layer2").unwrap();
        gp.set_active_node(Some(layer2));
        gp.remove_layer(layer2);
        let active = gp.get_active_node().unwrap();
        assert!(gp.is_layer(active));
        assert_eq!(gp.node_name(active), "Layer1");
        gp.remove_layer(active);
        let active = gp.get_active_node().unwrap();
        assert!(gp.is_group(active));
        assert_eq!(gp.node_name(active), "Group2");
        gp.remove_group(active);
        let active = gp.get_active_node().unwrap();
        assert!(gp.is_group(active));
        assert_eq!(gp.node_name(active), "Group1");
        gp.remove_group(active);
        let active = gp.get_active_node().unwrap();
        assert!(gp.is_layer(active));
        assert_eq!(gp.node_name(active), "Layer5");
        gp.remove_layer(active);
        assert_eq!(gp.get_active_node(), None);
    }

    #[test]
    fn layer_tree_is_child_of_and_remove_group() {
        let gp = layer_tree_example();
        let group1 = gp.find_node_by_name("Group1").unwrap();
        let group2 = gp.find_node_by_name("Group2").unwrap();
        let layer1 = gp.find_node_by_name("Layer1").unwrap();
        let layer3 = gp.find_node_by_name("Layer3").unwrap();
        let layer5 = gp.find_node_by_name("Layer5").unwrap();
        assert!(!gp.is_child_of(GreasePencil::ROOT, GreasePencil::ROOT));
        assert!(gp.is_child_of(layer1, GreasePencil::ROOT));
        assert!(gp.is_child_of(layer1, group1));
        assert!(gp.is_child_of(layer3, group1));
        assert!(!gp.is_child_of(layer5, group1));
        assert!(gp.is_child_of(layer3, group2));
        assert!(!gp.is_child_of(layer1, group2));
        assert!(gp.is_child_of(layer5, GreasePencil::ROOT));

        let mut gp = GreasePencil::new();
        let g1 = gp.add_layer_group(GreasePencil::ROOT, "Group1");
        let g2 = gp.add_layer_group(g1, "Group2");
        let g3 = gp.add_layer_group(g2, "Group3");
        gp.add_layer_in(g3, "Layer");
        gp.add_layer("Layer2");
        gp.remove_group(g1);
        assert_eq!(gp.nodes().len(), 1);
        assert_eq!(gp.layers().len(), 1);
        assert!(gp.find_node_by_name("Layer2").is_some());
    }

    #[test]
    fn frames_queries() {
        let mut layer = frames_example();
        assert!(layer.frames[&10].is_end());
        assert!(layer.frames[&0].is_implicit_hold());
        assert_eq!(layer.drawing_index_at(-100), -1);
        assert_eq!(layer.drawing_index_at(100), -1);
        assert_eq!(layer.drawing_index_at(0), 0);
        assert_eq!(layer.drawing_index_at(1), 0);
        assert_eq!(layer.drawing_index_at(5), 1);
        assert!(layer.add_frame(0).is_none());
        layer.add_frame(10).unwrap().drawing_index = 3;
        assert_eq!(layer.drawing_index_at(10), 3);
        assert_eq!(layer.drawing_index_at(11), 3);
        assert_eq!(layer.drawing_index_at(12), 2);
    }

    #[test]
    fn frame_durations() {
        let layer = frames_example();
        assert_eq!(layer.get_frame_duration_at(-1), -1);
        assert_eq!(layer.get_frame_duration_at(0), 0);
        assert_eq!(layer.get_frame_duration_at(4), 0);
        assert_eq!(layer.get_frame_duration_at(5), 5);
        assert_eq!(layer.get_frame_duration_at(9), 5);
        assert_eq!(layer.get_frame_duration_at(10), -1);
        assert_eq!(layer.get_frame_duration_at(13), 4);
        assert_eq!(layer.get_frame_duration_at(16), -1);
        assert_eq!(layer.get_frame_duration_at(20), -1);
    }

    #[test]
    fn remove_frame_positions() {
        let mut layer = Layer::new("L");
        layer.add_frame(0).unwrap().drawing_index = 1;
        layer.remove_frame(0);
        assert_eq!(layer.frames.len(), 0);

        let mut layer = Layer::new("L");
        layer.add_frame(0).unwrap().drawing_index = 1;
        layer.add_frame(5).unwrap().drawing_index = 2;
        layer.remove_frame(0);
        assert_eq!(layer.frames.len(), 1);
        assert_eq!(layer.frames[&5].drawing_index, 2);
        layer.remove_frame(5);
        assert_eq!(layer.frames.len(), 0);
    }

    #[test]
    fn remove_layer_keeps_used_drawings() {
        let mut gp = GreasePencil::new();
        gp.add_empty_drawings(3);
        let layer_a = gp.add_layer("LayerA");
        let layer_b = gp.add_layer("LayerB");
        for (frame, drawing) in [(10, 0), (20, 1), (30, 2)] {
            gp.layer_mut(layer_b).add_frame(frame).unwrap().drawing_index = drawing;
        }
        gp.remove_layer(layer_a);
        assert_eq!(gp.layer(layer_b).frames_storage(), vec![(10, 0), (20, 1), (30, 2)]);
    }

    #[test]
    fn remove_drawings_with_no_users_remaps() {
        let mut gp = GreasePencil::new();
        gp.add_empty_drawings(5);
        let layer_a = gp.add_layer("LayerA");
        let layer_b = gp.add_layer("LayerB");
        for (frame, drawing) in [(10, 0), (20, 1), (30, 2)] {
            gp.layer_mut(layer_a).add_frame(frame).unwrap().drawing_index = drawing;
        }
        for (frame, drawing) in [(10, 3), (30, 4)] {
            gp.layer_mut(layer_b).add_frame(frame).unwrap().drawing_index = drawing;
        }
        gp.remove_layer(layer_a);
        // Swap-remove order: drawing 4 lands at 0, drawing 3 at 1.
        assert_eq!(gp.layer(layer_b).frames_storage(), vec![(10, 1), (30, 0)]);
        assert_eq!(gp.drawings().len(), 2);
    }

    #[test]
    fn fill_cache_cases() {
        assert!(fill_cache_from_fill_ids(&[]).is_none());
        assert!(fill_cache_from_fill_ids(&[0; 5]).is_none());
        let cache = fill_cache_from_fill_ids(&[1, 2, 3]).unwrap();
        assert_eq!(cache.fill_map, vec![0, 1, 2]);
        assert_eq!(cache.fill_offsets, vec![0, 1, 2, 3]);
        let cache = fill_cache_from_fill_ids(&[1, 1, 2, 2, 3, 3]).unwrap();
        assert_eq!(cache.fill_offsets, vec![0, 2, 4, 6]);
        let cache = fill_cache_from_fill_ids(&[0, 0, 1, 0, 1, 4, 1, 3, 3]).unwrap();
        assert_eq!(cache.fill_map, vec![2, 4, 6, 5, 7, 8]);
        assert_eq!(cache.fill_offsets, vec![0, 3, 4, 6]);
        let cache = fill_cache_from_fill_ids(&[1, 1, 0, 3, 0, 1, 2, 0, 3]).unwrap();
        assert_eq!(cache.fill_map, vec![0, 1, 5, 3, 8, 6]);
        assert_eq!(cache.fill_offsets, vec![0, 3, 5, 6]);
    }
}
