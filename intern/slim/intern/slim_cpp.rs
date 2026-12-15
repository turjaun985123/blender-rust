//! SLIM solver core (Rabinovich et al. 2016, via libigl): surface
//! gradient operators, per-face Jacobians and closest rotations,
//! energy-dependent local weights, the weighted-ARAP proxy linear
//! system, distortion energies, and the iteration loop with
//! flip-avoiding line search and global-scale-invariance correction.
//! Eigen sparse matrices become triplet lists, `JacobiSVD` becomes a
//! closed-form 2×2 SVD, and `SimplicialLDLT` becomes a dense
//! Gaussian-elimination solve of the same normal equations.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/slim.cpp";
pub const ORIGINAL_LINES: u32 = 830;
pub const STATUS: &str = "written";

type Mat2 = [[f64; 2]; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlimFailedException;
impl std::fmt::Display for SlimFailedException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Slim operation failed")
    }
}
impl std::error::Error for SlimFailedException {}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SparseMatrix {
    pub rows: usize,
    pub cols: usize,
    pub triplets: Vec<(usize, usize, f64)>,
}

impl SparseMatrix {
    fn matvec(&self, x: &[f64]) -> Vec<f64> {
        let mut out = vec![0.0; self.rows];
        for &(r, c, value) in &self.triplets {
            out[r] += value * x[c];
        }
        out
    }
    fn transposed(&self) -> SparseMatrix {
        SparseMatrix {
            rows: self.cols,
            cols: self.rows,
            triplets: self.triplets.iter().map(|&(r, c, v)| (c, r, v)).collect(),
        }
    }
    fn scale(&mut self, factor: f64) {
        for entry in self.triplets.iter_mut() {
            entry.2 *= factor;
        }
    }
    /// Rows `[start, start + count)` as a new matrix (Eigen `block`).
    fn row_block(&self, start: usize, count: usize) -> SparseMatrix {
        SparseMatrix {
            rows: count,
            cols: self.cols,
            triplets: self
                .triplets
                .iter()
                .filter(|&&(r, _, _)| r >= start && r < start + count)
                .map(|&(r, c, v)| (r - start, c, v))
                .collect(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SlimEnergy {
    Arap,
    LogArap,
    #[default]
    SymmetricDirichlet,
    Conformal,
    ExpConformal,
    ExpSymmetricDirichlet,
}

/// Solver state; see `slim_h.rs` for field documentation.
#[derive(Clone, Debug)]
pub struct SlimData {
    pub valid: bool,
    pub v: Vec<[f64; 3]>,
    pub f: Vec<[usize; 3]>,
    pub slim_energy: SlimEnergy,
    pub b: Vec<usize>,
    pub bc: Vec<[f64; 2]>,
    pub soft_const_p: f64,
    pub exp_factor: f64,
    pub mesh_improvement_3d: bool,
    pub reflection_mode: i32,
    pub skip_initialization: bool,
    pub valid_pre_initialization: bool,
    pub expected_surface_area_of_resulting_map: f64,
    pub v_o: Vec<[f64; 2]>,
    pub old_uvs: Vec<[f64; 2]>,
    pub with_weighted_parameterization: bool,
    pub weightmap: Vec<f32>,
    pub weight_per_face_map: Vec<f32>,
    pub weight_influence: f64,
    pub global_scale_invariance_factor: f64,
    pub energy: f64,
    pub m: Vec<f64>,
    pub mesh_area: f64,
    pub avg_edge_length: f64,
    pub v_num: usize,
    pub f_num: usize,
    pub proximal_p: f64,
    pub wgl_m: Vec<f64>,
    pub rhs: Vec<f64>,
    pub ri: Vec<[f64; 4]>,
    pub ji: Vec<[f64; 4]>,
    pub w_11: Vec<f64>,
    pub w_12: Vec<f64>,
    pub w_13: Vec<f64>,
    pub w_21: Vec<f64>,
    pub w_22: Vec<f64>,
    pub w_23: Vec<f64>,
    pub w_31: Vec<f64>,
    pub w_32: Vec<f64>,
    pub w_33: Vec<f64>,
    pub dx: SparseMatrix,
    pub dy: SparseMatrix,
    pub dz: SparseMatrix,
    pub f_n: usize,
    pub v_n: usize,
    pub first_solve: bool,
    pub has_pre_calc: bool,
    pub dim: usize,
}

impl Default for SlimData {
    fn default() -> Self {
        SlimData {
            valid: true,
            v: Vec::new(),
            f: Vec::new(),
            slim_energy: SlimEnergy::default(),
            b: Vec::new(),
            bc: Vec::new(),
            soft_const_p: 0.0,
            exp_factor: 0.0,
            mesh_improvement_3d: false,
            reflection_mode: 0,
            skip_initialization: false,
            valid_pre_initialization: false,
            expected_surface_area_of_resulting_map: 0.0,
            v_o: Vec::new(),
            old_uvs: Vec::new(),
            with_weighted_parameterization: false,
            weightmap: Vec::new(),
            weight_per_face_map: Vec::new(),
            weight_influence: 0.0,
            global_scale_invariance_factor: 1.0,
            energy: 0.0,
            m: Vec::new(),
            mesh_area: 0.0,
            avg_edge_length: 0.0,
            v_num: 0,
            f_num: 0,
            proximal_p: 0.0,
            wgl_m: Vec::new(),
            rhs: Vec::new(),
            ri: Vec::new(),
            ji: Vec::new(),
            w_11: Vec::new(),
            w_12: Vec::new(),
            w_13: Vec::new(),
            w_21: Vec::new(),
            w_22: Vec::new(),
            w_23: Vec::new(),
            w_31: Vec::new(),
            w_32: Vec::new(),
            w_33: Vec::new(),
            dx: SparseMatrix::default(),
            dy: SparseMatrix::default(),
            dz: SparseMatrix::default(),
            f_n: 0,
            v_n: 0,
            first_solve: false,
            has_pre_calc: false,
            dim: 0,
        }
    }
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn norm3(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// Numerical gradient operator `G` (#F·3 × #V): gradient of a
/// piecewise-linear scalar field is constant per triangle,
/// `grad = (Xj−Xi)·(Vi−Vk)⊥/2A + (Xk−Xi)·(Vj−Vi)⊥/2A` with ⊥ the
/// 90° rotation about the face normal. With `uniform`, each face is
/// replaced by an equilateral triangle of the same area. (Upstream
/// leaves the normal uninitialized in the uniform branch; here it is
/// the normalized replacement-triangle normal.)
pub fn grad(v: &[[f64; 3]], f: &[[usize; 3]], uniform: bool) -> SparseMatrix {
    let mut eperp21 = vec![[0.0; 3]; f.len()];
    let mut eperp13 = vec![[0.0; 3]; f.len()];
    for (i, &[i1, i2, i3]) in f.iter().enumerate() {
        let mut v32 = sub3(v[i3], v[i2]);
        let mut v13 = sub3(v[i1], v[i3]);
        let mut v21 = sub3(v[i2], v[i1]);
        let mut n = cross(v32, v13);
        let dbl_a = norm3(n);
        let u;
        if !uniform {
            u = [n[0] / dbl_a, n[1] / dbl_a, n[2] / dbl_a];
        } else {
            // Equilateral triangle (0,0), (h,0), (h/2, √3/2·h) with
            // h from the face area: (h²·sin60°)/2 = Area.
            let h = (dbl_a / (std::f64::consts::PI / 3.0).sin()).sqrt();
            let (p1, p2, p3) = ([0.0, 0.0, 0.0], [h, 0.0, 0.0], [h / 2.0, 3.0f64.sqrt() / 2.0 * h, 0.0]);
            v32 = sub3(p3, p2);
            v13 = sub3(p1, p3);
            v21 = sub3(p2, p1);
            n = cross(v32, v13);
            let nn = norm3(n);
            u = [n[0] / nn, n[1] / nn, n[2] / nn];
        }
        let rotate = |edge: [f64; 3]| {
            let e = cross(u, edge);
            let scale = norm3(edge) / dbl_a / norm3(e);
            [e[0] * scale, e[1] * scale, e[2] * scale]
        };
        eperp21[i] = rotate(v21);
        eperp13[i] = rotate(v13);
    }
    // Triplets in upstream order: per coordinate block, columns
    // F(:,1), F(:,0), F(:,2), F(:,0) with values eperp13, −eperp13,
    // eperp21, −eperp21 of that coordinate.
    let mut triplets = Vec::with_capacity(f.len() * 12);
    for coord in 0..3 {
        for (col, sign, eperp) in [
            (1usize, 1.0, &eperp13),
            (0, -1.0, &eperp13),
            (2, 1.0, &eperp21),
            (0, -1.0, &eperp21),
        ] {
            for (i, face) in f.iter().enumerate() {
                triplets.push((coord * f.len() + i, face[col], sign * eperp[i][coord]));
            }
        }
    }
    SparseMatrix { rows: 3 * f.len(), cols: v.len(), triplets }
}

fn mat_mul(a: &Mat2, b: &Mat2) -> Mat2 {
    let mut out = [[0.0; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j];
        }
    }
    out
}
fn transpose(m: &Mat2) -> Mat2 {
    [[m[0][0], m[1][0]], [m[0][1], m[1][1]]]
}
fn det2(m: &Mat2) -> f64 {
    m[0][0] * m[1][1] - m[0][1] * m[1][0]
}

/// Closed-form SVD `a = u · diag(sigma) · vᵀ` (descending sigma),
/// replacing Eigen `JacobiSVD` for the 2×2 Jacobians.
fn svd2(a: &Mat2) -> (Mat2, [f64; 2], Mat2) {
    let ata = [
        [
            a[0][0] * a[0][0] + a[1][0] * a[1][0],
            a[0][0] * a[0][1] + a[1][0] * a[1][1],
        ],
        [
            a[0][0] * a[0][1] + a[1][0] * a[1][1],
            a[0][1] * a[0][1] + a[1][1] * a[1][1],
        ],
    ];
    let mean = (ata[0][0] + ata[1][1]) / 2.0;
    let radius = (((ata[0][0] - ata[1][1]) / 2.0).powi(2) + ata[0][1].powi(2)).sqrt();
    let (lam1, lam2) = ((mean + radius).max(0.0), (mean - radius).max(0.0));
    let cand1 = [lam1 - ata[1][1], ata[0][1]];
    let cand2 = [ata[0][1], lam1 - ata[0][0]];
    let norm = |p: [f64; 2]| (p[0] * p[0] + p[1] * p[1]).sqrt();
    let mut v1 = if norm(cand1) >= norm(cand2) { cand1 } else { cand2 };
    if norm(v1) == 0.0 {
        v1 = if ata[0][0] >= ata[1][1] { [1.0, 0.0] } else { [0.0, 1.0] };
    }
    let n = norm(v1);
    v1 = [v1[0] / n, v1[1] / n];
    let v2 = [-v1[1], v1[0]];
    let v: Mat2 = [[v1[0], v2[0]], [v1[1], v2[1]]];
    let sigma = [lam1.sqrt(), lam2.sqrt()];
    let apply = |p: [f64; 2]| {
        [
            a[0][0] * p[0] + a[0][1] * p[1],
            a[1][0] * p[0] + a[1][1] * p[1],
        ]
    };
    let eps = 1e-14;
    let u1 = if sigma[0] > eps {
        let p = apply(v1);
        [p[0] / sigma[0], p[1] / sigma[0]]
    } else {
        [1.0, 0.0]
    };
    let u2 = if sigma[1] > eps {
        let p = apply(v2);
        [p[0] / sigma[1], p[1] / sigma[1]]
    } else {
        [-u1[1], u1[0]]
    };
    ([[u1[0], u2[0]], [u1[1], u2[1]]], sigma, v)
}

/// Polar decomposition via SVD: returns (rotation `r`, stretch `t`,
/// `u`, singular values, `v`). On reflection the last column of `v`
/// is negated so `r` is always a proper rotation.
pub fn polar_svd(a: &Mat2) -> (Mat2, Mat2, Mat2, [f64; 2], Mat2) {
    let (u, sigma, v) = svd2(a);
    let mut r = mat_mul(&u, &transpose(&v));
    let svt = mat_mul(&[[sigma[0], 0.0], [0.0, sigma[1]]], &transpose(&v));
    let t;
    if det2(&r) < 0.0 {
        let mut w = v;
        w[0][1] *= -1.0;
        w[1][1] *= -1.0;
        r = mat_mul(&u, &transpose(&w));
        t = mat_mul(&w, &svt);
    } else {
        t = mat_mul(&v, &svt);
    }
    (r, t, u, sigma, v)
}

/// Gradient operators along local basis axes `f1`/`f2`:
/// `d1 = diag(f1.x)·Gx + diag(f1.y)·Gy + diag(f1.z)·Gz`, likewise d2.
fn compute_surface_gradient_matrix(
    v: &[[f64; 3]],
    f: &[[usize; 3]],
    f1: &[[f64; 3]],
    f2: &[[f64; 3]],
) -> (SparseMatrix, SparseMatrix) {
    let g = grad(v, f, false);
    let blocks = [
        g.row_block(0, f.len()),
        g.row_block(f.len(), f.len()),
        g.row_block(2 * f.len(), f.len()),
    ];
    let combine = |basis: &[[f64; 3]]| {
        let mut triplets = Vec::new();
        for (coord, block) in blocks.iter().enumerate() {
            for &(r, c, value) in &block.triplets {
                triplets.push((r, c, basis[r][coord] * value));
            }
        }
        SparseMatrix { rows: f.len(), cols: v.len(), triplets }
    };
    (combine(f1), combine(f2))
}

fn compute_jacobians(s: &mut SlimData, uv: &[[f64; 2]]) {
    debug_assert!(s.valid);
    let u: Vec<f64> = uv.iter().map(|p| p[0]).collect();
    let v: Vec<f64> = uv.iter().map(|p| p[1]).collect();
    // Ji = [D1·u, D2·u, D1·v, D2·v] per face.
    let cols = [s.dx.matvec(&u), s.dy.matvec(&u), s.dx.matvec(&v), s.dy.matvec(&v)];
    s.ji = (0..s.f.len())
        .map(|i| [cols[0][i], cols[1][i], cols[2][i], cols[3][i]])
        .collect();
    if s.with_weighted_parameterization {
        for (i, row) in s.ji.iter_mut().enumerate() {
            let w = s.weight_per_face_map[i] as f64;
            for entry in row.iter_mut() {
                *entry *= w;
            }
        }
    }
}

/// Local step of the SLIM iteration: per face, closest rotation and
/// energy-dependent weight matrix `W = U·diag(m)·Uᵀ` from the
/// Jacobian's singular values.
fn update_weights_and_closest_rotations(s: &mut SlimData, uv: &[[f64; 2]]) {
    debug_assert!(s.valid);
    compute_jacobians(s, uv);
    let eps = 1e-8;
    let exp_f = s.exp_factor;
    for i in 0..s.ji.len() {
        let ji: Mat2 = [[s.ji[i][0], s.ji[i][1]], [s.ji[i][2], s.ji[i][3]]];
        let (mut ri, _ti, ui, sing, vi) = polar_svd(&ji);
        let (s1, s2) = (sing[0], sing[1]);
        let mut m_sing_new = [1.0, 1.0];
        match s.slim_energy {
            SlimEnergy::Arap => {}
            SlimEnergy::SymmetricDirichlet => {
                let g1 = 2.0 * (s1 - s1.powi(-3));
                let g2 = 2.0 * (s2 - s2.powi(-3));
                m_sing_new = [(g1 / (2.0 * (s1 - 1.0))).sqrt(), (g2 / (2.0 * (s2 - 1.0))).sqrt()];
            }
            SlimEnergy::LogArap => {
                let g1 = 2.0 * (s1.ln() / s1);
                let g2 = 2.0 * (s2.ln() / s2);
                m_sing_new = [(g1 / (2.0 * (s1 - 1.0))).sqrt(), (g2 / (2.0 * (s2 - 1.0))).sqrt()];
            }
            SlimEnergy::Conformal => {
                let g1 = 1.0 / (2.0 * s2) - s2 / (2.0 * s1.powi(2));
                let g2 = 1.0 / (2.0 * s1) - s1 / (2.0 * s2.powi(2));
                let geo_avg = (s1 * s2).sqrt();
                m_sing_new = [
                    (g1 / (2.0 * (s1 - geo_avg))).sqrt(),
                    (g2 / (2.0 * (s2 - geo_avg))).sqrt(),
                ];
                // Local step targets the geometric-mean scale.
                ri = mat_mul(
                    &mat_mul(&ui, &[[geo_avg, 0.0], [0.0, geo_avg]]),
                    &transpose(&vi),
                );
            }
            SlimEnergy::ExpConformal => {
                let exp_thing = (exp_f * ((s1.powi(2) + s2.powi(2)) / (2.0 * s1 * s2))).exp();
                let g1 = 2.0 * (s1 - s1.powi(-3)) * exp_thing * exp_f;
                let g2 = 2.0 * (s2 - s2.powi(-3)) * exp_thing * exp_f;
                m_sing_new = [(g1 / (2.0 * (s1 - 1.0))).sqrt(), (g2 / (2.0 * (s2 - 1.0))).sqrt()];
            }
            SlimEnergy::ExpSymmetricDirichlet => {
                let exp_thing =
                    (exp_f * (s1.powi(2) + s1.powi(-2) + s2.powi(2) + s2.powi(-2))).exp();
                let g1 = 2.0 * (s1 - s1.powi(-3)) * exp_thing * exp_f;
                let g2 = 2.0 * (s2 - s2.powi(-3)) * exp_thing * exp_f;
                m_sing_new = [(g1 / (2.0 * (s1 - 1.0))).sqrt(), (g2 / (2.0 * (s2 - 1.0))).sqrt()];
            }
        }
        if (s1 - 1.0).abs() < eps {
            m_sing_new[0] = 1.0;
        }
        if (s2 - 1.0).abs() < eps {
            m_sing_new[1] = 1.0;
        }
        let mat_w = mat_mul(
            &mat_mul(&ui, &[[m_sing_new[0], 0.0], [0.0, m_sing_new[1]]]),
            &transpose(&ui),
        );
        s.w_11[i] = mat_w[0][0];
        s.w_12[i] = mat_w[0][1];
        s.w_21[i] = mat_w[1][0];
        s.w_22[i] = mat_w[1][1];
        // Stored transposed, as upstream.
        s.ri[i] = [ri[0][0], ri[1][0], ri[0][1], ri[1][1]];
    }
}

/// Per-face orthonormal basis: `b1` along edge 0→1, `b3` the face
/// normal, `b2 = −(b1 × b3)`.
fn local_basis(
    v: &[[f64; 3]],
    f: &[[usize; 3]],
) -> (Vec<[f64; 3]>, Vec<[f64; 3]>, Vec<[f64; 3]>) {
    let mut b1 = Vec::with_capacity(f.len());
    let mut b2 = Vec::with_capacity(f.len());
    let mut b3 = Vec::with_capacity(f.len());
    for &[i0, i1, i2] in f {
        let e = sub3(v[i1], v[i0]);
        let n = norm3(e);
        let v1 = [e[0] / n, e[1] / n, e[2] / n];
        let t = sub3(v[i2], v[i0]);
        let c = cross(v1, t);
        let n = norm3(c);
        let v3 = [c[0] / n, c[1] / n, c[2] / n];
        let c = cross(v1, v3);
        let n = norm3(c);
        let v2 = [c[0] / n, c[1] / n, c[2] / n];
        b1.push(v1);
        b2.push([-v2[0], -v2[1], -v2[2]]);
        b3.push(v3);
    }
    (b1, b2, b3)
}

fn pre_calc(s: &mut SlimData) {
    debug_assert!(s.valid);
    if s.has_pre_calc {
        return;
    }
    s.v_n = s.v_num;
    s.f_n = s.f_num;
    s.dim = 2;
    let (f1, f2, _f3) = local_basis(&s.v, &s.f);
    let (dx, dy) = compute_surface_gradient_matrix(&s.v, &s.f, &f1, &f2);
    s.dx = dx;
    s.dy = dy;
    s.w_11 = vec![0.0; s.f_n];
    s.w_12 = vec![0.0; s.f_n];
    s.w_21 = vec![0.0; s.f_n];
    s.w_22 = vec![0.0; s.f_n];
    s.ri = vec![[0.0; 4]; s.f_n];
    s.ji = vec![[0.0; 4]; s.f_n];
    s.rhs = vec![0.0; s.dim * s.v_num];
    // Flattened weight matrix: dim·dim copies of the area vector.
    s.wgl_m = (0..s.dim * s.dim).flat_map(|_| s.m.iter().copied()).collect();
    s.first_solve = true;
    s.has_pre_calc = true;
}

/// System matrix `A` (4#F × 2#V) of the weighted proxy, formula (35)
/// of the paper: blocks `W11·Dx, W12·Dx; W11·Dy, W12·Dy; W21·Dx,
/// W22·Dx; W21·Dy, W22·Dy`, each entry also scaled by the per-face
/// parameterization weight.
fn build_a(s: &SlimData) -> SparseMatrix {
    debug_assert!(s.valid);
    let mut triplets = Vec::new();
    for &(r, c, val) in &s.dx.triplets {
        let weight = s.weight_per_face_map[r] as f64;
        triplets.push((r, c, weight * val * s.w_11[r]));
        triplets.push((r, s.v_n + c, weight * val * s.w_12[r]));
        triplets.push((2 * s.f_n + r, c, weight * val * s.w_21[r]));
        triplets.push((2 * s.f_n + r, s.v_n + c, weight * val * s.w_22[r]));
    }
    for &(r, c, val) in &s.dy.triplets {
        let weight = s.weight_per_face_map[r] as f64;
        triplets.push((s.f_n + r, c, weight * val * s.w_11[r]));
        triplets.push((s.f_n + r, s.v_n + c, weight * val * s.w_12[r]));
        triplets.push((3 * s.f_n + r, c, weight * val * s.w_21[r]));
        triplets.push((3 * s.f_n + r, s.v_n + c, weight * val * s.w_22[r]));
    }
    SparseMatrix { rows: 4 * s.f_n, cols: 2 * s.v_n, triplets }
}

fn build_rhs(s: &mut SlimData, at: &SparseMatrix) {
    debug_assert!(s.valid);
    // b = [W11·R11 + W12·R21; W11·R12 + W12·R22;
    //      W21·R11 + W22·R21; W21·R12 + W22·R22]  (formula (36))
    let mut f_rhs = vec![0.0; 4 * s.f_n];
    for i in 0..s.f_n {
        f_rhs[i] = s.w_11[i] * s.ri[i][0] + s.w_12[i] * s.ri[i][1];
        f_rhs[s.f_n + i] = s.w_11[i] * s.ri[i][2] + s.w_12[i] * s.ri[i][3];
        f_rhs[2 * s.f_n + i] = s.w_21[i] * s.ri[i][0] + s.w_22[i] * s.ri[i][1];
        f_rhs[3 * s.f_n + i] = s.w_21[i] * s.ri[i][2] + s.w_22[i] * s.ri[i][3];
    }
    let weighted: Vec<f64> = f_rhs.iter().zip(&s.wgl_m).map(|(a, w)| a * w).collect();
    let mut rhs = at.matvec(&weighted);
    // Proximal term pulls towards the current UVs.
    for d in 0..s.dim {
        for j in 0..s.v_n {
            rhs[s.v_n * d + j] += s.proximal_p * s.v_o[j][d];
        }
    }
    s.rhs = rhs;
}

fn add_soft_constraints(s: &mut SlimData, l: &mut [Vec<f64>]) {
    debug_assert!(s.valid);
    for d in 0..s.dim {
        for (i, &v_idx) in s.b.iter().enumerate() {
            s.rhs[d * s.v_num + v_idx] += s.soft_const_p * s.bc[i][d];
            l[d * s.v_num + v_idx][d * s.v_num + v_idx] += s.soft_const_p;
        }
    }
}

/// Normal equations `L = Aᵀ·diag(WGL_M)·A + proximal_p·I` (dense)
/// plus soft pin constraints; also fills `s.rhs`.
fn build_linear_system(s: &mut SlimData) -> Vec<Vec<f64>> {
    debug_assert!(s.valid);
    let a = build_a(s);
    let at = a.transposed();
    let n = 2 * s.v_n;
    let mut l = vec![vec![0.0; n]; n];
    // Accumulate per row of A: L += wgl[row] · a_row ⊗ a_row.
    let mut by_row: Vec<Vec<(usize, f64)>> = vec![Vec::new(); a.rows];
    for &(r, c, value) in &a.triplets {
        by_row[r].push((c, value));
    }
    for (r, entries) in by_row.iter().enumerate() {
        for &(ci, vi) in entries {
            for &(cj, vj) in entries {
                l[ci][cj] += s.wgl_m[r] * vi * vj;
            }
        }
    }
    for i in 0..n {
        l[i][i] += s.proximal_p;
    }
    build_rhs(s, &at);
    add_soft_constraints(s, &mut l);
    l
}

fn compute_energy_with_jacobians(
    s: &SlimData,
    ji: &[[f64; 4]],
    areas: &[f64],
    singular_values: &mut [f64],
    gather_singular_values: bool,
) -> f64 {
    debug_assert!(s.valid);
    let mut energy = 0.0;
    for i in 0..s.f_n {
        let mat: Mat2 = [[ji[i][0], ji[i][1]], [ji[i][2], ji[i][3]]];
        let (_, _, _, sing, _) = polar_svd(&mat);
        let (s1, s2) = (sing[0], sing[1]);
        energy += areas[i]
            * match s.slim_energy {
                SlimEnergy::Arap => (s1 - 1.0).powi(2) + (s2 - 1.0).powi(2),
                SlimEnergy::SymmetricDirichlet => {
                    if gather_singular_values {
                        singular_values[i] = s1;
                        singular_values[i + s.f.len()] = s2;
                    }
                    s1.powi(2) + s1.powi(-2) + s2.powi(2) + s2.powi(-2)
                }
                SlimEnergy::ExpSymmetricDirichlet => {
                    (s.exp_factor * (s1.powi(2) + s1.powi(-2) + s2.powi(2) + s2.powi(-2))).exp()
                }
                SlimEnergy::LogArap => s1.ln().powi(2) + s2.ln().powi(2),
                SlimEnergy::Conformal => (s1.powi(2) + s2.powi(2)) / (2.0 * s1 * s2),
                SlimEnergy::ExpConformal => {
                    (s.exp_factor * ((s1.powi(2) + s2.powi(2)) / (2.0 * s1 * s2))).exp()
                }
            };
    }
    energy
}

fn compute_soft_const_energy(s: &SlimData, v_o: &[[f64; 2]]) -> f64 {
    debug_assert!(s.valid);
    s.b.iter()
        .enumerate()
        .map(|(i, &idx)| {
            let d = [s.bc[i][0] - v_o[idx][0], s.bc[i][1] - v_o[idx][1]];
            s.soft_const_p * (d[0] * d[0] + d[1] * d[1])
        })
        .sum()
}

fn compute_energy(
    s: &mut SlimData,
    v_new: &[[f64; 2]],
    singular_values: &mut [f64],
    gather_singular_values: bool,
) -> f64 {
    debug_assert!(s.valid);
    compute_jacobians(s, v_new);
    let ji = s.ji.clone();
    let areas = s.m.clone();
    compute_energy_with_jacobians(s, &ji, &areas, singular_values, gather_singular_values)
        + compute_soft_const_energy(s, v_new)
}

/// Fills `data` from the mesh, initial UVs and pins, precomputes
/// gradient operators and the initial energy per unit area.
pub fn slim_precompute(
    v: Vec<[f64; 3]>,
    f: Vec<[usize; 3]>,
    v_init: Vec<[f64; 2]>,
    data: &mut SlimData,
    slim_energy: SlimEnergy,
    b: Vec<usize>,
    bc: Vec<[f64; 2]>,
    soft_p: f64,
) {
    debug_assert!(data.valid);
    data.v_num = v.len();
    data.f_num = f.len();
    data.v = v;
    data.f = f;
    data.v_o = v_init;
    data.slim_energy = slim_energy;
    data.b = b;
    data.bc = bc;
    data.soft_const_p = soft_p;
    data.proximal_p = 0.0001;
    // Per-face areas (doublearea / 2).
    data.m = data
        .f
        .iter()
        .map(|&[i0, i1, i2]| {
            norm3(cross(sub3(data.v[i1], data.v[i0]), sub3(data.v[i2], data.v[i0]))) / 2.0
        })
        .collect();
    data.mesh_area = data.m.iter().sum();
    data.mesh_improvement_3d = false;
    data.exp_factor = 1.0;
    pre_calc(data);
    let v_o = data.v_o.clone();
    data.energy = compute_energy(data, &v_o, &mut [], false) / data.mesh_area;
}

/// Optimal global rescale factor for symmetric Dirichlet energy:
/// with `a = Σ area·σ²` and `b = Σ area/σ²` over both singular
/// values, energy under scaling by x is `a·x² + b/x²`, minimized at
/// `x = (b/a)^¼`; returns `1/x` (the gradient operators are divided
/// by it, which scales the map by x).
pub fn compute_global_scale_invariance_factor(singular_values: &[f64], areas: &[f64]) -> f64 {
    let n_faces = singular_values.len() / 2;
    let (mut a, mut b) = (0.0, 0.0);
    for i in 0..singular_values.len() {
        let area = areas[i % n_faces];
        a += area * singular_values[i].powi(2);
        b += area / singular_values[i].powi(2);
    }
    let x = (b / a).sqrt().sqrt();
    1.0 / x
}

/// Dense Gaussian elimination with partial pivoting (stand-in for
/// Eigen `SimplicialLDLT` on the same system).
fn solve_dense(a: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n = b.len();
    let mut m: Vec<Vec<f64>> = a
        .iter()
        .zip(b)
        .map(|(row, &rhs)| row.iter().copied().chain([rhs]).collect())
        .collect();
    for col in 0..n {
        let pivot = (col..n)
            .max_by(|&r1, &r2| m[r1][col].abs().total_cmp(&m[r2][col].abs()))
            .unwrap_or(col);
        m.swap(col, pivot);
        let diag = m[col][col];
        for row in col + 1..n {
            let factor = m[row][col] / diag;
            if factor != 0.0 {
                for k in col..=n {
                    m[row][k] -= factor * m[col][k];
                }
            }
        }
    }
    let mut x = vec![0.0; n];
    for row in (0..n).rev() {
        let rest: f64 = (row + 1..n).map(|k| m[row][k] * x[k]).sum();
        x[row] = (m[row][n] - rest) / m[row][row];
    }
    x
}

fn solve_weighted_arap(s: &mut SlimData, uv: &mut [[f64; 2]]) -> Result<(), SlimFailedException> {
    debug_assert!(s.valid);
    let l = build_linear_system(s);
    let uc = solve_dense(&l, &s.rhs);
    if uc.iter().any(|value| !value.is_finite()) {
        return Err(SlimFailedException);
    }
    for d in 0..s.dim {
        for j in 0..s.v_n {
            uv[j][d] = uc[d * s.v_n + j];
        }
    }
    Ok(())
}

// Flip-avoiding line search helpers (see flip_avoiding_line_search.cpp).
fn get_smallest_pos_quad_zero(a: f64, b: f64, c: f64) -> Result<f64, SlimFailedException> {
    let (mut t1, mut t2);
    if a != 0.0 {
        let delta_in = b * b - 4.0 * a * c;
        if delta_in < 0.0 {
            return Ok(f64::INFINITY);
        }
        let delta = delta_in.sqrt();
        t1 = (-b + delta) / (2.0 * a);
        t2 = (-b - delta) / (2.0 * a);
    } else {
        t1 = -b / c;
        t2 = t1;
    }
    if !t1.is_finite() || !t2.is_finite() {
        return Err(SlimFailedException);
    }
    if t2 > t1 {
        std::mem::swap(&mut t1, &mut t2);
    }
    if t1 == t2 || t1 <= 0.0 {
        return Ok(f64::INFINITY);
    }
    Ok(if t2 > 0.0 { t2 } else { t1 })
}

fn compute_max_step_from_singularities(
    uv: &[[f64; 2]],
    f: &[[usize; 3]],
    d: &[[f64; 2]],
) -> Result<f64, SlimFailedException> {
    let mut max_step = f64::INFINITY;
    for &[v1, v2, v3] in f {
        let (u, w) = ([uv[v1], uv[v2], uv[v3]], [d[v1], d[v2], d[v3]]);
        let a = w[0][0] * w[1][1] - w[0][1] * w[1][0] - w[0][0] * w[2][1] + w[0][1] * w[2][0]
            + w[1][0] * w[2][1] - w[1][1] * w[2][0];
        let b = u[0][0] * w[1][1] - u[0][1] * w[1][0] - u[1][0] * w[0][1] + u[1][1] * w[0][0]
            - u[0][0] * w[2][1] + u[0][1] * w[2][0] + u[2][0] * w[0][1] - u[2][1] * w[0][0]
            + u[1][0] * w[2][1] - u[1][1] * w[2][0] - u[2][0] * w[1][1] + u[2][1] * w[1][0];
        let c = u[0][0] * u[1][1] - u[0][1] * u[1][0] - u[0][0] * u[2][1] + u[0][1] * u[2][0]
            + u[1][0] * u[2][1] - u[1][1] * u[2][0];
        max_step = max_step.min(get_smallest_pos_quad_zero(a, b, c)?);
    }
    Ok(max_step)
}

/// Runs `iter_num` SLIM iterations: local step (weights/rotations),
/// global weighted-ARAP solve, flip-avoiding line search; with pins
/// present, also the global-scale-invariance correction of the
/// gradient operators each iteration. Returns the resulting UVs.
pub fn slim_solve(data: &mut SlimData, iter_num: i32) -> Result<Vec<[f64; 2]>, SlimFailedException> {
    debug_assert!(data.valid);
    let are_pins_present = !data.b.is_empty();
    let mut singular_values: Vec<f64> = Vec::new();
    if are_pins_present {
        singular_values = vec![0.0; data.f.len() * 2];
        let v_o = data.v_o.clone();
        data.energy = compute_energy(data, &v_o, &mut singular_values, true) / data.mesh_area;
    }
    for _ in 0..iter_num {
        let mut dest_res = data.v_o.clone();
        update_weights_and_closest_rotations(data, &dest_res.clone());
        solve_weighted_arap(data, &mut dest_res)?;

        // Flip-avoiding line search from current UVs towards dest.
        let cur = data.v_o.clone();
        let d: Vec<[f64; 2]> = dest_res
            .iter()
            .zip(&cur)
            .map(|(dst, c)| [dst[0] - c[0], dst[1] - c[1]])
            .collect();
        let min_step = compute_max_step_from_singularities(&cur, &data.f, &d)?;
        let mut step_size = 1.0f64.min(min_step * 0.8);
        let old_energy = data.energy * data.mesh_area;
        let mut new_energy = old_energy;
        let mut accepted = cur.clone();
        for _ in 0..12 {
            if new_energy < old_energy {
                break;
            }
            let candidate: Vec<[f64; 2]> = cur
                .iter()
                .zip(&d)
                .map(|(p, dir)| [p[0] + step_size * dir[0], p[1] + step_size * dir[1]])
                .collect();
            let cur_e = if are_pins_present {
                compute_energy(data, &candidate, &mut singular_values, true)
            } else {
                compute_energy(data, &candidate, &mut [], false)
            };
            if cur_e >= old_energy {
                step_size /= 2.0;
            } else {
                accepted = candidate;
                new_energy = cur_e;
            }
        }
        data.v_o = accepted;
        data.energy = new_energy / data.mesh_area;

        if are_pins_present {
            data.global_scale_invariance_factor =
                compute_global_scale_invariance_factor(&singular_values, &data.m);
            let factor = data.global_scale_invariance_factor;
            data.dx.scale(1.0 / factor);
            data.dy.scale(1.0 / factor);
            let v_o = data.v_o.clone();
            data.energy =
                compute_energy(data, &v_o, &mut singular_values, true) / data.mesh_area;
        }
    }
    Ok(data.v_o.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn polar_svd_of_rotation() {
        let theta = 0.7f64;
        let r = [[theta.cos(), -theta.sin()], [theta.sin(), theta.cos()]];
        let (rot, _t, _u, sing, _v) = polar_svd(&r);
        assert!((sing[0] - 1.0).abs() < 1e-12 && (sing[1] - 1.0).abs() < 1e-12);
        for i in 0..2 {
            for j in 0..2 {
                assert!((rot[i][j] - r[i][j]).abs() < 1e-12);
            }
        }
    }
    #[test]
    fn global_scale_factor() {
        // sigma = 2,2 on unit area: optimal x = 0.5, factor 1/x = 2.
        assert_eq!(compute_global_scale_invariance_factor(&[2.0, 2.0], &[1.0]), 2.0);
        assert_eq!(compute_global_scale_invariance_factor(&[1.0, 1.0], &[3.0]), 1.0);
    }
    #[test]
    fn identity_map_is_fixed_point() {
        let mut data = SlimData::default();
        data.weight_per_face_map = vec![1.0];
        slim_precompute(
            vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            vec![[0, 1, 2]],
            vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
            &mut data,
            SlimEnergy::SymmetricDirichlet,
            Vec::new(),
            Vec::new(),
            0.0,
        );
        // Singular values 1,1: energy/area = 1+1+1+1 = 4.
        assert!((data.energy - 4.0).abs() < 1e-9, "energy {}", data.energy);
        let uv = slim_solve(&mut data, 3).unwrap();
        for (got, want) in uv.iter().zip([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]) {
            assert!((got[0] - want[0]).abs() < 1e-6 && (got[1] - want[1]).abs() < 1e-6);
        }
    }
    #[test]
    fn stretched_map_energy_decreases() {
        // Two triangles forming a square, UVs stretched 2x in u.
        let mut data = SlimData::default();
        data.weight_per_face_map = vec![1.0, 1.0];
        slim_precompute(
            vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            vec![[0, 1, 2], [0, 2, 3]],
            vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]],
            &mut data,
            SlimEnergy::SymmetricDirichlet,
            Vec::new(),
            Vec::new(),
            0.0,
        );
        let before = data.energy;
        slim_solve(&mut data, 5).unwrap();
        assert!(data.energy < before, "{} !< {}", data.energy, before);
        assert!(data.energy >= 4.0 - 1e-9);
    }
}
