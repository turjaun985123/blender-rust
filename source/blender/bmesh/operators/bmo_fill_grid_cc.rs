//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_fill_grid.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Fill two isolated open edge loops with a grid of quads: the two input
//! chains plus two connecting "rail" chains (found as paths along
//! boundary/wire edges between chain endpoints, either pairing) form the
//! grid boundary. Shorter chains of each pair are expanded by splitting
//! their longest edges until lengths match. Interior verts are placed by
//! boundary interpolation — simple bilinear blend with
//! `use_interp_simple`, otherwise a Coons-style blend of the four
//! boundaries (upstream uses barycentric triangle transforms; results
//! differ in detail but share the boundary-exact property).
//! Omissions: single-closed-loop rail extraction, collapsing the split
//! edges back after filling, loop/vert custom-data interpolation, flip
//! detection from boundary edges (winding follows chain orientation), and
//! slot plumbing / error raising (errors return empty). Index mesh.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_fill_grid.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 721;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet, VecDeque};
pub type Vec3 = [f32; 3];
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { add(a, scale(sub(b, a), t)) }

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
    pub fn add_vert(&mut self, co: Vec3) -> usize {
        self.verts.push(co);
        self.verts.len() - 1
    }
    fn edge_face_count(&self, a: usize, b: usize) -> usize {
        self.faces.iter().filter(|f| f.alive).filter(|f| {
            (0..f.verts.len()).any(|i| {
                let (x, y) = (f.verts[i], f.verts[(i + 1) % f.verts.len()]);
                (x == a && y == b) || (x == b && y == a)
            })
        }).count()
    }
    /// Wire (0 faces) or boundary (1 face) edge: rail candidates.
    fn is_rail_edge(&self, e: [usize; 2]) -> bool {
        self.edge_face_count(e[0], e[1]) <= 1
    }
}

/// Extract ordered chains from the tagged edges. Closed loops are
/// returned with `closed = true` (upstream rejects them here).
fn extract_chains(mesh: &Mesh, tagged: &HashSet<usize>) -> Vec<(Vec<usize>, bool)> {
    let mut adjacency: HashMap<usize, Vec<usize>> = HashMap::new();
    for &ei in tagged {
        for v in mesh.edges[ei] {
            adjacency.entry(v).or_default().push(ei);
        }
    }
    let mut visited: HashSet<usize> = HashSet::new();
    let mut chains = Vec::new();
    let mut starts: Vec<usize> = tagged.iter().copied().collect();
    starts.sort_by_key(|&ei| {
        let [a, b] = mesh.edges[ei];
        (adjacency[&a].len() == 2 && adjacency[&b].len() == 2) as usize
    });
    for start_edge in starts {
        if visited.contains(&start_edge) { continue; }
        let [a, b] = mesh.edges[start_edge];
        let (mut v, mut e) = if adjacency[&a].len() != 2 {
            (a, start_edge)
        } else {
            (b, start_edge)
        };
        let mut verts = vec![v];
        let mut closed = false;
        loop {
            visited.insert(e);
            let [x, y] = mesh.edges[e];
            v = if x == v { y } else { x };
            if v == verts[0] { closed = true; break; }
            verts.push(v);
            match adjacency[&v].iter().copied()
                .find(|&ei| ei != e && !visited.contains(&ei))
            {
                Some(next) => e = next,
                None => break,
            }
        }
        chains.push((verts, closed));
    }
    chains
}

/// Shortest path (fewest edges) between two verts along rail edges,
/// excluding the input chains' edges. Returns ordered verts.
fn find_rail_path(mesh: &Mesh, excluded: &HashSet<usize>,
                  from: usize, to: usize) -> Option<Vec<usize>> {
    if from == to { return Some(vec![from]); }
    let mut prev: HashMap<usize, usize> = HashMap::new();
    let mut queue = VecDeque::from([from]);
    prev.insert(from, from);
    while let Some(v) = queue.pop_front() {
        for (ei, e) in mesh.edges.iter().enumerate() {
            if excluded.contains(&ei) || !e.contains(&v) || !mesh.is_rail_edge(*e) {
                continue;
            }
            let w = if e[0] == v { e[1] } else { e[0] };
            if prev.contains_key(&w) { continue; }
            prev.insert(w, v);
            if w == to {
                let mut path = vec![to];
                let mut cur = to;
                while cur != from {
                    cur = prev[&cur];
                    path.push(cur);
                }
                path.reverse();
                return Some(path);
            }
            queue.push_back(w);
        }
    }
    None
}

/// Expand a chain to `target` verts by repeatedly splitting its longest
/// segment at the midpoint (new vert created). `BM_edgeloop_expand`.
fn expand_chain(mesh: &mut Mesh, chain: &mut Vec<usize>, target: usize) {
    while chain.len() < target {
        let mut best_i = 0;
        let mut best_len = -1.0f32;
        for i in 0..chain.len() - 1 {
            let l = length(sub(mesh.verts[chain[i + 1]], mesh.verts[chain[i]]));
            if l > best_len { best_len = l; best_i = i; }
        }
        let mid = lerp(mesh.verts[chain[best_i]], mesh.verts[chain[best_i + 1]], 0.5);
        let nv = mesh.add_vert(mid);
        mesh.edges.push([chain[best_i], nv]);
        mesh.edges.push([nv, chain[best_i + 1]]);
        chain.insert(best_i + 1, nv);
    }
}

/// Barycentric weights of point p in triangle (a,b,c), 2D-projected onto
/// the triangle plane basis. Used for grid weight caching upstream.
pub fn barycentric_weights_tri(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> [f32; 3] {
    let v0 = sub(b, a);
    let v1 = sub(c, a);
    let v2 = sub(p, a);
    let d00 = dot(v0, v0);
    let d01 = dot(v0, v1);
    let d11 = dot(v1, v1);
    let d20 = dot(v2, v0);
    let d21 = dot(v2, v1);
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < f32::EPSILON { return [1.0, 0.0, 0.0]; }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    [1.0 - v - w, v, w]
}

/// Normal of a quad from its two edge vectors (`quad_edges_to_normal`).
pub fn quad_edges_to_normal(v0: Vec3, v1: Vec3, v2: Vec3, v3: Vec3) -> Vec3 {
    let n = cross(sub(v1, v0), sub(v3, v0));
    let n2 = cross(sub(v2, v1), sub(v0, v1));
    let sum = add(n, n2);
    let l = length(sum);
    if l > 0.0 { scale(sum, 1.0 / l) } else { [0.0; 3] }
}

/// Fill the grid array: boundary verts preset in `grid` (row-major,
/// xtot × ytot), interior created. Returns created face indices.
fn grid_fill_array(mesh: &mut Mesh, grid: &mut [Option<usize>],
                   xtot: usize, ytot: usize, mat_nr: i16, smooth: bool,
                   use_interp_simple: bool) -> Vec<usize> {
    let at = |grid: &[Option<usize>], x: usize, y: usize| grid[y * xtot + x];
    // Boundary positions for interpolation.
    let pos = |mesh: &Mesh, grid: &[Option<usize>], x: usize, y: usize| -> Vec3 {
        mesh.verts[at(grid, x, y).expect("boundary preset")]
    };
    for y in 1..ytot.saturating_sub(1) {
        for x in 1..xtot.saturating_sub(1) {
            let u = x as f32 / (xtot - 1) as f32;
            let v = y as f32 / (ytot - 1) as f32;
            let co = if use_interp_simple {
                // Bilinear blend of the four corners, corrected by the
                // boundary rows/columns at this u/v.
                let bottom = pos(mesh, grid, x, 0);
                let top = pos(mesh, grid, x, ytot - 1);
                let left = pos(mesh, grid, 0, y);
                let right = pos(mesh, grid, xtot - 1, y);
                let c00 = pos(mesh, grid, 0, 0);
                let c10 = pos(mesh, grid, xtot - 1, 0);
                let c01 = pos(mesh, grid, 0, ytot - 1);
                let c11 = pos(mesh, grid, xtot - 1, ytot - 1);
                let bilinear = lerp(lerp(c00, c10, u), lerp(c01, c11, u), v);
                // Coons correction.
                add(sub(add(lerp(bottom, top, v), lerp(left, right, u)), bilinear),
                    [0.0; 3])
            } else {
                // Barycentric-flavoured: interpolate along the two
                // boundary triangles of the corner quad, then blend by v.
                let c00 = pos(mesh, grid, 0, 0);
                let c10 = pos(mesh, grid, xtot - 1, 0);
                let c01 = pos(mesh, grid, 0, ytot - 1);
                let c11 = pos(mesh, grid, xtot - 1, ytot - 1);
                let bottom = pos(mesh, grid, x, 0);
                let top = pos(mesh, grid, x, ytot - 1);
                let left = pos(mesh, grid, 0, y);
                let right = pos(mesh, grid, xtot - 1, y);
                let ruled_v = lerp(bottom, top, v);
                let ruled_u = lerp(left, right, u);
                let bilinear = lerp(lerp(c00, c10, u), lerp(c01, c11, u), v);
                // Weight ruled surfaces by distance to their boundaries.
                let w_v = 1.0 - (2.0 * v - 1.0).abs();
                let w_u = 1.0 - (2.0 * u - 1.0).abs();
                let denom = (w_v + w_u).max(f32::EPSILON);
                let coons = sub(add(ruled_v, ruled_u), bilinear);
                lerp(coons, scale(add(scale(ruled_v, w_v), scale(ruled_u, w_u)),
                                  1.0 / denom), 0.5)
            };
            let nv = mesh.add_vert(co);
            grid[y * xtot + x] = Some(nv);
        }
    }
    let mut faces_out = Vec::new();
    for y in 0..ytot - 1 {
        for x in 0..xtot - 1 {
            let quad = vec![
                at(grid, x, y).unwrap(),
                at(grid, x + 1, y).unwrap(),
                at(grid, x + 1, y + 1).unwrap(),
                at(grid, x, y + 1).unwrap(),
            ];
            for i in 0..4 {
                mesh.edges.push([quad[i], quad[(i + 1) % 4]]);
            }
            let fi = mesh.faces.len();
            mesh.faces.push(Face { verts: quad, mat_nr, smooth, alive: true });
            faces_out.push(fi);
        }
    }
    faces_out
}

/// Slots: `edges`, `mat_nr`, `use_smooth`, `use_interp_simple`.
/// Out: `faces.out`.
#[derive(Clone, Debug)]
pub struct GridFillParams {
    pub edges: Vec<usize>,
    pub mat_nr: i16,
    pub use_smooth: bool,
    pub use_interp_simple: bool,
}

/// `bmo_grid_fill_exec`; empty on error (wrong chain count, closed
/// loops, no rails, overlapping rails).
pub fn grid_fill_exec(mesh: &mut Mesh, params: &GridFillParams) -> Vec<usize> {
    let tagged: HashSet<usize> = params.edges.iter().copied()
        .filter(|&e| e < mesh.edges.len()).collect();
    let chains = extract_chains(mesh, &tagged);
    if chains.len() != 2 { return Vec::new(); }
    let (mut chain_a, closed_a) = chains[0].clone();
    let (mut chain_b, closed_b) = chains[1].clone();
    if closed_a || closed_b { return Vec::new(); }
    if chain_a.len() < 2 || chain_b.len() < 2 { return Vec::new(); }

    // Rails: try straight pairing, then crossed (flipping chain_b).
    let rails = find_rail_path(mesh, &tagged, chain_a[0], chain_b[0])
        .zip(find_rail_path(mesh, &tagged, *chain_a.last().unwrap(),
                            *chain_b.last().unwrap()))
        .or_else(|| {
            let r = find_rail_path(mesh, &tagged, chain_a[0], *chain_b.last().unwrap())
                .zip(find_rail_path(mesh, &tagged, *chain_a.last().unwrap(), chain_b[0]));
            if r.is_some() { chain_b.reverse(); }
            r
        });
    let Some((mut rail_a, mut rail_b)) = rails else { return Vec::new() };

    // Overlapping rails (shared interior verts) are an error upstream.
    let rail_a_set: HashSet<usize> = rail_a.iter().copied().collect();
    if rail_b.iter().any(|v| rail_a_set.contains(v)
        && *v != chain_a[0] && *v != chain_b[0]
        && *v != *chain_a.last().unwrap() && *v != *chain_b.last().unwrap())
    {
        return Vec::new();
    }

    // Equalise pair lengths by expansion.
    let xtot = chain_a.len().max(chain_b.len());
    expand_chain(mesh, &mut chain_a, xtot);
    expand_chain(mesh, &mut chain_b, xtot);
    let ytot = rail_a.len().max(rail_b.len());
    expand_chain(mesh, &mut rail_a, ytot);
    expand_chain(mesh, &mut rail_b, ytot);
    if xtot < 2 || ytot < 2 { return Vec::new(); }

    // Assemble grid boundary: row 0 = chain_a, last row = chain_b,
    // column 0 = rail_a, last column = rail_b.
    let mut grid: Vec<Option<usize>> = vec![None; xtot * ytot];
    for (x, &v) in chain_a.iter().enumerate() { grid[x] = Some(v); }
    for (x, &v) in chain_b.iter().enumerate() { grid[(ytot - 1) * xtot + x] = Some(v); }
    for (y, &v) in rail_a.iter().enumerate() { grid[y * xtot] = Some(v); }
    for (y, &v) in rail_b.iter().enumerate() { grid[y * xtot + xtot - 1] = Some(v); }

    grid_fill_array(mesh, &mut grid, xtot, ytot,
                    params.mat_nr, params.use_smooth, params.use_interp_simple)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame_mesh() -> (Mesh, Vec<usize>) {
        // Rectangular frame: bottom chain (0-1-2), top chain (5-4-3)
        // selected; rails are the side edges 0-5 and 2-3 (wire).
        let mut mesh = Mesh::default();
        for co in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0],
                   [2.0, 2.0, 0.0], [1.0, 2.0, 0.0], [0.0, 2.0, 0.0]] {
            mesh.add_vert(co);
        }
        let mut tagged = Vec::new();
        for e in [[0, 1], [1, 2], [5, 4], [4, 3]] {
            mesh.edges.push(e);
            tagged.push(mesh.edges.len() - 1);
        }
        mesh.edges.push([0, 5]);
        mesh.edges.push([2, 3]);
        (mesh, tagged)
    }
    #[test]
    fn grid_fill_frame() {
        let (mut mesh, tagged) = frame_mesh();
        let out = grid_fill_exec(&mut mesh, &GridFillParams {
            edges: tagged, mat_nr: 2, use_smooth: true, use_interp_simple: true,
        });
        // xtot=3, ytot=2 => 2 quads.
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|&f| mesh.faces[f].mat_nr == 2 && mesh.faces[f].smooth));
    }
    #[test]
    fn grid_fill_with_interior() {
        // Chains of 3, rails of 3 (via mid verts) => 2x2 quads, 1 interior.
        let mut mesh = Mesh::default();
        for co in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0],
                   [2.0, 1.0, 0.0], [2.0, 2.0, 0.0], [1.0, 2.0, 0.0],
                   [0.0, 2.0, 0.0], [0.0, 1.0, 0.0]] {
            mesh.add_vert(co);
        }
        let mut tagged = Vec::new();
        for e in [[0, 1], [1, 2], [6, 5], [5, 4]] {
            mesh.edges.push(e);
            tagged.push(mesh.edges.len() - 1);
        }
        for e in [[0, 7], [7, 6], [2, 3], [3, 4]] {
            mesh.edges.push(e);
        }
        let verts_before = mesh.verts.len();
        let out = grid_fill_exec(&mut mesh, &GridFillParams {
            edges: tagged, mat_nr: 0, use_smooth: false, use_interp_simple: false,
        });
        assert_eq!(out.len(), 4);
        assert_eq!(mesh.verts.len(), verts_before + 1);
        let interior = mesh.verts[verts_before];
        assert!((interior[0] - 1.0).abs() < 0.01 && (interior[1] - 1.0).abs() < 0.01);
    }
    #[test]
    fn wrong_chain_count_errors() {
        let (mut mesh, tagged) = frame_mesh();
        let out = grid_fill_exec(&mut mesh, &GridFillParams {
            edges: tagged[..2].to_vec(), mat_nr: 0, use_smooth: false,
            use_interp_simple: true,
        });
        assert!(out.is_empty());
    }
    #[test]
    fn barycentric_weights_sum_to_one() {
        let w = barycentric_weights_tri([0.25, 0.25, 0.0],
            [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        assert!((w[0] - 0.5).abs() < 1e-6);
    }
}
