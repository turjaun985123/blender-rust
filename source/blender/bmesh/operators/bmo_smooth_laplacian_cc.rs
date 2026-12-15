// Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_smooth_laplacian.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Cotangent-weighted Laplacian smoothing as a linear system: boundary
// edges get inverse-length weights, selected faces contribute cotangent
// weights per loop corner, ring areas and per-vertex weight sums are
// accumulated, the diagonal encodes lambda (interior) or lambda_border
// (boundary), and the solution is validated against edge-length change
// limits (1.8x / 0.15x) before being applied, with optional volume
// preservation by uniform rescale. Eigen's least-squares solver is
// replaced by dense Gaussian elimination over the unlocked (selected)
// vertices; locked vertices keep their positions as Dirichlet data
// folded into the right-hand side.
// Omissions: BMOperator slot plumbing, Eigen sparse solver.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_smooth_laplacian.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 492;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub const MAX_EDGE_PERCENTAGE: f32 = 1.8;
pub const MIN_EDGE_PERCENTAGE: f32 = 0.15;
pub const MIN_AREA: f32 = 0.00001;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
    pub selected_faces: Vec<bool>,
    pub selected_edges: Vec<bool>,
}

impl Mesh {
    pub fn edges(&self) -> Vec<(usize, usize)> {
        let mut out: Vec<(usize, usize)> = Vec::new();
        for face in &self.faces {
            for i in 0..face.len() {
                let e = (face[i], face[(i + 1) % face.len()]);
                let key = if e.0 < e.1 { e } else { (e.1, e.0) };
                if !out.contains(&key) {
                    out.push(key);
                }
            }
        }
        out
    }
    fn edge_face_count(&self, e: (usize, usize)) -> usize {
        self.faces
            .iter()
            .filter(|f| {
                (0..f.len()).any(|i| {
                    let fe = (f[i], f[(i + 1) % f.len()]);
                    fe == e || fe == (e.1, e.0)
                })
            })
            .count()
    }
    pub fn is_boundary_edge(&self, e: (usize, usize)) -> bool {
        self.edge_face_count(e) == 1
    }
    /// Signed volume via divergence theorem over fan-triangulated faces.
    pub fn calc_volume(&self) -> f32 {
        let mut volume = 0.0;
        for face in &self.faces {
            for i in 1..face.len().saturating_sub(1) {
                let (a, b, c) =
                    (self.verts[face[0]], self.verts[face[i]], self.verts[face[i + 1]]);
                volume += dot(a, cross(b, c)) / 6.0;
            }
        }
        volume
    }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}
fn area_tri(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
    len(cross(sub(b, a), sub(c, a))) / 2.0
}
/// Cotangent of the angle at `a` in triangle (a, b, c), upstream
/// `cotangent_tri_weight_v3` convention (dot / |cross|).
fn cotangent_tri_weight(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
    let (u, v) = (sub(b, a), sub(c, a));
    let cr = len(cross(u, v));
    if cr == 0.0 { 0.0 } else { dot(u, v) / cr }
}

/// `BLaplacianSystem` equivalent (owned vectors instead of raw arrays).
#[derive(Clone, Debug, Default)]
pub struct LaplacianSystem {
    pub eweights: Vec<f32>,
    pub fweights: Vec<[f32; 3]>,
    pub ring_areas: Vec<f32>,
    pub vlengths: Vec<f32>,
    pub vweights: Vec<f32>,
    pub zerola: Vec<bool>,
    pub min_area: f32,
}

impl LaplacianSystem {
    pub fn new(num_edges: usize, num_loops: usize, num_verts: usize) -> Self {
        Self {
            eweights: vec![0.0; num_edges],
            fweights: vec![[0.0; 3]; num_loops],
            ring_areas: vec![0.0; num_verts],
            vlengths: vec![0.0; num_verts],
            vweights: vec![0.0; num_verts],
            zerola: vec![false; num_verts],
            min_area: MIN_AREA,
        }
    }
}

/// Boundary vertex: incident boundary edge, or incident unselected face.
pub fn vert_is_boundary(mesh: &Mesh, v: usize) -> bool {
    if mesh.edges().iter().any(|&e| (e.0 == v || e.1 == v) && mesh.is_boundary_edge(e)) {
        return true;
    }
    mesh.faces.iter().enumerate().any(|(fi, f)| {
        f.contains(&v) && !mesh.selected_faces.get(fi).copied().unwrap_or(false)
    })
}

/// `init_laplacian_matrix`: boundary edge weights + face cotangents.
fn init_laplacian_matrix(mesh: &Mesh, sys: &mut LaplacianSystem) {
    for (i, &e) in mesh.edges().iter().enumerate() {
        let selected = mesh.selected_edges.get(i).copied().unwrap_or(false);
        if selected || !mesh.is_boundary_edge(e) {
            continue;
        }
        let w = len(sub(mesh.verts[e.0], mesh.verts[e.1]));
        if w > sys.min_area {
            let inv = 1.0 / w;
            sys.eweights[i] = inv;
            sys.vlengths[e.0] += inv;
            sys.vlengths[e.1] += inv;
        } else {
            sys.zerola[e.0] = true;
            sys.zerola[e.1] = true;
        }
    }
    let mut loop_index = 0usize;
    for (fi, face) in mesh.faces.iter().enumerate() {
        if !mesh.selected_faces.get(fi).copied().unwrap_or(false) {
            loop_index += face.len();
            continue;
        }
        for i in 0..face.len() {
            let (prev, curr, next) = (
                face[(i + face.len() - 1) % face.len()],
                face[i],
                face[(i + 1) % face.len()],
            );
            let (co_prev, co_curr, co_next) =
                (mesh.verts[prev], mesh.verts[curr], mesh.verts[next]);
            let areaf = area_tri(co_prev, co_curr, co_next);
            if areaf < sys.min_area {
                sys.zerola[curr] = true;
            }
            sys.ring_areas[prev] += areaf;
            sys.ring_areas[curr] += areaf;
            sys.ring_areas[next] += areaf;
            let w1 = cotangent_tri_weight(co_curr, co_next, co_prev) / 2.0;
            let w2 = cotangent_tri_weight(co_next, co_prev, co_curr) / 2.0;
            let w3 = cotangent_tri_weight(co_prev, co_curr, co_next) / 2.0;
            sys.fweights[loop_index][0] += w1;
            sys.fweights[loop_index][1] += w2;
            sys.fweights[loop_index][2] += w3;
            sys.vweights[prev] += w1 + w2;
            sys.vweights[curr] += w2 + w3;
            sys.vweights[next] += w1 + w3;
            loop_index += 1;
        }
    }
}

/// Dense Gaussian elimination with partial pivoting, multiple RHS.
fn solve_dense(matrix: &mut [Vec<f32>], rhs: &mut [Vec<f32>]) -> Option<Vec<Vec<f32>>> {
    let n = matrix.len();
    if n == 0 {
        return Some(Vec::new());
    }
    let nrhs = rhs[0].len();
    for col in 0..n {
        let pivot = (col..n).max_by(|&a, &b| {
            matrix[a][col].abs().partial_cmp(&matrix[b][col].abs()).unwrap()
        })?;
        if matrix[pivot][col].abs() < 1e-12 {
            return None;
        }
        matrix.swap(col, pivot);
        rhs.swap(col, pivot);
        let div = matrix[col][col];
        for row in 0..n {
            if row != col && matrix[row][col] != 0.0 {
                let factor = matrix[row][col] / div;
                for k in col..n {
                    matrix[row][k] -= factor * matrix[col][k];
                }
                for k in 0..nrhs {
                    rhs[row][k] -= factor * rhs[col][k];
                }
            }
        }
    }
    Some(
        (0..n)
            .map(|i| (0..nrhs).map(|k| rhs[i][k] / matrix[i][i]).collect())
            .collect(),
    )
}

#[derive(Clone, Copy, Debug)]
pub struct SmoothLaplacianParams {
    pub lambda_factor: f32,
    pub lambda_border: f32,
    pub use_axis: [bool; 3],
    pub preserve_volume: bool,
}

/// `bmo_smooth_laplacian_vert_exec` equivalent over selected `verts`.
/// Returns false when there are no faces or the solve fails.
pub fn smooth_laplacian_vert(
    mesh: &mut Mesh,
    verts: &[usize],
    params: &SmoothLaplacianParams,
) -> bool {
    if mesh.faces.is_empty() {
        return false;
    }
    let edges = mesh.edges();
    let num_loops: usize = mesh.faces.iter().map(|f| f.len()).sum();
    let mut sys = LaplacianSystem::new(edges.len(), num_loops, mesh.verts.len());
    init_laplacian_matrix(mesh, &mut sys);

    // Unknowns: selected verts; others locked at current positions.
    let unknowns: Vec<usize> = verts.iter().copied().filter(|&v| v < mesh.verts.len()).collect();
    let index_of = |v: usize| unknowns.iter().position(|&u| u == v);
    let n = unknowns.len();
    let mut matrix = vec![vec![0.0f32; n]; n];
    let mut rhs: Vec<Vec<f32>> =
        unknowns.iter().map(|&v| mesh.verts[v].to_vec()).collect();

    // Per-vertex weight rescaling + diagonal (upstream exec loop).
    for &v in &unknowns {
        let i = index_of(v).unwrap();
        if !sys.zerola[v] && sys.ring_areas[v] != 0.0 {
            let w = sys.vweights[v] * sys.ring_areas[v];
            sys.vweights[v] = if w == 0.0 { 0.0 } else { -params.lambda_factor / (4.0 * w) };
            let wl = sys.vlengths[v];
            sys.vlengths[v] = if wl == 0.0 { 0.0 } else { -params.lambda_border * 2.0 / wl };
            matrix[i][i] += if !vert_is_boundary(mesh, v) {
                1.0 + params.lambda_factor / (4.0 * sys.ring_areas[v])
            } else {
                1.0 + params.lambda_border * 2.0
            };
        } else {
            matrix[i][i] += 1.0;
        }
    }

    // fill_laplacian_matrix: off-diagonal cotangent terms.
    let mut add_term = |matrix: &mut Vec<Vec<f32>>,
                        rhs: &mut Vec<Vec<f32>>,
                        row_v: usize,
                        col_v: usize,
                        value: f32| {
        if let Some(r) = index_of(row_v) {
            if let Some(c) = index_of(col_v) {
                matrix[r][c] += value;
            } else {
                // Locked column: fold into RHS.
                for k in 0..3 {
                    rhs[r][k] -= value * mesh.verts[col_v][k];
                }
            }
        }
    };
    let mut loop_index = 0usize;
    for (fi, face) in mesh.faces.iter().enumerate() {
        if !mesh.selected_faces.get(fi).copied().unwrap_or(false) {
            loop_index += face.len();
            continue;
        }
        for i in 0..face.len() {
            let (prev, curr, next) = (
                face[(i + face.len() - 1) % face.len()],
                face[i],
                face[(i + 1) % face.len()],
            );
            let ok = |v: usize| !sys.zerola[v] && !vert_is_boundary(mesh, v);
            let fw = sys.fweights[loop_index];
            if ok(prev) {
                add_term(&mut matrix, &mut rhs, prev, curr, fw[1] * sys.vweights[prev]);
                add_term(&mut matrix, &mut rhs, prev, next, fw[0] * sys.vweights[prev]);
            }
            if ok(curr) {
                add_term(&mut matrix, &mut rhs, curr, next, fw[2] * sys.vweights[curr]);
                add_term(&mut matrix, &mut rhs, curr, prev, fw[1] * sys.vweights[curr]);
            }
            if ok(next) {
                add_term(&mut matrix, &mut rhs, next, curr, fw[2] * sys.vweights[next]);
                add_term(&mut matrix, &mut rhs, next, prev, fw[0] * sys.vweights[next]);
            }
            loop_index += 1;
        }
    }
    for (i, &e) in edges.iter().enumerate() {
        let selected = mesh.selected_edges.get(i).copied().unwrap_or(false);
        if selected || !mesh.is_boundary_edge(e) {
            continue;
        }
        if !sys.zerola[e.0] && !sys.zerola[e.1] {
            add_term(&mut matrix, &mut rhs, e.0, e.1, sys.eweights[i] * sys.vlengths[e.0]);
            add_term(&mut matrix, &mut rhs, e.1, e.0, sys.eweights[i] * sys.vlengths[e.1]);
        }
    }

    let Some(solution) = solve_dense(&mut matrix, &mut rhs) else {
        return false;
    };
    // validate_solution: reject verts on edges that stretch/shrink too far.
    let solved_pos = |v: usize| -> [f32; 3] {
        match index_of(v) {
            Some(i) => [solution[i][0], solution[i][1], solution[i][2]],
            None => mesh.verts[v],
        }
    };
    for &e in &edges {
        let leni = len(sub(mesh.verts[e.0], mesh.verts[e.1]));
        let lene = len(sub(solved_pos(e.0), solved_pos(e.1)));
        if lene > leni * MAX_EDGE_PERCENTAGE || lene < leni * MIN_EDGE_PERCENTAGE {
            sys.zerola[e.0] = true;
            sys.zerola[e.1] = true;
        }
    }
    // Materialise solved positions before writing back: `solved_pos`
    // borrows `mesh` immutably, the write-back borrows it mutably.
    let solved: Vec<[f32; 3]> = unknowns.iter().map(|&v| solved_pos(v)).collect();
    let volume_ini = if params.preserve_volume { mesh.calc_volume() } else { 0.0 };
    for (&v, &pos) in unknowns.iter().zip(&solved) {
        if !sys.zerola[v] {
            for k in 0..3 {
                if params.use_axis[k] {
                    mesh.verts[v][k] = pos[k];
                }
            }
        }
    }
    if params.preserve_volume {
        let volume_end = mesh.calc_volume();
        if volume_end != 0.0 {
            let beta = (volume_ini / volume_end).powf(1.0 / 3.0);
            for &v in &unknowns {
                for k in 0..3 {
                    if params.use_axis[k] {
                        mesh.verts[v][k] *= beta;
                    }
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid_with_spike() -> Mesh {
        let mut verts = Vec::new();
        for y in 0..3 {
            for x in 0..3 {
                verts.push([x as f32, y as f32, if x == 1 && y == 1 { 1.0 } else { 0.0 }]);
            }
        }
        Mesh {
            verts,
            faces: vec![
                vec![0, 1, 4, 3],
                vec![1, 2, 5, 4],
                vec![3, 4, 7, 6],
                vec![4, 5, 8, 7],
            ],
            selected_faces: vec![true; 4],
            selected_edges: Vec::new(),
        }
    }

    #[test]
    fn spike_smooths_down() {
        let mut mesh = grid_with_spike();
        let params = SmoothLaplacianParams {
            lambda_factor: 0.5,
            lambda_border: 0.5,
            use_axis: [true; 3],
            preserve_volume: false,
        };
        assert!(smooth_laplacian_vert(&mut mesh, &[4], &params));
        assert!(mesh.verts[4][2] < 1.0 && mesh.verts[4][2] > 0.0);
    }

    #[test]
    fn no_faces_no_op() {
        let mut mesh = Mesh::default();
        let params = SmoothLaplacianParams {
            lambda_factor: 1.0,
            lambda_border: 1.0,
            use_axis: [true; 3],
            preserve_volume: false,
        };
        assert!(!smooth_laplacian_vert(&mut mesh, &[], &params));
    }
}
