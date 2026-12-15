//! Planarity checking, planar embedding, drawing and coloring.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/planarity.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention. Graphs
//! are node counts plus undirected edge lists over `usize` ids.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/planarity.h";
pub const ORIGINAL_LINES: u32 = 2754;
pub const STATUS: &str = "written-partial: Boyer-Myrvold PlanarityChecking/PlanarEmbedding internals and Kuratowski subdivision extraction omitted, replaced by Demoucron-Malgrange-Pertuiset face embedding over biconnected components; PlanarDrawing via Tutte barycentric embedding instead of upstream straight-line algorithm, PlanarColoring six-coloring by degeneracy and five-coloring by exact DSATUR search instead of Kempe chains; checkPlanarity/embedding/drawing/coloring queries ported";

use std::collections::{HashMap, HashSet, VecDeque};

type Edge = (usize, usize);

fn norm(u: usize, v: usize) -> Edge {
    if u <= v {
        (u, v)
    } else {
        (v, u)
    }
}

/// Simple-graph reduction: loops dropped, parallel edges merged
/// (neither affects planarity).
fn simplify(edges: &[Edge]) -> Vec<Edge> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for &(u, v) in edges {
        if u != v && seen.insert(norm(u, v)) {
            out.push(norm(u, v));
        }
    }
    out
}

fn adjacency(n: usize, edges: &[Edge]) -> Vec<Vec<(usize, usize)>> {
    // node -> (neighbour, edge id)
    let mut adj = vec![Vec::new(); n];
    for (id, &(u, v)) in edges.iter().enumerate() {
        adj[u].push((v, id));
        adj[v].push((u, id));
    }
    adj
}

/// Biconnected components (edge sets) via DFS lowlink + edge stack.
fn biconnected_components(n: usize, edges: &[Edge]) -> Vec<Vec<Edge>> {
    let adj = adjacency(n, edges);
    let mut disc = vec![usize::MAX; n];
    let mut low = vec![0usize; n];
    let mut time = 0usize;
    let mut stack: Vec<usize> = Vec::new();
    let mut comps: Vec<Vec<Edge>> = Vec::new();

    fn dfs(
        v: usize,
        parent_edge: usize,
        adj: &[Vec<(usize, usize)>],
        edges: &[Edge],
        disc: &mut [usize],
        low: &mut [usize],
        time: &mut usize,
        stack: &mut Vec<usize>,
        comps: &mut Vec<Vec<Edge>>,
    ) {
        disc[v] = *time;
        low[v] = *time;
        *time += 1;
        for &(to, eid) in &adj[v] {
            if eid == parent_edge {
                continue;
            }
            if disc[to] == usize::MAX {
                stack.push(eid);
                dfs(to, eid, adj, edges, disc, low, time, stack, comps);
                low[v] = low[v].min(low[to]);
                if low[to] >= disc[v] {
                    // Pop one biconnected component.
                    let mut comp = Vec::new();
                    loop {
                        let e = stack.pop().unwrap();
                        comp.push(edges[e]);
                        if e == eid {
                            break;
                        }
                    }
                    comps.push(comp);
                }
            } else if disc[to] < disc[v] {
                // Back edge up: push once.
                stack.push(eid);
                low[v] = low[v].min(disc[to]);
            }
        }
    }

    for v in 0..n {
        if disc[v] == usize::MAX && !adj[v].is_empty() {
            dfs(
                v,
                usize::MAX,
                &adj,
                edges,
                &mut disc,
                &mut low,
                &mut time,
                &mut stack,
                &mut comps,
            );
        }
    }
    comps
}

/// Find a cycle in a connected component with at least as many edges
/// as vertices, returned as a vertex sequence.
fn find_cycle(comp: &[Edge]) -> Option<Vec<usize>> {
    let start = comp[0].0;
    let mut adj: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(u, v) in comp {
        adj.entry(u).or_default().push(v);
        adj.entry(v).or_default().push(u);
    }
    // BFS spanning tree.
    let mut parent: HashMap<usize, usize> = HashMap::new();
    let mut depth: HashMap<usize, usize> = HashMap::new();
    let mut tree_edges: HashSet<Edge> = HashSet::new();
    let mut queue = VecDeque::from([start]);
    depth.insert(start, 0);
    while let Some(v) = queue.pop_front() {
        for &to in &adj[&v] {
            if !depth.contains_key(&to) {
                depth.insert(to, depth[&v] + 1);
                parent.insert(to, v);
                tree_edges.insert(norm(v, to));
                queue.push_back(to);
            }
        }
    }
    // A non-tree edge closes a cycle along tree paths to the LCA.
    for &(u, v) in comp {
        if tree_edges.contains(&norm(u, v)) {
            continue;
        }
        let (mut a, mut b) = (u, v);
        let mut path_a = vec![a];
        let mut path_b = vec![b];
        while depth[&a] > depth[&b] {
            a = parent[&a];
            path_a.push(a);
        }
        while depth[&b] > depth[&a] {
            b = parent[&b];
            path_b.push(b);
        }
        while a != b {
            a = parent[&a];
            path_a.push(a);
            b = parent[&b];
            path_b.push(b);
        }
        // path_a: u..lca, path_b: v..lca; cycle = u..lca..v + edge.
        let mut cycle = path_a;
        path_b.pop(); // drop duplicate lca
        cycle.extend(path_b.into_iter().rev());
        return Some(cycle);
    }
    None
}

/// Demoucron-Malgrange-Pertuiset embedding of one biconnected
/// component with >= 3 edges. Returns face cycles, or None if the
/// component is non-planar.
fn embed_component(comp: &[Edge]) -> Option<Vec<Vec<usize>>> {
    let cycle = find_cycle(comp)?;
    let mut faces: Vec<Vec<usize>> = vec![
        cycle.clone(),
        cycle.iter().rev().copied().collect(),
    ];
    let mut embedded_edges: HashSet<Edge> = HashSet::new();
    for i in 0..cycle.len() {
        embedded_edges.insert(norm(cycle[i], cycle[(i + 1) % cycle.len()]));
    }
    let mut embedded_nodes: HashSet<usize> = cycle.iter().copied().collect();
    let comp_set: HashSet<Edge> = comp.iter().copied().collect();

    while embedded_edges.len() < comp_set.len() {
        // Collect bridges: groups of unembedded edges.
        struct Bridge {
            edges: Vec<Edge>,
            attachments: Vec<usize>,
        }
        let mut bridges: Vec<Bridge> = Vec::new();
        let unembedded: Vec<Edge> = comp
            .iter()
            .copied()
            .filter(|e| !embedded_edges.contains(e))
            .collect();
        // (a) single unembedded edges between embedded nodes.
        let mut rest: Vec<Edge> = Vec::new();
        for e in unembedded {
            if embedded_nodes.contains(&e.0) && embedded_nodes.contains(&e.1) {
                bridges.push(Bridge {
                    edges: vec![e],
                    attachments: vec![e.0, e.1],
                });
            } else {
                rest.push(e);
            }
        }
        // (b) components of unembedded nodes.
        let mut rest_adj: HashMap<usize, Vec<usize>> = HashMap::new();
        for &(u, v) in &rest {
            rest_adj.entry(u).or_default().push(v);
            rest_adj.entry(v).or_default().push(u);
        }
        let mut seen: HashSet<usize> = HashSet::new();
        for &(u, _) in &rest {
            if embedded_nodes.contains(&u) || seen.contains(&u) {
                continue;
            }
            let mut nodes = Vec::new();
            let mut queue = VecDeque::from([u]);
            seen.insert(u);
            while let Some(x) = queue.pop_front() {
                nodes.push(x);
                for &to in &rest_adj[&x] {
                    if !embedded_nodes.contains(&to) && seen.insert(to) {
                        queue.push_back(to);
                    }
                }
            }
            let node_set: HashSet<usize> = nodes.iter().copied().collect();
            let edges: Vec<Edge> = rest
                .iter()
                .copied()
                .filter(|e| node_set.contains(&e.0) || node_set.contains(&e.1))
                .collect();
            let mut attachments: Vec<usize> = Vec::new();
            for e in &edges {
                for end in [e.0, e.1] {
                    if embedded_nodes.contains(&end) && !attachments.contains(&end) {
                        attachments.push(end);
                    }
                }
            }
            bridges.push(Bridge { edges, attachments });
        }

        // Admissible faces per bridge; pick the most constrained.
        let face_sets: Vec<HashSet<usize>> = faces
            .iter()
            .map(|f| f.iter().copied().collect())
            .collect();
        let mut best: Option<(usize, usize)> = None; // (bridge, face)
        let mut best_count = usize::MAX;
        for (bi, bridge) in bridges.iter().enumerate() {
            let admissible: Vec<usize> = (0..faces.len())
                .filter(|&fi| {
                    bridge
                        .attachments
                        .iter()
                        .all(|a| face_sets[fi].contains(a))
                })
                .collect();
            if admissible.is_empty() {
                return None;
            }
            if admissible.len() < best_count {
                best_count = admissible.len();
                best = Some((bi, admissible[0]));
            }
        }
        let (bi, fi) = best?;
        let bridge = &bridges[bi];
        if bridge.attachments.len() < 2 {
            // Cannot happen inside a biconnected component; treat a
            // dangling bridge as embeddable without splitting.
            for e in &bridge.edges {
                embedded_edges.insert(*e);
                embedded_nodes.insert(e.0);
                embedded_nodes.insert(e.1);
            }
            continue;
        }

        // Path through the bridge between two attachments, not
        // passing through other embedded nodes.
        let mut bridge_adj: HashMap<usize, Vec<usize>> = HashMap::new();
        for &(u, v) in &bridge.edges {
            bridge_adj.entry(u).or_default().push(v);
            bridge_adj.entry(v).or_default().push(u);
        }
        let start = bridge.attachments[0];
        let attach_set: HashSet<usize> = bridge.attachments.iter().copied().collect();
        let mut parent: HashMap<usize, usize> = HashMap::new();
        let mut queue = VecDeque::from([start]);
        parent.insert(start, start);
        let mut goal = None;
        while let Some(x) = queue.pop_front() {
            if x != start && attach_set.contains(&x) {
                goal = Some(x);
                break;
            }
            if x != start && embedded_nodes.contains(&x) {
                continue;
            }
            for &to in &bridge_adj[&x] {
                if !parent.contains_key(&to) {
                    parent.insert(to, x);
                    queue.push_back(to);
                }
            }
        }
        let goal = goal?;
        let mut path = vec![goal];
        let mut cur = goal;
        while cur != start {
            cur = parent[&cur];
            path.push(cur);
        }
        path.reverse();

        for w in path.windows(2) {
            embedded_edges.insert(norm(w[0], w[1]));
        }
        for &x in &path {
            embedded_nodes.insert(x);
        }

        // Split the chosen face along the path.
        let face = faces.remove(fi);
        let pa = face.iter().position(|&x| x == path[0]).unwrap();
        let pb = face.iter().position(|&x| x == *path.last().unwrap()).unwrap();
        let (lo, hi, flipped) = if pa < pb {
            (pa, pb, false)
        } else {
            (pb, pa, true)
        };
        let seg_lo_hi: Vec<usize> = face[lo..=hi].to_vec();
        let mut seg_hi_lo: Vec<usize> = face[hi..].to_vec();
        seg_hi_lo.extend_from_slice(&face[..=lo]);
        let internal: Vec<usize> = path[1..path.len() - 1].to_vec();
        // seg_lo_hi runs face[lo] -> face[hi]; the path runs
        // path[0] -> path[last]. Match orientations.
        let (path_fwd, path_rev): (Vec<usize>, Vec<usize>) = if flipped {
            // path[0] == face[hi], path[last] == face[lo]; internal
            // runs hi..lo, so face1 (lo..hi) needs it reversed and
            // face2 (hi..lo) needs it as-is.
            (
                internal.clone(),
                internal.iter().rev().copied().collect(),
            )
        } else {
            (
                internal.clone(),
                internal.iter().rev().copied().collect(),
            )
        };
        let mut face1 = seg_lo_hi;
        face1.extend(path_rev);
        let mut face2 = seg_hi_lo;
        face2.extend(path_fwd);
        faces.push(face1);
        faces.push(face2);
    }
    Some(faces)
}

/// Full embedding: rotation system plus face cycles, or None if
/// non-planar.
fn embed(n: usize, edges: &[Edge]) -> Option<(Vec<Vec<usize>>, Vec<Vec<usize>>)> {
    let simple = simplify(edges);
    let mut rotation: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut all_faces: Vec<Vec<usize>> = Vec::new();
    for comp in biconnected_components(n, &simple) {
        if comp.len() <= 2 {
            for &(u, v) in &comp {
                if !rotation[u].contains(&v) {
                    rotation[u].push(v);
                }
                if !rotation[v].contains(&u) {
                    rotation[v].push(u);
                }
            }
            continue;
        }
        let faces = embed_component(&comp)?;
        // Rotation successor map from face corners: in face
        // prev -> v -> next, `next` follows `prev` around v.
        let mut succ: HashMap<(usize, usize), usize> = HashMap::new();
        for face in &faces {
            let m = face.len();
            for i in 0..m {
                let prev = face[(i + m - 1) % m];
                let v = face[i];
                let next = face[(i + 1) % m];
                succ.insert((v, prev), next);
            }
        }
        let mut comp_nodes: Vec<usize> = Vec::new();
        for &(u, v) in &comp {
            if !comp_nodes.contains(&u) {
                comp_nodes.push(u);
            }
            if !comp_nodes.contains(&v) {
                comp_nodes.push(v);
            }
        }
        for v in comp_nodes {
            let neighbours: Vec<usize> = comp
                .iter()
                .filter_map(|&(a, b)| {
                    if a == v {
                        Some(b)
                    } else if b == v {
                        Some(a)
                    } else {
                        None
                    }
                })
                .collect();
            if neighbours.is_empty() {
                continue;
            }
            // Walk the successor cycle.
            let mut order = vec![neighbours[0]];
            let mut cur = neighbours[0];
            while let Some(&next) = succ.get(&(v, cur)) {
                if next == neighbours[0] || order.len() > neighbours.len() {
                    break;
                }
                order.push(next);
                cur = next;
            }
            if order.len() != neighbours.len() {
                order = neighbours;
            }
            rotation[v].extend(order);
        }
        all_faces.extend(faces);
    }
    Some((rotation, all_faces))
}

/// Upstream `checkPlanarity(graph)`.
pub fn check_planarity(node_count: usize, edges: &[Edge]) -> bool {
    embed(node_count, edges).is_some()
}

/// Planarity test object (upstream PlanarityChecking is internal;
/// this wraps the same query).
#[derive(Clone, Debug)]
pub struct PlanarityChecking {
    node_count: usize,
    edges: Vec<Edge>,
}

impl PlanarityChecking {
    pub fn new(node_count: usize, edges: Vec<Edge>) -> Self {
        PlanarityChecking { node_count, edges }
    }

    pub fn run(&self) -> bool {
        check_planarity(self.node_count, &self.edges)
    }
}

/// Planar embedding: rotation system (neighbours of each node in
/// cyclic order) and face cycles.
#[derive(Clone, Debug)]
pub struct PlanarEmbedding {
    node_count: usize,
    edges: Vec<Edge>,
    rotation: Vec<Vec<usize>>,
    faces: Vec<Vec<usize>>,
    planar: bool,
}

impl PlanarEmbedding {
    pub fn new(node_count: usize, edges: Vec<Edge>) -> Self {
        PlanarEmbedding {
            node_count,
            edges,
            rotation: Vec::new(),
            faces: Vec::new(),
            planar: false,
        }
    }

    /// Compute the embedding. `kuratowski` is accepted for API
    /// compatibility; subdivision extraction is not ported (STATUS).
    pub fn run(&mut self, _kuratowski: bool) -> bool {
        match embed(self.node_count, &self.edges) {
            Some((rotation, faces)) => {
                self.rotation = rotation;
                self.faces = faces;
                self.planar = true;
            }
            None => {
                self.planar = false;
            }
        }
        self.planar
    }

    pub fn planar(&self) -> bool {
        self.planar
    }

    /// Neighbours of `node` in cyclic (embedding) order.
    pub fn embedding(&self, node: usize) -> &[usize] {
        &self.rotation[node]
    }

    pub fn rotation(&self) -> &[Vec<usize>] {
        &self.rotation
    }

    pub fn faces(&self) -> &[Vec<usize>] {
        &self.faces
    }
}

/// Straight-line planar drawing with integer coordinates.
#[derive(Clone, Debug)]
pub struct PlanarDrawing {
    node_count: usize,
    edges: Vec<Edge>,
    coords: Vec<(i64, i64)>,
}

impl PlanarDrawing {
    pub fn new(node_count: usize, edges: Vec<Edge>) -> Self {
        PlanarDrawing {
            node_count,
            edges,
            coords: Vec::new(),
        }
    }

    /// Tutte barycentric embedding: largest face fixed on a circle,
    /// interior nodes at the centroid of their neighbours (linear
    /// system solved by Gaussian elimination). False if non-planar.
    pub fn run(&mut self) -> bool {
        let n = self.node_count;
        let Some((_, faces)) = embed(n, &self.edges) else {
            return false;
        };
        let simple = simplify(&self.edges);
        let adj = adjacency(n, &simple);
        let mut pos = vec![(0.0f64, 0.0f64); n];
        let outer: Vec<usize> = faces
            .iter()
            .max_by_key(|f| f.len())
            .cloned()
            .unwrap_or_default();
        if outer.len() < 3 {
            // Forest: place on a circle.
            for i in 0..n {
                let t = 2.0 * std::f64::consts::PI * i as f64 / n.max(1) as f64;
                pos[i] = (1000.0 * t.cos(), 1000.0 * t.sin());
            }
            self.coords = pos
                .iter()
                .map(|&(x, y)| (x.round() as i64, y.round() as i64))
                .collect();
            return true;
        }
        let mut fixed = vec![false; n];
        for (i, &v) in outer.iter().enumerate() {
            let t = 2.0 * std::f64::consts::PI * i as f64 / outer.len() as f64;
            pos[v] = (1000.0 * t.cos(), 1000.0 * t.sin());
            fixed[v] = true;
        }
        let interior: Vec<usize> = (0..n).filter(|&v| !fixed[v]).collect();
        let idx: HashMap<usize, usize> = interior
            .iter()
            .enumerate()
            .map(|(i, &v)| (v, i))
            .collect();
        let m = interior.len();
        if m > 0 {
            // Solve (I - averaging) x = boundary contributions, for
            // both coordinates at once.
            let mut a = vec![vec![0.0f64; m + 2]; m];
            for (i, &v) in interior.iter().enumerate() {
                let deg = adj[v].len().max(1) as f64;
                a[i][i] = 1.0;
                for &(to, _) in &adj[v] {
                    if fixed[to] {
                        a[i][m] += pos[to].0 / deg;
                        a[i][m + 1] += pos[to].1 / deg;
                    } else {
                        a[i][idx[&to]] -= 1.0 / deg;
                    }
                }
            }
            for col in 0..m {
                let pivot = (col..m)
                    .max_by(|&r1, &r2| {
                        a[r1][col]
                            .abs()
                            .partial_cmp(&a[r2][col].abs())
                            .unwrap()
                    })
                    .unwrap();
                if a[pivot][col].abs() < 1e-12 {
                    continue; // disconnected piece: leave at origin
                }
                a.swap(col, pivot);
                let d = a[col][col];
                for j in col..m + 2 {
                    a[col][j] /= d;
                }
                for r in 0..m {
                    if r != col && a[r][col] != 0.0 {
                        let factor = a[r][col];
                        for j in col..m + 2 {
                            a[r][j] -= factor * a[col][j];
                        }
                    }
                }
            }
            for (i, &v) in interior.iter().enumerate() {
                pos[v] = (a[i][m], a[i][m + 1]);
            }
        }
        self.coords = pos
            .iter()
            .map(|&(x, y)| (x.round() as i64, y.round() as i64))
            .collect();
        true
    }

    pub fn coords(&self) -> &[(i64, i64)] {
        &self.coords
    }

    pub fn coord(&self, node: usize) -> (i64, i64) {
        self.coords[node]
    }
}

/// RGB colour from the upstream six-colour palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

const PALETTE: [Color; 6] = [
    Color { r: 1, g: 0, b: 0 },
    Color { r: 0, g: 1, b: 0 },
    Color { r: 0, g: 0, b: 1 },
    Color { r: 1, g: 1, b: 0 },
    Color { r: 1, g: 0, b: 1 },
    Color { r: 0, g: 1, b: 1 },
];

/// Vertex colouring of a planar graph.
#[derive(Clone, Debug)]
pub struct PlanarColoring {
    node_count: usize,
    edges: Vec<Edge>,
    colors: Vec<i64>,
}

impl PlanarColoring {
    pub fn new(node_count: usize, edges: Vec<Edge>) -> Self {
        PlanarColoring {
            node_count,
            edges,
            colors: vec![-1; node_count],
        }
    }

    pub fn color_index(&self, node: usize) -> i64 {
        self.colors[node]
    }

    pub fn color(&self, node: usize) -> Color {
        PALETTE[self.colors[node] as usize]
    }

    pub fn colors(&self) -> &[i64] {
        &self.colors
    }

    /// Six-colouring by degeneracy ordering: repeatedly remove a
    /// minimum-degree node (degree <= 5 in any planar subgraph),
    /// then colour greedily in reverse. False if 6 colours do not
    /// suffice (graph not planar, or ordering unlucky upstream too).
    pub fn run_six_coloring(&mut self) -> bool {
        let n = self.node_count;
        let simple = simplify(&self.edges);
        let adj = adjacency(n, &simple);
        let mut alive = vec![true; n];
        let mut degree: Vec<usize> = adj.iter().map(|a| a.len()).collect();
        let mut order: Vec<usize> = Vec::with_capacity(n);
        for _ in 0..n {
            let v = (0..n)
                .filter(|&v| alive[v])
                .min_by_key(|&v| degree[v])
                .unwrap();
            alive[v] = false;
            order.push(v);
            for &(to, _) in &adj[v] {
                if alive[to] {
                    degree[to] -= 1;
                }
            }
        }
        self.colors = vec![-1; n];
        for &v in order.iter().rev() {
            let mut used = [false; 6];
            for &(to, _) in &adj[v] {
                if self.colors[to] >= 0 {
                    used[self.colors[to] as usize] = true;
                }
            }
            match (0..6).find(|&c| !used[c]) {
                Some(c) => self.colors[v] = c as i64,
                None => return false,
            }
        }
        true
    }

    /// Five-colouring by exact DSATUR backtracking search. Always
    /// succeeds on planar graphs (five-colour theorem); exponential
    /// in the worst case, unlike the upstream Kempe-chain method.
    pub fn run_five_coloring(&mut self) -> bool {
        let n = self.node_count;
        let simple = simplify(&self.edges);
        let adj = adjacency(n, &simple);
        self.colors = vec![-1; n];
        fn search(
            adj: &[Vec<(usize, usize)>],
            colors: &mut [i64],
            colored: usize,
        ) -> bool {
            if colored == colors.len() {
                return true;
            }
            // Pick uncoloured node with highest saturation, then degree.
            let mut best: Option<usize> = None;
            let mut best_key = (0usize, 0usize);
            for v in 0..colors.len() {
                if colors[v] >= 0 {
                    continue;
                }
                let mut sat = [false; 5];
                for &(to, _) in &adj[v] {
                    if colors[to] >= 0 {
                        sat[colors[to] as usize] = true;
                    }
                }
                let key = (sat.iter().filter(|&&s| s).count(), adj[v].len());
                if best.is_none() || key > best_key {
                    best = Some(v);
                    best_key = key;
                }
            }
            let v = best.unwrap();
            let mut used = [false; 5];
            for &(to, _) in &adj[v] {
                if colors[to] >= 0 {
                    used[colors[to] as usize] = true;
                }
            }
            for c in 0..5 {
                if !used[c] {
                    colors[v] = c as i64;
                    if search(adj, colors, colored + 1) {
                        return true;
                    }
                    colors[v] = -1;
                }
            }
            false
        }
        search(&adj, &mut self.colors, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn complete(n: usize) -> Vec<Edge> {
        let mut e = Vec::new();
        for u in 0..n {
            for v in u + 1..n {
                e.push((u, v));
            }
        }
        e
    }

    #[test]
    fn kuratowski_graphs_nonplanar() {
        assert!(!check_planarity(5, &complete(5))); // K5
        let mut k33 = Vec::new();
        for u in 0..3 {
            for v in 3..6 {
                k33.push((u, v));
            }
        }
        assert!(!check_planarity(6, &k33));
        // Petersen graph.
        let mut petersen: Vec<Edge> = (0..5).map(|i| (i, (i + 1) % 5)).collect();
        petersen.extend((0..5).map(|i| (5 + i, 5 + (i + 2) % 5)));
        petersen.extend((0..5).map(|i| (i, 5 + i)));
        assert!(!check_planarity(10, &petersen));
    }

    #[test]
    fn planar_graphs() {
        assert!(check_planarity(4, &complete(4))); // K4
        // Cube.
        let mut cube = Vec::new();
        for v in 0..8 {
            for bit in [1, 2, 4] {
                if v < v ^ bit {
                    cube.push((v, v ^ bit));
                }
            }
        }
        assert!(check_planarity(8, &cube));
        // 4x4 grid.
        let mut grid = Vec::new();
        for r in 0..4 {
            for c in 0..4 {
                if c < 3 {
                    grid.push((r * 4 + c, r * 4 + c + 1));
                }
                if r < 3 {
                    grid.push((r * 4 + c, (r + 1) * 4 + c));
                }
            }
        }
        assert!(check_planarity(16, &grid));
        // Tree and empty graph.
        assert!(check_planarity(5, &[(0, 1), (1, 2), (1, 3), (3, 4)]));
        assert!(check_planarity(3, &[]));
        // K5 minus an edge is planar.
        let k5m: Vec<Edge> = complete(5)
            .into_iter()
            .filter(|&e| e != (0, 1))
            .collect();
        assert!(check_planarity(5, &k5m));
    }

    #[test]
    fn embedding_rotation_degrees() {
        let mut emb = PlanarEmbedding::new(4, complete(4));
        assert!(emb.run(true));
        for v in 0..4 {
            assert_eq!(emb.embedding(v).len(), 3);
        }
        // Euler: V - E + F = 2.
        assert_eq!(4 - 6 + emb.faces().len() as i64, 2);
    }

    #[test]
    fn drawing_and_coloring() {
        let edges = complete(4);
        let mut draw = PlanarDrawing::new(4, edges.clone());
        assert!(draw.run());
        let coords = draw.coords();
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(coords[i], coords[j]);
            }
        }
        let mut coloring = PlanarColoring::new(4, edges);
        assert!(coloring.run_six_coloring());
        assert!(coloring.run_five_coloring());
        let mut used: Vec<i64> = coloring.colors().to_vec();
        used.sort();
        used.dedup();
        assert_eq!(used.len(), 4); // K4 needs four colours
    }
}
