//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_grease_pencil.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Grease pencil drawings, layer tree (layers/groups/masks/frames), runtime caches and ID-level operations.
//! Omissions: DNA layout/wrap reinterpretation, CurvesGeometry, depsgraph evaluation, materials and draw caches; geometry is curve point data and IDs are handles.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_grease_pencil.hh";
pub const ORIGINAL_LINES: u32 = 1265;
pub const STATUS: &str = "written-partial";

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI32, Ordering};

pub const GP_LAYER_TREE_NODE_HIDE: i32 = 1 << 0;
pub const GP_LAYER_TREE_NODE_LOCKED: i32 = 1 << 1;
pub const GP_LAYER_TREE_NODE_SELECT: i32 = 1 << 2;
pub const GP_LAYER_TREE_NODE_HIDE_ONION_SKINNING: i32 = 1 << 3;
pub const GP_LAYER_TREE_NODE_HIDE_MASKS: i32 = 1 << 4;
pub const GP_LAYER_TREE_NODE_IGNORE_LOCKED_MATERIALS: i32 = 1 << 5;
pub const GP_FRAME_IMPLICIT_HOLD: i32 = 1 << 0;
pub const GP_FRAME_SELECTED: i32 = 1 << 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeType { Stroke = 0, Fill = 1, Both = 2 }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FillCache { pub shape_offsets: Vec<i32>, pub shape_map: Vec<i32> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TriangleCache { pub triangles: Vec<[i32; 3]>, pub offsets: Vec<i32> }

#[derive(Debug, Default)]
pub struct DrawingRuntime {
    pub user_count: AtomicI32,
    pub fills_dirty: bool,
    pub triangles_dirty: bool,
    pub texture_matrices_dirty: bool,
}

/// One drawing: strokes as per-curve point positions plus point attributes.
#[derive(Debug, Default)]
pub struct Drawing {
    pub curve_offsets: Vec<i32>,
    pub positions: Vec<[f32; 3]>,
    pub radii: Vec<f32>,
    pub opacities: Vec<f32>,
    pub vertex_colors: Vec<[f32; 4]>,
    pub fill_colors: Vec<[f32; 4]>,
    pub fill_ids: Vec<i32>,
    pub texture_matrices: Vec<[[f32; 2]; 4]>,
    pub runtime: DrawingRuntime,
}
impl Clone for Drawing {
    fn clone(&self) -> Self {
        Self { curve_offsets: self.curve_offsets.clone(), positions: self.positions.clone(),
            radii: self.radii.clone(), opacities: self.opacities.clone(),
            vertex_colors: self.vertex_colors.clone(), fill_colors: self.fill_colors.clone(),
            fill_ids: self.fill_ids.clone(), texture_matrices: self.texture_matrices.clone(),
            runtime: DrawingRuntime::default() }
    }
}
impl Drawing {
    pub fn new() -> Self { Self::default() }
    pub fn curves_num(&self) -> usize { self.curve_offsets.len().saturating_sub(1) }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn add_stroke(&mut self, points: &[[f32; 3]], radius: f32) {
        if self.curve_offsets.is_empty() { self.curve_offsets.push(0); }
        self.positions.extend_from_slice(points);
        self.radii.extend(std::iter::repeat(radius).take(points.len()));
        self.opacities.extend(std::iter::repeat(1.0).take(points.len()));
        self.curve_offsets.push(self.positions.len() as i32);
        self.fill_ids.push(0);
    }
    pub fn tag_texture_matrices_changed(&mut self) { self.runtime.texture_matrices_dirty = true; }
    pub fn tag_triangles_changed(&mut self) { self.runtime.triangles_dirty = true; }
    pub fn tag_fills_changed(&mut self) { self.runtime.fills_dirty = true; }
    pub fn tag_positions_changed(&mut self) { self.tag_triangles_changed(); }
    pub fn tag_topology_changed(&mut self) {
        self.tag_triangles_changed(); self.tag_fills_changed();
    }
    pub fn set_texture_matrices(&mut self, matrices: &[[[f32; 2]; 4]], selection: &[usize]) {
        for (i, &curve) in selection.iter().enumerate() {
            if curve >= self.texture_matrices.len() {
                self.texture_matrices.resize(curve + 1, [[0.0; 2]; 4]);
            }
            if let Some(m) = matrices.get(i) { self.texture_matrices[curve] = *m; }
        }
    }
    pub fn add_user(&self) { self.runtime.user_count.fetch_add(1, Ordering::Relaxed); }
    pub fn remove_user(&self) { self.runtime.user_count.fetch_sub(1, Ordering::Relaxed); }
    pub fn is_instanced(&self) -> bool { self.user_count() > 1 }
    pub fn has_users(&self) -> bool { self.user_count() > 0 }
    pub fn user_count(&self) -> i32 { self.runtime.user_count.load(Ordering::Relaxed) }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawingReference { pub drawing_index: i32 }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencilFrame {
    pub drawing_index: i32,
    pub duration: i32,
    pub flag: i32,
}
impl GreasePencilFrame {
    pub fn end() -> Self { Self { drawing_index: -1, duration: 0, flag: 0 } }
    pub fn is_end(&self) -> bool { self.drawing_index < 0 }
    pub fn is_implicit_hold(&self) -> bool { self.flag & GP_FRAME_IMPLICIT_HOLD != 0 }
    pub fn is_selected(&self) -> bool { self.flag & GP_FRAME_SELECTED != 0 }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayerMask { pub name: String, pub hide: bool, pub invert: bool }
impl LayerMask {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), hide: false, invert: false }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayerTransformData {
    pub translation: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub enum TreeNodeKind { Layer(Layer), Group(LayerGroup) }

/// Layer-tree node with the common name/flag behaviour.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNode {
    pub name: String,
    pub flag: i32,
    pub parent_flag: i32,
    pub kind: TreeNodeKind,
}
impl TreeNode {
    pub fn new_layer(name: impl Into<String>) -> Self {
        let name = name.into();
        Self { name: name.clone(), flag: 0, parent_flag: 0,
            kind: TreeNodeKind::Layer(Layer::new(name)) }
    }
    pub fn new_group(name: impl Into<String>) -> Self {
        let name = name.into();
        Self { name: name.clone(), flag: 0, parent_flag: 0,
            kind: TreeNodeKind::Group(LayerGroup::new(name)) }
    }
    pub fn is_group(&self) -> bool { matches!(self.kind, TreeNodeKind::Group(_)) }
    pub fn is_layer(&self) -> bool { matches!(self.kind, TreeNodeKind::Layer(_)) }
    pub fn as_layer(&self) -> Option<&Layer> {
        match &self.kind { TreeNodeKind::Layer(l) => Some(l), _ => None }
    }
    pub fn as_layer_mut(&mut self) -> Option<&mut Layer> {
        match &mut self.kind { TreeNodeKind::Layer(l) => Some(l), _ => None }
    }
    pub fn as_group(&self) -> Option<&LayerGroup> {
        match &self.kind { TreeNodeKind::Group(g) => Some(g), _ => None }
    }
    pub fn as_group_mut(&mut self) -> Option<&mut LayerGroup> {
        match &mut self.kind { TreeNodeKind::Group(g) => Some(g), _ => None }
    }
    fn effective_flag(&self) -> i32 { self.flag | self.parent_flag }
    pub fn is_visible(&self) -> bool { self.effective_flag() & GP_LAYER_TREE_NODE_HIDE == 0 }
    pub fn set_visible(&mut self, visible: bool) {
        if visible { self.flag &= !GP_LAYER_TREE_NODE_HIDE; }
        else { self.flag |= GP_LAYER_TREE_NODE_HIDE; }
    }
    pub fn is_locked(&self) -> bool { self.effective_flag() & GP_LAYER_TREE_NODE_LOCKED != 0 }
    pub fn set_locked(&mut self, locked: bool) {
        if locked { self.flag |= GP_LAYER_TREE_NODE_LOCKED; }
        else { self.flag &= !GP_LAYER_TREE_NODE_LOCKED; }
    }
    pub fn is_editable(&self) -> bool { self.is_visible() && !self.is_locked() }
    pub fn is_selected(&self) -> bool { self.flag & GP_LAYER_TREE_NODE_SELECT != 0 }
    pub fn set_selected(&mut self, selected: bool) {
        if selected { self.flag |= GP_LAYER_TREE_NODE_SELECT; }
        else { self.flag &= !GP_LAYER_TREE_NODE_SELECT; }
    }
    pub fn use_onion_skinning(&self) -> bool {
        self.effective_flag() & GP_LAYER_TREE_NODE_HIDE_ONION_SKINNING == 0
    }
    pub fn use_masks(&self) -> bool {
        self.effective_flag() & GP_LAYER_TREE_NODE_HIDE_MASKS == 0
    }
    pub fn ignore_locked_materials(&self) -> bool {
        self.effective_flag() & GP_LAYER_TREE_NODE_IGNORE_LOCKED_MATERIALS != 0
    }
    pub fn depth_in(&self, root: &LayerGroup) -> Option<i64> {
        fn search(group: &LayerGroup, name: &str, depth: i64) -> Option<i64> {
            for node in &group.nodes {
                if node.name == name { return Some(depth); }
                if let Some(g) = node.as_group() {
                    if let Some(d) = search(g, name, depth + 1) { return Some(d); }
                }
            }
            None
        }
        search(root, &self.name, 0)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layer {
    pub name: String,
    pub frames: BTreeMap<i32, GreasePencilFrame>,
    pub masks: Vec<LayerMask>,
    pub transform: LayerTransformData,
    pub parent_bone_name: String,
    pub view_layer_name: String,
    pub opacity: f32,
}
impl Layer {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), opacity: 1.0, ..Self::default() }
    }
    pub fn is_empty(&self) -> bool { self.frames.is_empty() }
    pub fn add_frame(&mut self, key: i32, duration: i32) -> &mut GreasePencilFrame {
        self.frames.entry(key).or_insert(GreasePencilFrame {
            drawing_index: -1, duration, flag: 0 })
    }
    pub fn remove_frame(&mut self, key: i32) -> bool { self.frames.remove(&key).is_some() }
    pub fn sorted_keys(&self) -> Vec<i32> { self.frames.keys().copied().collect() }
    /// Frame active at `frame_number`: the last key at or before it.
    pub fn frame_key_at(&self, frame_number: i32) -> Option<i32> {
        self.frames.keys().rev().find(|&&k| k <= frame_number).copied()
    }
    pub fn frame_at(&self, frame_number: i32) -> Option<&GreasePencilFrame> {
        self.frame_key_at(frame_number).and_then(|k| self.frames.get(&k))
    }
    pub fn has_drawing_at(&self, frame_number: i32) -> bool {
        self.frame_at(frame_number).map(|f| f.drawing_index >= 0).unwrap_or(false)
    }
    pub fn drawing_index_at(&self, frame_number: i32) -> i32 {
        self.frame_at(frame_number).map(|f| f.drawing_index).unwrap_or(-1)
    }
    pub fn start_frame_at(&self, frame_number: i32) -> Option<i32> {
        self.frame_key_at(frame_number)
    }
    pub fn get_frame_duration_at(&self, frame_number: i32) -> i32 {
        let Some(start) = self.frame_key_at(frame_number) else { return 0 };
        let frame = &self.frames[&start];
        if frame.duration > 0 { return frame.duration; }
        match self.frames.keys().find(|&&k| k > start) {
            Some(next) => next - start,
            None => 1,
        }
    }
    pub fn set_parent_bone_name(&mut self, name: impl Into<String>) {
        self.parent_bone_name = name.into();
    }
    pub fn set_view_layer_name(&mut self, name: impl Into<String>) {
        self.view_layer_name = name.into();
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayerGroup {
    pub name: String,
    pub nodes: Vec<TreeNode>,
    pub expanded: bool,
}
impl LayerGroup {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), nodes: Vec::new(), expanded: true }
    }
    pub fn is_empty(&self) -> bool { self.nodes.is_empty() }
    pub fn num_direct_nodes(&self) -> i64 { self.nodes.len() as i64 }
    pub fn num_nodes_total(&self) -> i64 {
        self.nodes.iter().map(|n| 1 + n.as_group().map(|g| g.num_nodes_total()).unwrap_or(0)).sum()
    }
    pub fn layers(&self) -> Vec<&Layer> {
        let mut out = Vec::new();
        for node in &self.nodes {
            match &node.kind {
                TreeNodeKind::Layer(l) => out.push(l),
                TreeNodeKind::Group(g) => out.extend(g.layers()),
            }
        }
        out
    }
    pub fn find_node_by_name(&self, name: &str) -> Option<&TreeNode> {
        for node in &self.nodes {
            if node.name == name { return Some(node); }
            if let Some(g) = node.as_group() {
                if let Some(found) = g.find_node_by_name(name) { return Some(found); }
            }
        }
        None
    }
    pub fn add_node(&mut self, node: TreeNode) -> &mut TreeNode {
        self.nodes.push(node);
        self.nodes.last_mut().unwrap()
    }
    pub fn move_node_up(&mut self, index: usize, step: usize) {
        let target = index.saturating_sub(step.max(1));
        if index < self.nodes.len() && target != index {
            let node = self.nodes.remove(index);
            self.nodes.insert(target, node);
        }
    }
    pub fn move_node_down(&mut self, index: usize, step: usize) {
        if index < self.nodes.len() {
            let target = (index + step.max(1)).min(self.nodes.len() - 1);
            let node = self.nodes.remove(index);
            self.nodes.insert(target, node);
        }
    }
    pub fn move_node_top(&mut self, index: usize) { self.move_node_up(index, usize::MAX / 2); }
    pub fn move_node_bottom(&mut self, index: usize) { self.move_node_down(index, usize::MAX / 2); }
    pub fn unlink_node(&mut self, index: usize, keep_children: bool) -> bool {
        if index >= self.nodes.len() { return false; }
        let node = self.nodes.remove(index);
        if keep_children {
            if let TreeNodeKind::Group(group) = node.kind {
                for (i, child) in group.nodes.into_iter().enumerate() {
                    self.nodes.insert(index + i, child);
                }
            }
        }
        true
    }
    pub fn is_expanded(&self) -> bool { self.expanded }
    pub fn set_expanded(&mut self, expanded: bool) { self.expanded = expanded; }
}

#[derive(Default)]
pub struct GreasePencil {
    pub name: String,
    pub drawings: Vec<Drawing>,
    pub root_group: LayerGroup,
    pub active_node_name: Option<String>,
    pub material_names: Vec<String>,
}
impl GreasePencil {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Self::default() }
    }
    pub fn drawing(&self, index: usize) -> Option<&Drawing> { self.drawings.get(index) }
    pub fn layers(&self) -> Vec<&Layer> { self.root_group.layers() }
    pub fn has_active_layer(&self) -> bool {
        self.active_node_name.as_deref()
            .and_then(|n| self.root_group.find_node_by_name(n))
            .map(|n| n.is_layer()).unwrap_or(false)
    }
    pub fn has_active_group(&self) -> bool {
        self.active_node_name.as_deref()
            .and_then(|n| self.root_group.find_node_by_name(n))
            .map(|n| n.is_group()).unwrap_or(false)
    }
    pub fn stroke_point_count(&self) -> i32 {
        self.drawings.iter().map(|d| d.points_num() as i32).sum()
    }
    pub fn material_index_get_by_name(&self, name: &str) -> i32 {
        self.material_names.iter().position(|n| n == name).map(|i| i as i32).unwrap_or(-1)
    }
    pub fn material_ensure_by_name(&mut self, name: &str) -> i32 {
        let existing = self.material_index_get_by_name(name);
        if existing >= 0 { return existing; }
        self.material_names.push(name.to_string());
        self.material_names.len() as i32 - 1
    }
    pub fn material_index_remove(&mut self, index: usize) {
        if index < self.material_names.len() { self.material_names.remove(index); }
    }
}

/// Ensure every layer/group has a non-empty, unique name.
pub fn ensure_non_empty_layer_names(grease_pencil: &mut GreasePencil) {
    fn fix(group: &mut LayerGroup, seen: &mut Vec<String>, counter: &mut i32) {
        for node in &mut group.nodes {
            if node.name.is_empty() || seen.contains(&node.name) {
                *counter += 1;
                node.name = format!("Layer {}", counter);
            }
            seen.push(node.name.clone());
            if let Some(g) = node.as_group_mut() { fix(g, seen, counter); }
        }
    }
    fix(&mut grease_pencil.root_group, &mut Vec::new(), &mut 0);
}
pub fn bke_grease_pencil_add(name: &str) -> GreasePencil { GreasePencil::new(name) }
pub fn bke_grease_pencil_new_nomain() -> GreasePencil { GreasePencil::new("") }
pub fn bke_grease_pencil_stroke_point_count(gp: &GreasePencil) -> i32 { gp.stroke_point_count() }
/// Cyclic reference check reduced to name identity in this port.
pub fn bke_grease_pencil_references_cyclic_check(a: &GreasePencil, b: &GreasePencil) -> bool {
    !a.name.is_empty() && a.name == b.name
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layer_frames_and_tree() {
        let mut gp = bke_grease_pencil_add("GP");
        let mut drawing = Drawing::new();
        drawing.add_stroke(&[[0.0; 3], [1.0, 0.0, 0.0]], 0.1);
        gp.drawings.push(drawing);
        let node = gp.root_group.add_node(TreeNode::new_layer("Lines"));
        node.as_layer_mut().unwrap().frames.insert(1,
            GreasePencilFrame { drawing_index: 0, duration: 0, flag: 0 });
        node.as_layer_mut().unwrap().add_frame(10, 0);
        let layer = gp.layers()[0];
        assert_eq!(layer.drawing_index_at(5), 0);
        assert_eq!(layer.get_frame_duration_at(5), 9);
        assert_eq!(gp.stroke_point_count(), 2);
        gp.active_node_name = Some("Lines".into());
        assert!(gp.has_active_layer());
    }
}
