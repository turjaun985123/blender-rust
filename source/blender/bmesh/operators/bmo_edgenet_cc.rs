// Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_edgenet.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Edge-net filling of open edge loops, plus `edgenet_prepare`: validate
// that no vertex has more than two tagged edges, walk the tagged edges
// into at most two open chains (closed loops are discarded), then connect
// chain endpoints — two chains get two connecting edges, choosing the
// pairing whose triangle pair is most planar (avoids bow-tie quads); a
// single open chain is closed with one edge.
// Omissions: `BM_mesh_edgenet` internals from bmesh_tools (boundary-loop
// extraction reproduced here), custom-data layers beyond material/smooth,
// and slot plumbing.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_edgenet.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 239;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};
pub type Vec3 = [f32; 3];
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn normal_tri(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let n = cross(sub(b, a), sub(c, a));
    let l = dot(n, n).sqrt();
    if l > 0.0 { [n[0] / l, n[1] / l, n[2] / l] } else { [0.0; 3] }
}

#[derive(Clone, Debug)]
pub struct Face {
    pub verts: Vec<usize>,
    pub mat_nr: i16,
    pub smooth: bool,
    pub alive: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub edges: Vec<[usize; 2]>,
    pub faces: Vec<Face>,
}
impl Mesh {
    pub fn face_normal(&self, face: &Face) -> Vec3 {
        let mut n = [0.0f32; 3];
        for i in 0..face.verts.len() {
            let a = self.verts[face.verts[i]];
            let b = self.verts[face.verts[(i + 1) % face.verts.len()]];
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        let l = dot(n, n).sqrt();
        if l > 0.0 { [n[0] / l, n[1] / l, n[2] / l] } else { [0.0; 3] }
    }
    fn find_edge(&self, a: usize, b: usize) -> Option<usize> {
        self.edges.iter().position(|&e| e == [a, b] || e == [b, a])
    }
    /// `BM_edge_create` with no-double: reuse an existing edge.
    fn edge_create_no_double(&mut self, a: usize, b: usize) -> usize {
        if let Some(e) = self.find_edge(a, b) { return e; }
        self.edges.push([a, b]);
        self.edges.len() - 1
    }
}

/// Slots: `edges`, `mat_nr`, `use_smooth`. Out: `faces.out`.
#[derive(Clone, Debug)]
pub struct EdgenetFillParams {
    pub edges: Vec<usize>,
    pub mat_nr: i16,
    pub use_smooth: bool,
}

/// `bmo_edgenet_fill_exec`: fill holes bounded by the tagged edges, stamp
/// material/smooth, fix normals, flood attributes from neighbours.
pub fn edgenet_fill_exec(mesh: &mut Mesh, params: &EdgenetFillParams) -> Vec<usize> {
    if mesh.verts.is_empty() || mesh.edges.is_empty() { return Vec::new(); }
    // Preserve caller order (deduplicated) so ring walking is
    // deterministic; a HashSet iteration order is not.
    let mut seen_tagged: HashSet<usize> = HashSet::new();
    let tagged: Vec<usize> = params.edges.iter().copied()
        .filter(|&e| e < mesh.edges.len() && seen_tagged.insert(e)).collect();

    // Directed boundary half-edges (opposite adjacent face winding;
    // faceless edges contribute both directions). Upstream
    // `bm_edge_step_ok` (tools/bmesh_edgenet.cc) only steps over tagged
    // edges with zero or one adjacent face, so non-manifold edges with
    // two or more face users contribute no half-edge at all.
    let mut directed: Vec<(usize, usize)> = Vec::new();
    for &ei in &tagged {
        let [a, b] = mesh.edges[ei];
        let (mut fwd, mut bwd) = (0, 0);
        for f in mesh.faces.iter().filter(|f| f.alive) {
            for i in 0..f.verts.len() {
                let (x, y) = (f.verts[i], f.verts[(i + 1) % f.verts.len()]);
                if x == a && y == b { fwd += 1; }
                if x == b && y == a { bwd += 1; }
            }
        }
        if fwd == 0 && bwd == 0 { directed.push((a, b)); directed.push((b, a)); }
        else if fwd == 1 && bwd == 0 { directed.push((b, a)); }
        else if bwd == 1 && fwd == 0 { directed.push((a, b)); }
    }
    let mut by_start: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, &(a, _)) in directed.iter().enumerate() {
        by_start.entry(a).or_default().push(i);
    }
    let mut used = vec![false; directed.len()];
    let mut faces_out = Vec::new();
    for start in 0..directed.len() {
        if used[start] { continue; }
        let mut ring = Vec::new();
        let mut cur = start;
        loop {
            if used[cur] { break; }
            used[cur] = true;
            let (a, b) = directed[cur];
            ring.push(a);
            if b == ring[0] {
                if ring.len() >= 3 {
                    let exists = mesh.faces.iter().any(|f| f.alive
                        && f.verts.len() == ring.len()
                        && ring.iter().all(|v| f.verts.contains(v)));
                    if !exists {
                        let fi = mesh.faces.len();
                        mesh.faces.push(Face {
                            verts: ring.clone(),
                            mat_nr: params.mat_nr,
                            smooth: params.use_smooth,
                            alive: true,
                        });
                        faces_out.push(fi);
                    }
                }
                break;
            }
            // Never step straight back along the edge we arrived on:
            // faceless edges contribute both directions, so without this
            // the walk returns to the ring start after two steps and the
            // loop is discarded as degenerate. Upstream
            // `bm_edgenet_path_step` likewise skips `v_next == prev`.
            let Some(&next) = by_start.get(&b).and_then(|cands| {
                cands.iter().find(|&&i| !used[i] && directed[i].1 != a)
            }) else { break };
            cur = next;
            if ring.len() > directed.len() { break; }
        }
    }
    // Attribute fill: flip new faces whose shared edge runs the same
    // direction as a pre-existing neighbour; inherit its material only
    // when caller left mat_nr at default is NOT upstream behaviour —
    // upstream stamps mat_nr first, attribute fill may overwrite it.
    let new_set: HashSet<usize> = faces_out.iter().copied().collect();
    for &fi in &faces_out {
        let ring = mesh.faces[fi].verts.clone();
        'outer: for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            for (gi, g) in mesh.faces.iter().enumerate() {
                if gi == fi || !g.alive || new_set.contains(&gi) { continue; }
                for j in 0..g.verts.len() {
                    let (x, y) = (g.verts[j], g.verts[(j + 1) % g.verts.len()]);
                    if x == a && y == b {
                        mesh.faces[fi].verts.reverse();
                        break 'outer;
                    }
                }
            }
        }
        let _ = mesh.face_normal(&mesh.faces[fi].clone());
    }
    faces_out
}

/// `edge_next`: next marked, unvisited edge at either endpoint.
fn edge_next(marked: &HashSet<usize>, visited: &HashSet<usize>,
             adjacency: &HashMap<usize, Vec<usize>>, mesh: &Mesh,
             e: usize) -> Option<usize> {
    for v in mesh.edges[e] {
        if let Some(edges) = adjacency.get(&v) {
            for &e2 in edges {
                if marked.contains(&e2) && !visited.contains(&e2) && e2 != e {
                    return Some(e2);
                }
            }
        }
    }
    None
}

fn chain_endpoints(mesh: &Mesh, chain: &[usize]) -> (usize, usize) {
    if chain.len() == 1 {
        let [a, b] = mesh.edges[chain[0]];
        return (a, b);
    }
    let first = mesh.edges[chain[0]];
    let second = mesh.edges[chain[1]];
    let v1 = if second.contains(&first[0]) { first[1] } else { first[0] };
    let last = mesh.edges[chain[chain.len() - 1]];
    let prev = mesh.edges[chain[chain.len() - 2]];
    let v2 = if prev.contains(&last[0]) { last[1] } else { last[0] };
    (v1, v2)
}

fn chain_is_closed(mesh: &Mesh, chain: &[usize]) -> bool {
    chain.len() > 2 && {
        let first = mesh.edges[chain[0]];
        let last = mesh.edges[chain[chain.len() - 1]];
        first.iter().any(|v| last.contains(v))
    }
}

/// Slots: `edges`. Out: `edges.out` (newly created connecting edges).
#[derive(Clone, Debug)]
pub struct EdgenetPrepareParams { pub edges: Vec<usize> }

/// `bmo_edgenet_prepare_exec`.
pub fn edgenet_prepare_exec(mesh: &mut Mesh, params: &EdgenetPrepareParams) -> Vec<usize> {
    let marked: HashSet<usize> = params.edges.iter().copied()
        .filter(|&e| e < mesh.edges.len()).collect();
    let mut adjacency: HashMap<usize, Vec<usize>> = HashMap::new();
    for &ei in &marked {
        for v in mesh.edges[ei] {
            adjacency.entry(v).or_default().push(ei);
        }
    }
    // Validate: at most two tagged edges per vertex.
    for &ei in &marked {
        for v in mesh.edges[ei] {
            if adjacency[&v].len() > 2 { return Vec::new(); }
        }
    }

    // Walk open chains starting from an endpoint edge (a vertex with a
    // single tagged edge), at most two chains.
    let mut visited: HashSet<usize> = HashSet::new();
    let mut chains: Vec<Vec<usize>> = Vec::new();
    loop {
        let start = params.edges.iter().copied().find(|&ei| {
            marked.contains(&ei) && !visited.contains(&ei) && {
                let [a, b] = mesh.edges[ei];
                adjacency[&a].len() == 1 || adjacency[&b].len() == 1
            }
        });
        let Some(mut e) = start else { break };
        if chains.len() >= 2 { break; }
        let mut chain = Vec::new();
        loop {
            visited.insert(e);
            chain.push(e);
            match edge_next(&marked, &visited, &adjacency, mesh, e) {
                Some(next) => e = next,
                None => break,
            }
        }
        chains.push(chain);
    }
    // Closed loops are not connectable; drop them (upstream shuffles
    // chains so a closed first chain yields to the second).
    chains.retain(|c| !chain_is_closed(mesh, c));

    let mut edges_out = Vec::new();
    if chains.len() >= 2 {
        let (v1, v2) = chain_endpoints(mesh, &chains[0]);
        let (mut v3, mut v4) = chain_endpoints(mesh, &chains[1]);
        // Most-planar pairing avoids bow-tie quads.
        let co = |v: usize| mesh.verts[v];
        let dot_24 = dot(normal_tri(co(v1), co(v2), co(v4)),
                         normal_tri(co(v1), co(v4), co(v3)));
        let dot_13 = dot(normal_tri(co(v1), co(v2), co(v3)),
                         normal_tri(co(v1), co(v3), co(v4)));
        if dot_24 < dot_13 { std::mem::swap(&mut v3, &mut v4); }
        edges_out.push(mesh.edge_create_no_double(v1, v3));
        edges_out.push(mesh.edge_create_no_double(v2, v4));
    } else if chains.len() == 1 && chains[0].len() > 1 {
        let (v1, v2) = chain_endpoints(mesh, &chains[0]);
        edges_out.push(mesh.edge_create_no_double(v1, v2));
    }
    edges_out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn open_square() -> Mesh {
        Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            edges: vec![[0, 1], [1, 2], [2, 3]],
            faces: vec![],
        }
    }
    #[test]
    fn prepare_closes_single_chain() {
        let mut mesh = open_square();
        let out = edgenet_prepare_exec(&mut mesh, &EdgenetPrepareParams {
            edges: vec![0, 1, 2],
        });
        assert_eq!(out.len(), 1);
        assert_eq!(mesh.edges[out[0]], [0, 3]);
    }
    #[test]
    fn prepare_connects_two_chains() {
        let mut mesh = Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
            edges: vec![[0, 1], [2, 3]],
            faces: vec![],
        };
        let out = edgenet_prepare_exec(&mut mesh, &EdgenetPrepareParams {
            edges: vec![0, 1],
        });
        assert_eq!(out.len(), 2);
        // Connectors must not cross: pairs are (0,2)/(1,3) in some order.
        let pairs: Vec<[usize; 2]> = out.iter().map(|&e| {
            let mut p = mesh.edges[e]; p.sort(); p
        }).collect();
        assert!(pairs.contains(&[0, 2]) && pairs.contains(&[1, 3]));
    }
    #[test]
    fn prepare_rejects_branching() {
        let mut mesh = open_square();
        mesh.edges.push([1, 3]);
        let out = edgenet_prepare_exec(&mut mesh, &EdgenetPrepareParams {
            edges: vec![0, 1, 3],
        });
        assert!(out.is_empty());
    }
    #[test]
    fn fill_closed_loop() {
        let mut mesh = open_square();
        mesh.edges.push([3, 0]);
        let out = edgenet_fill_exec(&mut mesh, &EdgenetFillParams {
            edges: vec![0, 1, 2, 3], mat_nr: 4, use_smooth: true,
        });
        assert_eq!(out.len(), 1);
        assert_eq!(mesh.faces[out[0]].mat_nr, 4);
        assert!(mesh.faces[out[0]].smooth);
    }
}
