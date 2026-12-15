//! Runtime topology cache for a node tree: socket/node indexing,
//! directly and logically linked sockets (through reroutes and muted
//! nodes), topological sorts in both directions with cycle detection,
//! frame children, group output selection, dangling reroutes, nested
//! node references and stable link keys.
//!
//! Index-based model: nodes, sockets and links are addressed by position
//! in the tree vectors instead of raw pointers.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/node_runtime.cc";
pub const ORIGINAL_LINES: usize = 741;
pub const STATUS: &str = "written-partial: geometry-nodes lazy-function graph preprocessing and socket-usage inference (affects_node_output/inferred_socket_visibility) need the nodes subsystem; zone implicit links are supplied as data instead of zone-type registry lookups";

pub const SOCK_MULTI_INPUT: i32 = 1 << 11;
pub const NODE_DO_OUTPUT: i32 = 1 << 6;
pub const SOCK_IN: i32 = 1 << 0;
pub const SOCK_OUT: i32 = 1 << 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Normal,
    Reroute,
    Frame,
    Group,
    GroupOutput,
    Undefined,
}

#[derive(Clone, Debug)]
pub struct Socket {
    pub identifier: String,
    pub is_input: bool,
    pub available: bool,
    pub undefined_type: bool,
    pub flag: i32,
    // Runtime cache fields, filled by `ensure_topology_cache`.
    pub owner_node: usize,
    pub index_in_node: usize,
    pub index_in_all_sockets: usize,
    pub index_in_inout_sockets: usize,
    pub directly_linked_links: Vec<usize>,
    pub directly_linked_sockets: Vec<usize>,
    pub logically_linked_sockets: Vec<usize>,
    pub logically_linked_skipped_sockets: Vec<usize>,
    pub internal_link_input: Option<usize>,
}

impl Socket {
    pub fn new(identifier: impl Into<String>, is_input: bool) -> Self {
        Self {
            identifier: identifier.into(),
            is_input,
            available: true,
            undefined_type: false,
            flag: 0,
            owner_node: usize::MAX,
            index_in_node: 0,
            index_in_all_sockets: 0,
            index_in_inout_sockets: 0,
            directly_linked_links: Vec::new(),
            directly_linked_sockets: Vec::new(),
            logically_linked_sockets: Vec::new(),
            logically_linked_skipped_sockets: Vec::new(),
            internal_link_input: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Node {
    pub identifier: i32,
    pub idname: String,
    pub kind: NodeKind,
    pub muted: bool,
    pub flag: i32,
    pub parent_frame: Option<usize>,
    pub num_panel_states: usize,
    /// Internal (mute) links as (input socket index, output socket index)
    /// within this node.
    pub internal_links: Vec<(usize, usize)>,
    /// For group nodes: index of the referenced tree in a tree list.
    pub group_tree: Option<usize>,
    // Runtime fields.
    pub index_in_tree: usize,
    pub inputs: Vec<usize>,
    pub outputs: Vec<usize>,
    pub panels: Vec<bool>,
    pub has_available_linked_inputs: bool,
    pub has_available_linked_outputs: bool,
    pub direct_children_in_frame: Vec<usize>,
    pub is_dangling_reroute: bool,
    pub toposort_left_to_right_index: usize,
    pub toposort_right_to_left_index: usize,
}

impl Node {
    pub fn new(identifier: i32, idname: impl Into<String>) -> Self {
        Self {
            identifier,
            idname: idname.into(),
            kind: NodeKind::Normal,
            muted: false,
            flag: 0,
            parent_frame: None,
            num_panel_states: 0,
            internal_links: Vec::new(),
            group_tree: None,
            index_in_tree: 0,
            inputs: Vec::new(),
            outputs: Vec::new(),
            panels: Vec::new(),
            has_available_linked_inputs: false,
            has_available_linked_outputs: false,
            direct_children_in_frame: Vec::new(),
            is_dangling_reroute: false,
            toposort_left_to_right_index: 0,
            toposort_right_to_left_index: 0,
        }
    }
    pub fn is_reroute(&self) -> bool {
        self.kind == NodeKind::Reroute
    }
    pub fn is_frame(&self) -> bool {
        self.kind == NodeKind::Frame
    }
    pub fn is_group(&self) -> bool {
        self.kind == NodeKind::Group
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub from_node: usize,
    pub from_socket: usize,
    pub to_node: usize,
    pub to_socket: usize,
    pub available: bool,
    pub muted: bool,
    pub multi_input_sort_id: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NestedNodeRef {
    pub id: i32,
    pub node_id: i32,
    pub id_in_node: i32,
}

#[derive(Clone, Debug, Default)]
pub struct NodeTree {
    pub nodes: Vec<Node>,
    pub sockets: Vec<Socket>,
    pub links: Vec<Link>,
    pub nested_node_refs: Vec<NestedNodeRef>,
    /// Implicit zone links as (origin node, target node) pairs.
    pub implicit_links: Vec<(usize, usize)>,
    // Cache.
    pub group_nodes: Vec<usize>,
    pub input_sockets: Vec<usize>,
    pub output_sockets: Vec<usize>,
    pub nodes_by_type: HashMap<String, Vec<usize>>,
    pub toposort_left_to_right: Vec<usize>,
    pub toposort_right_to_left: Vec<usize>,
    pub has_available_link_cycle: bool,
    pub root_frames: Vec<usize>,
    pub group_output_node: Option<usize>,
    pub has_undefined_nodes_or_sockets: bool,
    pub topology_cache_exists: bool,
}

impl NodeTree {
    pub fn add_node(&mut self, mut node: Node, inputs: Vec<Socket>, outputs: Vec<Socket>) -> usize {
        let node_index = self.nodes.len();
        for mut socket in inputs {
            socket.owner_node = node_index;
            node.inputs.push(self.sockets.len());
            self.sockets.push(socket);
        }
        for mut socket in outputs {
            socket.owner_node = node_index;
            node.outputs.push(self.sockets.len());
            self.sockets.push(socket);
        }
        self.nodes.push(node);
        self.topology_cache_exists = false;
        node_index
    }

    pub fn add_link(&mut self, link: Link) -> usize {
        self.links.push(link);
        self.topology_cache_exists = false;
        self.links.len() - 1
    }

    pub fn node_by_id(&self, identifier: i32) -> Option<usize> {
        self.nodes.iter().position(|n| n.identifier == identifier)
    }

    pub fn socket_by_decl(&self, node: usize, in_out: i32, index: usize) -> Option<usize> {
        let node = self.nodes.get(node)?;
        if in_out == SOCK_IN {
            node.inputs.get(index).copied()
        } else {
            node.outputs.get(index).copied()
        }
    }

    pub fn ensure_topology_cache(&mut self) {
        if self.topology_cache_exists {
            return;
        }
        self.update_node_vector();
        self.update_socket_vectors_and_owner_node();
        self.update_panels();
        self.update_internal_link_inputs();
        self.update_directly_linked();
        self.update_nodes_by_type();
        self.update_logically_linked_sockets();
        let (sorted, cycle) = self.update_toposort(ToposortDirection::LeftToRight);
        self.has_available_link_cycle = cycle;
        for (i, &node) in sorted.iter().enumerate() {
            self.nodes[node].toposort_left_to_right_index = i;
        }
        self.toposort_left_to_right = sorted;
        let (sorted, _) = self.update_toposort(ToposortDirection::RightToLeft);
        for (i, &node) in sorted.iter().enumerate() {
            self.nodes[node].toposort_right_to_left_index = i;
        }
        self.toposort_right_to_left = sorted;
        self.update_root_frames();
        self.update_direct_frames_children();
        self.update_group_output_node();
        self.update_dangling_reroute_nodes();
        self.topology_cache_exists = true;
    }

    fn update_node_vector(&mut self) {
        self.group_nodes.clear();
        self.has_undefined_nodes_or_sockets = false;
        for i in 0..self.nodes.len() {
            self.nodes[i].index_in_tree = i;
            if self.nodes[i].kind == NodeKind::Undefined {
                self.has_undefined_nodes_or_sockets = true;
            }
            if self.nodes[i].is_group() {
                self.group_nodes.push(i);
            }
        }
    }

    fn update_socket_vectors_and_owner_node(&mut self) {
        self.input_sockets.clear();
        self.output_sockets.clear();
        let mut all_index = 0;
        for node_index in 0..self.nodes.len() {
            let inputs = self.nodes[node_index].inputs.clone();
            for (index_in_node, socket_index) in inputs.iter().enumerate() {
                let socket = &mut self.sockets[*socket_index];
                socket.index_in_node = index_in_node;
                socket.index_in_all_sockets = all_index;
                all_index += 1;
                socket.index_in_inout_sockets = self.input_sockets.len();
                socket.owner_node = node_index;
                if socket.undefined_type {
                    self.has_undefined_nodes_or_sockets = true;
                }
                self.input_sockets.push(*socket_index);
            }
            let outputs = self.nodes[node_index].outputs.clone();
            for (index_in_node, socket_index) in outputs.iter().enumerate() {
                let socket = &mut self.sockets[*socket_index];
                socket.index_in_node = index_in_node;
                socket.index_in_all_sockets = all_index;
                all_index += 1;
                socket.index_in_inout_sockets = self.output_sockets.len();
                socket.owner_node = node_index;
                if socket.undefined_type {
                    self.has_undefined_nodes_or_sockets = true;
                }
                self.output_sockets.push(*socket_index);
            }
        }
    }

    fn update_panels(&mut self) {
        for node in &mut self.nodes {
            node.panels = vec![false; node.num_panel_states];
        }
    }

    fn update_internal_link_inputs(&mut self) {
        for node_index in 0..self.nodes.len() {
            for &output in &self.nodes[node_index].outputs.clone() {
                self.sockets[output].internal_link_input = None;
            }
            for &(input, output) in &self.nodes[node_index].internal_links.clone() {
                if let (Some(&input_socket), Some(&output_socket)) = (
                    self.nodes[node_index].inputs.get(input),
                    self.nodes[node_index].outputs.get(output),
                ) {
                    self.sockets[output_socket].internal_link_input = Some(input_socket);
                }
            }
        }
    }

    fn update_directly_linked(&mut self) {
        for socket in &mut self.sockets {
            socket.directly_linked_links.clear();
            socket.directly_linked_sockets.clear();
        }
        for node in &mut self.nodes {
            node.has_available_linked_inputs = false;
            node.has_available_linked_outputs = false;
        }
        for link_index in 0..self.links.len() {
            let link = self.links[link_index];
            self.sockets[link.from_socket].directly_linked_links.push(link_index);
            self.sockets[link.from_socket].directly_linked_sockets.push(link.to_socket);
            self.sockets[link.to_socket].directly_linked_links.push(link_index);
            if link.available {
                self.nodes[link.from_node].has_available_linked_outputs = true;
                self.nodes[link.to_node].has_available_linked_inputs = true;
            }
        }
        // Multi-input sockets order their links by descending sort id;
        // the linked-socket list is built only after that sorting.
        let links = self.links.clone();
        for &socket_index in &self.input_sockets.clone() {
            if self.sockets[socket_index].flag & SOCK_MULTI_INPUT != 0 {
                self.sockets[socket_index]
                    .directly_linked_links
                    .sort_by_key(|&l| std::cmp::Reverse(links[l].multi_input_sort_id));
            }
            let linked: Vec<usize> = self.sockets[socket_index]
                .directly_linked_links
                .iter()
                .map(|&l| links[l].from_socket)
                .collect();
            self.sockets[socket_index].directly_linked_sockets = linked;
        }
    }

    fn find_logical_origins(
        &self,
        input_socket: usize,
        only_first: bool,
        chain: &mut Vec<usize>,
        origins: &mut Vec<usize>,
        skipped: &mut Vec<usize>,
    ) {
        if chain.contains(&input_socket) {
            return; // reroute recursion guard
        }
        chain.push(input_socket);
        let mut link_indices = self.sockets[input_socket].directly_linked_links.clone();
        if only_first {
            link_indices.truncate(1);
        }
        for link_index in link_indices {
            let link = self.links[link_index];
            if link.muted || !link.available {
                continue;
            }
            let origin_socket = link.from_socket;
            let origin_node = link.from_node;
            if !self.sockets[origin_socket].available {
                continue;
            }
            if self.nodes[origin_node].is_reroute() {
                if let (Some(&reroute_in), Some(&reroute_out)) = (
                    self.nodes[origin_node].inputs.first(),
                    self.nodes[origin_node].outputs.first(),
                ) {
                    skipped.push(reroute_in);
                    skipped.push(reroute_out);
                    self.find_logical_origins(reroute_in, false, chain, origins, skipped);
                }
                continue;
            }
            if self.nodes[origin_node].muted {
                if let Some(mute_input) = self.sockets[origin_socket].internal_link_input {
                    skipped.push(origin_socket);
                    skipped.push(mute_input);
                    self.find_logical_origins(mute_input, true, chain, origins, skipped);
                }
                continue;
            }
            origins.push(origin_socket);
        }
        chain.pop();
    }

    fn update_logically_linked_sockets(&mut self) {
        for &socket_index in &self.input_sockets.clone() {
            let mut origins = Vec::new();
            let mut skipped = Vec::new();
            let mut chain = Vec::new();
            self.find_logical_origins(socket_index, false, &mut chain, &mut origins, &mut skipped);
            self.sockets[socket_index].logically_linked_sockets = origins;
            self.sockets[socket_index].logically_linked_skipped_sockets = skipped;
        }
        for &socket_index in &self.output_sockets.clone() {
            self.sockets[socket_index].logically_linked_sockets.clear();
        }
        for &input in &self.input_sockets.clone() {
            for output in self.sockets[input].logically_linked_sockets.clone() {
                self.sockets[output].logically_linked_sockets.push(input);
            }
        }
    }

    fn update_nodes_by_type(&mut self) {
        self.nodes_by_type.clear();
        for (i, node) in self.nodes.iter().enumerate() {
            self.nodes_by_type.entry(node.idname.clone()).or_default().push(i);
        }
    }

    pub fn inputs_by_identifier(&self, node: usize) -> HashMap<String, usize> {
        self.nodes[node]
            .inputs
            .iter()
            .map(|&s| (self.sockets[s].identifier.clone(), s))
            .collect()
    }
    pub fn outputs_by_identifier(&self, node: usize) -> HashMap<String, usize> {
        self.nodes[node]
            .outputs
            .iter()
            .map(|&s| (self.sockets[s].identifier.clone(), s))
            .collect()
    }

    fn implicit_origins(&self, node: usize) -> Vec<usize> {
        self.implicit_links.iter().filter(|&&(_, to)| to == node).map(|&(from, _)| from).collect()
    }
    fn implicit_targets(&self, node: usize) -> Vec<usize> {
        self.implicit_links.iter().filter(|&&(from, _)| from == node).map(|&(_, to)| to).collect()
    }

    fn toposort_from_start(
        &self,
        direction: ToposortDirection,
        start: usize,
        states: &mut [ToposortNodeState],
        sorted: &mut Vec<usize>,
        cycle: &mut bool,
    ) {
        #[derive(Clone, Copy)]
        struct Item {
            node: usize,
            socket_index: usize,
            link_index: usize,
            implicit_index: usize,
        }
        let mut stack = vec![Item { node: start, socket_index: 0, link_index: 0, implicit_index: 0 }];
        states[start].is_in_stack = true;
        while let Some(mut item) = stack.last().copied() {
            let node = item.node;
            let mut pushed = false;
            let sockets = match direction {
                ToposortDirection::LeftToRight => self.nodes[node].inputs.clone(),
                ToposortDirection::RightToLeft => self.nodes[node].outputs.clone(),
            };
            while item.socket_index < sockets.len() {
                let socket = sockets[item.socket_index];
                let linked_links = &self.sockets[socket].directly_linked_links;
                if item.link_index >= linked_links.len() {
                    item.socket_index += 1;
                    item.link_index = 0;
                    continue;
                }
                let link = self.links[linked_links[item.link_index]];
                if !link.available {
                    item.link_index += 1;
                    continue;
                }
                let linked_socket = self.sockets[socket].directly_linked_sockets[item.link_index];
                let linked_node = self.sockets[linked_socket].owner_node;
                if states[linked_node].is_done {
                    item.link_index += 1;
                    continue;
                }
                if states[linked_node].is_in_stack {
                    *cycle = true;
                    item.link_index += 1;
                    continue;
                }
                states[linked_node].is_in_stack = true;
                stack.push(Item { node: linked_node, socket_index: 0, link_index: 0, implicit_index: 0 });
                pushed = true;
                break;
            }
            if !pushed {
                let implicit = match direction {
                    ToposortDirection::LeftToRight => self.implicit_origins(node),
                    ToposortDirection::RightToLeft => self.implicit_targets(node),
                };
                while item.implicit_index < implicit.len() {
                    let linked_node = implicit[item.implicit_index];
                    if states[linked_node].is_done {
                        item.implicit_index += 1;
                        continue;
                    }
                    if states[linked_node].is_in_stack {
                        *cycle = true;
                        item.implicit_index += 1;
                        continue;
                    }
                    states[linked_node].is_in_stack = true;
                    stack.push(Item {
                        node: linked_node,
                        socket_index: 0,
                        link_index: 0,
                        implicit_index: 0,
                    });
                    pushed = true;
                    break;
                }
            }
            if pushed {
                // Persist progress of the item below the newly pushed one.
                let below = stack.len() - 2;
                stack[below] = item;
            } else {
                states[node].is_done = true;
                states[node].is_in_stack = false;
                sorted.push(node);
                stack.pop();
            }
        }
    }

    fn update_toposort(&self, direction: ToposortDirection) -> (Vec<usize>, bool) {
        let mut sorted = Vec::with_capacity(self.nodes.len());
        let mut cycle = false;
        let mut states = vec![ToposortNodeState::default(); self.nodes.len()];
        for node in 0..self.nodes.len() {
            if states[node].is_done {
                continue;
            }
            let is_start = match direction {
                ToposortDirection::LeftToRight => !self.nodes[node].has_available_linked_outputs,
                ToposortDirection::RightToLeft => !self.nodes[node].has_available_linked_inputs,
            };
            if is_start {
                self.toposort_from_start(direction, node, &mut states, &mut sorted, &mut cycle);
            }
        }
        if sorted.len() < self.nodes.len() {
            cycle = true;
            for node in 0..self.nodes.len() {
                if !states[node].is_done {
                    self.toposort_from_start(direction, node, &mut states, &mut sorted, &mut cycle);
                }
            }
        }
        debug_assert_eq!(sorted.len(), self.nodes.len());
        (sorted, cycle)
    }

    fn update_root_frames(&mut self) {
        self.root_frames = (0..self.nodes.len())
            .filter(|&i| self.nodes[i].parent_frame.is_none() && self.nodes[i].is_frame())
            .collect();
    }

    fn update_direct_frames_children(&mut self) {
        for node in &mut self.nodes {
            node.direct_children_in_frame.clear();
        }
        for i in 0..self.nodes.len() {
            if let Some(frame) = self.nodes[i].parent_frame {
                if frame < self.nodes.len() {
                    self.nodes[frame].direct_children_in_frame.push(i);
                }
            }
        }
    }

    fn update_group_output_node(&mut self) {
        let candidates: Vec<usize> =
            self.nodes_by_type.get("NodeGroupOutput").cloned().unwrap_or_default();
        self.group_output_node = match candidates.len() {
            0 => None,
            1 => Some(candidates[0]),
            _ => candidates
                .into_iter()
                .find(|&i| self.nodes[i].flag & NODE_DO_OUTPUT != 0),
        };
    }

    fn update_dangling_reroute_nodes(&mut self) {
        for &node_index in &self.toposort_left_to_right.clone() {
            if !self.nodes[node_index].is_reroute() {
                self.nodes[node_index].is_dangling_reroute = false;
                continue;
            }
            let Some(&input) = self.nodes[node_index].inputs.first() else {
                self.nodes[node_index].is_dangling_reroute = true;
                continue;
            };
            match self.sockets[input].directly_linked_links.first() {
                None => self.nodes[node_index].is_dangling_reroute = true,
                Some(&link_index) => {
                    let source = self.links[link_index].from_node;
                    let dangling = self.nodes[source].is_dangling_reroute;
                    self.nodes[node_index].is_dangling_reroute = dangling;
                }
            }
        }
    }

    pub fn find_nested_node_ref(&self, nested_node_id: i32) -> Option<NestedNodeRef> {
        self.nested_node_refs.iter().copied().find(|r| r.id == nested_node_id)
    }

    /// Resolve a nested reference to a path of node identifiers, walking
    /// into group trees from `trees`.
    pub fn node_id_path_from_nested_node_ref(
        &self,
        trees: &[NodeTree],
        nested_node_id: i32,
        out: &mut Vec<i32>,
    ) -> bool {
        let Some(reference) = self.find_nested_node_ref(nested_node_id) else {
            return false;
        };
        let Some(node_index) = self.node_by_id(reference.node_id) else {
            return false;
        };
        out.push(reference.node_id);
        if !self.nodes[node_index].is_group() {
            return true;
        }
        let Some(group) = self.nodes[node_index].group_tree.and_then(|i| trees.get(i)) else {
            return false;
        };
        group.node_id_path_from_nested_node_ref(trees, reference.id_in_node, out)
    }

    pub fn nested_node_ref_from_node_id_path(
        &self,
        trees: &[NodeTree],
        node_ids: &[i32],
    ) -> Option<NestedNodeRef> {
        if node_ids.is_empty() {
            return None;
        }
        self.nested_node_refs.iter().copied().find(|reference| {
            let mut path = Vec::new();
            self.node_id_path_from_nested_node_ref(trees, reference.id, &mut path)
                && path == node_ids
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToposortDirection {
    LeftToRight,
    RightToLeft,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ToposortNodeState {
    pub is_done: bool,
    pub is_in_stack: bool,
}

/// Stable key for a link: target node id, input socket index and the
/// link's position among that socket's links. Survives cache rebuilds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeLinkKey {
    pub to_node_id: i32,
    pub input_socket_index: usize,
    pub input_link_index: usize,
}

impl NodeLinkKey {
    pub fn from_link(tree: &NodeTree, link_index: usize) -> Option<Self> {
        let link = tree.links.get(link_index)?;
        let to_node = tree.nodes.get(link.to_node)?;
        let input_socket_index = to_node.inputs.iter().position(|&s| s == link.to_socket)?;
        let input_link_index = tree.sockets[link.to_socket]
            .directly_linked_links
            .iter()
            .position(|&l| l == link_index)?;
        Some(Self { to_node_id: to_node.identifier, input_socket_index, input_link_index })
    }

    pub fn try_find(&self, tree: &NodeTree) -> Option<usize> {
        let to_node = tree.node_by_id(self.to_node_id)?;
        let socket = *tree.nodes[to_node].inputs.get(self.input_socket_index)?;
        tree.sockets[socket].directly_linked_links.get(self.input_link_index).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(from: (usize, usize), to: (usize, usize), tree: &NodeTree) -> Link {
        Link {
            from_node: from.0,
            from_socket: tree.nodes[from.0].outputs[from.1],
            to_node: to.0,
            to_socket: tree.nodes[to.0].inputs[to.1],
            available: true,
            muted: false,
            multi_input_sort_id: 0,
        }
    }

    fn chain() -> NodeTree {
        let mut tree = NodeTree::default();
        tree.add_node(Node::new(1, "Src"), vec![], vec![Socket::new("Out", false)]);
        let mut reroute = Node::new(2, "NodeReroute");
        reroute.kind = NodeKind::Reroute;
        tree.add_node(reroute, vec![Socket::new("In", true)], vec![Socket::new("Out", false)]);
        tree.add_node(Node::new(3, "Sink"), vec![Socket::new("In", true)], vec![]);
        let l0 = link((0, 0), (1, 0), &tree);
        let l1 = link((1, 0), (2, 0), &tree);
        tree.add_link(l0);
        tree.add_link(l1);
        tree.ensure_topology_cache();
        tree
    }

    #[test]
    fn toposort_and_logical_origins_skip_reroute() {
        let tree = chain();
        assert_eq!(tree.toposort_left_to_right, vec![0, 1, 2]);
        assert_eq!(tree.toposort_right_to_left, vec![2, 1, 0]);
        assert!(!tree.has_available_link_cycle);
        let sink_input = tree.nodes[2].inputs[0];
        assert_eq!(tree.sockets[sink_input].logically_linked_sockets, vec![tree.nodes[0].outputs[0]]);
        assert_eq!(tree.sockets[sink_input].logically_linked_skipped_sockets.len(), 2);
        assert!(!tree.nodes[1].is_dangling_reroute);
    }

    #[test]
    fn cycle_detected_and_all_nodes_sorted() {
        let mut tree = chain();
        // Back link sink -> reroute input creates a cycle (extra socket).
        let back = Link {
            from_node: 2,
            from_socket: tree.nodes[0].outputs[0],
            to_node: 1,
            to_socket: tree.nodes[1].inputs[0],
            available: true,
            muted: false,
            multi_input_sort_id: 0,
        };
        tree.add_link(back);
        tree.ensure_topology_cache();
        assert!(tree.has_available_link_cycle);
        assert_eq!(tree.toposort_left_to_right.len(), 3);
    }

    #[test]
    fn multi_input_links_sorted_descending() {
        let mut tree = NodeTree::default();
        tree.add_node(Node::new(1, "A"), vec![], vec![Socket::new("O", false)]);
        tree.add_node(Node::new(2, "B"), vec![], vec![Socket::new("O", false)]);
        let mut multi = Socket::new("In", true);
        multi.flag = SOCK_MULTI_INPUT;
        tree.add_node(Node::new(3, "Join"), vec![multi], vec![]);
        let mut l0 = link((0, 0), (2, 0), &tree);
        l0.multi_input_sort_id = 1;
        let mut l1 = link((1, 0), (2, 0), &tree);
        l1.multi_input_sort_id = 5;
        tree.add_link(l0);
        tree.add_link(l1);
        tree.ensure_topology_cache();
        let input = tree.nodes[2].inputs[0];
        assert_eq!(tree.sockets[input].directly_linked_links, vec![1, 0]);
        let key = NodeLinkKey::from_link(&tree, 0).unwrap();
        assert_eq!(key.try_find(&tree), Some(0));
    }

    #[test]
    fn group_output_prefers_active() {
        let mut tree = NodeTree::default();
        tree.add_node(Node::new(1, "NodeGroupOutput"), vec![], vec![]);
        let mut active = Node::new(2, "NodeGroupOutput");
        active.flag = NODE_DO_OUTPUT;
        tree.add_node(active, vec![], vec![]);
        tree.ensure_topology_cache();
        assert_eq!(tree.group_output_node, Some(1));
    }
}
