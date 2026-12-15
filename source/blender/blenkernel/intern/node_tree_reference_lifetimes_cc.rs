//! Reference-lifetime analysis for geometry node trees: which
//! referenced data (attributes behind fields, bundles, closures,
//! geometry) may flow to which sockets, and which of it is actually
//! required by group/closure outputs. The result lets evaluation keep
//! referenced data alive exactly as long as needed.
//!
//! Model: sockets and nodes are index-addressed, per-node relations
//! (available/use/propagation) are supplied as data (upstream they
//! come from node declarations and zone handling), and the analysis is
//! a bitset fixpoint with left-to-right and right-to-left passes.

use std::fmt;

pub const ORIGINAL_PATH: &str =
    "source/blender/blenkernel/intern/node_tree_reference_lifetimes.cc";
pub const ORIGINAL_LINES: usize = 1083;
pub const STATUS: &str = "written-partial: per-node relations from node declarations, zone discovery, closure/group nested-tree relations and simulation/repeat/bake special cases are supplied as relation data instead of being derived from declarations and zones";

// Socket datatypes (DNA eNodeSocketDatatype subset).
pub const SOCK_FLOAT: i16 = 0;
pub const SOCK_VECTOR: i16 = 1;
pub const SOCK_RGBA: i16 = 2;
pub const SOCK_BOOLEAN: i16 = 4;
pub const SOCK_INT: i16 = 6;
pub const SOCK_STRING: i16 = 7;
pub const SOCK_GEOMETRY: i16 = 10;
pub const SOCK_ROTATION: i16 = 14;
pub const SOCK_MENU: i16 = 15;
pub const SOCK_MATRIX: i16 = 16;
pub const SOCK_BUNDLE: i16 = 17;
pub const SOCK_CLOSURE: i16 = 18;
pub const SOCK_INT_VECTOR: i16 = 24;
pub const SOCK_DYNAMIC: i16 = 25;

pub fn socket_type_supports_fields(datatype: i16) -> bool {
    matches!(
        datatype,
        SOCK_FLOAT
            | SOCK_VECTOR
            | SOCK_RGBA
            | SOCK_BOOLEAN
            | SOCK_INT
            | SOCK_STRING
            | SOCK_ROTATION
            | SOCK_MENU
            | SOCK_MATRIX
            | SOCK_INT_VECTOR
    )
}

/// A socket value may hold a reference to data owned elsewhere.
pub fn can_contain_reference(datatype: i16) -> bool {
    socket_type_supports_fields(datatype)
        || matches!(datatype, SOCK_GEOMETRY | SOCK_BUNDLE | SOCK_CLOSURE | SOCK_DYNAMIC)
}

/// A socket value may be the referenced data itself.
pub fn can_contain_referenced_data(datatype: i16) -> bool {
    matches!(datatype, SOCK_GEOMETRY | SOCK_BUNDLE | SOCK_CLOSURE | SOCK_DYNAMIC)
}

/// Fixed-size bitset over reference sets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BitSet {
    words: Vec<u64>,
    len: usize,
}
impl BitSet {
    pub fn new(len: usize) -> Self {
        Self { words: vec![0; len.div_ceil(64)], len }
    }
    pub fn set(&mut self, index: usize) {
        if index < self.len {
            self.words[index / 64] |= 1 << (index % 64);
        }
    }
    pub fn get(&self, index: usize) -> bool {
        index < self.len && self.words[index / 64] >> (index % 64) & 1 == 1
    }
    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|&w| w == 0)
    }
    pub fn indices(&self) -> Vec<usize> {
        (0..self.len).filter(|&i| self.get(i)).collect()
    }
    /// `self |= other`; returns whether anything changed.
    pub fn or_from(&mut self, other: &BitSet) -> bool {
        let mut changed = false;
        for (dst, src) in self.words.iter_mut().zip(&other.words) {
            let merged = *dst | *src;
            changed |= merged != *dst;
            *dst = merged;
        }
        changed
    }
    pub fn or_masked_from(&mut self, other: &BitSet, mask: &BitSet) -> bool {
        let mut changed = false;
        for ((dst, src), mask_word) in
            self.words.iter_mut().zip(&other.words).zip(&mask.words)
        {
            let merged = *dst | (*src & *mask_word);
            changed |= merged != *dst;
            *dst = merged;
        }
        changed
    }
    pub fn masked_equal(&self, other: &BitSet, mask: &BitSet) -> bool {
        self.words
            .iter()
            .zip(&other.words)
            .zip(&mask.words)
            .all(|((a, b), m)| a & m == b & m)
    }
}

/// Make two bitsets equal to their union; true when either changed.
pub fn or_into_each_other(a: &mut BitSet, b: &mut BitSet) -> bool {
    if a == b {
        return false;
    }
    let union = {
        let mut union = a.clone();
        union.or_from(b);
        union
    };
    *a = union.clone();
    *b = union;
    true
}
pub fn or_into_each_other_masked(a: &mut BitSet, b: &mut BitSet, mask: &BitSet) -> bool {
    if a.masked_equal(b, mask) {
        return false;
    }
    let a_copy = a.clone();
    let b_copy = b.clone();
    a.or_masked_from(&b_copy, mask);
    b.or_masked_from(&a_copy, mask);
    // Second pass so both see the merged masked bits.
    let a_copy = a.clone();
    b.or_masked_from(&a_copy, mask);
    true
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AvailableRelation {
    pub reference_output: usize,
    pub data_output: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UseRelation {
    pub reference_input: usize,
    pub data_input: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Propagation {
    pub input: usize,
    pub output: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RelationsInNode {
    pub available_relations: Vec<AvailableRelation>,
    pub use_relations: Vec<UseRelation>,
    pub data_propagations: Vec<Propagation>,
    pub reference_propagations: Vec<Propagation>,
}

impl RelationsInNode {
    /// Reroute: data and references pass straight through.
    pub fn reroute() -> Self {
        Self {
            data_propagations: vec![Propagation { input: 0, output: 0 }],
            reference_propagations: vec![Propagation { input: 0, output: 0 }],
            ..Default::default()
        }
    }
    /// Repeat-zone input style relations: every data socket makes its
    /// references available/used by all reference sockets, and items
    /// propagate input -> output (offset by the leading sockets).
    pub fn repeat_zone(
        input_types: &[i16],
        output_types: &[i16],
        is_input_node: bool,
    ) -> Self {
        let mut relations = Self::default();
        for (data_index, &datatype) in output_types.iter().enumerate() {
            if can_contain_referenced_data(datatype) {
                for (reference_index, &other) in output_types.iter().enumerate() {
                    if can_contain_reference(other) {
                        relations.available_relations.push(AvailableRelation {
                            reference_output: reference_index,
                            data_output: data_index,
                        });
                    }
                }
            }
        }
        for (data_index, &datatype) in input_types.iter().enumerate() {
            if can_contain_referenced_data(datatype) {
                for (reference_index, &other) in input_types.iter().enumerate() {
                    if can_contain_reference(other) {
                        relations.use_relations.push(UseRelation {
                            reference_input: reference_index,
                            data_input: data_index,
                        });
                    }
                }
            }
        }
        if is_input_node {
            let items = output_types.len().saturating_sub(2);
            for i in 0..items {
                let input = 1 + i;
                let output = 1 + i;
                if input >= input_types.len() {
                    break;
                }
                if can_contain_referenced_data(input_types[input]) {
                    relations.data_propagations.push(Propagation { input, output });
                } else if can_contain_reference(input_types[input]) {
                    relations.reference_propagations.push(Propagation { input, output });
                }
            }
        }
        relations
    }
    /// Simulation/bake style: fields after a geometry socket use that
    /// geometry; outputs after a geometry have it available.
    pub fn simulation_like(input_types: &[i16], output_types: &[i16]) -> Self {
        let mut relations = Self::default();
        let mut previous_geometry: Option<usize> = None;
        for (i, &datatype) in input_types.iter().enumerate() {
            if datatype == SOCK_GEOMETRY {
                previous_geometry = Some(i);
                continue;
            }
            if let Some(data_input) = previous_geometry {
                if can_contain_reference(datatype) {
                    relations.use_relations.push(UseRelation {
                        reference_input: i,
                        data_input,
                    });
                }
            }
        }
        let mut previous_geometry: Option<usize> = None;
        for (i, &datatype) in output_types.iter().enumerate() {
            if datatype == SOCK_GEOMETRY {
                previous_geometry = Some(i);
            }
            if let Some(data_output) = previous_geometry {
                if can_contain_reference(datatype) {
                    relations.available_relations.push(AvailableRelation {
                        reference_output: i,
                        data_output,
                    });
                }
            }
        }
        relations
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Normal,
    GroupInput,
    GroupOutput,
    ClosureInput,
    ClosureOutput,
    Reroute,
}

#[derive(Clone, Debug)]
pub struct Socket {
    pub name: String,
    pub node: usize,
    pub is_input: bool,
    pub datatype: i16,
    pub available: bool,
    /// Sockets at the other end of links.
    pub linked: Vec<usize>,
    pub may_be_field: bool,
}
impl Socket {
    pub fn may_have_reference(&self) -> bool {
        self.may_be_field
            || matches!(
                self.datatype,
                SOCK_BUNDLE | SOCK_CLOSURE | SOCK_GEOMETRY | SOCK_DYNAMIC
            )
    }
    pub fn is_directly_linked(&self) -> bool {
        !self.linked.is_empty()
    }
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub muted: bool,
    pub inputs: Vec<usize>,
    pub outputs: Vec<usize>,
    pub relations: Option<RelationsInNode>,
}

#[derive(Clone, Debug, Default)]
pub struct Zone {
    pub input_node: Option<usize>,
    pub output_node: Option<usize>,
    pub is_closure: bool,
    pub closure_input_items: usize,
    pub closure_output_items: usize,
}
impl Zone {
    pub fn is_full(&self) -> bool {
        self.input_node.is_some() && self.output_node.is_some()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Tree {
    pub nodes: Vec<Node>,
    pub sockets: Vec<Socket>,
    pub interface_input_types: Vec<i16>,
    pub interface_output_types: Vec<i16>,
    pub zones: Vec<Zone>,
}

impl Tree {
    pub fn add_node(
        &mut self,
        kind: NodeKind,
        inputs: Vec<(&str, i16)>,
        outputs: Vec<(&str, i16)>,
        relations: Option<RelationsInNode>,
    ) -> usize {
        let node_index = self.nodes.len();
        let mut input_indices = Vec::new();
        for (name, datatype) in inputs {
            input_indices.push(self.sockets.len());
            self.sockets.push(Socket {
                name: name.to_owned(),
                node: node_index,
                is_input: true,
                datatype,
                available: true,
                linked: Vec::new(),
                may_be_field: socket_type_supports_fields(datatype),
            });
        }
        let mut output_indices = Vec::new();
        for (name, datatype) in outputs {
            output_indices.push(self.sockets.len());
            self.sockets.push(Socket {
                name: name.to_owned(),
                node: node_index,
                is_input: false,
                datatype,
                available: true,
                linked: Vec::new(),
                may_be_field: socket_type_supports_fields(datatype),
            });
        }
        self.nodes.push(Node {
            kind,
            muted: false,
            inputs: input_indices,
            outputs: output_indices,
            relations,
        });
        node_index
    }
    pub fn add_link(&mut self, from_socket: usize, to_socket: usize) {
        self.sockets[from_socket].linked.push(to_socket);
        self.sockets[to_socket].linked.push(from_socket);
    }
    pub fn group_input_nodes(&self) -> Vec<usize> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.kind == NodeKind::GroupInput)
            .map(|(i, _)| i)
            .collect()
    }
    pub fn group_output_node(&self) -> Option<usize> {
        self.nodes.iter().position(|n| n.kind == NodeKind::GroupOutput)
    }
    pub fn zone_of_node_if_full(&self, node: usize) -> Option<&Zone> {
        self.zones
            .iter()
            .find(|z| z.is_full() && (z.input_node == Some(node) || z.output_node == Some(node)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceSetType {
    GroupOutputData,
    GroupInputReferenceSet,
    LocalReferenceSet,
    ClosureInputReferenceSet,
    ClosureOutputData,
}

#[derive(Clone, Debug)]
pub struct ReferenceSetInfo {
    pub set_type: ReferenceSetType,
    /// Interface index for group sets.
    pub index: usize,
    /// Socket for local/closure sets.
    pub socket: Option<usize>,
    pub socket_name: String,
    pub potential_data_origins: Vec<usize>,
}
impl fmt::Display for ReferenceSetInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.set_type {
            ReferenceSetType::GroupOutputData => write!(f, "Group Output Data: {}", self.index),
            ReferenceSetType::GroupInputReferenceSet => {
                write!(f, "Group Input Reference: {}", self.index)
            }
            ReferenceSetType::LocalReferenceSet => write!(f, "Local: {}", self.socket_name),
            ReferenceSetType::ClosureInputReferenceSet => {
                write!(f, "Closure Input Reference: {}", self.socket_name)
            }
            ReferenceSetType::ClosureOutputData => {
                write!(f, "Closure Output Data: {}", self.socket_name)
            }
        }
    }
}

pub struct ReferenceSets {
    pub sets: Vec<ReferenceSetInfo>,
    pub group_output_sets: Vec<usize>,
    pub closure_output_sets: Vec<(usize, usize)>, // (zone index, set index)
}

pub fn find_reference_sets(tree: &Tree) -> ReferenceSets {
    let mut sets: Vec<ReferenceSetInfo> = Vec::new();
    let mut group_output_sets = Vec::new();
    let mut closure_output_sets = Vec::new();

    for (input_i, &datatype) in tree.interface_input_types.iter().enumerate() {
        if can_contain_reference(datatype) {
            sets.push(ReferenceSetInfo {
                set_type: ReferenceSetType::GroupInputReferenceSet,
                index: input_i,
                socket: None,
                socket_name: String::new(),
                potential_data_origins: Vec::new(),
            });
        }
    }
    for (output_i, &datatype) in tree.interface_output_types.iter().enumerate() {
        if can_contain_referenced_data(datatype) {
            group_output_sets.push(sets.len());
            sets.push(ReferenceSetInfo {
                set_type: ReferenceSetType::GroupOutputData,
                index: output_i,
                socket: None,
                socket_name: String::new(),
                potential_data_origins: Vec::new(),
            });
        }
    }
    // References from outside may live on any geometry-like input.
    for (input_i, &datatype) in tree.interface_input_types.iter().enumerate() {
        if can_contain_referenced_data(datatype) {
            for node in tree.group_input_nodes() {
                if let Some(&socket) = tree.nodes[node].outputs.get(input_i) {
                    for set in &mut sets {
                        set.potential_data_origins.push(socket);
                    }
                }
            }
        }
    }
    // Local sets from available relations of unmuted nodes.
    for node in &tree.nodes {
        if node.muted {
            continue;
        }
        let Some(relations) = &node.relations else { continue };
        for relation in &relations.available_relations {
            let (Some(&data_socket), Some(&reference_socket)) = (
                node.outputs.get(relation.data_output),
                node.outputs.get(relation.reference_output),
            ) else {
                continue;
            };
            let data = &tree.sockets[data_socket];
            let reference = &tree.sockets[reference_socket];
            if !reference.available || !data.available {
                continue;
            }
            if !reference.is_directly_linked() || !data.is_directly_linked() {
                continue;
            }
            sets.push(ReferenceSetInfo {
                set_type: ReferenceSetType::LocalReferenceSet,
                index: 0,
                socket: Some(reference_socket),
                socket_name: reference.name.clone(),
                potential_data_origins: vec![data_socket],
            });
        }
    }
    // Closure zones.
    for (zone_index, zone) in tree.zones.iter().enumerate() {
        if !zone.is_closure || !zone.is_full() {
            continue;
        }
        let input_node = &tree.nodes[zone.input_node.unwrap()];
        let output_node = &tree.nodes[zone.output_node.unwrap()];
        let first_new = sets.len();
        for i in 0..zone.closure_input_items {
            if let Some(&socket) = input_node.outputs.get(i) {
                if can_contain_reference(tree.sockets[socket].datatype) {
                    sets.push(ReferenceSetInfo {
                        set_type: ReferenceSetType::ClosureInputReferenceSet,
                        index: i,
                        socket: Some(socket),
                        socket_name: tree.sockets[socket].name.clone(),
                        potential_data_origins: Vec::new(),
                    });
                }
            }
        }
        for i in 0..zone.closure_output_items {
            if let Some(&socket) = output_node.inputs.get(i) {
                if can_contain_referenced_data(tree.sockets[socket].datatype) {
                    closure_output_sets.push((zone_index, sets.len()));
                    sets.push(ReferenceSetInfo {
                        set_type: ReferenceSetType::ClosureOutputData,
                        index: i,
                        socket: Some(socket),
                        socket_name: tree.sockets[socket].name.clone(),
                        potential_data_origins: Vec::new(),
                    });
                }
            }
        }
        for i in 0..zone.closure_input_items {
            if let Some(&socket) = input_node.outputs.get(i) {
                if can_contain_referenced_data(tree.sockets[socket].datatype) {
                    for set in &mut sets[first_new..] {
                        set.potential_data_origins.push(socket);
                    }
                }
            }
        }
    }
    ReferenceSets { sets, group_output_sets, closure_output_sets }
}

#[derive(Clone, Debug)]
pub struct ReferenceLifetimesInfo {
    pub reference_sets: Vec<ReferenceSetInfo>,
    /// Per socket: sets whose data may be present.
    pub potential_data_by_socket: Vec<BitSet>,
    /// Per socket: sets it may reference.
    pub potential_reference_by_socket: Vec<BitSet>,
    /// Per socket: sets whose data is required downstream.
    pub required_data_by_socket: Vec<BitSet>,
    /// Relations of the tree as a group node: available/use/propagate
    /// between interface sockets, by interface index.
    pub tree_relations: RelationsInNode,
}

fn pass_left_to_right(
    tree: &Tree,
    potential_data: &mut [BitSet],
    potential_reference: &mut [BitSet],
) -> bool {
    let mut changed = false;
    // Links: data and references flow output -> input.
    for (socket_index, socket) in tree.sockets.iter().enumerate() {
        if socket.is_input {
            continue;
        }
        for &linked in &socket.linked {
            let data = potential_data[socket_index].clone();
            changed |= potential_data[linked].or_from(&data);
            let reference = potential_reference[socket_index].clone();
            changed |= potential_reference[linked].or_from(&reference);
        }
    }
    for node in &tree.nodes {
        let Some(relations) = &node.relations else { continue };
        for propagation in &relations.data_propagations {
            if let (Some(&input), Some(&output)) =
                (node.inputs.get(propagation.input), node.outputs.get(propagation.output))
            {
                let data = potential_data[input].clone();
                changed |= potential_data[output].or_from(&data);
                let reference = potential_reference[input].clone();
                changed |= potential_reference[output].or_from(&reference);
            }
        }
        for propagation in &relations.reference_propagations {
            if let (Some(&input), Some(&output)) =
                (node.inputs.get(propagation.input), node.outputs.get(propagation.output))
            {
                let reference = potential_reference[input].clone();
                changed |= potential_reference[output].or_from(&reference);
            }
        }
        for relation in &relations.available_relations {
            if let (Some(&reference_output), Some(&data_output)) = (
                node.outputs.get(relation.reference_output),
                node.outputs.get(relation.data_output),
            ) {
                // The reference output may reference whatever data the
                // data output carries.
                let data = potential_data[data_output].clone();
                changed |= potential_reference[reference_output].or_from(&data);
            }
        }
    }
    changed
}

fn pass_right_to_left(
    tree: &Tree,
    potential_reference: &[BitSet],
    required_data: &mut [BitSet],
) -> bool {
    let mut changed = false;
    // Links: required data flows input -> output.
    for (socket_index, socket) in tree.sockets.iter().enumerate() {
        if !socket.is_input {
            continue;
        }
        for &linked in &socket.linked {
            let required = required_data[socket_index].clone();
            changed |= required_data[linked].or_from(&required);
        }
    }
    for node in &tree.nodes {
        let Some(relations) = &node.relations else { continue };
        for relation in &relations.use_relations {
            if let (Some(&reference_input), Some(&data_input)) = (
                node.inputs.get(relation.reference_input),
                node.inputs.get(relation.data_input),
            ) {
                // Using a reference requires its potential data.
                let reference = potential_reference[reference_input].clone();
                changed |= required_data[data_input].or_from(&reference);
            }
        }
        for propagation in &relations.data_propagations {
            if let (Some(&input), Some(&output)) =
                (node.inputs.get(propagation.input), node.outputs.get(propagation.output))
            {
                let required = required_data[output].clone();
                changed |= required_data[input].or_from(&required);
            }
        }
    }
    changed
}

pub fn make_reference_lifetimes_info(tree: &Tree) -> ReferenceLifetimesInfo {
    let found = find_reference_sets(tree);
    let set_count = found.sets.len();
    let socket_count = tree.sockets.len();
    let mut potential_data = vec![BitSet::new(set_count); socket_count];
    let mut potential_reference = vec![BitSet::new(set_count); socket_count];
    let mut required_data = vec![BitSet::new(set_count); socket_count];

    // Initial bits: origins carry their set's data; group/closure
    // input reference sockets reference their set.
    for (set_index, set) in found.sets.iter().enumerate() {
        for &origin in &set.potential_data_origins {
            potential_data[origin].set(set_index);
        }
        match set.set_type {
            ReferenceSetType::GroupInputReferenceSet => {
                for node in tree.group_input_nodes() {
                    if let Some(&socket) = tree.nodes[node].outputs.get(set.index) {
                        potential_reference[socket].set(set_index);
                    }
                }
            }
            ReferenceSetType::ClosureInputReferenceSet | ReferenceSetType::LocalReferenceSet => {
                if let Some(socket) = set.socket {
                    potential_reference[socket].set(set_index);
                }
            }
            _ => {}
        }
    }
    // Required data at group outputs and closure outputs.
    if let Some(output_node) = tree.group_output_node() {
        for &set_index in &found.group_output_sets {
            let output_i = found.sets[set_index].index;
            if let Some(&socket) = tree.nodes[output_node].inputs.get(output_i) {
                required_data[socket].set(set_index);
            }
        }
    }
    for &(_, set_index) in &found.closure_output_sets {
        if let Some(socket) = found.sets[set_index].socket {
            required_data[socket].set(set_index);
        }
    }

    // Fixpoint: potential flows left-to-right, requirements
    // right-to-left, until neither changes.
    loop {
        let mut changed = false;
        while pass_left_to_right(tree, &mut potential_data, &mut potential_reference) {
            changed = true;
        }
        while pass_right_to_left(tree, &potential_reference, &mut required_data) {
            changed = true;
        }
        if !changed {
            break;
        }
    }

    let tree_relations = get_tree_relations(
        tree,
        &found,
        &potential_data,
        &potential_reference,
        &required_data,
    );
    ReferenceLifetimesInfo {
        reference_sets: found.sets,
        potential_data_by_socket: potential_data,
        potential_reference_by_socket: potential_reference,
        required_data_by_socket: required_data,
        tree_relations,
    }
}

/// Derive how this tree behaves as a group node: an output makes
/// references available when its potential data intersects a set that
/// an input references, etc. Unused group outputs do not propagate.
fn get_tree_relations(
    tree: &Tree,
    found: &ReferenceSets,
    potential_data: &[BitSet],
    potential_reference: &[BitSet],
    required_data: &[BitSet],
) -> RelationsInNode {
    let mut relations = RelationsInNode::default();
    let Some(output_node) = tree.group_output_node() else {
        return relations;
    };
    let group_inputs = tree.group_input_nodes();
    for (output_i, &datatype) in tree.interface_output_types.iter().enumerate() {
        if !can_contain_referenced_data(datatype) {
            continue;
        }
        let Some(&output_socket) = tree.nodes[output_node].inputs.get(output_i) else {
            continue;
        };
        if required_data[output_socket].is_empty() {
            continue; // unused group output: no propagation
        }
        for (reference_i, &reference_type) in tree.interface_output_types.iter().enumerate() {
            if !can_contain_reference(reference_type) {
                continue;
            }
            let Some(&reference_socket) = tree.nodes[output_node].inputs.get(reference_i)
            else {
                continue;
            };
            let shared = potential_reference[reference_socket]
                .indices()
                .iter()
                .any(|&set| potential_data[output_socket].get(set));
            if shared {
                relations.available_relations.push(AvailableRelation {
                    reference_output: reference_i,
                    data_output: output_i,
                });
            }
        }
        // Data propagation from group inputs whose data reaches here.
        for (input_i, &input_type) in tree.interface_input_types.iter().enumerate() {
            if !can_contain_referenced_data(input_type) {
                continue;
            }
            let reaches = group_inputs.iter().any(|&node| {
                tree.nodes[node].outputs.get(input_i).is_some_and(|&socket| {
                    potential_data[socket]
                        .indices()
                        .iter()
                        .any(|&set| potential_data[output_socket].get(set))
                })
            });
            if reaches {
                relations.data_propagations.push(Propagation {
                    input: input_i,
                    output: output_i,
                });
            }
        }
    }
    let _ = found;
    relations
}

/// Analyse and report whether the tree-level relations changed
/// compared to `previous` (upstream returns interface-changed).
pub fn analyse_reference_lifetimes(
    tree: &Tree,
    previous: Option<&RelationsInNode>,
) -> (ReferenceLifetimesInfo, bool) {
    let info = make_reference_lifetimes_info(tree);
    let changed = previous.is_none_or(|prev| *prev != info.tree_relations);
    (info, changed)
}

/// Socket label with reference-set indices, for DOT debug export.
pub fn socket_dot_name(
    socket_name: &str,
    required_data: &BitSet,
    potential_references: &BitSet,
    potential_data: &BitSet,
) -> String {
    let mut extra = Vec::new();
    if !required_data.is_empty() {
        extra.push(format!("required:{:?}", required_data.indices()));
    }
    if !potential_references.is_empty() {
        extra.push(format!("refs:{:?}", potential_references.indices()));
    }
    if !potential_data.is_empty() {
        extra.push(format!("data:{:?}", potential_data.indices()));
    }
    if extra.is_empty() {
        socket_name.to_owned()
    } else {
        format!("{} {}", socket_name, extra.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_type_predicates() {
        assert!(can_contain_reference(SOCK_FLOAT));
        assert!(can_contain_reference(SOCK_GEOMETRY));
        assert!(!can_contain_referenced_data(SOCK_FLOAT));
        assert!(can_contain_referenced_data(SOCK_BUNDLE));
    }

    #[test]
    fn bitset_or_into_each_other() {
        let mut a = BitSet::new(130);
        let mut b = BitSet::new(130);
        a.set(1);
        b.set(129);
        assert!(or_into_each_other(&mut a, &mut b));
        assert_eq!(a.indices(), vec![1, 129]);
        assert!(!or_into_each_other(&mut a, &mut b));
        let mut mask = BitSet::new(130);
        mask.set(1);
        let mut c = BitSet::new(130);
        assert!(or_into_each_other_masked(&mut a, &mut c, &mask));
        assert_eq!(c.indices(), vec![1]);
    }

    #[test]
    fn geometry_input_field_reaches_group_output() {
        // Group input (geometry + float field) -> node using the field
        // on the geometry -> group output geometry.
        let mut tree = Tree {
            interface_input_types: vec![SOCK_GEOMETRY, SOCK_FLOAT],
            interface_output_types: vec![SOCK_GEOMETRY],
            ..Default::default()
        };
        let group_in = tree.add_node(
            NodeKind::GroupInput,
            vec![],
            vec![("Geometry", SOCK_GEOMETRY), ("Value", SOCK_FLOAT), ("", SOCK_FLOAT)],
            None,
        );
        let relations = RelationsInNode {
            use_relations: vec![UseRelation { reference_input: 1, data_input: 0 }],
            data_propagations: vec![Propagation { input: 0, output: 0 }],
            ..Default::default()
        };
        let node = tree.add_node(
            NodeKind::Normal,
            vec![("Geometry", SOCK_GEOMETRY), ("Value", SOCK_FLOAT)],
            vec![("Geometry", SOCK_GEOMETRY)],
            Some(relations),
        );
        let group_out = tree.add_node(
            NodeKind::GroupOutput,
            vec![("Geometry", SOCK_GEOMETRY), ("", SOCK_FLOAT)],
            vec![],
            None,
        );
        let geo_in = tree.nodes[group_in].outputs[0];
        let value_in = tree.nodes[group_in].outputs[1];
        tree.add_link(geo_in, tree.nodes[node].inputs[0]);
        tree.add_link(value_in, tree.nodes[node].inputs[1]);
        let node_out = tree.nodes[node].outputs[0];
        tree.add_link(node_out, tree.nodes[group_out].inputs[0]);

        let (info, changed) = analyse_reference_lifetimes(&tree, None);
        assert!(changed);
        // Sets: group input geometry ref, float ref, group output data.
        assert_eq!(info.reference_sets.len(), 3);
        // The float reference set is required on the geometry input.
        let float_set = info
            .reference_sets
            .iter()
            .position(|s| {
                s.set_type == ReferenceSetType::GroupInputReferenceSet && s.index == 1
            })
            .unwrap();
        assert!(info.required_data_by_socket[geo_in].get(float_set));
        assert!(info.potential_reference_by_socket[value_in].get(float_set));
        // Tree relation: geometry propagates input 0 -> output 0.
        assert!(info
            .tree_relations
            .data_propagations
            .contains(&Propagation { input: 0, output: 0 }));
    }

    #[test]
    fn reroute_and_zone_relation_builders() {
        assert_eq!(RelationsInNode::reroute().data_propagations.len(), 1);
        let repeat = RelationsInNode::repeat_zone(
            &[SOCK_INT, SOCK_GEOMETRY, SOCK_FLOAT],
            &[SOCK_INT, SOCK_GEOMETRY, SOCK_FLOAT, SOCK_FLOAT],
            true,
        );
        assert!(!repeat.available_relations.is_empty());
        assert!(!repeat.use_relations.is_empty());
        let sim = RelationsInNode::simulation_like(
            &[SOCK_GEOMETRY, SOCK_FLOAT],
            &[SOCK_GEOMETRY, SOCK_FLOAT],
        );
        assert_eq!(sim.use_relations.len(), 1);
        assert_eq!(sim.available_relations.len(), 2);
    }
}
