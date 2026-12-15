//! Rust port of `source/blender/nodes/intern/node_exec.cc`: legacy socket-stack execution setup/teardown.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_exec.cc";
pub const ORIGINAL_LINES: u32 = 307;
pub const STATUS: &str = "written-partial: DNA nodes/zones represented by socket/node summaries; stack-index and code-gen ordering logic implemented";
/// Socket datatypes verified against DNA_node_types.h.
pub mod sock {
    pub const FLOAT: i32 = 0; pub const VECTOR: i32 = 1; pub const RGBA: i32 = 2;
    pub const SHADER: i32 = 3; pub const BOOLEAN: i32 = 4; pub const INT: i32 = 6;
    pub const STRING: i32 = 7; pub const ROTATION: i32 = 14;
}
pub const NODE_LINK_MUTED: u32 = 1 << 1;
pub const NODE_LINK_VALID: u32 = 1 << 0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackEntry { pub vec: [f32;4], pub has_input: bool,
    pub has_output: bool, pub socket_type: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExecSocket {
    pub socket_type: i32, pub is_output: bool, pub stack_index: i32,
    pub link_flag: Option<u32>, pub link_from_stack_index: Option<i32>,
    pub internal_link_input_stack_index: Option<i32>,
    pub default_vec: [f32;4],
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExecNode {
    pub identifier: i32, pub muted: bool, pub reroute: bool,
    pub inputs: Vec<ExecSocket>, pub outputs: Vec<ExecSocket>,
    pub need_exec: bool, pub free_exec_fn: Option<&'static str>,
    pub has_init_exec: bool, pub zone_id: Option<i32>,
    pub zone_output_node_id: Option<i32>, pub parent_zone_id: Option<i32>,
}
/// Int/bool are supported as float (EEVEE note upstream).
pub fn node_exec_socket_use_stack(socket_type: i32) -> bool {
    matches!(socket_type, sock::INT | sock::BOOLEAN | sock::FLOAT |
             sock::VECTOR | sock::RGBA | sock::SHADER | sock::ROTATION)
}
pub fn node_get_socket_stack_index(stack_len: usize, stack_index: i32) -> Option<usize> {
    if stack_index >= 0 && (stack_index as usize) < stack_len {
        Some(stack_index as usize) } else { None }
}
fn init_input_index(socket: &mut ExecSocket, index: &mut i32) {
    let linked = socket.link_flag.map_or(false, |f| f & NODE_LINK_MUTED == 0);
    if linked {
        if let Some(from) = socket.link_from_stack_index.filter(|&i| i >= 0) {
            socket.stack_index = from; return;
        }
    }
    if node_exec_socket_use_stack(socket.socket_type) {
        socket.stack_index = *index; *index += 1;
    } else { socket.stack_index = -1; }
}
fn init_output_index_muted(socket: &mut ExecSocket, index: &mut i32) {
    if let Some(internal) = socket.internal_link_input_stack_index {
        socket.stack_index = internal; return;
    }
    init_output_index(socket, index);
}
fn init_output_index(socket: &mut ExecSocket, index: &mut i32) {
    if node_exec_socket_use_stack(socket.socket_type) {
        socket.stack_index = *index; *index += 1;
    } else { socket.stack_index = -1; }
}
/// Prepare one stack entry from the socket default, unless it is owned by a
/// linked/muted/reroute source. Returns the stack index when present.
pub fn setup_stack(stack: &mut [StackEntry], node_muted: bool, node_reroute: bool,
    socket: &ExecSocket) -> Option<usize> {
    let idx = node_get_socket_stack_index(stack.len(), socket.stack_index)?;
    let linked = socket.link_flag.map_or(false, |f| f & NODE_LINK_MUTED == 0);
    if linked { return Some(idx); }
    if node_muted && socket.internal_link_input_stack_index.is_some() { return Some(idx); }
    if socket.is_output && node_reroute { return Some(idx); }
    stack[idx].socket_type = socket.socket_type;
    match socket.socket_type {
        sock::INT | sock::BOOLEAN | sock::FLOAT => stack[idx].vec[0] = socket.default_vec[0],
        sock::VECTOR | sock::RGBA | sock::ROTATION => stack[idx].vec = socket.default_vec,
        _ => {}
    }
    Some(idx)
}
/// Pack zone nodes together right before the zone output (insertion sort).
pub fn get_node_code_gen_order(nodes: Vec<ExecNode>) -> Vec<ExecNode> {
    let mut nodes = nodes;
    if nodes.iter().all(|n| n.zone_id.is_none()) { return nodes; }
    for old_i in (0..nodes.len()).rev() {
        let mut zone = nodes[old_i].zone_id;
        if let (Some(z), Some(out)) = (zone, nodes[old_i].zone_output_node_id) {
            if out == nodes[old_i].identifier { let _ = z; zone = nodes[old_i].parent_zone_id; }
        }
        let Some(zone) = zone else { continue };
        for new_i in old_i + 1..nodes.len() {
            let next_zone = nodes[new_i].zone_id;
            // contains_zone_recursively approximated by direct/parent match.
            let same = next_zone == Some(zone) || nodes[new_i].parent_zone_id == Some(zone);
            if same { break; }
            nodes.swap(new_i - 1, new_i);
        }
    }
    nodes
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeExecEntry { pub node_identifier: i32,
    pub free_exec_fn: Option<&'static str>, pub data: Option<u64> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeExec {
    pub nodes: Vec<ExecNode>, pub node_exec: Vec<NodeExecEntry>,
    pub stack: Vec<StackEntry>,
}
impl TreeExec {
    pub fn total_nodes(&self) -> usize { self.node_exec.len() }
    pub fn stack_size(&self) -> usize { self.stack.len() }
}
/// `ntree_exec_begin`: order nodes, assign stack indices, allocate stack
/// (all entries has_input), tag inputs/outputs, run init-exec hooks.
pub fn ntree_exec_begin<F: FnMut(&ExecNode) -> Option<u64>>(nodes: Vec<ExecNode>,
    mut init_exec: F) -> TreeExec {
    let mut nodes = get_node_code_gen_order(nodes);
    let mut index = 0i32;
    for node in &mut nodes {
        for socket in &mut node.inputs { init_input_index(socket, &mut index); }
        let muted_or_reroute = node.muted || node.reroute;
        for socket in &mut node.outputs {
            if muted_or_reroute { init_output_index_muted(socket, &mut index); }
            else { init_output_index(socket, &mut index); }
        }
    }
    let mut stack = vec![StackEntry { has_input: true, ..Default::default() };
                         index.max(0) as usize];
    let mut node_exec = Vec::with_capacity(nodes.len());
    for node in &mut nodes {
        node.need_exec = true;
        for socket in &node.inputs {
            if let Some(flag) = socket.link_flag {
                if flag & NODE_LINK_VALID == 0 { node.need_exec = false; }
            }
            if let Some(idx) = setup_stack(&mut stack, node.muted, node.reroute, socket) {
                stack[idx].has_output = true;
            }
        }
        for socket in &node.outputs {
            setup_stack(&mut stack, node.muted, node.reroute, socket);
        }
        let data = if node.has_init_exec { init_exec(node) } else { None };
        node_exec.push(NodeExecEntry { node_identifier: node.identifier,
            free_exec_fn: node.free_exec_fn, data });
    }
    TreeExec { nodes, node_exec, stack }
}
/// `ntree_exec_end`: free per-node data via stored free functions; returns freed names.
pub fn ntree_exec_end(mut exec: TreeExec) -> Vec<&'static str> {
    exec.stack.clear();
    let mut freed = Vec::new();
    for entry in &mut exec.node_exec {
        if entry.data.take().is_some() {
            if let Some(name) = entry.free_exec_fn { freed.push(name); }
        }
    }
    freed
}

#[cfg(test)]
mod tests {
    use super::*;
    fn socket(t: i32, out: bool, v: f32) -> ExecSocket {
        ExecSocket { socket_type: t, is_output: out, stack_index: -1,
            default_vec: [v, 0.0, 0.0, 0.0], ..Default::default() }
    }
    #[test] fn stack_indices_and_defaults() {
        let mut a = ExecNode { identifier: 1, inputs: vec![socket(sock::FLOAT,false,0.5)],
            outputs: vec![socket(sock::FLOAT,true,0.0), socket(sock::STRING,true,0.0)],
            has_init_exec: true, free_exec_fn: Some("free_a"), ..Default::default() };
        a.outputs[0].default_vec = [2.0,0.0,0.0,0.0];
        let mut b_in = socket(sock::FLOAT, false, 9.0);
        b_in.link_flag = Some(NODE_LINK_VALID); b_in.link_from_stack_index = Some(1);
        let b = ExecNode { identifier: 2, inputs: vec![b_in], ..Default::default() };
        let exec = ntree_exec_begin(vec![a, b], |_| Some(42));
        assert_eq!(exec.stack_size(), 2); // string socket gets -1
        assert_eq!(exec.nodes[0].outputs[1].stack_index, -1);
        assert_eq!(exec.nodes[1].inputs[0].stack_index, 1); // shared with source
        assert_eq!(exec.stack[0].vec[0], 0.5);
        assert!(exec.stack.iter().all(|s| s.has_input));
        assert_eq!(ntree_exec_end(exec), vec!["free_a"]);
    }
    #[test] fn muted_output_forwards_internal() {
        let mut out = socket(sock::FLOAT, true, 0.0);
        out.internal_link_input_stack_index = Some(0);
        let n = ExecNode { identifier: 1, muted: true,
            inputs: vec![socket(sock::FLOAT,false,1.0)], outputs: vec![out],
            ..Default::default() };
        let exec = ntree_exec_begin(vec![n], |_| None);
        assert_eq!(exec.nodes[0].outputs[0].stack_index, 0);
        assert_eq!(exec.stack_size(), 1);
    }
}
