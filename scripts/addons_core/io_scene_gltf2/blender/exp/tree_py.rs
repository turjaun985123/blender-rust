//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Virtual export tree: node records with the original type/parent
//! constants, natural name sorting, bone collection, and the full
//! filter pipeline (tag -> perform -> prune) over plain records.
//! Scene traversal constructing nodes from bpy objects is the
//! named omission; the tree algorithms themselves are modelled.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/tree.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1287;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy scene traversal/node construction omitted (node constants, sorting, bone queries, filter pipeline and bone-collection tree modelled over plain records)";

pub const HOOK_FILTER_TAG: &str = "gather_tree_filter_tag_hook";

/// VExportNode blender_type constants.
pub const OBJECT: u32 = 1;
pub const ARMATURE: u32 = 2;
pub const BONE: u32 = 3;
pub const LIGHT: u32 = 4;
pub const CAMERA: u32 = 5;
pub const COLLECTION: u32 = 6;
pub const INSTANCE: u32 = 7;
pub const INST_COLLECTION: u32 = 8;

/// Parent-type constants.
pub const NO_PARENT: u32 = 54;
pub const PARENT_OBJECT: u32 = 50;
pub const PARENT_BONE: u32 = 51;
pub const PARENT_BONE_RELATIVE: u32 = 52;
pub const PARENT_ROOT_BONE: u32 = 53;
pub const PARENT_BONE_BONE: u32 = 55;

/// Children-type constants (instance collections).
pub const CHILDREN_REAL: u32 = 90;
pub const CHILDREN_IS_IN_COLLECTION: u32 = 91;

/// Natural sort key: split digit runs so "Bone.2" < "Bone.10".
pub fn natural_sort_key(name: &str) -> Vec<NaturalPart> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut cur_digit: Option<bool> = None;
    for ch in name.chars() {
        let digit = ch.is_ascii_digit();
        if cur_digit == Some(digit) || cur.is_empty() {
            cur.push(ch);
            cur_digit = Some(digit);
        } else {
            parts.push(part_of(&cur));
            cur = ch.to_string();
            cur_digit = Some(digit);
        }
    }
    if !cur.is_empty() {
        parts.push(part_of(&cur));
    }
    parts
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum NaturalPart {
    Text(String),
    Number(u64),
}

fn part_of(s: &str) -> NaturalPart {
    if s.chars().all(|c| c.is_ascii_digit()) {
        NaturalPart::Number(s.parse().unwrap_or(0))
    } else {
        NaturalPart::Text(s.to_string())
    }
}

pub fn sort_by_name(names: &mut [String]) {
    names.sort_by(|a, b| natural_sort_key(a).cmp(&natural_sort_key(b)));
}

/// Per-node filter flags; all default true except filtered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeFlagStatus {
    pub is_visible: bool,
    pub is_selected: bool,
    pub is_rendered: bool,
    pub is_filtered: bool,
}

impl Default for NodeFlagStatus {
    fn default() -> Self {
        NodeFlagStatus {
            is_visible: true,
            is_selected: true,
            is_rendered: true,
            is_filtered: false,
        }
    }
}

/// One virtual export node (plain-record form).
#[derive(Debug, Clone, PartialEq)]
pub struct VExportNode {
    pub uuid: usize,
    pub blender_type: u32,
    pub name: String,
    pub bone_name: Option<String>,
    pub children: Vec<usize>,
    /// child uuid -> CHILDREN_REAL / CHILDREN_IS_IN_COLLECTION
    pub children_type: Vec<(usize, u32)>,
    pub parent_uuid: Option<usize>,
    pub parent_type: u32,
    pub armature: Option<usize>,
    pub use_deform: Option<bool>,
    pub is_instancer: bool,
    pub force_as_empty: bool,
    pub flag_status: NodeFlagStatus,
    pub keep_tag: bool,
    // Inheritable-filter inputs (resolved from bpy by the caller).
    pub select_get: bool,
    pub visible_get: bool,
    pub hide_viewport: bool,
    pub all_collections_hide_viewport: bool,
    pub hide_render: bool,
    pub in_export_collection: bool,
    pub in_active_collection: bool,
}

impl VExportNode {
    pub fn new(uuid: usize, blender_type: u32, name: &str) -> Self {
        VExportNode {
            uuid,
            blender_type,
            name: name.to_string(),
            bone_name: None,
            children: Vec::new(),
            children_type: Vec::new(),
            parent_uuid: None,
            parent_type: NO_PARENT,
            armature: None,
            use_deform: None,
            is_instancer: false,
            force_as_empty: false,
            flag_status: NodeFlagStatus::default(),
            keep_tag: true,
            select_get: true,
            visible_get: true,
            hide_viewport: false,
            all_collections_hide_viewport: false,
            hide_render: false,
            in_export_collection: true,
            in_active_collection: true,
        }
    }
    pub fn add_child(&mut self, uuid: usize) {
        self.children.push(uuid);
    }
}

/// Filter settings (`filter_modes`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FilterSettings {
    pub gltf_visible: bool,
    pub gltf_selected: bool,
    pub gltf_renderable: bool,
    pub gltf_cameras: bool,
    pub gltf_lights: bool,
    pub gltf_def_bones: bool,
    pub gltf_hierarchy_full_collections: bool,
    pub gltf_armature_object_remove: bool,
    pub gltf_collection: bool,
    pub gltf_active_collection: bool,
    pub gltf_active_collection_with_nested: bool,
}

/// The virtual tree.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VExportTree {
    pub nodes: Vec<VExportNode>,
    pub roots: Vec<usize>,
    pub tree_truncated: bool,
}

impl VExportTree {
    pub fn node(&self, uuid: usize) -> Option<&VExportNode> {
        self.nodes.iter().find(|n| n.uuid == uuid)
    }
    fn node_mut(&mut self, uuid: usize) -> Option<&mut VExportNode> {
        self.nodes.iter_mut().find(|n| n.uuid == uuid)
    }
    pub fn add_node(&mut self, node: VExportNode) {
        if node.parent_uuid.is_none() {
            self.roots.push(node.uuid);
        }
        self.nodes.push(node);
    }
    pub fn add_children(&mut self, parent: usize, child: usize) {
        if let Some(p) = self.node_mut(parent) {
            p.add_child(child);
        }
        if let Some(c) = self.node_mut(child) {
            c.parent_uuid = Some(parent);
        }
        self.roots.retain(|r| *r != child);
    }

    /// All bone uuids under an armature, depth-first.
    pub fn get_all_bones(&self, uuid: usize) -> Vec<usize> {
        let Some(node) = self.node(uuid) else { return Vec::new() };
        if node.blender_type != ARMATURE {
            return Vec::new();
        }
        let mut out = Vec::new();
        for child in &node.children {
            self.collect_bones(*child, &mut out);
        }
        out
    }

    fn collect_bones(&self, uuid: usize, out: &mut Vec<usize>) {
        let Some(node) = self.node(uuid) else { return };
        if node.blender_type == BONE {
            out.push(uuid);
            for child in &node.children {
                self.collect_bones(*child, out);
            }
        }
    }

    /// Root bones of an armature; deform-only when requested.
    pub fn get_root_bones_uuid(&self, uuid: usize, def_bones_only: bool) -> Vec<usize> {
        let Some(node) = self.node(uuid) else { return Vec::new() };
        if node.blender_type != ARMATURE {
            return Vec::new();
        }
        node.children
            .iter()
            .copied()
            .filter(|c| self.node(*c).map(|n| n.blender_type) == Some(BONE))
            .filter(|c| {
                !def_bones_only
                    || self.node(*c).and_then(|n| n.use_deform) == Some(true)
            })
            .collect()
    }

    pub fn get_all_node_of_type(&self, node_type: u32) -> Vec<usize> {
        self.nodes
            .iter()
            .filter(|n| n.blender_type == node_type)
            .map(|n| n.uuid)
            .collect()
    }

    /// Full filter pipeline: tag, perform, prune empty
    /// collections and filtered nodes.
    pub fn filter(&mut self, settings: &FilterSettings) {
        let roots = self.roots.clone();
        for r in roots {
            self.recursive_filter_tag(r, NodeFlagStatus::default(), false, false, settings);
        }
        let roots = self.roots.clone();
        for r in roots {
            self.recursive_filter(r, None, settings);
        }
        self.remove_empty_collections(settings);
        self.remove_filtered_nodes();
    }

    fn recursive_filter_tag(
        &mut self,
        uuid: usize,
        parent_status: NodeFlagStatus,
        in_instance: bool,
        instance_filtered: bool,
        s: &FilterSettings,
    ) {
        if in_instance {
            if let Some(n) = self.node_mut(uuid) {
                n.flag_status.is_selected = parent_status.is_selected;
                n.flag_status.is_visible = parent_status.is_visible;
                n.flag_status.is_rendered = parent_status.is_rendered;
                n.flag_status.is_filtered = instance_filtered;
            }
        }
        self.node_filter_not_inheritable(uuid, s);
        self.node_filter_inheritable(uuid, in_instance, s);

        // keep_tag computation.
        let (is_bone, armature_uuid, mut keep) = match self.node(uuid) {
            Some(n) => (n.bone_name.is_some(), n.armature, !n.flag_status.is_filtered),
            None => return,
        };
        if !is_bone {
            if let Some(n) = self.node(uuid) {
                if s.gltf_visible {
                    keep = keep && n.flag_status.is_visible;
                }
                if s.gltf_selected {
                    keep = keep && n.flag_status.is_selected;
                }
                if s.gltf_renderable {
                    keep = keep && n.flag_status.is_rendered;
                }
            }
        } else if let Some(arm) = armature_uuid {
            if let Some(a) = self.node(arm) {
                if s.gltf_visible {
                    keep = keep && a.flag_status.is_visible;
                }
                if s.gltf_selected {
                    keep = keep && a.flag_status.is_selected;
                }
                if s.gltf_renderable {
                    keep = keep && a.flag_status.is_rendered;
                }
            }
        }
        if let Some(n) = self.node_mut(uuid) {
            n.keep_tag = keep;
        }

        let (children, blender_type, is_instancer, children_type, status) =
            match self.node(uuid) {
                Some(n) => (
                    n.children.clone(),
                    n.blender_type,
                    n.is_instancer,
                    n.children_type.clone(),
                    n.flag_status,
                ),
                None => return,
            };
        for child in children {
            if blender_type == INST_COLLECTION || is_instancer {
                let ctype = children_type
                    .iter()
                    .find(|(c, _)| *c == child)
                    .map(|(_, t)| *t);
                if ctype == Some(CHILDREN_IS_IN_COLLECTION) {
                    let new_filtered = if in_instance {
                        instance_filtered
                    } else {
                        status.is_filtered
                    };
                    self.recursive_filter_tag(child, status, true, new_filtered, s);
                } else {
                    self.recursive_filter_tag(child, status, in_instance, instance_filtered, s);
                }
            } else {
                self.recursive_filter_tag(child, status, in_instance, instance_filtered, s);
            }
        }

        if !s.gltf_hierarchy_full_collections && blender_type == COLLECTION {
            if let Some(n) = self.node_mut(uuid) {
                n.keep_tag = false;
            }
        }
    }

    fn node_filter_not_inheritable(&mut self, uuid: usize, s: &FilterSettings) {
        let Some(n) = self.node(uuid) else { return };
        let (ty, use_deform, non_bone_children) = (
            n.blender_type,
            n.use_deform,
            n.children
                .iter()
                .filter(|c| self.node(**c).map(|x| x.blender_type) != Some(BONE))
                .count(),
        );
        let filtered = (ty == CAMERA && !s.gltf_cameras)
            || (ty == LIGHT && !s.gltf_lights)
            || (ty == BONE
                && s.gltf_def_bones
                && use_deform == Some(false)
                && non_bone_children == 0);
        if filtered {
            if let Some(n) = self.node_mut(uuid) {
                n.flag_status.is_filtered = true;
            }
        }
    }

    fn node_filter_inheritable(&mut self, uuid: usize, in_instance: bool, s: &FilterSettings) {
        let Some(n) = self.node(uuid) else { return };
        if n.blender_type == COLLECTION {
            return;
        }
        let facts = (
            n.select_get,
            n.visible_get,
            n.hide_viewport,
            n.all_collections_hide_viewport,
            n.hide_render,
            n.in_export_collection,
            n.in_active_collection,
        );
        if let Some(n) = self.node_mut(uuid) {
            if !in_instance && !facts.0 {
                n.flag_status.is_selected = false;
            }
            if !in_instance && !facts.1 {
                n.flag_status.is_visible = false;
            }
            if facts.2 || facts.3 {
                n.flag_status.is_visible = false;
            }
            if facts.4 {
                n.flag_status.is_rendered = false;
            }
            if !in_instance && s.gltf_collection && !facts.5 {
                n.flag_status.is_filtered = true;
            }
            if s.gltf_active_collection && !facts.6 {
                n.flag_status.is_filtered = true;
            }
        }
    }

    fn recursive_filter(
        &mut self,
        uuid: usize,
        parent_kept_uuid: Option<usize>,
        s: &FilterSettings,
    ) {
        let Some(node) = self.node(uuid) else { return };
        let children = node.children.clone();
        let keep = node.keep_tag;
        let parent_uuid = node.parent_uuid;
        let blender_type = node.blender_type;
        let new_parent_kept = if !keep {
            if let Some(parent) = parent_uuid {
                if let Some(p) = self.node_mut(parent) {
                    p.children.retain(|c| *c != uuid);
                }
                if blender_type == ARMATURE && s.gltf_armature_object_remove {
                    if let Some(n) = self.node_mut(uuid) {
                        n.parent_uuid = None;
                    }
                }
            } else {
                self.roots.retain(|r| *r != uuid);
            }
            parent_kept_uuid
        } else {
            if parent_kept_uuid != parent_uuid && parent_kept_uuid.is_some() {
                self.tree_truncated = true;
                let pk = parent_kept_uuid.unwrap();
                if let Some(p) = self.node_mut(pk) {
                    if !p.children.contains(&uuid) {
                        p.children.push(uuid);
                    }
                }
            }
            if parent_uuid.is_some() && parent_kept_uuid.is_none() {
                self.tree_truncated = true;
                if !self.roots.contains(&uuid) {
                    self.roots.push(uuid);
                }
            }
            if let Some(n) = self.node_mut(uuid) {
                n.parent_uuid = parent_kept_uuid;
            }
            Some(uuid)
        };
        for child in children {
            self.recursive_filter(child, new_parent_kept, s);
        }
    }

    fn remove_empty_collections(&mut self, s: &FilterSettings) {
        if !s.gltf_hierarchy_full_collections {
            return;
        }
        // Iteratively drop collection nodes with no kept children.
        loop {
            let empty: Vec<usize> = self
                .nodes
                .iter()
                .filter(|n| n.blender_type == COLLECTION && n.children.is_empty())
                .map(|n| n.uuid)
                .collect();
            if empty.is_empty() {
                break;
            }
            for uuid in &empty {
                if let Some(parent) = self.node(*uuid).and_then(|n| n.parent_uuid) {
                    if let Some(p) = self.node_mut(parent) {
                        p.children.retain(|c| c != uuid);
                    }
                }
                self.roots.retain(|r| r != uuid);
            }
            self.nodes.retain(|n| !empty.contains(&n.uuid));
        }
    }

    fn remove_filtered_nodes(&mut self) {
        let kept: Vec<usize> = self
            .nodes
            .iter()
            .filter(|n| n.keep_tag)
            .map(|n| n.uuid)
            .collect();
        self.nodes.retain(|n| n.keep_tag);
        for n in self.nodes.iter_mut() {
            n.children.retain(|c| kept.contains(c));
        }
        self.roots.retain(|r| kept.contains(r));
    }

    /// Unused skins: armatures no kept node references.
    pub fn get_unused_skins(&self, skin_armatures: &[usize]) -> Vec<usize> {
        skin_armatures
            .iter()
            .copied()
            .filter(|a| !self.nodes.iter().any(|n| n.armature == Some(*a) && n.keep_tag))
            .collect()
    }
}

/// Bone collection tree (visibility propagation).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoneCollection {
    pub name: String,
    pub children: Vec<String>,
    pub bones: Vec<String>,
    pub is_visible: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoneCollectionTree {
    pub collections: Vec<BoneCollection>,
}

impl BoneCollectionTree {
    pub fn add_collection(&mut self, name: &str) {
        if !self.collections.iter().any(|c| c.name == name) {
            self.collections.push(BoneCollection {
                name: name.to_string(),
                is_visible: true,
                ..Default::default()
            });
        }
    }
    pub fn add_bone(&mut self, bone_name: &str, collection_name: &str) {
        self.add_collection(collection_name);
        if let Some(c) = self.collections.iter_mut().find(|c| c.name == collection_name) {
            c.bones.push(bone_name.to_string());
        }
    }
    /// Bone visibility: visible when any containing collection is.
    pub fn bone_visibility(&self, bone_name: &str) -> bool {
        self.collections
            .iter()
            .filter(|c| c.bones.iter().any(|b| b == bone_name))
            .any(|c| c.is_visible)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_sort() {
        let mut names = vec!["Bone.10".to_string(), "Bone.2".to_string()];
        sort_by_name(&mut names);
        assert_eq!(names, vec!["Bone.2", "Bone.10"]);
    }

    #[test]
    fn filter_prunes_hidden_and_reparents() {
        let mut tree = VExportTree::default();
        tree.add_node(VExportNode::new(0, OBJECT, "Root"));
        let mut hidden = VExportNode::new(1, OBJECT, "Hidden");
        hidden.visible_get = false;
        tree.add_node(hidden);
        tree.add_node(VExportNode::new(2, OBJECT, "Child"));
        tree.add_children(0, 1);
        tree.add_children(1, 2);
        let settings = FilterSettings {
            gltf_visible: true,
            gltf_cameras: true,
            gltf_lights: true,
            ..Default::default()
        };
        tree.filter(&settings);
        assert!(tree.node(1).is_none());
        // Child kept and reparented to root (tree truncated).
        assert_eq!(tree.node(2).unwrap().parent_uuid, Some(0));
        assert!(tree.tree_truncated);
    }

    #[test]
    fn bones_queries() {
        let mut tree = VExportTree::default();
        tree.add_node(VExportNode::new(0, ARMATURE, "Arm"));
        let mut b1 = VExportNode::new(1, BONE, "Hips");
        b1.bone_name = Some("Hips".into());
        b1.use_deform = Some(true);
        tree.add_node(b1);
        let mut b2 = VExportNode::new(2, BONE, "Ctrl");
        b2.bone_name = Some("Ctrl".into());
        b2.use_deform = Some(false);
        tree.add_node(b2);
        tree.add_children(0, 1);
        tree.add_children(0, 2);
        assert_eq!(tree.get_all_bones(0), vec![1, 2]);
        assert_eq!(tree.get_root_bones_uuid(0, true), vec![1]);
    }
}
