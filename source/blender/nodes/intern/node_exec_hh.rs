//! Rust port of `source/blender/nodes/intern/node_exec.hh`: legacy node-tree execution data structures.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_exec.hh";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";

/// Stand-in for `bNodeExecData`: opaque per-node custom data, represented by an id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BNodeExecData { pub data: Option<u64> }

/// Stand-in for a node reference (index/identifier in the owning tree).
pub type BNodeRef = i32;
/// Stand-in for a socket stack entry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BNodeStack {
    pub vec: [f32; 4],
    pub has_input: bool,
    pub has_output: bool,
    pub socket_type: i32,
    pub data: Option<u64>,
}

/// Per-node execution data (`bNodeExec`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BNodeExec {
    pub node: BNodeRef,
    pub data: BNodeExecData,
    /// Name/id of the free function, stored here so it outlives the node pointer.
    pub free_exec_fn: Option<&'static str>,
}
impl BNodeExec {
    pub fn new(node: BNodeRef, free_exec_fn: Option<&'static str>) -> Self {
        Self { node, data: BNodeExecData::default(), free_exec_fn }
    }
    /// Invoke the registered free callback (stand-in: returns its name if data existed).
    pub fn free(&mut self) -> Option<&'static str> {
        if self.data.data.take().is_some() { self.free_exec_fn } else { None }
    }
}

/// One stack copy per thread (material/texture trees).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BNodeThreadStack {
    pub stack: Vec<BNodeStack>,
    pub used: bool,
}
impl BNodeThreadStack {
    pub fn new(stack_size: usize) -> Self { Self { stack: vec![BNodeStack::default(); stack_size], used: false } }
    pub fn claim(&mut self) -> bool { if self.used { false } else { self.used = true; true } }
    pub fn release(&mut self) { self.used = false; }
}

/// Execution data for one instance of node-tree execution (`bNodeTreeExec`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BNodeTreeExec {
    pub node_tree: u64,
    pub total_nodes: usize,
    pub node_exec: Vec<BNodeExec>,
    pub stack: Vec<BNodeStack>,
    pub thread_stacks: Vec<BNodeThreadStack>,
}
impl BNodeTreeExec {
    pub fn new(node_tree: u64, nodes: Vec<BNodeExec>, stack_size: usize) -> Self {
        let total_nodes = nodes.len();
        Self { node_tree, total_nodes, node_exec: nodes,
               stack: vec![BNodeStack::default(); stack_size], thread_stacks: Vec::new() }
    }
    pub fn stack_size(&self) -> usize { self.stack.len() }
    /// Find (or create) a free per-thread stack copy.
    pub fn thread_stack(&mut self) -> usize {
        if let Some(i) = self.thread_stacks.iter().position(|t| !t.used) {
            self.thread_stacks[i].claim(); return i;
        }
        let mut t = BNodeThreadStack::new(self.stack.len());
        t.claim(); self.thread_stacks.push(t); self.thread_stacks.len() - 1
    }
}

/// For a given socket stack index, find the actual stack entry.
pub fn node_get_socket_stack<'a>(stack: &'a mut [BNodeStack], stack_index: i32) -> Option<&'a mut BNodeStack> {
    if stack_index < 0 { return None; }
    stack.get_mut(stack_index as usize)
}
/// Build input/output stack-index views for a node.
pub fn node_get_stack(input_indices: &[i32], output_indices: &[i32]) -> (Vec<Option<usize>>, Vec<Option<usize>>) {
    let conv = |v: &[i32]| v.iter().map(|&i| if i >= 0 { Some(i as usize) } else { None }).collect();
    (conv(input_indices), conv(output_indices))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn thread_stack_reuse() {
        let mut e = BNodeTreeExec::new(1, vec![BNodeExec::new(7, Some("free"))], 4);
        assert_eq!(e.total_nodes, 1); assert_eq!(e.stack_size(), 4);
        let a = e.thread_stack(); let b = e.thread_stack(); assert_ne!(a, b);
        e.thread_stacks[a].release(); assert_eq!(e.thread_stack(), a);
    }
    #[test] fn socket_stack_bounds() {
        let mut s = vec![BNodeStack::default(); 2];
        assert!(node_get_socket_stack(&mut s, -1).is_none());
        assert!(node_get_socket_stack(&mut s, 2).is_none());
        assert!(node_get_socket_stack(&mut s, 1).is_some());
        assert_eq!(node_get_stack(&[0, -1], &[1]), (vec![Some(0), None], vec![Some(1)]));
    }
}
