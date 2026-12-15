//! Rust port of Mantaflow `plugin/meshplugins.cpp` (preprocessed upstream):
//! surface mesh smoothing, subdivision/collapse and component cleanup.
//! (Upstream notes these functions are (C) Chris Wojtan.)
//!
//! Third-party code: Mantaflow fluid solver framework, Apache License 2.0
//! (see `extern/mantaflow/README.blender`). Independent Rust
//! reimplementation of the public behaviour on a plain node/triangle
//! mesh. Generated Python registration (`_W_*`/`PbRegister_*`), the
//! half-edge corner structure, node/triangle data channels,
//! `ModifiedButterflySubdivision` placement and the exact `CollapseEdge`
//! topology surgery from `edgecollapse.h` are not ported: edge splits use
//! the midpoint fallback and collapses merge nodes directly, which
//! preserves the length/angle guarantees approximately, not identically.

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/meshplugins.cpp";
pub const ORIGINAL_LINES: u32 = 780;
pub const STATUS: &str =
    "written-partial: PbRegister/Python wrappers, half-edge corners/channels, ModifiedButterflySubdivision and exact CollapseEdge topology unported (midpoint splits, node-merge collapses)";

pub type Real = f32;
pub type Vec3 = [Real; 3];

/// `Mesh::NfKillme` node flag (value is local to this port).
pub const NF_KILLME: i32 = 1;
/// `Mesh::NfFixed`-style marker used by `isNodeFixed`.
pub const NF_FIXED: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub pos: Vec3,
    pub flags: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle {
    pub c: [usize; 3],
    pub flags: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub nodes: Vec<Node>,
    pub tris: Vec<Triangle>,
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: Vec3, s: Real) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: Vec3, b: Vec3) -> Real {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: Vec3) -> Real {
    dot(a, a).sqrt()
}

impl Mesh {
    pub fn num_nodes(&self) -> usize {
        self.nodes.len()
    }
    pub fn num_tris(&self) -> usize {
        self.tris.len()
    }
    pub fn is_node_fixed(&self, n: usize) -> bool {
        self.nodes[n].flags & NF_FIXED != 0
    }
    /// Edge vector of triangle `t` starting at corner `c` (c -> c+1).
    pub fn edge(&self, t: usize, c: usize) -> Vec3 {
        let tri = self.tris[t];
        sub(self.nodes[tri.c[(c + 1) % 3]].pos, self.nodes[tri.c[c]].pos)
    }
    pub fn face_area(&self, t: usize) -> Real {
        0.5 * norm(cross(self.edge(t, 0), scale(self.edge(t, 2), -1.0)))
    }
    /// Signed volume and centre of mass via the divergence theorem
    /// (`computeCenterOfMass`); returns (volume, centre).
    pub fn center_of_mass(&self) -> (Real, Vec3) {
        let mut volume = 0.0;
        let mut moment = [0.0; 3];
        for tri in &self.tris {
            let (a, b, c) = (
                self.nodes[tri.c[0]].pos,
                self.nodes[tri.c[1]].pos,
                self.nodes[tri.c[2]].pos,
            );
            let v = dot(a, cross(b, c)) / 6.0;
            volume += v;
            moment = add(moment, scale(add(add(a, b), c), v * 0.25));
        }
        if volume.abs() > Real::EPSILON {
            (volume, scale(moment, 1.0 / volume))
        } else {
            (volume, [0.0; 3])
        }
    }
    /// 1-ring neighbour node sets, rebuilt from triangles
    /// (upstream caches these in `get1Ring`).
    fn one_rings(&self) -> Vec<Vec<usize>> {
        let mut rings: Vec<Vec<usize>> = vec![Vec::new(); self.nodes.len()];
        for tri in &self.tris {
            for c in 0..3 {
                let (a, b) = (tri.c[c], tri.c[(c + 1) % 3]);
                if !rings[a].contains(&b) {
                    rings[a].push(b);
                }
                if !rings[b].contains(&a) {
                    rings[b].push(a);
                }
            }
        }
        rings
    }
    /// Drop triangles referencing removed nodes and compact the node list,
    /// returning (nodes removed, tris removed). Local stand-in for
    /// `removeTri`/`removeNodes`.
    fn compact(&mut self, dead_node: &[bool], dead_tri: &[bool]) -> (usize, usize) {
        let mut remap = vec![usize::MAX; self.nodes.len()];
        let mut nodes = Vec::new();
        for (i, node) in self.nodes.iter().enumerate() {
            if !dead_node[i] {
                remap[i] = nodes.len();
                nodes.push(*node);
            }
        }
        let removed_nodes = self.nodes.len() - nodes.len();
        let old_tris = self.tris.len();
        self.tris = self
            .tris
            .iter()
            .enumerate()
            .filter(|(t, tri)| {
                !dead_tri[*t] && tri.c.iter().all(|&n| remap[n] != usize::MAX)
            })
            .map(|(_, tri)| Triangle {
                c: [remap[tri.c[0]], remap[tri.c[1]], remap[tri.c[2]]],
                flags: tri.flags,
            })
            .collect();
        self.nodes = nodes;
        (removed_nodes, old_tris - self.tris.len())
    }
}

/// `smoothMesh`: Desbrun-style implicit fairing step — move each node
/// along the sum of unit edge vectors to its 1-ring, scaled by
/// min(dt*strength, 1)/total edge length, then rescale about the centre
/// of mass to preserve volume. Fixed nodes do not move.
pub fn smooth_mesh(mesh: &mut Mesh, strength: Real, steps: usize, min_length: Real, dt: Real) {
    let str_ = (dt * strength).min(1.0);
    let (orig_volume, orig_cm) = mesh.center_of_mass();
    for _ in 0..steps {
        let rings = mesh.one_rings();
        let mut temp: Vec<Vec3> = mesh.nodes.iter().map(|n| n.pos).collect();
        for node in 0..mesh.nodes.len() {
            let pos = mesh.nodes[node].pos;
            let mut dx = [0.0; 3];
            let mut total_len = 0.0;
            for &nb in &rings[node] {
                let edge = sub(mesh.nodes[nb].pos, pos);
                let len = norm(edge);
                if len > min_length {
                    dx = add(dx, scale(edge, 1.0 / len));
                    total_len += len;
                } else {
                    total_len = 0.0;
                    break;
                }
            }
            if total_len != 0.0 {
                temp[node] = add(pos, scale(dx, str_ / total_len));
            }
        }
        for n in 0..mesh.nodes.len() {
            if !mesh.is_node_fixed(n) {
                mesh.nodes[n].pos = temp[n];
            }
        }
    }
    let (new_volume, new_cm) = mesh.center_of_mass();
    if new_volume.abs() > Real::EPSILON && orig_volume.abs() > Real::EPSILON {
        let beta = (orig_volume / new_volume).cbrt();
        for n in 0..mesh.nodes.len() {
            if !mesh.is_node_fixed(n) {
                mesh.nodes[n].pos = add(orig_cm, scale(sub(mesh.nodes[n].pos, new_cm), beta));
            }
        }
    }
}

/// Statistics returned by `subdivide_mesh` (upstream prints them).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubdivideStats {
    pub edge_subdivs: usize,
    pub edge_colls_len: usize,
    pub edge_colls_angle: usize,
    pub edge_kill: usize,
}

/// Merge node `from` into `to`: retarget triangles, drop degenerates.
fn collapse_nodes(mesh: &mut Mesh, from: usize, to: usize) {
    if from == to {
        return;
    }
    for tri in &mut mesh.tris {
        for c in &mut tri.c {
            if *c == from {
                *c = to;
            }
        }
    }
    mesh.tris.retain(|t| t.c[0] != t.c[1] && t.c[1] != t.c[2] && t.c[2] != t.c[0]);
}

/// Split every triangle sharing edge (a,b) at its midpoint; returns the
/// new node index. Midpoint fallback (no butterfly placement).
fn split_edge(mesh: &mut Mesh, a: usize, b: usize) -> usize {
    let mid = scale(add(mesh.nodes[a].pos, mesh.nodes[b].pos), 0.5);
    let flags = mesh.nodes[a].flags | mesh.nodes[b].flags;
    let new_node = mesh.nodes.len();
    mesh.nodes.push(Node { pos: mid, flags });
    let mut out = Vec::with_capacity(mesh.tris.len() + 2);
    for tri in mesh.tris.drain(..) {
        let has = |n: usize| tri.c.contains(&n);
        if has(a) && has(b) {
            // Opposite corner first, then the split edge in tri order.
            let opp = *tri.c.iter().find(|&&n| n != a && n != b).unwrap();
            let (first, second) = if tri.c[(tri.c.iter().position(|&n| n == opp).unwrap() + 1) % 3] == a {
                (a, b)
            } else {
                (b, a)
            };
            out.push(Triangle { c: [opp, first, new_node], flags: tri.flags });
            out.push(Triangle { c: [opp, new_node, second], flags: tri.flags });
        } else {
            out.push(tri);
        }
    }
    mesh.tris = out;
    new_node
}

/// `subdivideMesh`: collapse kill-marked, small-angle and short edges,
/// split long edges, so edge lengths land between min/max and angles
/// stay above `min_angle` (upstream's 1-cos approximation). Passes run
/// in upstream order: kill, angle, subdivision, length.
pub fn subdivide_mesh(
    mesh: &mut Mesh,
    min_angle: Real,
    min_length: Real,
    max_length: Real,
    _cut_tubes: bool,
) -> SubdivideStats {
    let mut stats = SubdivideStats::default();
    // Kill-marked: collapse triangles with >= 2 killme nodes onto the third.
    let mut t = 0;
    while t < mesh.tris.len() {
        let tri = mesh.tris[t];
        let kill: Vec<bool> = tri.c.iter().map(|&n| mesh.nodes[n].flags & NF_KILLME != 0).collect();
        if kill.iter().filter(|&&k| k).count() >= 2 {
            if let Some(keep) = (0..3).find(|&c| !kill[c]) {
                let target = tri.c[keep];
                for c in 0..3 {
                    if kill[c] {
                        collapse_nodes(mesh, tri.c[c], target);
                        stats.edge_kill += 1;
                    }
                }
                continue; // triangles shifted; re-examine same index
            }
        }
        t += 1;
    }
    // Small angle: collapse the edge opposite the worst corner.
    if min_angle > 0.0 {
        let mut t = 0;
        while t < mesh.tris.len() {
            let e = [mesh.edge(t, 0), mesh.edge(t, 1), mesh.edge(t, 2)];
            let ne: Vec<Vec3> = e
                .iter()
                .map(|v| {
                    let l = norm(*v);
                    if l > 0.0 { scale(*v, 1.0 / l) } else { *v }
                })
                .collect();
            let angle = [
                1.0 - dot(ne[0], scale(ne[2], -1.0)),
                1.0 - dot(ne[1], scale(ne[0], -1.0)),
                1.0 - dot(ne[2], scale(ne[1], -1.0)),
            ];
            let which = (0..3).min_by(|&a, &b| angle[a].partial_cmp(&angle[b]).unwrap()).unwrap();
            if angle[which] < min_angle {
                let tri = mesh.tris[t];
                // Collapse the two nodes of the edge facing `which`.
                collapse_nodes(mesh, tri.c[(which + 1) % 3], tri.c[(which + 2) % 3]);
                stats.edge_colls_angle += 1;
                continue;
            }
            t += 1;
        }
    }
    // Subdivision: repeatedly split the longest edge over max_length.
    if max_length > 0.0 {
        loop {
            let mut worst: Option<(Real, usize, usize)> = None;
            for tri in &mesh.tris {
                for c in 0..3 {
                    let (a, b) = (tri.c[c], tri.c[(c + 1) % 3]);
                    let d = norm(sub(mesh.nodes[b].pos, mesh.nodes[a].pos));
                    if d > max_length && worst.map_or(true, |(w, _, _)| d > w) {
                        worst = Some((d, a, b));
                    }
                }
            }
            match worst {
                Some((_, a, b)) => {
                    split_edge(mesh, a, b);
                    stats.edge_subdivs += 1;
                }
                None => break,
            }
        }
    }
    // Short edge collapse.
    if min_length > 0.0 {
        let mut t = 0;
        while t < mesh.tris.len() {
            let tri = mesh.tris[t];
            let mut shortest: Option<(Real, usize, usize)> = None;
            for c in 0..3 {
                let (a, b) = (tri.c[c], tri.c[(c + 1) % 3]);
                let d = norm(sub(mesh.nodes[b].pos, mesh.nodes[a].pos));
                if shortest.map_or(true, |(s, _, _)| d < s) {
                    shortest = Some((d, a, b));
                }
            }
            if let Some((d, a, b)) = shortest {
                if d < min_length {
                    collapse_nodes(mesh, a, b);
                    stats.edge_colls_len += 1;
                    continue;
                }
            }
            t += 1;
        }
    }
    // Remove now-unreferenced nodes.
    let mut used = vec![false; mesh.nodes.len()];
    for tri in &mesh.tris {
        for &n in &tri.c {
            used[n] = true;
        }
    }
    let dead_node: Vec<bool> = used.iter().map(|&u| !u).collect();
    let dead_tri = vec![false; mesh.tris.len()];
    mesh.compact(&dead_node, &dead_tri);
    stats
}

/// `killSmallComponents`: delete connected components (shared-edge
/// adjacency, as via corner opposites upstream) with fewer than
/// `elements` triangles. Returns (nodes deleted, tris deleted).
pub fn kill_small_components(mesh: &mut Mesh, elements: usize) -> (usize, usize) {
    let num = mesh.tris.len();
    // Edge -> triangles map for adjacency.
    let mut edge_tris: std::collections::HashMap<(usize, usize), Vec<usize>> =
        std::collections::HashMap::new();
    for (t, tri) in mesh.tris.iter().enumerate() {
        for c in 0..3 {
            let (a, b) = (tri.c[c], tri.c[(c + 1) % 3]);
            edge_tris.entry((a.min(b), a.max(b))).or_default().push(t);
        }
    }
    let mut comp = vec![0usize; num];
    let mut num_el: Vec<usize> = Vec::new();
    let mut cur = 0;
    for i in 0..num {
        if comp[i] != 0 {
            continue;
        }
        cur += 1;
        comp[i] = cur;
        let mut stack = vec![i];
        let mut cnt = 1;
        while let Some(tri_idx) = stack.pop() {
            let tri = mesh.tris[tri_idx];
            for c in 0..3 {
                let (a, b) = (tri.c[c], tri.c[(c + 1) % 3]);
                if let Some(neighbours) = edge_tris.get(&(a.min(b), a.max(b))) {
                    for &ntri in neighbours {
                        if comp[ntri] == 0 {
                            comp[ntri] = cur;
                            stack.push(ntri);
                            cnt += 1;
                        }
                    }
                }
            }
        }
        num_el.push(cnt);
    }
    let mut dead_tri = vec![false; num];
    let mut dead_node = vec![false; mesh.nodes.len()];
    for j in 0..num {
        if num_el[comp[j] - 1] < elements {
            dead_tri[j] = true;
            for &n in &mesh.tris[j].c {
                dead_node[n] = true;
            }
        }
    }
    mesh.compact(&dead_node, &dead_tri)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tetra(offset: Real) -> Mesh {
        let nodes = vec![
            Node { pos: [offset, 0.0, 0.0], flags: 0 },
            Node { pos: [offset + 1.0, 0.0, 0.0], flags: 0 },
            Node { pos: [offset, 1.0, 0.0], flags: 0 },
            Node { pos: [offset, 0.0, 1.0], flags: 0 },
        ];
        let tris = vec![
            Triangle { c: [0, 2, 1], flags: 0 },
            Triangle { c: [0, 1, 3], flags: 0 },
            Triangle { c: [0, 3, 2], flags: 0 },
            Triangle { c: [1, 2, 3], flags: 0 },
        ];
        Mesh { nodes, tris }
    }

    #[test]
    fn smooth_preserves_volume_roughly() {
        let mut mesh = tetra(0.0);
        let (v0, _) = mesh.center_of_mass();
        smooth_mesh(&mut mesh, 1.0, 1, 1e-5, 0.1);
        let (v1, _) = mesh.center_of_mass();
        assert!((v1 - v0).abs() < 1e-4, "{v0} vs {v1}");
    }

    #[test]
    fn subdivide_splits_long_edges() {
        let mut mesh = tetra(0.0);
        let stats = subdivide_mesh(&mut mesh, 0.0, 0.0, 0.6, false);
        assert!(stats.edge_subdivs > 0);
        for tri in &mesh.tris {
            for c in 0..3 {
                let d = norm(mesh.edge(mesh.tris.iter().position(|t| t == tri).unwrap(), c));
                assert!(d <= 0.6 + 1e-5);
            }
        }
    }

    #[test]
    fn kill_small_components_removes_isolated_tetra() {
        let mut mesh = tetra(0.0);
        let big = tetra(5.0);
        // Duplicate the big tetra shifted in y to make an 8-tri component
        // is unnecessary: threshold 5 kills both 4-tri components, so use
        // threshold 4 (keeps both) then a lone extra triangle.
        mesh.nodes.extend(big.nodes);
        mesh.tris.extend(big.tris.iter().map(|t| Triangle {
            c: [t.c[0] + 4, t.c[1] + 4, t.c[2] + 4],
            flags: 0,
        }));
        let base = mesh.nodes.len();
        for p in [[9.0, 0.0, 0.0], [10.0, 0.0, 0.0], [9.0, 1.0, 0.0]] {
            mesh.nodes.push(Node { pos: p, flags: 0 });
        }
        mesh.tris.push(Triangle { c: [base, base + 1, base + 2], flags: 0 });
        let (nodes, tris) = kill_small_components(&mut mesh, 4);
        assert_eq!((nodes, tris), (3, 1));
        assert_eq!(mesh.num_tris(), 8);
    }
}
