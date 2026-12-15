//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/christofides_tsp.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Christofides TSP approximation on a complete graph given by a cost
//! matrix: Kruskal MST, odd-degree nodes, minimum matching on them
//! (exact DP over subsets for <=22 odd nodes, greedy beyond), Euler
//! circuit of MST+matching, shortcutting. Original used MWPM (blossom).
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/christofides_tsp.h";
pub const ORIGINAL_LINES: u32 = 254;
pub const STATUS: &str = "written-partial: blossom MWPM replaced by exact subset-DP matching (greedy fallback for >22 odd nodes)";
#[derive(Debug, Clone)]
pub struct ChristofidesTsp {
    n: usize,
    cost: Vec<Vec<f64>>,
    path: Vec<usize>,
    tour_cost: f64,
}
impl ChristofidesTsp {
    /// Cost matrix of the complete graph (symmetric, zero diagonal).
    pub fn new(cost: Vec<Vec<f64>>) -> Self {
        let n = cost.len();
        Self { n, cost, path: Vec::new(), tour_cost: 0.0 }
    }
    pub fn node_num(&self) -> usize { self.n }
    pub fn tour_cost(&self) -> f64 { self.tour_cost }
    pub fn tour_nodes(&self) -> &[usize] { &self.path }
    /// Tour as arcs (from,to) including closing arc.
    pub fn tour_arcs(&self) -> Vec<(usize, usize)> {
        if self.path.len() < 2 { return Vec::new(); }
        let mut out: Vec<_> = self.path.windows(2).map(|w| (w[0], w[1])).collect();
        out.push((*self.path.last().unwrap(), self.path[0]));
        out
    }
    pub fn run(&mut self) -> f64 {
        self.path.clear();
        self.tour_cost = 0.0;
        if self.n == 0 { return 0.0; }
        if self.n == 1 { self.path.push(0); return 0.0; }
        if self.n == 2 {
            self.path = vec![0, 1];
            self.tour_cost = 2.0 * self.cost[0][1];
            return self.tour_cost;
        }
        // Kruskal MST
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for i in 0..self.n { for j in (i + 1)..self.n { edges.push((i, j)); } }
        edges.sort_by(|a, b| self.cost[a.0][a.1].partial_cmp(&self.cost[b.0][b.1]).unwrap());
        let mut parent: Vec<usize> = (0..self.n).collect();
        fn find(p: &mut [usize], mut x: usize) -> usize {
            while p[x] != x { let nxt = p[p[x]]; p[x] = nxt; x = p[x]; }
            x
        }
        let mut tree: Vec<(usize, usize)> = Vec::new();
        for (u, v) in edges {
            let (ru, rv) = (find(&mut parent, u), find(&mut parent, v));
            if ru != rv {
                parent[ru] = rv;
                tree.push((u, v));
                if tree.len() == self.n - 1 { break; }
            }
        }
        let mut deg = vec![0usize; self.n];
        for &(u, v) in &tree { deg[u] += 1; deg[v] += 1; }
        let odd: Vec<usize> = (0..self.n).filter(|&i| deg[i] % 2 == 1).collect();
        let matching = self.min_matching(&odd);
        // Multigraph adjacency with edge ids for Hierholzer.
        let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); self.n];
        let mut eid = 0usize;
        for &(u, v) in tree.iter().chain(matching.iter()) {
            adj[u].push((v, eid));
            adj[v].push((u, eid));
            eid += 1;
        }
        let mut used = vec![false; eid];
        let mut stack = vec![0usize];
        let mut circuit: Vec<usize> = Vec::new();
        while let Some(&u) = stack.last() {
            let mut advanced = false;
            while let Some((v, e)) = adj[u].pop() {
                if !used[e] {
                    used[e] = true;
                    stack.push(v);
                    advanced = true;
                    break;
                }
            }
            if !advanced { circuit.push(stack.pop().unwrap()); }
        }
        circuit.reverse();
        // Shortcut repeated nodes.
        let mut seen = vec![false; self.n];
        for node in circuit {
            if !seen[node] { seen[node] = true; self.path.push(node); }
        }
        let mut total = 0.0;
        for w in self.path.windows(2) { total += self.cost[w[0]][w[1]]; }
        if self.path.len() >= 2 {
            total += self.cost[*self.path.last().unwrap()][self.path[0]];
        }
        self.tour_cost = total;
        total
    }
    fn min_matching(&self, odd: &[usize]) -> Vec<(usize, usize)> {
        let k = odd.len();
        if k == 0 { return Vec::new(); }
        if k > 22 {
            // Greedy nearest pairing fallback.
            let mut rest: Vec<usize> = odd.to_vec();
            let mut out = Vec::new();
            while rest.len() >= 2 {
                let a = rest.remove(0);
                let (bi, _) = rest.iter().enumerate()
                    .min_by(|x, y| self.cost[a][*x.1].partial_cmp(&self.cost[a][*y.1]).unwrap())
                    .unwrap();
                let b = rest.remove(bi);
                out.push((a, b));
            }
            return out;
        }
        // Exact DP over subsets: dp[mask] = min cost to match set mask.
        let size = 1usize << k;
        let mut dp = vec![f64::INFINITY; size];
        let mut choice = vec![usize::MAX; size];
        dp[0] = 0.0;
        for mask in 0..size {
            if dp[mask].is_infinite() { continue; }
            let i = match (0..k).find(|&i| mask & (1 << i) == 0) { Some(i) => i, None => continue };
            for j in (i + 1)..k {
                if mask & (1 << j) == 0 {
                    let nm = mask | (1 << i) | (1 << j);
                    let c = dp[mask] + self.cost[odd[i]][odd[j]];
                    if c < dp[nm] { dp[nm] = c; choice[nm] = i * k + j; }
                }
            }
        }
        let mut out = Vec::new();
        let mut mask = size - 1;
        while mask != 0 {
            let ij = choice[mask];
            let (i, j) = (ij / k, ij % k);
            out.push((odd[i], odd[j]));
            mask &= !(1 << i); mask &= !(1 << j);
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn square_tour() {
        // unit square: optimal tour = 4
        let c = vec![
            vec![0.0, 1.0, 2.0f64.sqrt(), 1.0],
            vec![1.0, 0.0, 1.0, 2.0f64.sqrt()],
            vec![2.0f64.sqrt(), 1.0, 0.0, 1.0],
            vec![1.0, 2.0f64.sqrt(), 1.0, 0.0],
        ];
        let mut tsp = ChristofidesTsp::new(c);
        let cost = tsp.run();
        assert_eq!(tsp.tour_nodes().len(), 4);
        assert!((cost - 4.0).abs() < 1e-9, "cost {cost}");
        assert_eq!(tsp.tour_arcs().len(), 4);
    }
    #[test]
    fn small_cases() {
        let mut t1 = ChristofidesTsp::new(vec![vec![0.0]]);
        assert_eq!(t1.run(), 0.0);
        let mut t2 = ChristofidesTsp::new(vec![vec![0.0, 3.0], vec![3.0, 0.0]]);
        assert_eq!(t2.run(), 6.0);
    }
}
