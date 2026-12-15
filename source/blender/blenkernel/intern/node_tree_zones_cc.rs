// Node-tree zone discovery.
//
// A zone is the region between a paired input/output node (simulation,
// repeat, closure, ...). Discovery propagates, in topological order,
// two bitsets per node: zones the node is inside (depends on the zone
// input) and zones it is after (depends on the zone output). From
// those bits the nesting tree, per-node zone, border links and link
// legality rules are derived. Invalid configurations (link cycles,
// incomplete pairs, a node both inside and after a zone, cyclic or
// overlapping nesting, tree outputs inside a zone) yield `None`.
//
// The node/socket model is duplicated locally: a node carries its
// idname, legacy type and, for zone input nodes, the identifier of its
// corresponding output node (the upstream per-type callback).

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::{Mutex, OnceLock};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/node_tree_zones.cc";
pub const ORIGINAL_LINES: usize = 662;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub identifier: i32,
    pub name: String,
    pub idname: String,
    pub type_legacy: i32,
    /// For a zone input node: identifier of its paired output node.
    pub corresponding_output_id: Option<i32>,
}

impl Node {
    pub fn new(identifier: i32, name: &str, idname: &str, type_legacy: i32) -> Self {
        Self {
            identifier,
            name: name.to_owned(),
            idname: idname.to_owned(),
            type_legacy,
            corresponding_output_id: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketRef {
    pub node_id: i32,
    pub is_input: bool,
    pub name: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub from_node: i32,
    pub from_socket: &'static str,
    pub to_node: i32,
    pub to_socket: &'static str,
    pub available: bool,
    pub muted: bool,
    pub from_is_dangling_reroute: bool,
}

impl Link {
    pub fn new(from_node: i32, to_node: i32) -> Self {
        Self {
            from_node,
            from_socket: "out",
            to_node,
            to_socket: "in",
            available: true,
            muted: false,
            from_is_dangling_reroute: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct NodeTree {
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
}

impl NodeTree {
    pub fn node_by_id(&self, identifier: i32) -> Option<&Node> {
        self.nodes.iter().find(|n| n.identifier == identifier)
    }
    pub fn nodes_by_type<'a>(&'a self, idname: &str) -> impl Iterator<Item = &'a Node> + 'a {
        let idname = idname.to_owned();
        self.nodes.iter().filter(move |n| n.idname == idname)
    }
    fn index_of(&self, identifier: i32) -> Option<usize> {
        self.nodes.iter().position(|n| n.identifier == identifier)
    }

    /// Kahn topological order over available, unmuted links, stable in
    /// node order (left-to-right). `None` when a link cycle exists.
    pub fn toposort_left_to_right(&self) -> Option<Vec<usize>> {
        let n = self.nodes.len();
        let mut indegree = vec![0usize; n];
        let mut outgoing: Vec<Vec<usize>> = vec![Vec::new(); n];
        for link in &self.links {
            if !link.available || link.muted {
                continue;
            }
            if let (Some(from), Some(to)) = (self.index_of(link.from_node), self.index_of(link.to_node)) {
                if from != to {
                    outgoing[from].push(to);
                    indegree[to] += 1;
                }
            }
        }
        let mut ready: Vec<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
        let mut order = Vec::with_capacity(n);
        while let Some(pos) = ready.iter().position(|_| true) {
            let node = ready.remove(pos);
            order.push(node);
            for &next in &outgoing[node] {
                indegree[next] -= 1;
                if indegree[next] == 0 {
                    // Keep stable left-to-right flavour.
                    let at = ready.iter().position(|&r| r > next).unwrap_or(ready.len());
                    ready.insert(at, next);
                }
            }
        }
        if order.len() == n {
            Some(order)
        } else {
            None
        }
    }

    pub fn has_available_link_cycle(&self) -> bool {
        self.toposort_left_to_right().is_none()
    }
}

/// A registered zone kind: paired input/output node types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeZoneType {
    pub input_idname: String,
    pub output_idname: String,
    pub input_type: i32,
    pub output_type: i32,
}

impl NodeZoneType {
    pub fn get_corresponding_output<'a>(&self, tree: &'a NodeTree, input: &Node) -> Option<&'a Node> {
        tree.node_by_id(input.corresponding_output_id?)
    }
    pub fn get_corresponding_input<'a>(&self, tree: &'a NodeTree, output: &Node) -> Option<&'a Node> {
        tree.nodes_by_type(&self.input_idname)
            .find(|n| n.corresponding_output_id == Some(output.identifier))
    }
}

fn zone_types_vector() -> &'static Mutex<Vec<NodeZoneType>> {
    static TYPES: OnceLock<Mutex<Vec<NodeZoneType>>> = OnceLock::new();
    TYPES.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn register_node_zone_type(zone_type: NodeZoneType) {
    zone_types_vector().lock().unwrap().push(zone_type);
}

pub fn all_zone_types() -> Vec<NodeZoneType> {
    zone_types_vector().lock().unwrap().clone()
}

pub fn all_zone_node_types() -> Vec<i32> {
    all_zone_types().iter().flat_map(|t| [t.input_type, t.output_type]).collect()
}
pub fn all_zone_input_node_types() -> Vec<i32> {
    all_zone_types().iter().map(|t| t.input_type).collect()
}
pub fn all_zone_output_node_types() -> Vec<i32> {
    all_zone_types().iter().map(|t| t.output_type).collect()
}
pub fn zone_type_by_node_type(node_type: i32) -> Option<NodeZoneType> {
    all_zone_types()
        .into_iter()
        .find(|t| t.input_type == node_type || t.output_type == node_type)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeTreeZone {
    pub index: usize,
    pub input_node_id: Option<i32>,
    pub output_node_id: Option<i32>,
    pub parent_zone: Option<usize>,
    pub child_zones: Vec<usize>,
    pub child_node_ids: Vec<i32>,
    /// Indices into `NodeTree::links` crossing into this zone.
    pub border_links: Vec<usize>,
    pub depth: i32,
}

impl NodeTreeZone {
    fn new(index: usize) -> Self {
        Self {
            index,
            input_node_id: None,
            output_node_id: None,
            parent_zone: None,
            child_zones: Vec::new(),
            child_node_ids: Vec::new(),
            border_links: Vec::new(),
            depth: -1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct ZoneRelation {
    parent: usize,
    child: usize,
}

#[derive(Clone, Debug)]
pub struct NodeTreeZones {
    pub zones: Vec<NodeTreeZone>,
    pub root_zones: Vec<usize>,
    pub zone_by_node_id: HashMap<i32, usize>,
    pub node_ids_outside_zones: Vec<i32>,
}

fn update_zone_depths(zones: &mut [NodeTreeZone], index: usize) {
    if zones[index].depth >= 0 {
        return;
    }
    match zones[index].parent_zone {
        None => zones[index].depth = 0,
        Some(parent) => {
            update_zone_depths(zones, parent);
            zones[index].depth = zones[parent].depth + 1;
        }
    }
}

/// Pair output nodes with their inputs. Returns zones plus a map from
/// inout node identifier to zone index; `None` on incomplete pairs.
fn find_zone_nodes(
    tree: &NodeTree,
    zone_types: &[NodeZoneType],
) -> Option<(Vec<NodeTreeZone>, HashMap<i32, usize>)> {
    let mut zones: Vec<NodeTreeZone> = Vec::new();
    let mut zone_by_inout: HashMap<i32, usize> = HashMap::new();
    for zone_type in zone_types {
        for node in tree.nodes_by_type(&zone_type.output_idname) {
            let mut zone = NodeTreeZone::new(zones.len());
            zone.output_node_id = Some(node.identifier);
            zone_by_inout.insert(node.identifier, zone.index);
            zones.push(zone);
        }
    }
    for zone_type in zone_types {
        for input in tree.nodes_by_type(&zone_type.input_idname) {
            if let Some(output) = zone_type.get_corresponding_output(tree, input) {
                if let Some(&zone_i) = zone_by_inout.get(&output.identifier) {
                    zones[zone_i].input_node_id = Some(input.identifier);
                    zone_by_inout.insert(input.identifier, zone_i);
                }
            }
        }
    }
    if zones.iter().any(|z| z.input_node_id.is_none() || z.output_node_id.is_none()) {
        return None;
    }
    Some((zones, zone_by_inout))
}

/// Direct parent/child relations from the inside-bitsets of the zone
/// output nodes, with transitive relations removed. `None` on cycles.
fn get_direct_zone_relations(
    zones: &[NodeTreeZone],
    tree: &NodeTree,
    depend_on_input: &[Vec<bool>],
) -> Option<Vec<ZoneRelation>> {
    let mut all: Vec<ZoneRelation> = Vec::new();
    for zone in zones {
        if let Some(output_id) = zone.output_node_id {
            if let Some(node_i) = tree.index_of(output_id) {
                for (parent_i, &inside) in depend_on_input[node_i].iter().enumerate() {
                    if inside && parent_i != zone.index {
                        let relation = ZoneRelation { parent: parent_i, child: zone.index };
                        if !all.contains(&relation) {
                            all.push(relation);
                        }
                    }
                }
            }
        }
    }
    for relation in &all {
        let reverse = ZoneRelation { parent: relation.child, child: relation.parent };
        if all.contains(&reverse) {
            return None;
        }
    }
    let mut transitive: HashSet<usize> = HashSet::new();
    for (a, relation_a) in all.iter().enumerate() {
        for (b, relation_b) in all.iter().enumerate() {
            if a != b && relation_a.child == relation_b.parent {
                let shortcut = ZoneRelation { parent: relation_a.parent, child: relation_b.child };
                if let Some(i) = all.iter().position(|r| *r == shortcut) {
                    transitive.insert(i);
                }
            }
        }
    }
    Some(
        all.into_iter()
            .enumerate()
            .filter(|(i, _)| !transitive.contains(i))
            .map(|(_, r)| r)
            .collect(),
    )
}

impl NodeTreeZones {
    pub fn get_zone_by_node(&self, node_id: i32) -> Option<&NodeTreeZone> {
        self.zone_by_node_id.get(&node_id).map(|&i| &self.zones[i])
    }

    pub fn get_zone_by_socket(&self, socket: SocketRef) -> Option<&NodeTreeZone> {
        let zone = self.get_zone_by_node(socket.node_id)?;
        if zone.input_node_id == Some(socket.node_id) && socket.is_input {
            return zone.parent_zone.map(|i| &self.zones[i]);
        }
        if zone.output_node_id == Some(socket.node_id) && !socket.is_input {
            return zone.parent_zone.map(|i| &self.zones[i]);
        }
        Some(zone)
    }

    pub fn contains_node_recursively(&self, zone: usize, node_id: i32) -> bool {
        let mut current = self.zone_by_node_id.get(&node_id).copied();
        while let Some(i) = current {
            if i == zone {
                return true;
            }
            current = self.zones[i].parent_zone;
        }
        false
    }

    pub fn contains_zone_recursively(&self, zone: usize, other: usize) -> bool {
        let mut current = self.zones[other].parent_zone;
        while let Some(i) = current {
            if i == zone {
                return true;
            }
            current = self.zones[i].parent_zone;
        }
        false
    }

    pub fn link_between_zones_is_allowed(&self, from: Option<usize>, to: Option<usize>) -> bool {
        if from == to {
            return true;
        }
        match (from, to) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some(from), Some(to)) => self.contains_zone_recursively(from, to),
        }
    }

    pub fn link_between_sockets_is_allowed(&self, from: SocketRef, to: SocketRef) -> bool {
        debug_assert!(!from.is_input && to.is_input);
        let from_zone = self.get_zone_by_socket(from).map(|z| z.index);
        let to_zone = self.get_zone_by_socket(to).map(|z| z.index);
        self.link_between_zones_is_allowed(from_zone, to_zone)
    }

    /// Zones entered when linking from `outer` into `inner`, outermost first.
    pub fn get_zones_to_enter(&self, outer: Option<usize>, inner: Option<usize>) -> Vec<usize> {
        debug_assert!(self.link_between_zones_is_allowed(outer, inner));
        let mut result = Vec::new();
        let mut current = inner;
        while current != outer {
            match current {
                Some(i) => {
                    result.push(i);
                    current = self.zones[i].parent_zone;
                }
                None => break,
            }
        }
        result.reverse();
        result
    }

    pub fn get_zones_to_enter_from_root(&self, zone: Option<usize>) -> Vec<usize> {
        self.get_zones_to_enter(None, zone)
    }

    pub fn input_node<'a>(&self, tree: &'a NodeTree, zone: usize) -> Option<&'a Node> {
        tree.node_by_id(self.zones[zone].input_node_id?)
    }
    pub fn output_node<'a>(&self, tree: &'a NodeTree, zone: usize) -> Option<&'a Node> {
        tree.node_by_id(self.zones[zone].output_node_id?)
    }
    pub fn child_nodes<'a>(&self, tree: &'a NodeTree, zone: usize) -> Vec<Option<&'a Node>> {
        node_ids_to_vector(tree, &self.zones[zone].child_node_ids)
    }
    pub fn nodes_outside_zones<'a>(&self, tree: &'a NodeTree) -> Vec<Option<&'a Node>> {
        node_ids_to_vector(tree, &self.node_ids_outside_zones)
    }
}

fn node_ids_to_vector<'a>(tree: &'a NodeTree, node_ids: &[i32]) -> Vec<Option<&'a Node>> {
    node_ids.iter().map(|&id| tree.node_by_id(id)).collect()
}

const TREE_OUTPUT_IDNAMES: [&str; 5] = [
    "NodeGroupOutput",
    "ShaderNodeOutputMaterial",
    "ShaderNodeOutputLight",
    "ShaderNodeOutputWorld",
    "ShaderNodeOutputAOV",
];

/// Discover the zone nesting of `tree` using explicitly supplied zone
/// types (the registry-backed entry point is [`discover_tree_zones`]).
pub fn discover_tree_zones_with_types(
    tree: &NodeTree,
    zone_types: &[NodeZoneType],
) -> Option<NodeTreeZones> {
    let sorted = tree.toposort_left_to_right()?;
    let input_types: HashSet<i32> = zone_types.iter().map(|t| t.input_type).collect();
    let output_types: HashSet<i32> = zone_types.iter().map(|t| t.output_type).collect();

    let (mut zones, zone_by_inout) = find_zone_nodes(tree, zone_types)?;
    let zones_num = zones.len();
    let nodes_num = tree.nodes.len();
    let mut depend_on_input = vec![vec![false; zones_num]; nodes_num];
    let mut depend_on_output = vec![vec![false; zones_num]; nodes_num];

    for &node_i in &sorted {
        let node = &tree.nodes[node_i];
        for link in &tree.links {
            if link.to_node != node.identifier || !link.available || link.muted {
                continue;
            }
            if let Some(from_i) = tree.index_of(link.from_node) {
                for z in 0..zones_num {
                    depend_on_input[node_i][z] |= depend_on_input[from_i][z];
                    depend_on_output[node_i][z] |= depend_on_output[from_i][z];
                }
            }
        }
        if input_types.contains(&node.type_legacy) {
            if let Some(&zone_i) = zone_by_inout.get(&node.identifier) {
                depend_on_input[node_i][zone_i] = true;
            }
        } else if output_types.contains(&node.type_legacy) {
            if let Some(&zone_i) = zone_by_inout.get(&node.identifier) {
                if let Some(input_id) = zones[zone_i].input_node_id {
                    if let Some(input_i) = tree.index_of(input_id) {
                        for z in 0..zones_num {
                            depend_on_input[node_i][z] |= depend_on_input[input_i][z];
                            depend_on_output[node_i][z] |= depend_on_output[input_i][z];
                        }
                    }
                }
                depend_on_input[node_i][zone_i] = false;
                depend_on_output[node_i][zone_i] = true;
            }
        }
        if (0..zones_num).any(|z| depend_on_input[node_i][z] && depend_on_output[node_i][z]) {
            return None;
        }
    }

    let relations = get_direct_zone_relations(&zones, tree, &depend_on_input)?;
    for relation in &relations {
        if zones[relation.child].parent_zone.is_some() {
            // A zone with two direct parents overlaps another zone.
            return None;
        }
        zones[relation.child].parent_zone = Some(relation.parent);
        zones[relation.parent].child_zones.push(relation.child);
    }
    for zone in &zones {
        let mut seen = HashSet::new();
        let mut current = Some(zone.index);
        while let Some(i) = current {
            if !seen.insert(i) {
                return None;
            }
            current = zones[i].parent_zone;
        }
    }
    for i in 0..zones_num {
        update_zone_depths(&mut zones, i);
    }
    let root_zones: Vec<usize> = zones.iter().filter(|z| z.depth == 0).map(|z| z.index).collect();

    // Assign each node to its innermost containing zone.
    let mut zone_by_node_id: HashMap<i32, usize> = HashMap::new();
    let mut node_ids_outside_zones: Vec<i32> = Vec::new();
    for (node_i, node) in tree.nodes.iter().enumerate() {
        let mut parent_zone: Option<usize> = None;
        for (zone_i, &inside) in depend_on_input[node_i].iter().enumerate() {
            if !inside {
                continue;
            }
            if zones[zone_i].input_node_id == Some(node.identifier)
                || zones[zone_i].output_node_id == Some(node.identifier)
            {
                continue;
            }
            match parent_zone {
                None => parent_zone = Some(zone_i),
                Some(current) => {
                    let is_ancestor = |ancestor: usize, mut of: usize, zones: &[NodeTreeZone]| {
                        loop {
                            match zones[of].parent_zone {
                                Some(p) if p == ancestor => return true,
                                Some(p) => of = p,
                                None => return false,
                            }
                        }
                    };
                    if is_ancestor(current, zone_i, &zones) {
                        parent_zone = Some(zone_i);
                    } else if !is_ancestor(zone_i, current, &zones) {
                        return None; // Node in multiple unrelated zones.
                    }
                }
            }
        }
        match parent_zone {
            None => {
                if !zone_by_inout.contains_key(&node.identifier) {
                    node_ids_outside_zones.push(node.identifier);
                }
            }
            Some(zone_i) => {
                zone_by_node_id.insert(node.identifier, zone_i);
            }
        }
    }
    for (&node_id, &zone_i) in &zone_by_inout {
        zone_by_node_id.insert(node_id, zone_i);
    }

    for idname in TREE_OUTPUT_IDNAMES {
        for node in tree.nodes_by_type(idname) {
            if zone_by_node_id.contains_key(&node.identifier) {
                return None;
            }
        }
    }

    for node in &tree.nodes {
        if let Some(&zone_i) = zone_by_node_id.get(&node.identifier) {
            if zones[zone_i].input_node_id != Some(node.identifier)
                && zones[zone_i].output_node_id != Some(node.identifier)
            {
                zones[zone_i].child_node_ids.push(node.identifier);
            }
        }
    }

    let mut tree_zones = NodeTreeZones {
        zones,
        root_zones,
        zone_by_node_id,
        node_ids_outside_zones,
    };
    update_zone_border_links(tree, &mut tree_zones);
    Some(tree_zones)
}

fn update_zone_border_links(tree: &NodeTree, tree_zones: &mut NodeTreeZones) {
    for (link_i, link) in tree.links.iter().enumerate() {
        if !link.available || link.muted || link.from_is_dangling_reroute {
            continue;
        }
        let from_zone = tree_zones
            .get_zone_by_socket(SocketRef { node_id: link.from_node, is_input: false, name: link.from_socket })
            .map(|z| z.index);
        let to_zone = tree_zones
            .get_zone_by_socket(SocketRef { node_id: link.to_node, is_input: true, name: link.to_socket })
            .map(|z| z.index);
        if from_zone == to_zone {
            continue;
        }
        let mut current = to_zone;
        while current != from_zone {
            match current {
                Some(zone_i) => {
                    tree_zones.zones[zone_i].border_links.push(link_i);
                    current = tree_zones.zones[zone_i].parent_zone;
                }
                None => break,
            }
        }
    }
}

pub fn discover_tree_zones(tree: &NodeTree) -> Option<NodeTreeZones> {
    discover_tree_zones_with_types(tree, &all_zone_types())
}

/// Cache mirroring the upstream runtime cache: keeps the last valid
/// discovery alongside the current (possibly invalid) one.
#[derive(Clone, Debug, Default)]
pub struct TreeZonesCache {
    pub current: Option<NodeTreeZones>,
    pub last_valid: Option<NodeTreeZones>,
}

impl TreeZonesCache {
    pub fn get_tree_zones(&mut self, tree: &NodeTree) -> Option<&NodeTreeZones> {
        self.current = discover_tree_zones(tree);
        if self.current.is_some() {
            self.last_valid = self.current.clone();
        }
        self.current.as_ref()
    }
}

impl fmt::Display for NodeTreeZones {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, zone) in self.zones.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{}", ZoneDisplay { zones: self, zone })?;
        }
        Ok(())
    }
}

struct ZoneDisplay<'a> {
    zones: &'a NodeTreeZones,
    zone: &'a NodeTreeZone,
}

impl fmt::Display for ZoneDisplay<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: Parent index: ", self.zone.index)?;
        match self.zone.parent_zone {
            Some(parent) => write!(f, "{parent}")?,
            None => write!(f, "*")?,
        }
        write!(
            f,
            "; Input: {}, Output: {}; Border Links: {}",
            self.zone.input_node_id.map_or("null".to_owned(), |id| id.to_string()),
            self.zone.output_node_id.map_or("null".to_owned(), |id| id.to_string()),
            self.zone.border_links.len()
        )?;
        let _ = self.zones;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sim_type() -> NodeZoneType {
        NodeZoneType {
            input_idname: "NodeSimulationInput".to_owned(),
            output_idname: "NodeSimulationOutput".to_owned(),
            input_type: 100,
            output_type: 101,
        }
    }

    fn node(id: i32, idname: &str, ty: i32) -> Node {
        Node::new(id, idname, idname, ty)
    }

    #[test]
    fn simple_zone_contains_middle_node() {
        let mut input = node(1, "NodeSimulationInput", 100);
        input.corresponding_output_id = Some(3);
        let tree = NodeTree {
            nodes: vec![input, node(2, "NodeMath", 1), node(3, "NodeSimulationOutput", 101), node(4, "NodeGroupOutput", 2)],
            links: vec![Link::new(1, 2), Link::new(2, 3), Link::new(3, 4)],
        };
        let zones = discover_tree_zones_with_types(&tree, &[sim_type()]).expect("valid zones");
        assert_eq!(zones.zones.len(), 1);
        assert_eq!(zones.root_zones, vec![0]);
        assert_eq!(zones.zones[0].child_node_ids, vec![2]);
        assert_eq!(zones.node_ids_outside_zones, vec![4]);
        assert!(zones.contains_node_recursively(0, 2));
        assert!(!zones.contains_node_recursively(0, 4));
        // Root may link in, zone may not link out to root.
        assert!(zones.link_between_zones_is_allowed(None, Some(0)));
        assert!(!zones.link_between_zones_is_allowed(Some(0), None));
        assert_eq!(zones.get_zones_to_enter_from_root(Some(0)), vec![0]);
    }

    #[test]
    fn nested_zones_have_depths_and_border_links() {
        let mut outer_in = node(1, "NodeSimulationInput", 100);
        outer_in.corresponding_output_id = Some(6);
        let mut inner_in = node(2, "NodeSimulationInput", 100);
        inner_in.corresponding_output_id = Some(4);
        let tree = NodeTree {
            nodes: vec![
                outer_in,
                inner_in,
                node(3, "NodeMath", 1),
                node(4, "NodeSimulationOutput", 101),
                node(5, "NodeMath", 1),
                node(6, "NodeSimulationOutput", 101),
            ],
            links: vec![Link::new(1, 2), Link::new(2, 3), Link::new(3, 4), Link::new(4, 5), Link::new(5, 6)],
        };
        let zones = discover_tree_zones_with_types(&tree, &[sim_type()]).expect("valid zones");
        assert_eq!(zones.zones.len(), 2);
        let inner = zones.get_zone_by_node(3).unwrap().index;
        let outer = zones.get_zone_by_node(5).unwrap().index;
        assert_eq!(zones.zones[inner].parent_zone, Some(outer));
        assert_eq!(zones.zones[inner].depth, 1);
        assert!(zones.contains_zone_recursively(outer, inner));
        assert!(zones.link_between_zones_is_allowed(Some(outer), Some(inner)));
        assert!(!zones.link_between_zones_is_allowed(Some(inner), Some(outer)));
        assert_eq!(zones.get_zones_to_enter(Some(outer), Some(inner)), vec![inner]);
    }

    #[test]
    fn incomplete_zone_is_invalid() {
        let tree = NodeTree {
            nodes: vec![node(1, "NodeSimulationOutput", 101)],
            links: Vec::new(),
        };
        assert!(discover_tree_zones_with_types(&tree, &[sim_type()]).is_none());
    }

    #[test]
    fn link_cycle_is_invalid() {
        let tree = NodeTree {
            nodes: vec![node(1, "NodeMath", 1), node(2, "NodeMath", 1)],
            links: vec![Link::new(1, 2), Link::new(2, 1)],
        };
        assert!(tree.has_available_link_cycle());
        assert!(discover_tree_zones_with_types(&tree, &[sim_type()]).is_none());
    }

    #[test]
    fn node_both_inside_and_after_zone_is_invalid() {
        // Middle node feeds from both the zone input and the zone output.
        let mut input = node(1, "NodeSimulationInput", 100);
        input.corresponding_output_id = Some(2);
        let tree = NodeTree {
            nodes: vec![input, node(2, "NodeSimulationOutput", 101), node(3, "NodeMath", 1)],
            links: vec![Link::new(1, 3), Link::new(1, 2), Link::new(2, 3)],
        };
        assert!(discover_tree_zones_with_types(&tree, &[sim_type()]).is_none());
    }

    #[test]
    fn registry_round_trip() {
        register_node_zone_type(NodeZoneType {
            input_idname: "TestZoneInput".to_owned(),
            output_idname: "TestZoneOutput".to_owned(),
            input_type: 9001,
            output_type: 9002,
        });
        assert!(all_zone_input_node_types().contains(&9001));
        assert!(all_zone_output_node_types().contains(&9002));
        assert!(all_zone_node_types().contains(&9001));
        assert_eq!(zone_type_by_node_type(9002).unwrap().input_type, 9001);
        assert!(zone_type_by_node_type(-12345).is_none());
    }
}
