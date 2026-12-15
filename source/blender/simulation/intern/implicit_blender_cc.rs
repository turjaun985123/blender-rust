//! Rust port of upstream Blender file
//! `source/blender/simulation/intern/implicit_blender.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial: preconditioned
//! CG variant (dead code upstream, call commented out) and debug matrix
//! printing omitted (written, unverified; no build run).
//!
//! Blender's own implicit mass-spring backend (Baraff & Witkin, "Large
//! Steps in Cloth Simulation"): forces and their Jacobians `dFdX/dFdV`
//! accumulate into symmetric sparse matrices of 3x3 blocks (one diagonal
//! block per vertex, one off-diagonal block per spring), then
//! `A = M - dt*dFdV - dt^2*dFdX`, `B = dt*F + dt^2*dFdX*V` and a
//! constraint-filtered conjugate gradient solves `A dV = B`.
//! Positions/velocities live in per-vertex root frames (hair roots);
//! the public accessors transform to/from world space.
//! Original algorithm reimplemented; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/simulation/intern/implicit_blender.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2345;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: preconditioned CG variant (dead code upstream) and debug matrix printing omitted";

pub type Vec3 = [f32; 3];
const ZERO3: Vec3 = [0.0; 3];
const ALMOST_ZERO: f32 = 1e-6;

// ---------- small vector/matrix algebra (row-major Mat3) ----------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub m: [[f32; 3]; 3], // m[row][col]
}

impl Mat3 {
    pub const ZERO: Self = Self { m: [[0.0; 3]; 3] };
    pub const IDENTITY: Self =
        Self { m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] };
    pub fn diag(s: f32) -> Self {
        Self::IDENTITY.scaled(s)
    }
    /// From Blender `float[3][3]` layout (columns are basis vectors).
    pub fn from_blender(v: &[[f32; 3]; 3]) -> Self {
        let mut m = [[0.0; 3]; 3];
        for c in 0..3 {
            for r in 0..3 {
                m[r][c] = v[c][r];
            }
        }
        Self { m }
    }
    pub fn transpose(&self) -> Self {
        let mut m = [[0.0; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] = self.m[c][r];
            }
        }
        Self { m }
    }
    pub fn scaled(&self, s: f32) -> Self {
        let mut m = self.m;
        for row in &mut m {
            for v in row.iter_mut() {
                *v *= s;
            }
        }
        Self { m }
    }
    pub fn mul_vec(&self, v: Vec3) -> Vec3 {
        let mut out = ZERO3;
        for r in 0..3 {
            out[r] = self.m[r].iter().zip(v).map(|(a, b)| a * b).sum();
        }
        out
    }
    pub fn mul_transposed_vec(&self, v: Vec3) -> Vec3 {
        self.transpose().mul_vec(v)
    }
    pub fn mul_mat(&self, o: &Self) -> Self {
        let mut m = [[0.0; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] = (0..3).map(|k| self.m[r][k] * o.m[k][c]).sum();
            }
        }
        Self { m }
    }
    pub fn determinant(&self) -> f32 {
        let m = &self.m;
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    }
    /// Inverse via adjugate; zero matrix when singular (upstream divides
    /// by the determinant unchecked).
    pub fn inverse(&self) -> Self {
        let det = self.determinant();
        if det == 0.0 {
            return Self::ZERO;
        }
        let m = &self.m;
        let mut inv = [[0.0; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                let (r1, r2) = ((r + 1) % 3, (r + 2) % 3);
                let (c1, c2) = ((c + 1) % 3, (c + 2) % 3);
                inv[c][r] = (m[r1][c1] * m[r2][c2] - m[r1][c2] * m[r2][c1]) / det;
            }
        }
        Self { m: inv }
    }
    /// Outer product `a b^T`.
    pub fn outer(a: Vec3, b: Vec3) -> Self {
        let mut m = [[0.0; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] = a[r] * b[c];
            }
        }
        Self { m }
    }
    /// Skew matrix `[v]x` such that `[v]x u = v x u` (`cross_v3_identity`).
    pub fn cross_identity(v: Vec3) -> Self {
        Self { m: [[0.0, -v[2], v[1]], [v[2], 0.0, -v[0]], [-v[1], v[0], 0.0]] }
    }
}
impl std::ops::Add for Mat3 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        let mut m = self.m;
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] += rhs.m[r][c];
            }
        }
        Self { m }
    }
}
impl std::ops::Sub for Mat3 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        self + rhs.scaled(-1.0)
    }
}
impl std::ops::AddAssign for Mat3 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}
impl std::ops::SubAssign for Mat3 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

fn vadd(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn vsub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn vscale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn vmadd(a: Vec3, b: Vec3, s: f32) -> Vec3 {
    vadd(a, vscale(b, s))
}
fn vdot(a: Vec3, b: Vec3) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
fn vcross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn vlen(a: Vec3) -> f32 {
    vdot(a, a).sqrt()
}
/// Normalize in place, returning the original length (0 leaves zeroes).
fn vnormalize(a: &mut Vec3) -> f32 {
    let len = vlen(*a);
    if len > 0.0 {
        *a = vscale(*a, 1.0 / len);
    } else {
        *a = ZERO3;
    }
    len
}

// ---------- long vectors (`lfVector` arrays) ----------

pub type LfVector = Vec<Vec3>;

pub fn lf_dot(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| vdot(*x, *y)).sum()
}
pub fn lf_add_scaled(a: &[Vec3], sa: f32, b: &[Vec3], sb: f32) -> LfVector {
    a.iter()
        .zip(b)
        .map(|(x, y)| vadd(vscale(*x, sa), vscale(*y, sb)))
        .collect()
}

// ---------- symmetric block-sparse matrix (`fmatrix3x3` array) ----------

/// One off-diagonal 3x3 block; the matrix is symmetric, so a block at
/// (r, c) also contributes its transpose at (c, r) when multiplying.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub r: usize,
    pub c: usize,
    pub m: Mat3,
}

#[derive(Clone, Debug)]
pub struct BlockMatrix {
    pub diag: Vec<Mat3>,
    pub off: Vec<Block>,
}

impl BlockMatrix {
    pub fn new(numverts: usize, numsprings: usize) -> Self {
        Self {
            diag: vec![Mat3::ZERO; numverts],
            off: Vec::with_capacity(numsprings),
        }
    }
    pub fn numverts(&self) -> usize {
        self.diag.len()
    }
    /// Append a zero off-diagonal block, returning its index.
    pub fn add_block(&mut self, r: usize, c: usize) -> usize {
        self.off.push(Block { r, c, m: Mat3::ZERO });
        self.off.len() - 1
    }
    pub fn zero_all(&mut self) {
        for d in &mut self.diag {
            *d = Mat3::ZERO;
        }
        self.off.clear();
    }
    /// Symmetric multiply `to = self * v` (`mul_bfmatrix_lfvector`).
    pub fn mul_vec(&self, v: &[Vec3]) -> LfVector {
        let mut to: LfVector =
            self.diag.iter().zip(v).map(|(d, x)| d.mul_vec(*x)).collect();
        for b in &self.off {
            to[b.r] = vadd(to[b.r], b.m.mul_vec(v[b.c]));
            to[b.c] = vadd(to[b.c], b.m.mul_transposed_vec(v[b.r]));
        }
        to
    }
}

/// `A -= a_s * B + b_s * C` block-wise (`subadd_bfmatrixS_bfmatrixS`);
/// all three matrices share the same block layout.
fn subadd_scaled(a: &mut BlockMatrix, b: &BlockMatrix, a_s: f32, c: &BlockMatrix, b_s: f32) {
    for i in 0..a.diag.len() {
        a.diag[i] -= b.diag[i].scaled(a_s) + c.diag[i].scaled(b_s);
    }
    for i in 0..a.off.len() {
        a.off[i].m -= b.off[i].m.scaled(a_s) + c.off[i].m.scaled(b_s);
    }
}

// ---------- solver state ----------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImplicitSolverResult {
    pub status: u32,
    pub iterations: i32,
    pub error: f32,
}
pub const SIM_SOLVER_SUCCESS: u32 = 1 << 0;
pub const SIM_SOLVER_NO_CONVERGENCE: u32 = 1 << 2;

pub struct ImplicitData {
    numverts: usize,
    numsprings: usize,
    tfm: Vec<Mat3>, // root-frame transform per vertex
    mass: BlockMatrix,
    force: LfVector,
    dfdv: BlockMatrix,
    dfdx: BlockMatrix,
    x: LfVector,
    x_new: LfVector,
    v: LfVector,
    v_new: LfVector,
    z: LfVector,      // target velocity in constrained directions
    s: Vec<Mat3>,      // constraint filter (diagonal blocks)
}

impl ImplicitData {
    /// `SIM_mass_spring_solver_create`. Root transforms start as identity
    /// (upstream zeroes them and relies on set-positions to fill them).
    pub fn create(numverts: usize, numsprings: usize) -> Self {
        Self {
            numverts,
            numsprings,
            tfm: vec![Mat3::IDENTITY; numverts],
            mass: BlockMatrix::new(numverts, numsprings),
            force: vec![ZERO3; numverts],
            dfdv: BlockMatrix::new(numverts, numsprings),
            dfdx: BlockMatrix::new(numverts, numsprings),
            x: vec![ZERO3; numverts],
            x_new: vec![ZERO3; numverts],
            v: vec![ZERO3; numverts],
            v_new: vec![ZERO3; numverts],
            z: vec![ZERO3; numverts],
            s: vec![Mat3::IDENTITY; numverts],
        }
    }
    pub fn numvert(&self) -> usize {
        self.numverts
    }

    fn world_to_root_v3(&self, index: usize, v: Vec3) -> Vec3 {
        self.tfm[index].mul_transposed_vec(v)
    }
    fn root_to_world_v3(&self, index: usize, v: Vec3) -> Vec3 {
        self.tfm[index].mul_vec(v)
    }
    fn world_to_root_m3(&self, index: usize, m: &Mat3) -> Mat3 {
        self.tfm[index].transpose().mul_mat(m)
    }

    // ---- state accessors ----
    pub fn set_vertex_mass(&mut self, index: usize, mass: f32) {
        self.mass.diag[index] = Mat3::diag(mass);
    }
    pub fn set_rest_transform(&mut self, index: usize, tfm: &[[f32; 3]; 3]) {
        self.tfm[index] = Mat3::from_blender(tfm);
    }
    pub fn set_motion_state(&mut self, index: usize, x: Vec3, v: Vec3) {
        self.x[index] = self.world_to_root_v3(index, x);
        self.v[index] = self.world_to_root_v3(index, v);
    }
    pub fn set_position(&mut self, index: usize, x: Vec3) {
        self.x[index] = self.world_to_root_v3(index, x);
    }
    pub fn set_velocity(&mut self, index: usize, v: Vec3) {
        self.v[index] = self.world_to_root_v3(index, v);
    }
    pub fn position(&self, index: usize) -> Vec3 {
        self.root_to_world_v3(index, self.x[index])
    }
    pub fn velocity(&self, index: usize) -> Vec3 {
        self.root_to_world_v3(index, self.v[index])
    }
    pub fn new_position(&self, index: usize) -> Vec3 {
        self.root_to_world_v3(index, self.x_new[index])
    }
    pub fn set_new_position(&mut self, index: usize, x: Vec3) {
        self.x_new[index] = self.world_to_root_v3(index, x);
    }
    pub fn new_velocity(&self, index: usize) -> Vec3 {
        self.root_to_world_v3(index, self.v_new[index])
    }
    pub fn set_new_velocity(&mut self, index: usize, v: Vec3) {
        self.v_new[index] = self.world_to_root_v3(index, v);
    }

    // ---- constraints (filter matrix S, target z) ----
    pub fn clear_constraints(&mut self) {
        for i in 0..self.numverts {
            self.s[i] = Mat3::IDENTITY;
            self.z[i] = ZERO3;
        }
    }
    pub fn add_constraint_ndof0(&mut self, index: usize, dv: Vec3) {
        self.s[index] = Mat3::ZERO;
        self.z[index] = self.world_to_root_v3(index, dv);
    }
    pub fn add_constraint_ndof1(&mut self, index: usize, c1: Vec3, c2: Vec3, dv: Vec3) {
        let p = self.world_to_root_v3(index, c1);
        let q = self.world_to_root_v3(index, c2);
        self.s[index] = Mat3::IDENTITY - Mat3::outer(p, p) - Mat3::outer(q, q);
        self.z[index] = vadd(self.z[index], self.world_to_root_v3(index, dv));
    }
    pub fn add_constraint_ndof2(&mut self, index: usize, c1: Vec3, dv: Vec3) {
        let p = self.world_to_root_v3(index, c1);
        self.s[index] = Mat3::IDENTITY - Mat3::outer(p, p);
        self.z[index] = vadd(self.z[index], self.world_to_root_v3(index, dv));
    }

    fn filter(&self, vec: &mut [Vec3]) {
        for i in 0..self.numverts {
            vec[i] = self.s[i].mul_vec(vec[i]);
        }
    }

    // ---- stepping ----
    /// Constraint-filtered CG for `A dV = B` (`cg_filtered`): at most 100
    /// iterations, relative tolerance 0.01, initial guess `z`.
    fn cg_filtered(
        &self,
        a: &BlockMatrix,
        b: &[Vec3],
        result: &mut ImplicitSolverResult,
    ) -> LfVector {
        const LOOP_LIMIT: usize = 100;
        const EPSILON: f32 = 0.01;

        let mut dv = self.z.clone();
        let mut fb = b.to_vec();
        self.filter(&mut fb);
        let bnorm2 = lf_dot(&fb, &fb);
        let delta_target = EPSILON * EPSILON * bnorm2;

        let adv = a.mul_vec(&dv);
        let mut r: LfVector = b.iter().zip(&adv).map(|(bi, ai)| vsub(*bi, *ai)).collect();
        self.filter(&mut r);
        let mut c = r.clone();
        self.filter(&mut c);
        let mut delta_new = lf_dot(&r, &c);

        let mut count = 0usize;
        while delta_new > delta_target && count < LOOP_LIMIT {
            let mut q = a.mul_vec(&c);
            self.filter(&mut q);
            let alpha = delta_new / lf_dot(&c, &q);
            for i in 0..self.numverts {
                dv[i] = vmadd(dv[i], c[i], alpha);
                r[i] = vmadd(r[i], q[i], -alpha);
            }
            let delta_old = delta_new;
            delta_new = lf_dot(&r, &r);
            let beta = delta_new / delta_old;
            for i in 0..self.numverts {
                c[i] = vmadd(r[i], c[i], beta);
            }
            self.filter(&mut c);
            count += 1;
        }
        result.status =
            if count < LOOP_LIMIT { SIM_SOLVER_SUCCESS } else { SIM_SOLVER_NO_CONVERGENCE };
        result.iterations = count as i32;
        result.error = if bnorm2 > 0.0 { (delta_new / bnorm2).sqrt() } else { 0.0 };
        dv
    }

    pub fn solve_velocities(&mut self, dt: f32, result: &mut ImplicitSolverResult) -> bool {
        // A = M - dt*dFdV - dt^2*dFdX ; B = dt*F + dt^2*dFdX*V
        let mut a = self.mass.clone();
        // Off-diagonal layout comes from the Jacobians (springs added
        // this step); mass has none.
        a.off = self.dfdx.off.iter().map(|b| Block { m: Mat3::ZERO, ..*b }).collect();
        subadd_scaled(&mut a, &self.dfdv, dt, &self.dfdx, dt * dt);
        let dfdx_v = self.dfdx.mul_vec(&self.v);
        let b = lf_add_scaled(&self.force, dt, &dfdx_v, dt * dt);
        let dv = self.cg_filtered(&a, &b, result);
        self.v_new = self.v.iter().zip(&dv).map(|(v, d)| vadd(*v, *d)).collect();
        result.status == SIM_SOLVER_SUCCESS
    }

    pub fn solve_positions(&mut self, dt: f32) -> bool {
        self.x_new =
            self.x.iter().zip(&self.v_new).map(|(x, v)| vmadd(*x, *v, dt)).collect();
        true
    }

    pub fn apply_result(&mut self) {
        self.x = self.x_new.clone();
        self.v = self.v_new.clone();
    }

    // ---- forces ----
    pub fn clear_forces(&mut self) {
        self.force.iter_mut().for_each(|f| *f = ZERO3);
        self.dfdx.zero_all();
        self.dfdv.zero_all();
    }

    /// Fictitious forces of the moving root frame: Euler, Coriolis and
    /// centrifugal terms plus their Jacobians.
    pub fn force_reference_frame(
        &mut self,
        index: usize,
        acceleration: Vec3,
        omega: Vec3,
        domega_dt: Vec3,
        mass: f32,
    ) {
        let acc = self.world_to_root_v3(index, acceleration);
        let w = self.world_to_root_v3(index, omega);
        let dwdt = self.world_to_root_v3(index, domega_dt);
        let (x, v) = (self.x[index], self.v[index]);

        let euler = vcross(dwdt, x);
        let coriolis = vscale(vcross(w, v), 2.0);
        let centrifugal = vcross(w, vcross(w, x));
        let f = vscale(vsub(vsub(vsub(acc, euler), coriolis), centrifugal), mass);

        let deuler = Mat3::cross_identity(dwdt);
        let dcoriolis = Mat3::cross_identity(w).scaled(2.0);
        let dcentrifugal = Mat3::cross_identity(w).mul_mat(&Mat3::cross_identity(w));
        let dfdx = (deuler + dcentrifugal).scaled(-mass);
        let dfdv = dcoriolis.scaled(-mass);

        self.force[index] = vadd(self.force[index], f);
        self.dfdx.diag[index] += dfdx;
        self.dfdv.diag[index] += dfdv;
    }

    pub fn force_gravity(&mut self, index: usize, mass: f32, g: Vec3) {
        let f = vscale(self.world_to_root_v3(index, g), mass);
        self.force[index] = vadd(self.force[index], f);
    }

    pub fn force_drag(&mut self, drag: f32) {
        for i in 0..self.numverts {
            self.force[i] = vmadd(self.force[i], self.v[i], -drag);
            self.dfdv.diag[i] += Mat3::diag(-drag);
        }
    }

    pub fn force_extern(&mut self, i: usize, f: Vec3, dfdx: &Mat3, dfdv: &Mat3) {
        self.force[i] = vadd(self.force[i], self.world_to_root_v3(i, f));
        self.dfdx.diag[i] += self.world_to_root_m3(i, dfdx);
        self.dfdv.diag[i] += self.world_to_root_m3(i, dfdv);
    }

    /// Face normal (unit) and area of a triangle in root space.
    fn tri_normal_area(&self, v1: usize, v2: usize, v3: usize) -> (Vec3, f32) {
        let n1 = vsub(self.x[v1], self.x[v2]);
        let n2 = vsub(self.x[v2], self.x[v3]);
        let mut nor = vcross(n1, n2);
        let area = vnormalize(&mut nor) / 2.0;
        (nor, area)
    }

    pub fn tri_area(&self, v1: usize, v2: usize, v3: usize) -> f32 {
        self.tri_normal_area(v1, v2, v3).1
    }

    /// Signed tetrahedron volume x6 (origin + triangle).
    pub fn tri_tetra_volume_signed_6x(&self, v1: usize, v2: usize, v3: usize) -> f32 {
        vdot(self.x[v1], vcross(self.x[v2], self.x[v3]))
    }

    /// Shared face-pressure distribution: per-corner pressures `p` give
    /// vertex forces `(sum(p) + p_i) * area / 12` along the normal,
    /// scaled by `scale` and corner `weights`.
    fn apply_face_pressure(
        &mut self,
        vs: [usize; 3],
        nor: Vec3,
        area: f32,
        scale: f32,
        p: [f32; 3],
        common: f32,
        weights: [f32; 3],
    ) {
        let factor = scale * area / 3.0;
        let f = [p[0] * factor / 4.0, p[1] * factor / 4.0, p[2] * factor / 4.0];
        let base = common * factor + f[0] + f[1] + f[2];
        for i in 0..3 {
            self.force[vs[i]] = vmadd(self.force[vs[i]], nor, (base + f[i]) * weights[i]);
        }
    }

    pub fn force_face_wind(&mut self, v1: usize, v2: usize, v3: usize, winvec: &[Vec3]) {
        const EFFECTOR_SCALE: f32 = 0.02;
        let vs = [v1, v2, v3];
        let (nor, area) = self.tri_normal_area(v1, v2, v3);
        let mut p = [0.0; 3];
        for i in 0..3 {
            p[i] = vdot(self.world_to_root_v3(vs[i], winvec[vs[i]]), nor);
        }
        self.apply_face_pressure(vs, nor, area, EFFECTOR_SCALE, p, 0.0, [1.0; 3]);
    }

    pub fn force_face_extern(&mut self, v1: usize, v2: usize, v3: usize, forcevec: &[Vec3]) {
        const EFFECTOR_SCALE: f32 = 0.02;
        let vs = [v1, v2, v3];
        let (_nor, area) = self.tri_normal_area(v1, v2, v3);
        let factor = EFFECTOR_SCALE * area / 3.0;
        let mut f = [ZERO3; 3];
        let mut base = ZERO3;
        for i in 0..3 {
            f[i] = vscale(self.world_to_root_v3(vs[i], forcevec[vs[i]]), factor / 4.0);
            base = vadd(base, f[i]);
        }
        for i in 0..3 {
            self.force[vs[i]] = vadd(self.force[vs[i]], vadd(f[i], base));
        }
    }

    pub fn force_pressure(
        &mut self,
        v1: usize,
        v2: usize,
        v3: usize,
        common_pressure: f32,
        vertex_pressure: Option<&[f32]>,
        weights: [f32; 3],
    ) {
        let vs = [v1, v2, v3];
        let (nor, area) = self.tri_normal_area(v1, v2, v3);
        let p = match vertex_pressure {
            Some(vp) => [vp[v1], vp[v2], vp[v3]],
            None => [0.0; 3],
        };
        self.apply_face_pressure(vs, nor, area, 1.0, p, common_pressure, weights);
    }

    fn edge_wind_vertex(dir: Vec3, length: f32, radius: f32, wind: Vec3) -> Vec3 {
        const DENSITY: f32 = 0.01;
        let windlen = vlen(wind);
        if windlen == 0.0 {
            return ZERO3;
        }
        let cos_alpha = vdot(wind, dir) / windlen;
        let sin_alpha = (1.0 - cos_alpha * cos_alpha).max(0.0).sqrt();
        let cross_section =
            radius * (std::f32::consts::PI * radius * sin_alpha + length * cos_alpha);
        vscale(wind, DENSITY * cross_section)
    }

    pub fn force_edge_wind(
        &mut self,
        v1: usize,
        v2: usize,
        radius1: f32,
        radius2: f32,
        winvec: &[Vec3],
    ) {
        let mut dir = vsub(self.x[v1], self.x[v2]);
        let length = vnormalize(&mut dir);
        for (v, radius) in [(v1, radius1), (v2, radius2)] {
            let wind = self.world_to_root_v3(v, winvec[v]);
            let f = Self::edge_wind_vertex(dir, length, radius, wind);
            self.force[v] = vadd(self.force[v], f);
        }
    }

    pub fn force_vertex_wind(&mut self, v: usize, _radius: f32, winvec: &[Vec3]) {
        const DENSITY: f32 = 0.01;
        let wind = self.world_to_root_v3(v, winvec[v]);
        self.force[v] = vmadd(self.force[v], wind, DENSITY);
    }

    // ---- springs ----
    fn spring_length(&self, i: usize, j: usize) -> (Vec3, f32, Vec3) {
        // (unit dir i->j, length, relative velocity)
        let extent = vsub(self.x[j], self.x[i]);
        let vel = vsub(self.v[j], self.v[i]);
        let length = vlen(extent);
        let dir = if length > ALMOST_ZERO {
            vscale(extent, 1.0 / length)
        } else {
            ZERO3
        };
        (dir, length, vel)
    }

    fn apply_spring(&mut self, i: usize, j: usize, f: Vec3, dfdx: Mat3, dfdv: Mat3) {
        let block = self.dfdx.add_block(i, j);
        self.dfdv.add_block(i, j);
        debug_assert!(block < self.numsprings.max(1) || self.numsprings == 0);
        self.force[i] = vadd(self.force[i], f);
        self.force[j] = vsub(self.force[j], f);
        self.dfdx.diag[i] += dfdx;
        self.dfdx.diag[j] += dfdx;
        self.dfdx.off[block].m -= dfdx;
        self.dfdv.diag[i] += dfdv;
        self.dfdv.diag[j] += dfdv;
        self.dfdv.off[block].m -= dfdv;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn force_spring_linear(
        &mut self,
        i: usize,
        j: usize,
        restlen: f32,
        stiffness_tension: f32,
        damping_tension: f32,
        stiffness_compression: f32,
        damping_compression: f32,
        resist_compress: bool,
        new_compress: bool,
        clamp_force: f32,
    ) -> bool {
        let (dir, length, vel) = self.spring_length(i, j);
        let (mut f, dfdx, damping);
        if (length >= restlen && length > 0.0) || resist_compress {
            damping = damping_tension;
            let mut stretch = stiffness_tension * (length - restlen);
            if clamp_force > 0.0 && stretch > clamp_force {
                stretch = clamp_force;
            }
            f = vscale(dir, stretch);
            dfdx = dfdx_spring(dir, length, restlen, stiffness_tension);
        } else if new_compress {
            // Choi-Ko compression model.
            let kb = stiffness_compression;
            damping = damping_compression;
            f = vscale(dir, fbstar(length, restlen, kb, kb));
            dfdx = Mat3::outer(dir, dir).scaled(fbstar_jacobi(length, restlen, kb, kb));
        } else {
            return false;
        }
        f = vmadd(f, dir, damping * vdot(vel, dir));
        let dfdv = dfdv_damp(dir, damping);
        self.apply_spring(i, j, f, dfdx, dfdv);
        true
    }

    pub fn force_spring_bending(
        &mut self,
        i: usize,
        j: usize,
        restlen: f32,
        kb: f32,
        cb: f32,
    ) -> bool {
        let (dir, length, _vel) = self.spring_length(i, j);
        if length >= restlen {
            return false;
        }
        let f = vscale(dir, fbstar(length, restlen, kb, cb));
        let dfdx = Mat3::outer(dir, dir).scaled(fbstar_jacobi(length, restlen, kb, cb));
        self.apply_spring(i, j, f, dfdx, Mat3::ZERO);
        true
    }

    /// Angular bending between polygons sharing edge i-j. Force-only
    /// upstream (no Jacobian blocks), distributed over polygon vertices
    /// with the counter-force split over the edge endpoints.
    #[allow(clippy::too_many_arguments)]
    pub fn force_spring_angular(
        &mut self,
        i: usize,
        j: usize,
        poly_a: &[usize],
        poly_b: &[usize],
        restang: f32,
        stiffness: f32,
        damping: f32,
    ) -> bool {
        let dir_a = self.poly_norm(j, i, poly_a);
        let dir_b = self.poly_norm(i, j, poly_b);
        let mut dir_e = vsub(self.x[j], self.x[i]);
        vnormalize(&mut dir_e);
        let angle = bend_angle(dir_a, dir_b, dir_e);
        let vel_a = self.poly_avg(&self.v, poly_a);
        let vel_b = self.poly_avg(&self.v, poly_b);

        let force = stiffness * (angle - restang)
            - damping * (vdot(vel_a, dir_a) + vdot(vel_b, dir_b));
        let f_a = vscale(dir_a, force / poly_a.len() as f32);
        let f_b = vscale(dir_b, force / poly_b.len() as f32);
        for &idx in poly_a {
            self.force[idx] = vadd(self.force[idx], f_a);
        }
        for &idx in poly_b {
            self.force[idx] = vadd(self.force[idx], f_b);
        }
        let f_e = vscale(vadd(dir_a, dir_b), force * 0.5);
        self.force[i] = vsub(self.force[i], f_e);
        self.force[j] = vsub(self.force[j], f_e);
        true
    }

    fn poly_avg(&self, data: &[Vec3], inds: &[usize]) -> Vec3 {
        let mut avg = ZERO3;
        for &idx in inds {
            avg = vadd(avg, data[idx]);
        }
        vscale(avg, 1.0 / inds.len() as f32)
    }
    /// Direction from edge midpoint to polygon centroid, normalized.
    fn poly_norm(&self, i: usize, j: usize, inds: &[usize]) -> Vec3 {
        let avg = self.poly_avg(&self.x, inds);
        let edge_avg = vscale(vadd(self.x[i], self.x[j]), 0.5);
        let mut dir = vsub(avg, edge_avg);
        vnormalize(&mut dir);
        dir
    }

    /// Hair bending: segment j-k is pulled toward the target edge vector;
    /// Jacobians by central finite differences, as upstream.
    pub fn force_spring_bending_hair(
        &mut self,
        i: usize,
        j: usize,
        k: usize,
        target: Vec3,
        stiffness: f32,
        damping: f32,
    ) -> bool {
        let goal = self.world_to_root_v3(j, target);
        let fk = self.hairbend_force(i, j, k, goal, stiffness, damping, k, ZERO3, ZERO3);
        let fj = vscale(fk, -1.0);

        let dfk_dxi = self.hairbend_estimate(i, j, k, goal, stiffness, damping, i, true);
        let dfk_dxj = self.hairbend_estimate(i, j, k, goal, stiffness, damping, j, true);
        let dfk_dxk = self.hairbend_estimate(i, j, k, goal, stiffness, damping, k, true);
        let dfk_dvi = self.hairbend_estimate(i, j, k, goal, stiffness, damping, i, false);
        let dfk_dvj = self.hairbend_estimate(i, j, k, goal, stiffness, damping, j, false);
        let dfk_dvk = self.hairbend_estimate(i, j, k, goal, stiffness, damping, k, false);

        let block_ij = self.dfdx.add_block(i, j);
        self.dfdv.add_block(i, j);
        let block_jk = self.dfdx.add_block(j, k);
        self.dfdv.add_block(j, k);
        let block_ik = self.dfdx.add_block(i, k);
        self.dfdv.add_block(i, k);

        self.force[j] = vadd(self.force[j], fj);
        self.force[k] = vadd(self.force[k], fk);

        self.dfdx.diag[j] += dfk_dxj.scaled(-1.0);
        self.dfdx.diag[k] += dfk_dxk;
        self.dfdx.off[block_ij].m += dfk_dxi.scaled(-1.0);
        self.dfdx.off[block_jk].m += dfk_dxj;
        self.dfdx.off[block_ik].m += dfk_dxi;

        self.dfdv.diag[j] += dfk_dvj.scaled(-1.0);
        self.dfdv.diag[k] += dfk_dvk;
        self.dfdv.off[block_ij].m += dfk_dvi.scaled(-1.0);
        self.dfdv.off[block_jk].m += dfk_dvj;
        self.dfdv.off[block_ik].m += dfk_dvi;
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn hairbend_force(
        &self,
        i: usize,
        j: usize,
        k: usize,
        goal: Vec3,
        stiffness: f32,
        damping: f32,
        q: usize,
        dx: Vec3,
        dv: Vec3,
    ) -> Vec3 {
        let mut edge_jk = vsub(self.x[k], self.x[j]);
        if q == j {
            edge_jk = vsub(edge_jk, dx);
        }
        if q == k {
            edge_jk = vadd(edge_jk, dx);
        }
        let mut dir_jk = edge_jk;
        vnormalize(&mut dir_jk);
        let mut vel_jk = vsub(self.v[k], self.v[j]);
        if q == j {
            vel_jk = vsub(vel_jk, dv);
        }
        if q == k {
            vel_jk = vadd(vel_jk, dv);
        }
        let _ = i; // segment i-j only orients the target upstream
        let f_bend = vscale(vsub(goal, edge_jk), stiffness);
        let vel_ortho = vmadd(vel_jk, dir_jk, -vdot(vel_jk, dir_jk));
        vsub(f_bend, vscale(vel_ortho, damping))
    }

    #[allow(clippy::too_many_arguments)]
    fn hairbend_estimate(
        &self,
        i: usize,
        j: usize,
        k: usize,
        goal: Vec3,
        stiffness: f32,
        damping: f32,
        q: usize,
        wrt_position: bool,
    ) -> Mat3 {
        const DELTA: f32 = 0.00001;
        let mut m = [[0.0; 3]; 3];
        for axis in 0..3 {
            let mut d = ZERO3;
            d[axis] = DELTA * 0.5;
            let (dxp, dvp) = if wrt_position { (d, ZERO3) } else { (ZERO3, d) };
            let (dxn, dvn) = if wrt_position {
                (vscale(d, -1.0), ZERO3)
            } else {
                (ZERO3, vscale(d, -1.0))
            };
            let fp = self.hairbend_force(i, j, k, goal, stiffness, damping, q, dxp, dvp);
            let fn_ = self.hairbend_force(i, j, k, goal, stiffness, damping, q, dxn, dvn);
            // Column `axis` of the Jacobian (upstream stores rows of the
            // transposed layout; the block multiply convention matches).
            for r in 0..3 {
                m[r][axis] = (fp[r] - fn_[r]) / DELTA;
            }
        }
        Mat3 { m }
    }

    pub fn force_spring_goal(
        &mut self,
        i: usize,
        goal_x: Vec3,
        goal_v: Vec3,
        stiffness: f32,
        damping: f32,
    ) -> bool {
        let root_goal_x = self.world_to_root_v3(i, goal_x);
        let root_goal_v = self.world_to_root_v3(i, goal_v);
        let extent = vsub(root_goal_x, self.x[i]);
        let vel = vsub(root_goal_v, self.v[i]);
        let mut dir = extent;
        let length = vnormalize(&mut dir);
        if length <= ALMOST_ZERO {
            return false;
        }
        let mut f = vscale(dir, stiffness * length);
        f = vmadd(f, dir, damping * vdot(vel, dir));
        self.force[i] = vadd(self.force[i], f);
        self.dfdx.diag[i] += dfdx_spring(dir, length, 0.0, stiffness);
        self.dfdv.diag[i] += dfdv_damp(dir, damping);
        true
    }
}

/// Spring force Jacobian: `((I - dir dir^T) * (rest/length) - I) * k`
/// with the sign convention of the upstream derivation (force on i
/// toward j). Note upstream comment says `-k`; the code multiplies by
/// `+k` after the subtraction, which is what is reproduced.
pub fn dfdx_spring(dir: Vec3, length: f32, rest: f32, k: f32) -> Mat3 {
    let m = Mat3::IDENTITY - Mat3::outer(dir, dir);
    (m.scaled(rest / length) - Mat3::IDENTITY).scaled(k)
}

/// Damping Jacobian `-damping * dir dir^T`.
pub fn dfdv_damp(dir: Vec3, damping: f32) -> Mat3 {
    Mat3::outer(dir, dir).scaled(-damping)
}

/// Choi-Ko bending polynomial in `x = length / rest`.
pub fn fb(length: f32, rest: f32) -> f32 {
    let x = length / rest;
    let (xx, xxx) = (x * x, x * x * x);
    -11.541 * xxx * x + 34.193 * xxx - 39.083 * xx + 23.116 * x - 9.713
}
pub fn fb_deriv(length: f32, rest: f32) -> f32 {
    let x = length / rest;
    -46.164 * x * x * x + 102.579 * x * x - 78.166 * x + 23.116
}
/// Bending force magnitude: polynomial clamped below by the linear term.
pub fn fbstar(length: f32, rest: f32, kb: f32, cb: f32) -> f32 {
    (kb * fb(length, rest)).max(cb * (length - rest))
}
pub fn fbstar_jacobi(length: f32, rest: f32, kb: f32, cb: f32) -> f32 {
    if kb * fb(length, rest) < cb * (length - rest) {
        -cb
    } else {
        -kb * fb_deriv(length, rest)
    }
}

fn bend_angle(dir_a: Vec3, dir_b: Vec3, dir_e: Vec3) -> f32 {
    let cos = vdot(dir_a, dir_b);
    let sin = vdot(vcross(dir_a, dir_b), dir_e);
    sin.atan2(cos)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_vert_solver() -> ImplicitData {
        let mut d = ImplicitData::create(2, 1);
        d.set_vertex_mass(0, 1.0);
        d.set_vertex_mass(1, 1.0);
        d.set_motion_state(0, [0.0, 0.0, 0.0], ZERO3);
        d.set_motion_state(1, [2.0, 0.0, 0.0], ZERO3);
        d.clear_constraints();
        d
    }

    #[test]
    fn stretched_spring_pulls_together() {
        let mut d = two_vert_solver();
        d.clear_forces();
        // rest 1, current 2, stiffness 10 -> force 10 toward each other.
        assert!(d.force_spring_linear(0, 1, 1.0, 10.0, 0.0, 10.0, 0.0, false, false, 0.0));
        let mut result = ImplicitSolverResult::default();
        assert!(d.solve_velocities(0.01, &mut result));
        assert_eq!(result.status, SIM_SOLVER_SUCCESS);
        assert!(d.solve_positions(0.01));
        d.apply_result();
        let gap = d.position(1)[0] - d.position(0)[0];
        assert!(gap < 2.0 && gap > 1.9, "gap {gap}");
    }

    #[test]
    fn pinned_vertex_does_not_move() {
        let mut d = two_vert_solver();
        d.clear_forces();
        d.force_gravity(0, 1.0, [0.0, 0.0, -9.8]);
        d.force_gravity(1, 1.0, [0.0, 0.0, -9.8]);
        d.add_constraint_ndof0(0, ZERO3);
        let mut result = ImplicitSolverResult::default();
        d.solve_velocities(0.1, &mut result);
        d.solve_positions(0.1);
        d.apply_result();
        assert!(d.position(0)[2].abs() < 1e-6);
        assert!(d.position(1)[2] < -0.05);
    }

    #[test]
    fn compressed_spring_without_model_is_inert() {
        let mut d = ImplicitData::create(2, 1);
        d.set_motion_state(0, ZERO3, ZERO3);
        d.set_motion_state(1, [0.5, 0.0, 0.0], ZERO3);
        d.clear_forces();
        assert!(!d.force_spring_linear(0, 1, 1.0, 10.0, 0.0, 10.0, 0.0, false, false, 0.0));
        // With the Choi-Ko compression model it pushes apart.
        assert!(d.force_spring_linear(0, 1, 1.0, 10.0, 0.0, 10.0, 0.0, false, true, 0.0));
    }

    #[test]
    fn block_matrix_symmetric_multiply() {
        let mut m = BlockMatrix::new(2, 1);
        m.diag[0] = Mat3::diag(2.0);
        m.diag[1] = Mat3::diag(3.0);
        let b = m.add_block(0, 1);
        m.off[b].m = Mat3::outer([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let out = m.mul_vec(&[[0.0, 1.0, 0.0], [1.0, 0.0, 0.0]]);
        // row0: 2*[0,1,0] + M*[1,0,0] = [0,2,0]; row1: 3*[1,0,0] + M^T*[0,1,0] = [3,0,0]+[1,0,0]
        assert_eq!(out[0], [0.0, 2.0, 0.0]);
        assert_eq!(out[1], [4.0, 0.0, 0.0]);
    }
}
