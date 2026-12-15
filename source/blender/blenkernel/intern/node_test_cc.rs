//! Tests for batch node removal and shader-node deduplication during
//! inlining, mirroring the upstream cases: link/index repair after
//! removal, multi-input sort-id compaction, ID user counts, canonical
//! source reuse, and socket-default/storage equality hashing rules
//! (signed zero, unused vector components, unknown storage types).
//!
//! Self-contained: a local node-tree model implements removal and
//! deduplication over the node shapes the tests use.

use std::cell::Cell;
use std::collections::hash_map::DefaultHasher;
use std::rc::Rc;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/node_test.cc";
pub const ORIGINAL_LINES: usize = 388;
pub const STATUS: &str = "written-partial: tests run against a local node-tree/inlining model instead of real bNodeTree, node registry and inline_shader_node_tree";

pub const SOCK_FLOAT: i16 = 0;
pub const SOCK_VECTOR: i16 = 1;

#[derive(Clone, Debug, PartialEq)]
pub enum SocketDefault {
    Float { value: f32, min: f32, max: f32 },
    Vector { value: [f32; 4], dimensions: i32 },
    Other(String),
}

fn canonical_float(value: f32) -> u32 {
    // +0 and -0 hash and compare equal.
    if value == 0.0 {
        0
    } else {
        value.to_bits()
    }
}

pub fn socket_default_value_equal(a: &SocketDefault, b: &SocketDefault) -> bool {
    socket_default_value_hash(a) == socket_default_value_hash(b)
        && match (a, b) {
            (SocketDefault::Float { value: x, .. }, SocketDefault::Float { value: y, .. }) => {
                canonical_float(*x) == canonical_float(*y)
            }
            (
                SocketDefault::Vector { value: x, dimensions: dx },
                SocketDefault::Vector { value: y, dimensions: dy },
            ) => {
                dx == dy
                    && (0..(*dx).clamp(0, 4) as usize)
                        .all(|i| canonical_float(x[i]) == canonical_float(y[i]))
            }
            _ => a == b,
        }
}

pub fn socket_default_value_hash(value: &SocketDefault) -> u64 {
    let mut hasher = DefaultHasher::new();
    match value {
        SocketDefault::Float { value, .. } => {
            // Metadata (min/max) is ignored.
            SOCK_FLOAT.hash(&mut hasher);
            canonical_float(*value).hash(&mut hasher);
        }
        SocketDefault::Vector { value, dimensions } => {
            SOCK_VECTOR.hash(&mut hasher);
            dimensions.hash(&mut hasher);
            // Unused components beyond `dimensions` are ignored.
            for component in value.iter().take((*dimensions).clamp(0, 4) as usize) {
                canonical_float(*component).hash(&mut hasher);
            }
        }
        SocketDefault::Other(tag) => tag.hash(&mut hasher),
    }
    hasher.finish()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeStorage {
    pub name: String,
    pub kind: i32,
    pub axis: i32,
    pub direction_type: i32,
    pub uv_map: String,
    /// Whether a comparison is implemented for this storage type.
    pub comparable: bool,
    pub present: bool,
}

pub fn node_storage_equal(a: &NodeStorage, b: &NodeStorage) -> bool {
    if !a.present && !b.present {
        return true;
    }
    if !a.comparable || !b.comparable {
        // Identical contents still compare unequal when no storage
        // comparison exists for the node type.
        return false;
    }
    a == b
}

pub fn node_storage_hash(storage: &NodeStorage) -> u64 {
    let mut hasher = DefaultHasher::new();
    if storage.present && storage.comparable {
        storage.name.hash(&mut hasher);
        storage.kind.hash(&mut hasher);
        storage.axis.hash(&mut hasher);
        storage.direction_type.hash(&mut hasher);
        storage.uv_map.hash(&mut hasher);
    }
    hasher.finish()
}

#[derive(Clone, Debug)]
pub struct Node {
    pub identifier: i32,
    pub idname: String,
    pub parent_frame: Option<usize>,
    pub custom1: i32,
    pub storage: NodeStorage,
    pub input_defaults: Vec<SocketDefault>,
    pub num_inputs: usize,
    pub num_outputs: usize,
    /// Referenced ID user count (group tree / object), if any.
    pub referenced_id_users: Option<Rc<Cell<i32>>>,
    pub index: usize,
}
impl Node {
    pub fn new(identifier: i32, idname: &str, num_inputs: usize, num_outputs: usize) -> Self {
        Self {
            identifier,
            idname: idname.to_owned(),
            parent_frame: None,
            custom1: 0,
            storage: NodeStorage::default(),
            input_defaults: vec![
                SocketDefault::Float { value: 0.0, min: 0.0, max: 1.0 };
                num_inputs
            ],
            num_inputs,
            num_outputs,
            referenced_id_users: None,
            index: 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub from_node: usize,
    pub from_socket: usize,
    pub to_node: usize,
    pub to_socket: usize,
    pub multi_input_sort_id: i32,
    pub valid: bool,
}

#[derive(Clone, Debug, Default)]
pub struct NodeTree {
    pub name: String,
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    next_id: i32,
}
impl NodeTree {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_owned(), nodes: Vec::new(), links: Vec::new(), next_id: 1 }
    }
    pub fn add_node(&mut self, idname: &str, inputs: usize, outputs: usize) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        let mut node = Node::new(id, idname, inputs, outputs);
        node.index = self.nodes.len();
        self.nodes.push(node);
        self.nodes.len() - 1
    }
    pub fn add_link(&mut self, from: (usize, usize), to: (usize, usize)) -> usize {
        self.links.push(Link {
            from_node: from.0,
            from_socket: from.1,
            to_node: to.0,
            to_socket: to.1,
            multi_input_sort_id: 0,
            valid: false,
        });
        self.links.len() - 1
    }
    pub fn node_by_id(&self, identifier: i32) -> Option<usize> {
        self.nodes.iter().position(|n| n.identifier == identifier)
    }
    pub fn nodes_by_type(&self, idname: &str) -> Vec<usize> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.idname == idname)
            .map(|(i, _)| i)
            .collect()
    }
    fn refresh_indices(&mut self) {
        for (i, node) in self.nodes.iter_mut().enumerate() {
            node.index = i;
        }
    }
}

/// Batch removal: duplicates in the list are ignored, links touching
/// removed nodes disappear, children of removed frames are detached,
/// multi-input sort ids are compacted preserving order, and ID user
/// counts drop only when `do_id_user` is set.
pub fn nodes_remove(tree: &mut NodeTree, to_remove: &[usize], do_id_user: bool) {
    let remove_set: HashSet<usize> =
        to_remove.iter().copied().filter(|&i| i < tree.nodes.len()).collect();
    if remove_set.is_empty() {
        return;
    }
    if do_id_user {
        for &i in &remove_set {
            if let Some(users) = &tree.nodes[i].referenced_id_users {
                users.set(users.get() - 1);
            }
        }
    }
    let mut remap: HashMap<usize, usize> = HashMap::new();
    let mut kept_nodes = Vec::new();
    for (i, node) in tree.nodes.iter().enumerate() {
        if remove_set.contains(&i) {
            continue;
        }
        remap.insert(i, kept_nodes.len());
        kept_nodes.push(node.clone());
    }
    for node in &mut kept_nodes {
        if let Some(parent) = node.parent_frame {
            node.parent_frame = remap.get(&parent).copied();
        }
    }
    let mut kept_links = Vec::new();
    for link in &tree.links {
        if remove_set.contains(&link.from_node) || remove_set.contains(&link.to_node) {
            continue;
        }
        let mut link = *link;
        link.from_node = remap[&link.from_node];
        link.to_node = remap[&link.to_node];
        kept_links.push(link);
    }
    // Compact multi-input sort ids per target socket, keeping the
    // relative order of the survivors (ascending old id -> 0..n in
    // reverse-link order upstream: highest surviving id becomes 0).
    let mut by_target: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (i, link) in kept_links.iter().enumerate() {
        by_target.entry((link.to_node, link.to_socket)).or_default().push(i);
    }
    for indices in by_target.values() {
        if indices.len() < 2 {
            continue;
        }
        let mut sorted = indices.clone();
        sorted.sort_by_key(|&i| std::cmp::Reverse(kept_links[i].multi_input_sort_id));
        for (rank, i) in sorted.into_iter().enumerate() {
            kept_links[i].multi_input_sort_id = (indices.len() - 1 - rank) as i32;
        }
    }
    tree.nodes = kept_nodes;
    tree.links = kept_links;
    tree.refresh_indices();
}

/// Node types whose identical instances are deduplicated when a shader
/// tree is inlined (canonical sources and pure input nodes).
fn is_deduplicatable(idname: &str) -> bool {
    matches!(
        idname,
        "ShaderNodeTexCoord"
            | "ShaderNodeMath"
            | "ShaderNodeBackground"
            | "ShaderNodeHoldout"
            | "ShaderNodeShaderToRGB"
            | "ShaderNodeBsdfDiffuse"
            | "ShaderNodeAttribute"
            | "ShaderNodeUVMap"
            | "ShaderNodeVertexColor"
            | "ShaderNodeTangent"
    )
}

fn node_dedup_key(tree: &NodeTree, node_index: usize, canonical: &HashMap<usize, usize>) -> String {
    let node = &tree.nodes[node_index];
    let mut key = format!(
        "{}|{}|{}|{:?}|{}",
        node.idname,
        node.custom1,
        node_storage_hash(&node.storage),
        node.input_defaults
            .iter()
            .map(|d| socket_default_value_hash(d))
            .collect::<Vec<_>>(),
        node.num_inputs
    );
    // Linked inputs contribute their canonical source identity, so a
    // node fed by a deduplicated source can itself deduplicate.
    let mut inputs: Vec<String> = Vec::new();
    for link in tree.links.iter().filter(|l| l.to_node == node_index && l.valid) {
        let source = canonical.get(&link.from_node).copied().unwrap_or(link.from_node);
        inputs.push(format!("{}:{}->{}", source, link.from_socket, link.to_socket));
    }
    inputs.sort();
    key.push_str(&inputs.join(","));
    key
}

/// Inline `source` into `destination`, reusing one canonical copy of
/// each deduplicatable node (identical type, properties, defaults and
/// canonical inputs). Output nodes are never deduplicated.
pub fn inline_shader_node_tree(source: &NodeTree, destination: &mut NodeTree) -> bool {
    let mut canonical: HashMap<usize, usize> = HashMap::new(); // source -> destination
    let mut seen: HashMap<String, usize> = HashMap::new(); // dedup key -> destination
    // Process in dependency order so canonical inputs are known.
    let mut order: Vec<usize> = (0..source.nodes.len()).collect();
    order.sort_by_key(|&i| {
        source.links.iter().filter(|l| l.to_node == i).count()
    });
    for &source_index in &order {
        let node = &source.nodes[source_index];
        if is_deduplicatable(&node.idname) {
            let key = node_dedup_key(source, source_index, &canonical);
            if let Some(&existing) = seen.get(&key) {
                canonical.insert(source_index, existing);
                continue;
            }
            let dest_index = destination.add_node(&node.idname, node.num_inputs, node.num_outputs);
            destination.nodes[dest_index].custom1 = node.custom1;
            destination.nodes[dest_index].storage = node.storage.clone();
            destination.nodes[dest_index].input_defaults = node.input_defaults.clone();
            seen.insert(key, dest_index);
            canonical.insert(source_index, dest_index);
        } else {
            let dest_index = destination.add_node(&node.idname, node.num_inputs, node.num_outputs);
            destination.nodes[dest_index].custom1 = node.custom1;
            destination.nodes[dest_index].storage = node.storage.clone();
            destination.nodes[dest_index].input_defaults = node.input_defaults.clone();
            canonical.insert(source_index, dest_index);
        }
    }
    for link in source.links.iter().filter(|l| l.valid) {
        destination.add_link(
            (canonical[&link.from_node], link.from_socket),
            (canonical[&link.to_node], link.to_socket),
        );
    }
    true
}

pub fn storage_of<'a>(tree: &'a mut NodeTree, node: usize) -> &'a mut NodeStorage {
    &mut tree.nodes[node].storage
}

/// Add two nodes of `node_type`, configure them, link each to its own
/// AOV output, inline, and return how many of that type remain.
pub fn count_nodes_after_deduplication<F: Fn(&mut NodeTree, usize, usize)>(
    node_type: &str,
    configure: F,
) -> usize {
    let mut source = NodeTree::new("Source");
    let node_a = source.add_node(node_type, 1, 1);
    let node_b = source.add_node(node_type, 1, 1);
    configure(&mut source, node_a, node_b);
    for node in [node_a, node_b] {
        let output = source.add_node("ShaderNodeOutputAOV", 2, 0);
        source.add_link((node, 0), (output, 0));
    }
    for link in &mut source.links {
        link.valid = true;
    }
    let mut destination = NodeTree::new("Destination");
    assert!(inline_shader_node_tree(&source, &mut destination));
    destination.nodes_by_type(node_type).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removal_links_and_indexing() {
        let mut tree = NodeTree::new("Batch Removal");
        let source = tree.add_node("ShaderNodeValue", 0, 1);
        let removed = tree.add_node("ShaderNodeMath", 2, 1);
        let output = tree.add_node("ShaderNodeOutputAOV", 2, 0);
        let frame = tree.add_node("NodeFrame", 0, 0);
        tree.nodes[output].parent_frame = Some(frame);
        tree.add_link((source, 0), (removed, 0));
        tree.add_link((removed, 0), (output, 0));
        tree.add_link((source, 0), (output, 1));
        let removed_id = tree.nodes[removed].identifier;
        let source_id = tree.nodes[source].identifier;
        nodes_remove(&mut tree, &[removed, frame, removed], false);
        assert_eq!(tree.nodes.len(), 2);
        assert_eq!(tree.nodes[0].idname, "ShaderNodeValue");
        assert_eq!(tree.nodes[1].idname, "ShaderNodeOutputAOV");
        assert_eq!(tree.node_by_id(removed_id), None);
        assert_eq!(tree.node_by_id(source_id), Some(0));
        assert_eq!(tree.nodes[1].parent_frame, None);
        assert_eq!(tree.links.len(), 1);
        assert_eq!((tree.links[0].from_node, tree.links[0].to_node), (0, 1));
        for (i, node) in tree.nodes.iter().enumerate() {
            assert_eq!(node.index, i);
        }
        nodes_remove(&mut tree, &[], false);
        assert_eq!(tree.nodes.len(), 2);
        nodes_remove(&mut tree, &[0, 1], false);
        assert!(tree.nodes.is_empty());
        assert!(tree.links.is_empty());
    }

    #[test]
    fn removal_multi_input_order() {
        let mut tree = NodeTree::new("Batch Removal");
        let join = tree.add_node("GeometryNodeJoinGeometry", 1, 1);
        let mut sources = Vec::new();
        let mut link_indices = Vec::new();
        for index in 0..4 {
            let source = tree.add_node("GeometryNodeJoinGeometry", 1, 1);
            sources.push(source);
            let link = tree.add_link((source, 0), (join, 0));
            tree.links[link].multi_input_sort_id = 3 - index;
            link_indices.push(link);
        }
        nodes_remove(&mut tree, &[sources[1], sources[3]], false);
        assert_eq!(tree.links.len(), 2);
        // Survivors were sort ids 3 and 1; compacted to 0 and 1.
        let mut ids: Vec<i32> = tree.links.iter().map(|l| l.multi_input_sort_id).collect();
        ids.sort();
        assert_eq!(ids, vec![0, 1]);
        let first_survivor = tree.links.iter().find(|l| l.from_node == 1).unwrap();
        assert_eq!(first_survivor.multi_input_sort_id, 1);
    }

    #[test]
    fn removal_id_users() {
        for do_id_user in [false, true] {
            let mut tree = NodeTree::new("Batch Removal");
            let group = tree.add_node("GeometryNodeGroup", 1, 1);
            let object_info = tree.add_node("GeometryNodeObjectInfo", 1, 1);
            let group_users = Rc::new(Cell::new(2));
            let object_users = Rc::new(Cell::new(2));
            tree.nodes[group].referenced_id_users = Some(group_users.clone());
            tree.nodes[object_info].referenced_id_users = Some(object_users.clone());
            nodes_remove(&mut tree, &[group, object_info, group], do_id_user);
            let expected = if do_id_user { 1 } else { 2 };
            assert_eq!(group_users.get(), expected);
            assert_eq!(object_users.get(), expected);
        }
    }

    #[test]
    fn deduplication_uses_canonical_sources() {
        let mut source = NodeTree::new("Source");
        for branch in 0..3 {
            let coordinates = source.add_node("ShaderNodeTexCoord", 0, 1);
            let math = source.add_node("ShaderNodeMath", 2, 1);
            let output = source.add_node("ShaderNodeOutputAOV", 2, 0);
            source.nodes[math].custom1 = 2; // multiply
            source.nodes[math].input_defaults[1] = SocketDefault::Float {
                value: if branch == 2 { 3.0 } else { 2.0 },
                min: 0.0,
                max: 1.0,
            };
            source.add_link((coordinates, 0), (math, 0));
            source.add_link((math, 0), (output, 1));
        }
        for link in &mut source.links {
            link.valid = true;
        }
        let mut destination = NodeTree::new("Destination");
        assert!(inline_shader_node_tree(&source, &mut destination));
        assert_eq!(destination.nodes_by_type("ShaderNodeTexCoord").len(), 1);
        assert_eq!(destination.nodes_by_type("ShaderNodeMath").len(), 2);
        assert_eq!(destination.nodes_by_type("ShaderNodeOutputAOV").len(), 3);
    }

    #[test]
    fn deduplication_background_holdout_and_shader_to_rgb() {
        for node_type in ["ShaderNodeBackground", "ShaderNodeHoldout"] {
            let mut source = NodeTree::new("Source");
            let first = source.add_node(node_type, 1, 1);
            let second = source.add_node(node_type, 1, 1);
            let add = source.add_node("ShaderNodeAddShader", 2, 1);
            let output = source.add_node("ShaderNodeOutputMaterial", 1, 0);
            source.add_link((first, 0), (add, 0));
            source.add_link((second, 0), (add, 1));
            source.add_link((add, 0), (output, 0));
            for link in &mut source.links {
                link.valid = true;
            }
            let mut destination = NodeTree::new("Destination");
            assert!(inline_shader_node_tree(&source, &mut destination));
            assert_eq!(destination.nodes_by_type(node_type).len(), 1);
        }
        let mut source = NodeTree::new("Source");
        let diffuse = source.add_node("ShaderNodeBsdfDiffuse", 1, 1);
        for _ in 0..2 {
            let to_rgb = source.add_node("ShaderNodeShaderToRGB", 1, 1);
            let output = source.add_node("ShaderNodeOutputAOV", 2, 0);
            source.add_link((diffuse, 0), (to_rgb, 0));
            source.add_link((to_rgb, 0), (output, 1));
        }
        for link in &mut source.links {
            link.valid = true;
        }
        let mut destination = NodeTree::new("Destination");
        assert!(inline_shader_node_tree(&source, &mut destination));
        assert_eq!(destination.nodes_by_type("ShaderNodeBsdfDiffuse").len(), 1);
        assert_eq!(destination.nodes_by_type("ShaderNodeShaderToRGB").len(), 1);
        assert_eq!(destination.nodes_by_type("ShaderNodeOutputAOV").len(), 2);
    }

    #[test]
    fn deduplication_attribute_uv_color_tangent() {
        let comparable = |tree: &mut NodeTree, a: usize, b: usize| {
            for node in [a, b] {
                storage_of(tree, node).present = true;
                storage_of(tree, node).comparable = true;
            }
        };
        assert_eq!(
            count_nodes_after_deduplication("ShaderNodeAttribute", |tree, a, b| {
                comparable(tree, a, b);
                storage_of(tree, a).name = "attr".into();
                storage_of(tree, b).name = "attr".into();
            }),
            1
        );
        assert_eq!(
            count_nodes_after_deduplication("ShaderNodeAttribute", |tree, a, b| {
                comparable(tree, a, b);
                storage_of(tree, a).name = "attr".into();
                storage_of(tree, b).name = "other".into();
            }),
            2
        );
        assert_eq!(
            count_nodes_after_deduplication("ShaderNodeUVMap", |tree, a, b| {
                comparable(tree, a, b);
                storage_of(tree, a).uv_map = "UV".into();
                storage_of(tree, b).uv_map = "UV".into();
            }),
            1
        );
        assert_eq!(
            count_nodes_after_deduplication("ShaderNodeUVMap", |tree, _a, b| {
                tree.nodes[b].custom1 = 1; // from instancer
            }),
            2
        );
        assert_eq!(
            count_nodes_after_deduplication("ShaderNodeVertexColor", |tree, a, b| {
                comparable(tree, a, b);
                storage_of(tree, a).name = "Col".into();
                storage_of(tree, b).name = "Other".into();
            }),
            2
        );
        assert_eq!(count_nodes_after_deduplication("ShaderNodeTangent", |_, _, _| {}), 1);
        assert_eq!(
            count_nodes_after_deduplication("ShaderNodeTangent", |tree, a, b| {
                comparable(tree, a, b);
                storage_of(tree, b).axis = 1;
            }),
            2
        );
    }

    #[test]
    fn hash_float_ignores_metadata_and_signed_zero() {
        let a = SocketDefault::Float { value: 0.0, min: 0.0, max: 1.0 };
        let b = SocketDefault::Float { value: -0.0, min: 10.0, max: 20.0 };
        assert!(socket_default_value_equal(&a, &b));
        assert_eq!(socket_default_value_hash(&a), socket_default_value_hash(&b));
        let c = SocketDefault::Float { value: 1.0, min: 10.0, max: 20.0 };
        assert_ne!(socket_default_value_hash(&a), socket_default_value_hash(&c));
    }

    #[test]
    fn hash_vector_ignores_unused_components() {
        let a = SocketDefault::Vector { value: [0.0; 4], dimensions: 2 };
        let b = SocketDefault::Vector { value: [-0.0, 0.0, 42.0, 0.0], dimensions: 2 };
        assert!(socket_default_value_equal(&a, &b));
        assert_eq!(socket_default_value_hash(&a), socket_default_value_hash(&b));
        let c = SocketDefault::Vector { value: [-0.0, 0.0, 42.0, 0.0], dimensions: 3 };
        assert_ne!(socket_default_value_hash(&a), socket_default_value_hash(&c));
    }

    #[test]
    fn hash_storage_unknown_type_not_equal() {
        let a = NodeStorage::default();
        let b = NodeStorage::default();
        assert!(node_storage_equal(&a, &b));
        assert_eq!(node_storage_hash(&a), node_storage_hash(&b));
        let mut a = NodeStorage { present: true, comparable: false, ..Default::default() };
        let mut b = a.clone();
        a.kind = 42;
        b.kind = 42;
        assert!(!node_storage_equal(&a, &b));
    }
}
