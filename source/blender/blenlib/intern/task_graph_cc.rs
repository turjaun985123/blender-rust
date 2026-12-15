//! Rust port of upstream Blender file `source/blender/blenlib/intern/task_graph.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/task_graph.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 151;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Task graph: forest of directed trees; pushing work on a node runs it
//! and forwards execution along edges (a child with multiple parents runs
//! once per parent). Upstream uses TBB flow graph `continue_node`s, with
//! serial successor recursion when single-threaded. Here each push runs
//! the node on a scoped thread tree: successors run in parallel after
//! their parent, and `work_and_wait` joins everything pushed so far.
//!
//! Omissions: nodes are identified by index (upstream raw pointers);
//! task data is owned by the node closure (free_func becomes drop).

use std::sync::{Arc, Mutex};

type NodeFn = Box<dyn Fn() + Send + Sync>;

struct TaskNode {
    run: NodeFn,
    successors: Mutex<Vec<usize>>,
}

/// Handle to a node in a `TaskGraph`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskNodeId(pub usize);

#[derive(Default)]
pub struct TaskGraph {
    nodes: Vec<Arc<TaskNode>>,
    pending: Vec<std::thread::JoinHandle<()>>,
}

impl TaskGraph {
    pub fn new() -> Self {
        Self::default()
    }
    /// Create a node; `run` owns its task data.
    pub fn node_create<F>(&mut self, run: F) -> TaskNodeId
    where
        F: Fn() + Send + Sync + 'static,
    {
        self.nodes.push(Arc::new(TaskNode { run: Box::new(run), successors: Mutex::new(Vec::new()) }));
        TaskNodeId(self.nodes.len() - 1)
    }
    pub fn edge_create(&self, from: TaskNodeId, to: TaskNodeId) {
        self.nodes[from.0].successors.lock().unwrap().push(to.0);
    }
    fn run_node(nodes: &[Arc<TaskNode>], index: usize, parallel: bool) {
        let node = &nodes[index];
        (node.run)();
        let successors = node.successors.lock().unwrap().clone();
        if parallel && successors.len() > 1 {
            std::thread::scope(|scope| {
                for succ in successors {
                    scope.spawn(move || Self::run_node(nodes, succ, parallel));
                }
            });
        } else {
            for succ in successors {
                Self::run_node(nodes, succ, parallel);
            }
        }
    }
    /// Trigger execution starting at `node`. Returns true (upstream
    /// `try_put` result; serial fallback always succeeds).
    pub fn node_push_work(&mut self, node: TaskNodeId) -> bool {
        let parallel = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) > 1;
        if parallel {
            let nodes = self.nodes.clone();
            self.pending
                .push(std::thread::spawn(move || Self::run_node(&nodes, node.0, true)));
        } else {
            Self::run_node(&self.nodes, node.0, false);
        }
        true
    }
    pub fn work_and_wait(&mut self) {
        for handle in self.pending.drain(..) {
            let _ = handle.join();
        }
    }
}
impl Drop for TaskGraph {
    fn drop(&mut self) {
        self.work_and_wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI64, Ordering};
    #[test]
    fn diamond_runs_child_per_parent() {
        let hits = Arc::new(AtomicI64::new(0));
        let mut graph = TaskGraph::new();
        let mk = |hits: &Arc<AtomicI64>| {
            let hits = Arc::clone(hits);
            move || {
                hits.fetch_add(1, Ordering::Relaxed);
            }
        };
        let root = graph.node_create(mk(&hits));
        let a = graph.node_create(mk(&hits));
        let b = graph.node_create(mk(&hits));
        let leaf = graph.node_create(mk(&hits));
        graph.edge_create(root, a);
        graph.edge_create(root, b);
        graph.edge_create(a, leaf);
        graph.edge_create(b, leaf);
        assert!(graph.node_push_work(root));
        graph.work_and_wait();
        assert_eq!(hits.load(Ordering::Relaxed), 5); // leaf twice
    }
}
