//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_space_edge_loops_evenly.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Distribute vertices evenly along edge loops: chains from tagged edges
//! (all-duplicate chains skipped), cumulative chord-length measurement,
//! uniform resampling of the chain either linearly or through a natural
//! cubic spline (cyclic for closed loops), blended by `factor`, with
//! per-axis locks; open-chain endpoints stay anchored.
//! Omissions: BMOperator slot plumbing; chain finding is a local walk
//! over tagged edges instead of `BM_mesh_edgeloops_find`.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_space_edge_loops_evenly.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 328;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

pub const INTERP_LINEAR: i32 = 0;
pub const INTERP_CUBIC: i32 = 1;
const DUPLICATE_POSITION_THRESHOLD: f32 = 1e-6;
const SPACE_EPSILON: f32 = 1e-8;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
}

#[derive(Clone, Debug, Default)]
pub struct SpaceChainData {
    pub verts: Vec<usize>,
    pub is_closed: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SpaceMeasurements {
    pub positions: Vec<[f32; 3]>,
    /// Cumulative distances; closed chains append the total length.
    pub knot_distances: Vec<f32>,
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

fn dist_sq(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum()
}

/// Walk tagged edges into chains, skipping all-duplicate-position chains.
pub fn get_space_input_chains(mesh: &Mesh, edges: &[(usize, usize)]) -> Vec<SpaceChainData> {
    let mut adj: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(a, b) in edges {
        adj.entry(a).or_default().push(b);
        adj.entry(b).or_default().push(a);
    }
    let key = |a: usize, b: usize| if a < b { (a, b) } else { (b, a) };
    let mut used: Vec<(usize, usize)> = Vec::new();
    let mut chains = Vec::new();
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
            let mut chain = vec![start, next];
            used.push(key(start, next));
            let (mut prev, mut cur) = (start, next);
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
            let all_duplicate = chain.windows(2).all(|w| {
                dist_sq(mesh.verts[w[0]], mesh.verts[w[1]])
                    <= DUPLICATE_POSITION_THRESHOLD.powi(2)
            });
            if !all_duplicate && chain.len() >= 2 {
                chains.push(SpaceChainData { verts: chain, is_closed });
            }
        }
    }
    chains
}

/// Cumulative chord lengths along the chain.
pub fn measure_chain(mesh: &Mesh, chain: &SpaceChainData) -> SpaceMeasurements {
    let positions: Vec<[f32; 3]> = chain.verts.iter().map(|&v| mesh.verts[v]).collect();
    let n = positions.len();
    let mut knot_distances = vec![0.0; n + usize::from(chain.is_closed)];
    for i in 1..n {
        knot_distances[i] = knot_distances[i - 1] + dist_sq(positions[i], positions[i - 1]).sqrt();
    }
    if chain.is_closed && n > 0 {
        knot_distances[n] = knot_distances[n - 1] + dist_sq(positions[0], positions[n - 1]).sqrt();
    }
    SpaceMeasurements { positions, knot_distances }
}

fn tridiagonal_solve(lower: &[f32], diag: &[f32], upper: &[f32], rhs: &[f32]) -> Vec<f32> {
    let n = diag.len();
    if n == 0 {
        return Vec::new();
    }
    let (mut c, mut d) = (vec![0.0; n], vec![0.0; n]);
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

fn tridiagonal_solve_cyclic(lower: &[f32], diag: &[f32], upper: &[f32], rhs: &[f32]) -> Vec<f32> {
    let n = diag.len();
    if n < 3 {
        return tridiagonal_solve(lower, diag, upper, rhs);
    }
    let (alpha, beta) = (upper[n - 1], lower[0]);
    let gamma = -diag[0];
    let mut diag2 = diag.to_vec();
    diag2[0] = diag[0] - gamma;
    diag2[n - 1] = diag[n - 1] - alpha * beta / gamma;
    let mut u = vec![0.0; n];
    u[0] = gamma;
    u[n - 1] = alpha;
    let y = tridiagonal_solve(lower, &diag2, upper, rhs);
    let z = tridiagonal_solve(lower, &diag2, upper, &u);
    let factor = (y[0] + beta * y[n - 1] / gamma) / (1.0 + z[0] + beta * z[n - 1] / gamma);
    (0..n).map(|i| y[i] - factor * z[i]).collect()
}

/// Natural cubic spline coefficients for one axis (cyclic when closed).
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
            if l > 0.0 { l } else { SPACE_EPSILON }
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
        c_vals[1..n - 1].copy_from_slice(&tridiagonal_solve(&lower, &diag, &upper, &rhs));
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

/// Segment containing `target_distance` in the knot distances.
pub fn calc_spline_segment(knot_distances: &[f32], target_distance: f32) -> usize {
    knot_distances
        .iter()
        .rposition(|&d| d <= target_distance)
        .unwrap_or(0)
        .min(knot_distances.len().saturating_sub(2))
}

/// Evaluate the per-axis cubic spline at `target_distance`.
pub fn evaluate_cubic(
    knot_distances: &[f32],
    coeffs: &[Vec<SplineCoeffs>; 3],
    target_distance: f32,
) -> [f32; 3] {
    let seg = calc_spline_segment(knot_distances, target_distance);
    std::array::from_fn(|axis| coeffs[axis][seg].eval(target_distance))
}

/// Uniform sample (segment, factor) pairs: open chains include both
/// endpoints, closed chains wrap with `n` samples over the total length.
fn sample_uniform(measure: &SpaceMeasurements, is_closed: bool) -> Vec<(usize, f32)> {
    let n = measure.positions.len();
    let total = *measure.knot_distances.last().unwrap_or(&0.0);
    let divisor = if is_closed { n } else { n.saturating_sub(1).max(1) } as f32;
    (0..n)
        .map(|i| {
            let target = total * i as f32 / divisor;
            let seg = calc_spline_segment(&measure.knot_distances, target);
            let span = measure.knot_distances[seg + 1] - measure.knot_distances[seg];
            let fac = if span > 0.0 {
                (target - measure.knot_distances[seg]) / span
            } else {
                0.0
            };
            (seg, fac.clamp(0.0, 1.0))
        })
        .collect()
}

/// `bmo_space_edge_loops_evenly_exec` equivalent over tagged `edges`.
pub fn space_edge_loops_evenly(
    mesh: &mut Mesh,
    edges: &[(usize, usize)],
    factor: f32,
    interpolation: i32,
    lock: [bool; 3],
) {
    for chain in get_space_input_chains(mesh, edges) {
        let n = chain.verts.len();
        let measure = measure_chain(mesh, &chain);
        let samples = sample_uniform(&measure, chain.is_closed);
        let coeffs: [Vec<SplineCoeffs>; 3] = if interpolation == INTERP_LINEAR {
            Default::default()
        } else {
            std::array::from_fn(|axis| {
                let coords: Vec<f32> = measure.positions.iter().map(|p| p[axis]).collect();
                calculate_splines_axis(&measure.knot_distances, &coords, chain.is_closed)
            })
        };
        for i in 0..n {
            if !chain.is_closed && (i == 0 || i == n - 1) {
                continue; // anchored endpoints
            }
            let (seg, fac) = samples[i];
            let mut new_pos = if interpolation == INTERP_LINEAR {
                let a = measure.positions[seg % n];
                let b = measure.positions[(seg + 1) % n];
                std::array::from_fn(|k| a[k] + (b[k] - a[k]) * fac)
            } else {
                let target = measure.knot_distances[seg]
                    + (measure.knot_distances[seg + 1] - measure.knot_distances[seg]) * fac;
                evaluate_cubic(&measure.knot_distances, &coeffs, target)
            };
            for axis in 0..3 {
                if lock[axis] {
                    new_pos[axis] = measure.positions[i][axis];
                }
            }
            let old = measure.positions[i];
            mesh.verts[chain.verts[i]] =
                std::array::from_fn(|k| old[k] + (new_pos[k] - old[k]) * factor);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uneven_line_becomes_even() {
        let mut mesh = Mesh {
            verts: vec![[0.0, 0.0, 0.0], [0.1, 0.0, 0.0], [3.0, 0.0, 0.0]],
            faces: Vec::new(),
        };
        space_edge_loops_evenly(&mut mesh, &[(0, 1), (1, 2)], 1.0, INTERP_LINEAR, [false; 3]);
        assert!((mesh.verts[1][0] - 1.5).abs() < 1e-6);
        assert_eq!(mesh.verts[0][0], 0.0);
        assert_eq!(mesh.verts[2][0], 3.0);
    }

    #[test]
    fn factor_and_lock() {
        let mut mesh = Mesh {
            verts: vec![[0.0, 0.0, 0.0], [0.1, 5.0, 0.0], [3.0, 0.0, 0.0]],
            faces: Vec::new(),
        };
        space_edge_loops_evenly(
            &mut mesh,
            &[(0, 1), (1, 2)],
            0.5,
            INTERP_CUBIC,
            [false, true, false],
        );
        assert_eq!(mesh.verts[1][1], 5.0); // y locked
        assert!(mesh.verts[1][0] > 0.1 && mesh.verts[1][0] < 1.5);
    }
}
