//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_relax_edge_loops.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Relax vertices along edge loops: chains are found from tagged edges,
//! split into two phases (even knots/odd points, then swapped; closed
//! loops get the upstream extended-index treatment), each phase fits a
//! natural cubic spline (cyclic for closed loops) through its knots
//! parameterised by cumulative chord length, samples it at the points'
//! distances (or knot midpoints with even spacing), and moves each point
//! halfway toward the sample. Linear interpolation is the alternative.
//! Omissions: BMOperator slot plumbing; chain finding is a local walk
//! over tagged edges instead of `BM_mesh_edgeloops_find`.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_relax_edge_loops.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 401;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

pub const INTERP_LINEAR: i32 = 0;
pub const INTERP_CUBIC: i32 = 1;
const RELAX_EPSILON: f32 = 1e-8;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
}

#[derive(Clone, Debug, Default)]
pub struct RelaxPhase {
    pub knot_indices: Vec<usize>,
    pub point_indices: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct RelaxChainData {
    pub verts: Vec<usize>,
    pub is_closed: bool,
    pub phases: Vec<RelaxPhase>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SplineCoeffs {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub x: f32,
}

impl SplineCoeffs {
    fn eval(&self, t: f32) -> f32 {
        let dt = t - self.x;
        self.a + dt * (self.b + dt * (self.c + dt * self.d))
    }
}

/// Thomas algorithm for a tridiagonal system (lower/diag/upper/rhs).
fn tridiagonal_solve(lower: &[f32], diag: &[f32], upper: &[f32], rhs: &[f32]) -> Vec<f32> {
    let n = diag.len();
    if n == 0 {
        return Vec::new();
    }
    let mut c = vec![0.0; n];
    let mut d = vec![0.0; n];
    let mut denom = diag[0];
    c[0] = if n > 1 { upper[0] / denom } else { 0.0 };
    d[0] = rhs[0] / denom;
    for i in 1..n {
        denom = diag[i] - lower[i] * c[i - 1];
        c[i] = if i + 1 < n { upper[i] / denom } else { 0.0 };
        d[i] = (rhs[i] - lower[i] * d[i - 1]) / denom;
    }
    let mut x = vec![0.0; n];
    x[n - 1] = d[n - 1];
    for i in (0..n - 1).rev() {
        x[i] = d[i] - c[i] * x[i + 1];
    }
    x
}

/// Cyclic tridiagonal solve via Sherman-Morrison (upstream
/// `BLI_tridiagonal_solve_cyclic`): corner entries are lower[0] (top
/// right) and upper[n-1] (bottom left) in this file's convention.
fn tridiagonal_solve_cyclic(lower: &[f32], diag: &[f32], upper: &[f32], rhs: &[f32]) -> Vec<f32> {
    let n = diag.len();
    if n < 3 {
        return tridiagonal_solve(lower, diag, upper, rhs);
    }
    let (alpha, beta) = (upper[n - 1], lower[0]); // bottom-left, top-right
    let gamma = -diag[0];
    let mut diag2 = diag.to_vec();
    diag2[0] = diag[0] - gamma;
    diag2[n - 1] = diag[n - 1] - alpha * beta / gamma;
    let mut u = vec![0.0; n];
    u[0] = gamma;
    u[n - 1] = alpha;
    let y = tridiagonal_solve(lower, &diag2, upper, rhs);
    let z = tridiagonal_solve(lower, &diag2, upper, &u);
    let vy = y[0] + beta * y[n - 1] / gamma;
    let vz = z[0] + beta * z[n - 1] / gamma;
    let factor = vy / (1.0 + vz);
    (0..n).map(|i| y[i] - factor * z[i]).collect()
}

/// Natural cubic spline coefficients for one axis. `distances` has one
/// more entry than `coords` when closed (total length appended) or the
/// same count when open, matching upstream call sites.
pub fn calculate_splines_axis(
    distances: &[f32],
    coords: &[f32],
    is_closed: bool,
) -> Vec<SplineCoeffs> {
    let n = coords.len();
    if n < 2 {
        return Vec::new();
    }
    let segments = if is_closed { n } else { n - 1 };
    let seg_len: Vec<f32> = (0..segments)
        .map(|i| {
            let l = distances[i + 1] - distances[i];
            if l > 0.0 { l } else { RELAX_EPSILON }
        })
        .collect();
    let mut c_vals = vec![0.0; n];
    if is_closed {
        let (mut lower, mut diag, mut upper, mut rhs) =
            (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        for i in 0..n {
            let prev = (i + n - 1) % n;
            let next = (i + 1) % n;
            lower[i] = seg_len[prev];
            diag[i] = 2.0 * (seg_len[prev] + seg_len[i]);
            upper[i] = seg_len[i];
            rhs[i] = 3.0
                * ((coords[next] - coords[i]) / seg_len[i]
                    - (coords[i] - coords[prev]) / seg_len[prev]);
        }
        c_vals = tridiagonal_solve_cyclic(&lower, &diag, &upper, &rhs);
    } else if n > 2 {
        let interior = n - 2;
        let (mut lower, mut diag, mut upper, mut rhs) = (
            vec![0.0; interior],
            vec![0.0; interior],
            vec![0.0; interior],
            vec![0.0; interior],
        );
        for i in 0..interior {
            lower[i] = seg_len[i];
            diag[i] = 2.0 * (seg_len[i] + seg_len[i + 1]);
            upper[i] = seg_len[i + 1];
            rhs[i] = 3.0
                * ((coords[i + 2] - coords[i + 1]) / seg_len[i + 1]
                    - (coords[i + 1] - coords[i]) / seg_len[i]);
        }
        let solved = tridiagonal_solve(&lower, &diag, &upper, &rhs);
        c_vals[1..n - 1].copy_from_slice(&solved);
    }
    (0..segments)
        .map(|i| {
            let next = if is_closed { (i + 1) % n } else { i + 1 };
            SplineCoeffs {
                a: coords[i],
                b: (coords[next] - coords[i]) / seg_len[i]
                    - seg_len[i] * (c_vals[next] + 2.0 * c_vals[i]) / 3.0,
                c: c_vals[i],
                d: (c_vals[next] - c_vals[i]) / (3.0 * seg_len[i]),
                x: distances[i],
            }
        })
        .collect()
}

/// Two alternating knot/point phases; closed loops use upstream's
/// extended index list so odd counts still alternate around the seam.
pub fn build_relax_phases(verts_num: usize, is_closed: bool) -> Vec<RelaxPhase> {
    let mut phases = Vec::new();
    if !is_closed {
        for phase_index in 0..2 {
            let mut phase = RelaxPhase::default();
            for i in 0..verts_num {
                if i % 2 == phase_index {
                    phase.knot_indices.push(i);
                } else if i > 0 && i < verts_num - 1 {
                    phase.point_indices.push(i);
                }
            }
            phases.push(phase);
        }
        return phases;
    }
    let mut vert_indices: Vec<usize> = (0..verts_num).collect();
    for j in 0..2 {
        let extend = if verts_num % 2 == 1 { j == 1 } else { j == 0 };
        let knot_start = if !extend && j == 1 { 1 } else { 0 };
        let point_start = if !extend && j == 1 { 2 } else { 1 };
        if extend {
            let (last, first) = (*vert_indices.last().unwrap(), vert_indices[0]);
            vert_indices.insert(0, last);
            vert_indices.push(first);
        }
        let mut phase = RelaxPhase::default();
        let mut i = knot_start;
        while i < vert_indices.len() {
            phase.knot_indices.push(vert_indices[i]);
            i += 2;
        }
        let mut i = point_start;
        while i < vert_indices.len() {
            let val = vert_indices[i];
            if phase.point_indices.first() != Some(&val) {
                phase.point_indices.push(val);
            }
            i += 2;
        }
        if phase.knot_indices.first() != phase.knot_indices.last() {
            let first = phase.knot_indices[0];
            phase.knot_indices.push(first);
        }
        if !phase.point_indices.is_empty() {
            phases.push(phase);
        }
    }
    phases
}

/// Walk tagged edges into chains (junctions split chains, as upstream
/// `use_vert_junction`). Chains shorter than 3 verts are dropped.
pub fn get_relax_input_chains(edges: &[(usize, usize)]) -> Vec<RelaxChainData> {
    let mut adj: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(a, b) in edges {
        adj.entry(a).or_default().push(b);
        adj.entry(b).or_default().push(a);
    }
    let mut used: Vec<(usize, usize)> = Vec::new();
    let key = |a: usize, b: usize| if a < b { (a, b) } else { (b, a) };
    let mut chains = Vec::new();
    // Start at endpoints/junctions first, then closed loops.
    let mut starts: Vec<usize> =
        adj.iter().filter(|(_, ns)| ns.len() != 2).map(|(&v, _)| v).collect();
    starts.extend(adj.keys().copied());
    for start in starts {
        loop {
            let Some(&next) = adj
                .get(&start)
                .and_then(|ns| ns.iter().find(|&&n| !used.contains(&key(start, n))))
            else {
                break;
            };
            let mut chain = vec![start];
            let (mut prev, mut cur) = (start, next);
            used.push(key(prev, cur));
            chain.push(cur);
            let mut is_closed = false;
            loop {
                if cur == start {
                    is_closed = true;
                    chain.pop();
                    break;
                }
                let neighbours = adj.get(&cur).cloned().unwrap_or_default();
                if neighbours.len() != 2 {
                    break;
                }
                let Some(&nxt) =
                    neighbours.iter().find(|&&n| n != prev && !used.contains(&key(cur, n)))
                else {
                    break;
                };
                used.push(key(cur, nxt));
                prev = cur;
                cur = nxt;
                chain.push(cur);
            }
            if chain.len() >= 3 {
                chains.push(RelaxChainData { verts: chain, is_closed, phases: Vec::new() });
            }
        }
    }
    chains
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt()
}

/// Knot/point cumulative distances along the interleaved phase sequence.
fn calculate_phase_distances(
    positions: &[[f32; 3]],
    phase: &RelaxPhase,
    regular: bool,
) -> (Vec<f32>, Vec<f32>) {
    let total = phase.knot_indices.len() + phase.point_indices.len();
    let mut seq: Vec<[f32; 3]> = Vec::with_capacity(total);
    for i in 0..total {
        let idx = if i % 2 == 0 {
            phase.knot_indices[i / 2]
        } else if i == total - 1 {
            *phase.knot_indices.last().unwrap()
        } else {
            phase.point_indices[i / 2]
        };
        seq.push(positions[idx]);
    }
    let mut cumulative = vec![0.0; total];
    for i in 1..total {
        cumulative[i] = cumulative[i - 1] + dist(seq[i], seq[i - 1]);
    }
    let (mut knot_distances, mut point_distances) = (Vec::new(), Vec::new());
    for i in 0..total {
        if i % 2 == 0 || i == total - 1 {
            knot_distances.push(cumulative[i]);
        } else {
            point_distances.push(cumulative[i]);
        }
    }
    if regular {
        point_distances = (0..phase.point_indices.len())
            .map(|p| (knot_distances[p] + knot_distances[p + 1]) / 2.0)
            .collect();
    }
    (knot_distances, point_distances)
}

fn execute_relax_phase(
    positions: &[[f32; 3]],
    phase: &RelaxPhase,
    is_closed: bool,
    interpolation: i32,
    regular: bool,
    out: &mut [[f32; 3]],
) {
    if phase.point_indices.is_empty() {
        return;
    }
    let (knot_distances, point_distances) =
        calculate_phase_distances(positions, phase, regular);
    // Segment + factor for each point distance within knot distances.
    let sample = |t: f32| -> (usize, f32) {
        let seg = knot_distances
            .iter()
            .rposition(|&d| d <= t)
            .unwrap_or(0)
            .min(knot_distances.len() - 2);
        let span = knot_distances[seg + 1] - knot_distances[seg];
        (seg, if span > 0.0 { (t - knot_distances[seg]) / span } else { 0.0 })
    };
    let knot_positions: Vec<[f32; 3]> =
        phase.knot_indices.iter().map(|&i| positions[i]).collect();
    let coeffs: [Vec<SplineCoeffs>; 3] = if interpolation == INTERP_LINEAR {
        Default::default()
    } else {
        let coords_num = if is_closed {
            phase.knot_indices.len() - 1
        } else {
            phase.knot_indices.len()
        };
        std::array::from_fn(|axis| {
            let coords: Vec<f32> =
                knot_positions[..coords_num].iter().map(|p| p[axis]).collect();
            calculate_splines_axis(&knot_distances, &coords, is_closed)
        })
    };
    for (pi, &v_index) in phase.point_indices.iter().enumerate() {
        let t = point_distances[pi];
        let sampled = if interpolation == INTERP_LINEAR {
            let (seg, fac) = sample(t);
            let (a, b) = (knot_positions[seg], knot_positions[seg + 1]);
            std::array::from_fn(|k| a[k] + (b[k] - a[k]) * fac)
        } else {
            let (seg, _) = sample(t);
            std::array::from_fn(|axis| coeffs[axis][seg].eval(t))
        };
        let cur = positions[v_index];
        out[v_index] = std::array::from_fn(|k| (cur[k] + sampled[k]) / 2.0);
    }
}

/// `bmo_relax_edge_loops_exec` equivalent over tagged `edges`.
pub fn relax_edge_loops(
    mesh: &mut Mesh,
    edges: &[(usize, usize)],
    iterations: i32,
    interpolation: i32,
    even_spacing: bool,
) {
    let mut chains = get_relax_input_chains(edges);
    for chain in &mut chains {
        chain.phases = build_relax_phases(chain.verts.len(), chain.is_closed);
    }
    for chain in &chains {
        let mut positions: Vec<[f32; 3]> = chain.verts.iter().map(|&v| mesh.verts[v]).collect();
        for _ in 0..iterations.max(0) {
            let mut new_positions = positions.clone();
            for phase in &chain.phases {
                execute_relax_phase(
                    &positions,
                    phase,
                    chain.is_closed,
                    interpolation,
                    even_spacing,
                    &mut new_positions,
                );
            }
            for phase in &chain.phases {
                for &v_index in &phase.point_indices {
                    positions[v_index] = new_positions[v_index];
                }
            }
        }
        for (i, &v) in chain.verts.iter().enumerate() {
            mesh.verts[v] = positions[i];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spike_relaxes_toward_line() {
        let mut mesh = Mesh {
            verts: vec![
                [0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [2.0, 0.0, 0.0],
                [3.0, 1.0, 0.0], [4.0, 0.0, 0.0],
            ],
            faces: Vec::new(),
        };
        let edges = [(0, 1), (1, 2), (2, 3), (3, 4)];
        relax_edge_loops(&mut mesh, &edges, 3, INTERP_CUBIC, false);
        assert!(mesh.verts[1][1] < 1.0 && mesh.verts[1][1] > 0.0);
        // Endpoints never move in an open chain.
        assert_eq!(mesh.verts[0], [0.0, 0.0, 0.0]);
        assert_eq!(mesh.verts[4], [4.0, 0.0, 0.0]);
    }

    #[test]
    fn closed_loop_chain_detected() {
        let chains = get_relax_input_chains(&[(0, 1), (1, 2), (2, 3), (3, 0)]);
        assert_eq!(chains.len(), 1);
        assert!(chains[0].is_closed);
        assert_eq!(chains[0].verts.len(), 4);
    }

    #[test]
    fn spline_interpolates_knots() {
        let distances = [0.0, 1.0, 2.0, 3.0];
        let coords = [0.0, 1.0, 0.0, 1.0];
        let coeffs = calculate_splines_axis(&distances, &coords, false);
        for (i, &c) in coords.iter().enumerate().take(3) {
            assert!((coeffs[i].eval(distances[i]) - c).abs() < 1e-6);
        }
    }
}
