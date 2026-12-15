//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/circulation.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Feasible circulation with lower/upper bounds and node supplies.
//! Original: push-relabel with elevator/barrier. Here the equivalent
//! lower-bound reduction to max-flow (Dinic) is implemented, which
//! decides the same feasibility problem exactly for integral data.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/circulation.h";
pub const ORIGINAL_LINES: u32 = 807;
pub const STATUS: &str = "written-partial: push-relabel elevator/barrier + traits template machinery replaced by Dinic lower-bound reduction";
#[derive(Debug, Clone, Copy, Default)]
pub struct CirculationDefaultTraits;
#[derive(Debug, Clone)]
struct Edge { to: usize, rev: usize, cap: i64 }
#[derive(Debug, Clone)]
struct Dinic { g: Vec<Vec<Edge>>, level: Vec<i32>, it: Vec<usize> }
impl Dinic {
    fn new(n: usize) -> Self { Self { g: (0..n).map(|_| Vec::new()).collect(), level: vec![0; n], it: vec![0; n] } }
    fn add_edge(&mut self, u: usize, v: usize, cap: i64) -> (usize, usize) {
        let pos = (u, self.g[u].len());
        let fwd = Edge { to: v, rev: self.g[v].len(), cap };
        let bwd = Edge { to: u, rev: self.g[u].len(), cap: 0 };
        self.g[u].push(fwd); self.g[v].push(bwd);
        pos
    }
    fn bfs(&mut self, s: usize, t: usize) -> bool {
        self.level.iter_mut().for_each(|l| *l = -1);
        let mut q = std::collections::VecDeque::from([s]);
        self.level[s] = 0;
        while let Some(u) = q.pop_front() {
            for e in &self.g[u] {
                if e.cap > 0 && self.level[e.to] < 0 {
                    self.level[e.to] = self.level[u] + 1;
                    q.push_back(e.to);
                }
            }
        }
        self.level[t] >= 0
    }
    fn dfs(&mut self, u: usize, t: usize, f: i64) -> i64 {
        if u == t { return f; }
        while self.it[u] < self.g[u].len() {
            let i = self.it[u];
            let (to, cap, rev) = (self.g[u][i].to, self.g[u][i].cap, self.g[u][i].rev);
            if cap > 0 && self.level[to] == self.level[u] + 1 {
                let pushed = self.dfs(to, t, f.min(cap));
                if pushed > 0 {
                    self.g[u][i].cap -= pushed;
                    self.g[to][rev].cap += pushed;
                    return pushed;
                }
            }
            self.it[u] += 1;
        }
        0
    }
    fn max_flow(&mut self, s: usize, t: usize) -> i64 {
        let mut flow = 0;
        while self.bfs(s, t) {
            self.it.iter_mut().for_each(|i| *i = 0);
            loop {
                let f = self.dfs(s, t, i64::MAX);
                if f == 0 { break; }
                flow += f;
            }
        }
        flow
    }
}
#[derive(Debug, Clone)]
pub struct Circulation {
    n: usize,
    arcs: Vec<(usize, usize)>,
    lower: Vec<i64>,
    upper: Vec<i64>,
    supply: Vec<i64>,
    flow: Vec<i64>,
    feasible: Option<bool>,
}
impl Circulation {
    pub fn new(node_num: usize, arcs: Vec<(usize, usize)>) -> Self {
        let m = arcs.len();
        Self { n: node_num, arcs, lower: vec![0; m], upper: vec![0; m],
               supply: vec![0; node_num], flow: vec![0; m], feasible: None }
    }
    pub fn lower_map(&mut self, v: Vec<i64>) { self.lower = v; }
    pub fn upper_map(&mut self, v: Vec<i64>) { self.upper = v; }
    pub fn supply_map(&mut self, v: Vec<i64>) { self.supply = v; }
    pub fn set_lower(&mut self, a: usize, v: i64) { self.lower[a] = v; }
    pub fn set_upper(&mut self, a: usize, v: i64) { self.upper[a] = v; }
    pub fn set_supply(&mut self, node: usize, v: i64) { self.supply[node] = v; }
    pub fn flow(&self, a: usize) -> i64 { self.flow[a] }
    pub fn flow_map(&self) -> Vec<i64> { self.flow.clone() }
    /// Barrier value analogue: total bound violation of current flow.
    pub fn barrier(&self) -> i64 {
        (0..self.arcs.len()).map(|a| {
            (self.lower[a] - self.flow[a]).max(0) + (self.flow[a] - self.upper[a]).max(0)
        }).sum()
    }
    pub fn check(&self) -> bool {
        if self.barrier() != 0 { return false; }
        let mut bal = vec![0i64; self.n];
        for (a, &(u, v)) in self.arcs.iter().enumerate() {
            bal[u] -= self.flow[a];
            bal[v] += self.flow[a];
        }
        // supply>0: node must send out net supply => bal == -supply
        (0..self.n).all(|i| bal[i] == -self.supply[i])
    }
    pub fn run(&mut self) -> bool {
        let ok = self.solve();
        self.feasible = Some(ok);
        ok
    }
    fn solve(&mut self) -> bool {
        if self.lower.iter().zip(&self.upper).any(|(l, u)| l > u) { return false; }
        if self.supply.iter().sum::<i64>() != 0 { return false; }
        // demand[i]: net inflow f' must provide after lower transform.
        let mut demand = vec![0i64; self.n];
        for i in 0..self.n { demand[i] = -self.supply[i]; }
        for (a, &(u, v)) in self.arcs.iter().enumerate() {
            demand[u] += self.lower[a];
            demand[v] -= self.lower[a];
            self.flow[a] = self.lower[a];
        }
        // demand[i] > 0: needs net outflow of f' ... convert to SS/TT:
        // edge SS->i cap demand[i] if demand>0 (i supplies f'),
        // edge i->TT cap -demand[i] if demand<0.
        let ss = self.n;
        let tt = self.n + 1;
        let mut dinic = Dinic::new(self.n + 2);
        let mut pos = Vec::new();
        for (a, &(u, v)) in self.arcs.iter().enumerate() {
            pos.push(dinic.add_edge(u, v, self.upper[a] - self.lower[a]));
        }
        let mut need = 0i64;
        for i in 0..self.n {
            if demand[i] > 0 { dinic.add_edge(ss, i, demand[i]); need += demand[i]; }
            else if demand[i] < 0 { dinic.add_edge(i, tt, -demand[i]); }
        }
        // circulation closure edge TT->SS infinite
        dinic.add_edge(tt, ss, i64::MAX / 4);
        let sent = dinic.max_flow(ss, tt);
        if sent < need { return false; }
        for (a, &(u, idx)) in pos.iter().enumerate() {
            let residual = dinic.g[u][idx].cap;
            self.flow[a] = self.lower[a] + (self.upper[a] - self.lower[a] - residual);
        }
        self.check()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn feasible_circulation() {
        // triangle, each arc [1,5], no supply -> flow 1..5 around cycle
        let mut c = Circulation::new(3, vec![(0,1),(1,2),(2,0)]);
        c.lower_map(vec![1,1,1]); c.upper_map(vec![5,5,5]);
        assert!(c.run());
        assert!(c.check());
        assert!(c.flow_map().iter().all(|&f| (1..=5).contains(&f)));
    }
    #[test]
    fn supply_and_infeasible() {
        let mut c = Circulation::new(2, vec![(0,1)]);
        c.upper_map(vec![10]); c.supply_map(vec![4,-4]);
        assert!(c.run());
        assert_eq!(c.flow(0), 4);
        let mut bad = Circulation::new(2, vec![(0,1)]);
        bad.lower_map(vec![5]); bad.upper_map(vec![10]); bad.supply_map(vec![0,0]);
        assert!(!bad.run());
    }
}
