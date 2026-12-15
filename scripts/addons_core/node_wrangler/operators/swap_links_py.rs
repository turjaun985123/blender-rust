//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/swap_links.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 130;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_swap_links";
pub const BL_LABEL: &str = "Swap Links";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
pub const LOST_CONNECTIONS_WARNING: &str =
    "Some connections have been lost due to differing numbers of output sockets";

#[derive(Debug, Clone, PartialEq)]
pub struct InputSocket {
    pub name: String,
    pub socket_type: String,
    pub is_multi_input: bool,
    /// (from node, from socket) of the first link, when linked.
    pub first_link_from: Option<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    /// Per output socket: destination (node, socket) list.
    pub output_links: Vec<Vec<(String, String)>>,
    pub inputs: Vec<InputSocket>,
}

/// A planned reconnection: source (node, socket index or name) to a
/// destination (node, socket).
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedLink {
    pub from_node: String,
    pub from_socket: String,
    pub to_node: String,
    pub to_socket: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub links: Vec<PlannedLink>,
    pub warnings: Vec<String>,
}

/// Poll: at most two selected nodes.
pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library && (1..=2).contains(&selected)
}

/// Two selected nodes: swap all output connections socket-index-wise.
/// Connections whose index does not exist on the other node are lost
/// with a warning (one per lost connection upstream).
pub fn swap_outputs(n1: &Node, n2: &Node) -> Outcome {
    let mut outcome = Outcome { links: Vec::new(), warnings: Vec::new() };
    if n1.output_links.is_empty() || n2.output_links.is_empty() {
        outcome.warnings.push(if n1.output_links.is_empty() && n2.output_links.is_empty() {
            "Neither of the nodes have outputs".into()
        } else { "One of the nodes has no outputs".into() });
        return outcome;
    }
    for (from, to) in [(n1, n2), (n2, n1)] {
        for (index, targets) in from.output_links.iter().enumerate() {
            for (to_node, to_socket) in targets {
                if index < to.output_links.len() {
                    outcome.links.push(PlannedLink {
                        from_node: to.name.clone(),
                        from_socket: format!("outputs[{}]", index),
                        to_node: to_node.clone(), to_socket: to_socket.clone() });
                } else {
                    outcome.warnings.push(LOST_CONNECTIONS_WARNING.into());
                }
            }
        }
    }
    outcome
}

/// One selected node: swap two similar linked inputs. With exactly two
/// linked inputs of the most common type they trade sources; a single
/// linked input moves to the next unlinked input (wrapping); two
/// linked inputs of different types trade sources.
pub fn swap_inputs(node: &Node) -> Outcome {
    let mut outcome = Outcome { links: Vec::new(), warnings: Vec::new() };
    if node.inputs.is_empty() {
        outcome.warnings.push("This node has no inputs to swap".into());
        return outcome;
    }
    if node.inputs[0].is_multi_input {
        outcome.warnings.push("Cannot swap inputs of a multi-input socket".into());
        return outcome;
    }
    // (input index, count of linked non-multi inputs sharing its type)
    let mut types: Vec<(usize, usize)> = Vec::new();
    for (i, input) in node.inputs.iter().enumerate() {
        if input.first_link_from.is_some() && !input.is_multi_input {
            let similar = node.inputs.iter().filter(|other|
                other.socket_type == input.socket_type
                    && other.first_link_from.is_some() && !other.is_multi_input).count();
            types.push((i, similar));
        }
    }
    types.sort_by(|a, b| b.1.cmp(&a.1));
    if types.is_empty() {
        outcome.warnings.push("This node has no input connections to swap".into());
        return outcome;
    }
    let trade = |a: usize, b: usize, outcome: &mut Outcome| {
        let (fa, fb) = (&node.inputs[a].first_link_from, &node.inputs[b].first_link_from);
        if let (Some((na, sa)), Some((nb, sb))) = (fa, fb) {
            outcome.links.push(PlannedLink { from_node: na.clone(), from_socket: sa.clone(),
                to_node: node.name.clone(), to_socket: node.inputs[b].name.clone() });
            outcome.links.push(PlannedLink { from_node: nb.clone(), from_socket: sb.clone(),
                to_node: node.name.clone(), to_socket: node.inputs[a].name.clone() });
        }
    };
    let (top_index, top_count) = types[0];
    if top_count == 2 {
        if let Some((other, _)) = types.iter().find(|(i, _)| *i != top_index
            && node.inputs[*i].socket_type == node.inputs[top_index].socket_type) {
            trade(top_index, *other, &mut outcome);
        }
    } else if top_count == 1 {
        if types.len() == 1 {
            if let Some((from_node, from_socket)) = &node.inputs[top_index].first_link_from {
                let mut i = top_index;
                if i + 1 == node.inputs.len() { i = usize::MAX; }
                i = i.wrapping_add(1);
                while i < node.inputs.len() && node.inputs[i].first_link_from.is_some() {
                    i += 1;
                }
                if i < node.inputs.len() {
                    outcome.links.push(PlannedLink { from_node: from_node.clone(),
                        from_socket: from_socket.clone(), to_node: node.name.clone(),
                        to_socket: node.inputs[i].name.clone() });
                }
            }
        } else if types.len() == 2 {
            trade(types[0].0, types[1].0, &mut outcome);
        }
    }
    outcome
}

/// Mirror of `execute` (plus `force_update` upstream); always FINISHED.
pub fn execute(selected: &[Node]) -> Outcome {
    match selected.len() {
        2 => swap_outputs(&selected[0], &selected[1]),
        1 => swap_inputs(&selected[0]),
        _ => Outcome { links: Vec::new(), warnings: Vec::new() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input(name: &str, ty: &str, from: Option<(&str, &str)>) -> InputSocket {
        InputSocket { name: name.into(), socket_type: ty.into(), is_multi_input: false,
            first_link_from: from.map(|(a, b)| (a.into(), b.into())) }
    }
    #[test]
    fn two_similar_inputs_trade() {
        let node = Node { name: "Mix".into(), output_links: vec![],
            inputs: vec![input("A", "RGBA", Some(("X", "Color"))),
                         input("B", "RGBA", Some(("Y", "Color")))] };
        let out = swap_inputs(&node);
        assert_eq!(out.links.len(), 2);
        assert_eq!(out.links[0].to_socket, "B");
    }
    #[test]
    fn output_swap_warns_on_missing_socket() {
        let n1 = Node { name: "A".into(), inputs: vec![],
            output_links: vec![vec![], vec![("C".into(), "Value".into())]] };
        let n2 = Node { name: "B".into(), inputs: vec![], output_links: vec![vec![]] };
        let out = swap_outputs(&n1, &n2);
        assert_eq!(out.warnings, vec![LOST_CONNECTIONS_WARNING.to_string()]);
    }
}
