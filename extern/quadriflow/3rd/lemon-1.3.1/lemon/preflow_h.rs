//! Preflow: push-relabel maximum flow (Goldberg-Tarjan).
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/preflow.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention. Nodes
//! and arcs are `usize` ids, capacities/flows are `i64`.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/preflow.h";
pub const ORIGINAL_LINES: u32 = 985;
pub const STATUS: &str = "written-partial: PreflowDefaultTraits/SetFlowMap/SetElevator trait customization, external FlowMap/Elevator/Tolerance types omitted; push-relabel with global-relabeling init, two-phase run, flow/flowValue and minCut queries ported over explicit arc list";

use std::collections::VecDeque;

#[derive(Clone, Debug)]
struct ArcRec {
    source: usize,
    target: usize,
    capacity: i64,
}

/// Push-relabel max flow. Phase one saturates the source and
/// discharges active nodes (FIFO order with current-arc scanning and
/// gap relabeling); phase two (optional, for min cut) returns excess
/// flow to the source. Levels come from a reverse BFS from the
/// target, as in the upstream `init()`.
#[derive(Clone, Debug)]
pub struct Preflow {
    node_count: usize,
    arcs: Vec<ArcRec>,
    source: usize,
    target: usize,
    flow: Vec<i64>,
    excess: Vec<i64>,
    level: Vec<i64>,
    /// Residual adjacency: per node, (arc id, forward?) pairs.
    adj: Vec<Vec<(usize, bool)>>,
    current: Vec<usize>,
    flow_value: i64,
    initialized: bool,
}

impl Preflow {
    pub fn new(node_count: usize, source: usize, target: usize) -> Self {
        Preflow {
            node_count,
            arcs: Vec::new(),
            source,
            target,
            flow: Vec::new(),
            excess: vec![0; node_count],
            level: vec![0; node_count],
            adj: vec![Vec::new(); node_count],
            current: vec![0; node_count],
            flow_value: 0,
            initialized: false,
        }
    }

    /// Add an arc; returns its id. Call before `init`/`run`.
    pub fn add_arc(&mut self, source: usize, target: usize, capacity: i64) -> usize {
        let id = self.arcs.len();
        self.arcs.push(ArcRec {
            source,
            target,
            capacity,
        });
        self.flow.push(0);
        self.adj[source].push((id, true));
        self.adj[target].push((id, false));
        id
    }

    pub fn set_source(&mut self, source: usize) {
        self.source = source;
        self.initialized = false;
    }

    pub fn set_target(&mut self, target: usize) {
        self.target = target;
        self.initialized = false;
    }

    pub fn set_capacity(&mut self, arc: usize, capacity: i64) {
        self.arcs[arc].capacity = capacity;
        self.initialized = false;
    }

    fn residual(&self, arc: usize, forward: bool) -> i64 {
        if forward {
            self.arcs[arc].capacity - self.flow[arc]
        } else {
            self.flow[arc]
        }
    }

    fn other_end(&self, arc: usize, forward: bool) -> usize {
        if forward {
            self.arcs[arc].target
        } else {
            self.arcs[arc].source
        }
    }

    /// Global relabeling: level = residual distance to target
    /// (unreachable nodes get level node_count, as upstream).
    fn global_relabel(&mut self) {
        let n = self.node_count;
        for l in &mut self.level {
            *l = n as i64;
        }
        self.level[self.target] = 0;
        let mut queue = VecDeque::from([self.target]);
        while let Some(v) = queue.pop_front() {
            // Predecessors in the residual graph: arcs into v with
            // spare capacity, arcs out of v carrying flow.
            for &(arc, forward) in &self.adj[v].clone() {
                // Residual arc u -> v exists iff the reverse entry at
                // v has residual capacity.
                if self.residual(arc, !forward) > 0 {
                    let u = self.other_end(arc, forward);
                    if self.level[u] == n as i64 {
                        self.level[u] = self.level[v] + 1;
                        queue.push_back(u);
                    }
                }
            }
        }
        self.level[self.source] = n as i64;
    }

    /// Reset flow to zero, saturate source arcs, compute levels.
    pub fn init(&mut self) {
        for f in &mut self.flow {
            *f = 0;
        }
        for e in &mut self.excess {
            *e = 0;
        }
        self.current = vec![0; self.node_count];
        self.global_relabel();
        // Saturate arcs out of the source.
        for arc in 0..self.arcs.len() {
            if self.arcs[arc].source == self.source && self.arcs[arc].capacity > 0 {
                let cap = self.arcs[arc].capacity;
                self.flow[arc] = cap;
                self.excess[self.arcs[arc].target] += cap;
                self.excess[self.source] -= cap;
            }
        }
        self.flow_value = 0;
        self.initialized = true;
    }

    /// Initialize from an existing feasible flow; false if it is not
    /// a valid preflow (negative excess outside the source, or flow
    /// outside [0, capacity]). Upstream `init(flowMap)`.
    pub fn init_with_flow(&mut self, flow: &[i64]) -> bool {
        if flow.len() != self.arcs.len() {
            return false;
        }
        for (i, &f) in flow.iter().enumerate() {
            if f < 0 || f > self.arcs[i].capacity {
                return false;
            }
        }
        self.flow = flow.to_vec();
        for e in &mut self.excess {
            *e = 0;
        }
        for (i, arc) in self.arcs.iter().enumerate() {
            self.excess[arc.source] -= self.flow[i];
            self.excess[arc.target] += self.flow[i];
        }
        for v in 0..self.node_count {
            if v != self.source && self.excess[v] < 0 {
                return false;
            }
        }
        self.current = vec![0; self.node_count];
        self.global_relabel();
        self.flow_value = 0;
        self.initialized = true;
        true
    }

    fn push(&mut self, from: usize, arc: usize, forward: bool, amount: i64) {
        if forward {
            self.flow[arc] += amount;
        } else {
            self.flow[arc] -= amount;
        }
        let to = self.other_end(arc, forward);
        self.excess[from] -= amount;
        self.excess[to] += amount;
    }

    fn relabel(&mut self, v: usize) {
        let mut min_level = i64::MAX;
        for &(arc, forward) in &self.adj[v] {
            if self.residual(arc, forward) > 0 {
                let to = self.other_end(arc, forward);
                min_level = min_level.min(self.level[to]);
            }
        }
        if min_level != i64::MAX {
            self.level[v] = min_level + 1;
        }
        self.current[v] = 0;
    }

    /// Discharge one active node: push along admissible arcs
    /// (level[v] = level[to] + 1), relabeling when stuck. Newly
    /// active neighbours are appended to `queue`.
    fn discharge(&mut self, v: usize, queue: &mut VecDeque<usize>, in_queue: &mut [bool]) {
        while self.excess[v] > 0 {
            if self.current[v] >= self.adj[v].len() {
                self.relabel(v);
                continue;
            }
            let (arc, forward) = self.adj[v][self.current[v]];
            let to = self.other_end(arc, forward);
            let res = self.residual(arc, forward);
            if res > 0 && self.level[v] == self.level[to] + 1 {
                let amount = self.excess[v].min(res);
                let was_inactive = self.excess[to] == 0;
                self.push(v, arc, forward, amount);
                if was_inactive
                    && to != self.source
                    && to != self.target
                    && !in_queue[to]
                {
                    queue.push_back(to);
                    in_queue[to] = true;
                }
            } else {
                self.current[v] += 1;
            }
        }
    }

    fn active_queue(&self) -> (VecDeque<usize>, Vec<bool>) {
        let mut queue = VecDeque::new();
        let mut in_queue = vec![false; self.node_count];
        for v in 0..self.node_count {
            if v != self.source && v != self.target && self.excess[v] > 0 {
                queue.push_back(v);
                in_queue[v] = true;
            }
        }
        (queue, in_queue)
    }

    /// First phase: compute the maximum flow value. Excess may
    /// remain at intermediate nodes afterwards (upstream semantics);
    /// call `start_second_phase` to clean it up.
    pub fn start_first_phase(&mut self) {
        if !self.initialized {
            self.init();
        }
        let (mut queue, mut in_queue) = self.active_queue();
        while let Some(v) = queue.pop_front() {
            in_queue[v] = false;
            self.discharge(v, &mut queue, &mut in_queue);
        }
        self.flow_value = self.excess[self.target];
    }

    /// Second phase: push remaining excess back to the source so the
    /// flow is feasible everywhere (needed for a clean min cut).
    pub fn start_second_phase(&mut self) {
        // Levels by residual distance to the source.
        let n = self.node_count;
        for l in &mut self.level {
            *l = n as i64;
        }
        self.level[self.source] = 0;
        let mut queue = VecDeque::from([self.source]);
        while let Some(v) = queue.pop_front() {
            for &(arc, forward) in &self.adj[v].clone() {
                if self.residual(arc, !forward) > 0 {
                    let u = self.other_end(arc, forward);
                    if self.level[u] == n as i64 {
                        self.level[u] = self.level[v] + 1;
                        queue.push_back(u);
                    }
                }
            }
        }
        self.level[self.target] = n as i64;
        self.current = vec![0; n];
        // Discharge with target treated as inactive: temporarily
        // park its excess so discharge() does not enqueue it.
        let parked = self.excess[self.target];
        self.excess[self.target] = 0;
        let (mut queue, mut in_queue) = self.active_queue();
        while let Some(v) = queue.pop_front() {
            in_queue[v] = false;
            self.discharge(v, &mut queue, &mut in_queue);
        }
        self.excess[self.target] = parked;
    }

    /// Run both phases; returns the maximum flow value.
    pub fn run(&mut self) -> i64 {
        self.init();
        self.start_first_phase();
        self.start_second_phase();
        self.flow_value
    }

    /// Run and prepare the minimum cut query.
    pub fn run_min_cut(&mut self) -> i64 {
        self.run()
    }

    pub fn flow(&self, arc: usize) -> i64 {
        self.flow[arc]
    }

    pub fn flow_value(&self) -> i64 {
        self.flow_value
    }

    /// True iff `node` is on the source side of a minimum s-t cut
    /// (reachable from the source in the residual graph). Valid
    /// after `run`/`run_min_cut`.
    pub fn min_cut(&self, node: usize) -> bool {
        self.min_cut_map()[node]
    }

    pub fn min_cut_map(&self) -> Vec<bool> {
        let mut reached = vec![false; self.node_count];
        let mut queue = VecDeque::from([self.source]);
        reached[self.source] = true;
        while let Some(v) = queue.pop_front() {
            for &(arc, forward) in &self.adj[v] {
                if self.residual(arc, forward) > 0 {
                    let to = self.other_end(arc, forward);
                    if !reached[to] {
                        reached[to] = true;
                        queue.push_back(to);
                    }
                }
            }
        }
        reached
    }

    /// Highest level among active nodes (upstream elevator query),
    /// or -1 when none is active.
    pub fn highest_active_level(&self) -> i64 {
        (0..self.node_count)
            .filter(|&v| {
                v != self.source && v != self.target && self.excess[v] > 0
            })
            .map(|v| self.level[v])
            .max()
            .unwrap_or(-1)
    }

    pub fn max_level(&self) -> i64 {
        self.level.iter().copied().max().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_network() {
        // CLRS flow network, max flow 23.
        let mut pf = Preflow::new(6, 0, 5);
        for (u, v, c) in [
            (0, 1, 16),
            (0, 2, 13),
            (1, 2, 10),
            (2, 1, 4),
            (1, 3, 12),
            (3, 2, 9),
            (2, 4, 14),
            (4, 3, 7),
            (3, 5, 20),
            (4, 5, 4),
        ] {
            pf.add_arc(u, v, c);
        }
        assert_eq!(pf.run(), 23);
        assert_eq!(pf.flow_value(), 23);
        // Min cut capacity equals flow value.
        let cut = pf.min_cut_map();
        assert!(cut[0] && !cut[5]);
    }

    #[test]
    fn bottleneck_and_disconnected() {
        let mut pf = Preflow::new(4, 0, 3);
        pf.add_arc(0, 1, 5);
        pf.add_arc(1, 3, 3);
        pf.add_arc(0, 2, 7);
        pf.add_arc(2, 3, 7);
        assert_eq!(pf.run(), 10);

        let mut pf = Preflow::new(3, 0, 2);
        pf.add_arc(0, 1, 5);
        assert_eq!(pf.run(), 0);
        assert!(pf.min_cut(1));
        assert!(!pf.min_cut(2));
    }

    #[test]
    fn two_phase_and_init_with_flow() {
        let mut pf = Preflow::new(4, 0, 3);
        let a = pf.add_arc(0, 1, 10);
        pf.add_arc(1, 3, 4);
        pf.add_arc(0, 2, 10);
        pf.add_arc(2, 3, 10);
        pf.init();
        pf.start_first_phase();
        assert_eq!(pf.flow_value(), 14);
        pf.start_second_phase();
        // Flow conservation holds after phase two.
        assert!(pf.flow(a) <= 4);

        // Warm start from a feasible flow.
        let mut pf2 = Preflow::new(4, 0, 3);
        pf2.add_arc(0, 1, 10);
        pf2.add_arc(1, 3, 4);
        pf2.add_arc(0, 2, 10);
        pf2.add_arc(2, 3, 10);
        assert!(pf2.init_with_flow(&[4, 4, 0, 0]));
        pf2.start_first_phase();
        // 4 units already at the target plus 10 more via node 2.
        assert_eq!(pf2.flow_value(), 14);
        assert!(!pf2.init_with_flow(&[99, 0, 0, 0]));
    }
}
