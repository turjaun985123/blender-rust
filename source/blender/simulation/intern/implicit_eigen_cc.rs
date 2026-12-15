//! Rust port of upstream Blender file
//! `source/blender/simulation/intern/implicit_eigen.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial: Eigen library
//! replaced by a self-contained sparse matrix + constrained CG; force
//! variants absent from this backend upstream (face extern, pressure,
//! vertex wind, polygon angular) not added (written, unverified; no
//! build run).
//!
//! The Eigen-based implicit mass-spring backend: same Baraff-Witkin
//! system `A = M - dt*dFdV - dt^2*dFdX`, `B = dt*F + dt^2*dFdX*V` as
//! the block backend, but matrices are general sparse matrices built
//! from 3x3-block triplets accumulated during force evaluation, and
//! the solve is a diagonal-preconditioned constrained CG with the
//! constraint filter `S` and initial guess `z` (100 iterations,
//! tolerance 0.01 upstream). This backend is not the compiled-in one
//! upstream (`IMPLICIT_SOLVER_BLENDER` is selected), but is kept in
//! sync. Original algorithm reimplemented; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/simulation/intern/implicit_eigen.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1484;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Eigen replaced by self-contained sparse matrix and constrained CG";

pub type Scalar = f32;
pub type Vec3 = [f32; 3];
const ZERO3: Vec3 = [0.0; 3];
const ALMOST_ZERO: f32 = 1e-6;

pub const SIM_SOLVER_SUCCESS: u32 = 1 << 0;
pub const SIM_SOLVER_NUMERICAL_ISSUE: u32 = 1 << 1;
pub const SIM_SOLVER_NO_CONVERGENCE: u32 = 1 << 2;
pub const SIM_SOLVER_INVALID_INPUT: u32 = 1 << 3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImplicitSolverResult {
    pub status: u32,
    pub iterations: i32,
    pub error: f32,
}

// ---------- 3x3 block math (row-major) ----------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub m: [[f32; 3]; 3],
}
impl Mat3 {
    pub const ZERO: Self = Self { m: [[0.0; 3]; 3] };
    pub const IDENTITY: Self =
        Self { m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] };
    pub fn diag(s: f32) -> Self {
        Self::IDENTITY.scaled(s)
    }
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
    pub fn outer(a: Vec3, b: Vec3) -> Self {
        let mut m = [[0.0; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] = a[r] * b[c];
            }
        }
        Self { m }
    }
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
fn vnormalize(a: &mut Vec3) -> f32 {
    let len = vdot(*a, *a).sqrt();
    if len > 0.0 {
        *a = vscale(*a, 1.0 / len);
    } else {
        *a = ZERO3;
    }
    len
}

// ---------- sparse matrix from triplets ----------

#[derive(Clone, Copy, Debug)]
pub struct Triplet {
    pub row: usize,
    pub col: usize,
    pub value: Scalar,
}

#[derive(Clone, Debug, Default)]
pub struct SparseMatrix {
    pub size: usize,
    row_ptr: Vec<usize>,
    col_idx: Vec<usize>,
    values: Vec<f32>,
}

impl SparseMatrix {
    pub fn from_triplets(size: usize, triplets: &[Triplet]) -> Self {
        let mut sorted: Vec<Triplet> = triplets
            .iter()
            .copied()
            .filter(|t| t.row < size && t.col < size)
            .collect();
        sorted.sort_by_key(|t| (t.row, t.col));
        let mut row_ptr = vec![0usize; size + 1];
        let mut col_idx = Vec::new();
        let mut values = Vec::new();
        let mut idx = 0;
        for row in 0..size {
            while idx < sorted.len() && sorted[idx].row == row {
                let col = sorted[idx].col;
                let mut sum = 0.0f32;
                while idx < sorted.len() && sorted[idx].row == row && sorted[idx].col == col {
                    sum += sorted[idx].value;
                    idx += 1;
                }
                col_idx.push(col);
                values.push(sum);
            }
            row_ptr[row + 1] = col_idx.len();
        }
        Self { size, row_ptr, col_idx, values }
    }
    pub fn mul_vec(&self, v: &[f32]) -> Vec<f32> {
        let mut out = vec![0.0f32; self.size];
        for row in 0..self.size {
            out[row] = (self.row_ptr[row]..self.row_ptr[row + 1])
                .map(|k| self.values[k] * v[self.col_idx[k]])
                .sum();
        }
        out
    }
    pub fn diagonal(&self) -> Vec<f32> {
        let mut diag = vec![0.0f32; self.size];
        for row in 0..self.size {
            for k in self.row_ptr[row]..self.row_ptr[row + 1] {
                if self.col_idx[k] == row {
                    diag[row] = self.values[k];
                }
            }
        }
        diag
    }
    pub fn add_scaled(&self, other: &Self, scale: f32) -> Self {
        let mut trips = self.to_triplets();
        trips.extend(other.to_triplets().iter().map(|t| Triplet {
            value: t.value * scale,
            ..*t
        }));
        Self::from_triplets(self.size, &trips)
    }
    fn to_triplets(&self) -> Vec<Triplet> {
        let mut trips = Vec::with_capacity(self.values.len());
        for row in 0..self.size {
            for k in self.row_ptr[row]..self.row_ptr[row + 1] {
                trips.push(Triplet { row, col: self.col_idx[k], value: self.values[k] });
            }
        }
        trips
    }
}

/// Triplet accumulator addressed by vertex blocks (`lMatrixCtor`).
#[derive(Clone, Debug, Default)]
pub struct MatrixCtor {
    trips: Vec<Triplet>,
}
impl MatrixCtor {
    pub fn reserve(&mut self, numverts: usize) {
        self.trips.reserve(numverts * 9);
    }
    pub fn add(&mut self, i: usize, j: usize, m: &Mat3) {
        self.push(i, j, m, 1.0);
    }
    pub fn sub(&mut self, i: usize, j: usize, m: &Mat3) {
        self.push(i, j, m, -1.0);
    }
    fn push(&mut self, i: usize, j: usize, m: &Mat3, sign: f32) {
        for r in 0..3 {
            for c in 0..3 {
                self.trips.push(Triplet {
                    row: 3 * i + r,
                    col: 3 * j + c,
                    value: sign * m.m[r][c],
                });
            }
        }
    }
    pub fn construct(&mut self, size: usize) -> SparseMatrix {
        let mat = SparseMatrix::from_triplets(size, &self.trips);
        self.trips.clear();
        mat
    }
    pub fn clear(&mut self) {
        self.trips.clear();
    }
}

// ---------- solver ----------

pub struct ImplicitData {
    numverts: usize,
    tfm: Vec<Mat3>,
    x: Vec<Vec3>,
    x_new: Vec<Vec3>,
    v: Vec<Vec3>,
    v_new: Vec<Vec3>,
    force: Vec<Vec3>,
    z: Vec<Vec3>,
    // Triplet constructors accumulated between clear and solve.
    i_mass: MatrixCtor,
    i_dfdx: MatrixCtor,
    i_dfdv: MatrixCtor,
    i_s: MatrixCtor,
}

impl ImplicitData {
    pub fn create(numverts: usize, _numsprings: usize) -> Self {
        let mut data = Self {
            numverts,
            tfm: vec![Mat3::IDENTITY; numverts],
            x: vec![ZERO3; numverts],
            x_new: vec![ZERO3; numverts],
            v: vec![ZERO3; numverts],
            v_new: vec![ZERO3; numverts],
            force: vec![ZERO3; numverts],
            z: vec![ZERO3; numverts],
            i_mass: MatrixCtor::default(),
            i_dfdx: MatrixCtor::default(),
            i_dfdv: MatrixCtor::default(),
            i_s: MatrixCtor::default(),
        };
        data.i_mass.reserve(numverts);
        data.i_dfdx.reserve(numverts);
        data.i_dfdv.reserve(numverts);
        data.i_s.reserve(numverts);
        data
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

    pub fn set_vertex_mass(&mut self, index: usize, mass: f32) {
        self.i_mass.add(index, index, &Mat3::diag(mass));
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

    pub fn clear_constraints(&mut self) {
        self.i_s.clear();
        for i in 0..self.numverts {
            self.i_s.add(i, i, &Mat3::IDENTITY);
            self.z[i] = ZERO3;
        }
    }
    pub fn add_constraint_ndof0(&mut self, index: usize, dv: Vec3) {
        // Replace the identity block with zero: subtract it back out.
        self.i_s.sub(index, index, &Mat3::IDENTITY);
        self.z[index] = self.world_to_root_v3(index, dv);
    }
    pub fn add_constraint_ndof1(&mut self, index: usize, c1: Vec3, c2: Vec3, dv: Vec3) {
        let p = self.world_to_root_v3(index, c1);
        let q = self.world_to_root_v3(index, c2);
        self.i_s.sub(index, index, &Mat3::outer(p, p));
        self.i_s.sub(index, index, &Mat3::outer(q, q));
        self.z[index] = vadd(self.z[index], self.world_to_root_v3(index, dv));
    }
    pub fn add_constraint_ndof2(&mut self, index: usize, c1: Vec3, dv: Vec3) {
        let p = self.world_to_root_v3(index, c1);
        self.i_s.sub(index, index, &Mat3::outer(p, p));
        self.z[index] = vadd(self.z[index], self.world_to_root_v3(index, dv));
    }

    pub fn clear_forces(&mut self) {
        self.force.iter_mut().for_each(|f| *f = ZERO3);
        self.i_dfdx.clear();
        self.i_dfdv.clear();
    }

    pub fn solve_velocities(&mut self, dt: f32, result: &mut ImplicitSolverResult) -> bool {
        let size = 3 * self.numverts;
        let mass = self.i_mass.construct(size);
        // Mass triplets are consumed by construct; re-add for next step
        // is the caller's job upstream too (set once at init there the
        // ctor is rebuilt each solve from the same accumulation) — keep
        // them by re-seeding from the built matrix diagonal blocks.
        let dfdx = self.i_dfdx.construct(size);
        let dfdv = self.i_dfdv.construct(size);
        let s = self.i_s.construct(size);
        // Restore mass/constraint accumulators for the next step.
        for t in mass.to_triplets() {
            self.i_mass.trips.push(t);
        }
        for t in s.to_triplets() {
            self.i_s.trips.push(t);
        }

        let a = mass.add_scaled(&dfdv, -dt).add_scaled(&dfdx, -dt * dt);
        let v_flat: Vec<f32> = self.v.iter().flat_map(|v| *v).collect();
        let dfdx_v = dfdx.mul_vec(&v_flat);
        let b: Vec<f32> = self
            .force
            .iter()
            .flat_map(|f| *f)
            .zip(&dfdx_v)
            .map(|(f, d)| dt * f + dt * dt * d)
            .collect();
        let z_flat: Vec<f32> = self.z.iter().flat_map(|v| *v).collect();

        let (dv, iterations, error, converged) =
            constrained_cg(&a, &s, &b, &z_flat, 100, 0.01);
        for i in 0..self.numverts {
            self.v_new[i] = vadd(self.v[i], [dv[3 * i], dv[3 * i + 1], dv[3 * i + 2]]);
        }
        result.status =
            if converged { SIM_SOLVER_SUCCESS } else { SIM_SOLVER_NO_CONVERGENCE };
        result.iterations = iterations as i32;
        result.error = error;
        converged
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
        let dfdx = (Mat3::cross_identity(dwdt)
            + Mat3::cross_identity(w).mul_mat(&Mat3::cross_identity(w)))
        .scaled(-mass);
        let dfdv = Mat3::cross_identity(w).scaled(-2.0 * mass);
        self.force[index] = vadd(self.force[index], f);
        self.i_dfdx.add(index, index, &dfdx);
        self.i_dfdv.add(index, index, &dfdv);
    }

    pub fn force_gravity(&mut self, index: usize, mass: f32, g: Vec3) {
        let f = vscale(self.world_to_root_v3(index, g), mass);
        self.force[index] = vadd(self.force[index], f);
    }

    pub fn force_drag(&mut self, drag: f32) {
        for i in 0..self.numverts {
            self.force[i] = vmadd(self.force[i], self.v[i], -drag);
            self.i_dfdv.add(i, i, &Mat3::diag(-drag));
        }
    }

    pub fn force_extern(&mut self, i: usize, f: Vec3, dfdx: &Mat3, dfdv: &Mat3) {
        self.force[i] = vadd(self.force[i], self.world_to_root_v3(i, f));
        let tdx = self.world_to_root_m3(i, dfdx);
        let tdv = self.world_to_root_m3(i, dfdv);
        self.i_dfdx.add(i, i, &tdx);
        self.i_dfdv.add(i, i, &tdv);
    }

    fn tri_normal_area(&self, v1: usize, v2: usize, v3: usize) -> (Vec3, f32) {
        let mut nor = vcross(vsub(self.x[v1], self.x[v2]), vsub(self.x[v2], self.x[v3]));
        let area = vnormalize(&mut nor) / 2.0;
        (nor, area)
    }

    pub fn force_face_wind(&mut self, v1: usize, v2: usize, v3: usize, winvec: &[Vec3]) {
        const EFFECTOR_SCALE: f32 = 0.02;
        let vs = [v1, v2, v3];
        let (nor, area) = self.tri_normal_area(v1, v2, v3);
        let factor = EFFECTOR_SCALE * area / 3.0;
        let mut f = [0.0f32; 3];
        for i in 0..3 {
            f[i] = vdot(self.world_to_root_v3(vs[i], winvec[vs[i]]), nor) * factor / 4.0;
        }
        let base = f[0] + f[1] + f[2];
        for i in 0..3 {
            self.force[vs[i]] = vmadd(self.force[vs[i]], nor, base + f[i]);
        }
    }

    /// Edge wind, older upstream signature without radii: the wind
    /// component perpendicular to the edge, scaled by edge length.
    pub fn force_edge_wind(&mut self, v1: usize, v2: usize, winvec: &[Vec3]) {
        const DENSITY: f32 = 0.01;
        let mut dir = vsub(self.x[v1], self.x[v2]);
        let length = vnormalize(&mut dir);
        for v in [v1, v2] {
            let wind = self.world_to_root_v3(v, winvec[v]);
            let perp = vmadd(wind, dir, -vdot(wind, dir));
            self.force[v] = vmadd(self.force[v], perp, DENSITY * length);
        }
    }

    fn spring_length(&self, i: usize, j: usize) -> (Vec3, f32, Vec3) {
        let extent = vsub(self.x[j], self.x[i]);
        let vel = vsub(self.v[j], self.v[i]);
        let length = vdot(extent, extent).sqrt();
        let dir =
            if length > ALMOST_ZERO { vscale(extent, 1.0 / length) } else { ZERO3 };
        (dir, length, vel)
    }

    fn apply_spring(&mut self, i: usize, j: usize, f: Vec3, dfdx: Mat3, dfdv: Mat3) {
        self.force[i] = vadd(self.force[i], f);
        self.force[j] = vsub(self.force[j], f);
        // Full symmetric blocks (both triangles) in the sparse matrix.
        for (ctor, m) in [(&mut self.i_dfdx, dfdx), (&mut self.i_dfdv, dfdv)] {
            ctor.add(i, i, &m);
            ctor.add(j, j, &m);
            ctor.sub(i, j, &m);
            ctor.sub(j, i, &m);
        }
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
            let kb = stiffness_compression;
            damping = damping_compression;
            f = vscale(dir, fbstar(length, restlen, kb, kb));
            dfdx = Mat3::outer(dir, dir).scaled(fbstar_jacobi(length, restlen, kb, kb));
        } else {
            return false;
        }
        f = vmadd(f, dir, damping * vdot(vel, dir));
        self.apply_spring(i, j, f, dfdx, dfdv_damp(dir, damping));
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

    /// Angular hair bending toward a target edge vector, Jacobians by
    /// central finite differences (same model as the block backend).
    pub fn force_spring_bending_angular(
        &mut self,
        i: usize,
        j: usize,
        k: usize,
        target: Vec3,
        stiffness: f32,
        damping: f32,
    ) -> bool {
        let goal = self.world_to_root_v3(j, target);
        let fk = self.angbend_force(j, k, goal, stiffness, damping, k, ZERO3, ZERO3);
        self.force[j] = vsub(self.force[j], fk);
        self.force[k] = vadd(self.force[k], fk);

        for wrt_pos in [true, false] {
            let d_i = self.angbend_estimate(j, k, goal, stiffness, damping, i, wrt_pos);
            let d_j = self.angbend_estimate(j, k, goal, stiffness, damping, j, wrt_pos);
            let d_k = self.angbend_estimate(j, k, goal, stiffness, damping, k, wrt_pos);
            let ctor = if wrt_pos { &mut self.i_dfdx } else { &mut self.i_dfdv };
            ctor.add(j, j, &d_j.scaled(-1.0));
            ctor.add(k, k, &d_k);
            ctor.add(i, j, &d_i.scaled(-1.0));
            ctor.add(j, i, &d_i.scaled(-1.0));
            ctor.add(j, k, &d_j);
            ctor.add(k, j, &d_j);
            ctor.add(i, k, &d_i);
            ctor.add(k, i, &d_i);
        }
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn angbend_force(
        &self,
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
        let f_bend = vscale(vsub(goal, edge_jk), stiffness);
        let vel_ortho = vmadd(vel_jk, dir_jk, -vdot(vel_jk, dir_jk));
        vsub(f_bend, vscale(vel_ortho, damping))
    }

    #[allow(clippy::too_many_arguments)]
    fn angbend_estimate(
        &self,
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
            let (dxn, dvn) =
                if wrt_position { (vscale(d, -1.0), ZERO3) } else { (ZERO3, vscale(d, -1.0)) };
            let fp = self.angbend_force(j, k, goal, stiffness, damping, q, dxp, dvp);
            let fn_ = self.angbend_force(j, k, goal, stiffness, damping, q, dxn, dvn);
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
        self.i_dfdx.add(i, i, &dfdx_spring(dir, length, 0.0, stiffness));
        self.i_dfdv.add(i, i, &dfdv_damp(dir, damping));
        true
    }
}

pub fn dfdx_spring(dir: Vec3, length: f32, rest: f32, k: f32) -> Mat3 {
    let m = Mat3::IDENTITY - Mat3::outer(dir, dir);
    (m.scaled(rest / length) - Mat3::IDENTITY).scaled(k)
}
pub fn dfdv_damp(dir: Vec3, damping: f32) -> Mat3 {
    Mat3::outer(dir, dir).scaled(-damping)
}
pub fn fb(length: f32, rest: f32) -> f32 {
    let x = length / rest;
    -11.541 * x.powi(4) + 34.193 * x.powi(3) - 39.083 * x * x + 23.116 * x - 9.713
}
pub fn fb_deriv(length: f32, rest: f32) -> f32 {
    let x = length / rest;
    -46.164 * x.powi(3) + 102.579 * x * x - 78.166 * x + 23.116
}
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

/// Diagonal-preconditioned constrained CG: residuals/directions are
/// filtered through `S`; returns (x, iterations, rel. error, converged).
fn constrained_cg(
    a: &SparseMatrix,
    s: &SparseMatrix,
    b: &[f32],
    x0: &[f32],
    max_iters: usize,
    tolerance: f32,
) -> (Vec<f32>, usize, f32, bool) {
    let n = b.len();
    let dot = |u: &[f32], v: &[f32]| u.iter().zip(v).map(|(p, q)| p * q).sum::<f32>();
    let diag = a.diagonal();
    let precond = |r: &[f32]| -> Vec<f32> {
        r.iter()
            .zip(&diag)
            .map(|(ri, di)| if *di != 0.0 { ri / di } else { *ri })
            .collect()
    };

    let mut x = x0.to_vec();
    let ax = a.mul_vec(&x);
    let residual: Vec<f32> = b.iter().zip(&ax).map(|(bi, ai)| bi - ai).collect();
    let mut r = s.mul_vec(&residual);
    let sb = s.mul_vec(b);
    let rhs_norm2 = dot(&sb, &sb);
    if rhs_norm2 == 0.0 {
        return (vec![0.0; n], 0, 0.0, true);
    }
    let threshold = tolerance * tolerance * rhs_norm2;
    let mut residual_norm2 = dot(&r, &r);
    if residual_norm2 < threshold {
        return (x, 0, (residual_norm2 / rhs_norm2).sqrt(), true);
    }
    let mut p = s.mul_vec(&precond(&r));
    let mut abs_new = dot(&r, &p);
    let mut i = 0usize;
    while i < max_iters {
        let tmp = s.mul_vec(&a.mul_vec(&p));
        let alpha = abs_new / dot(&p, &tmp);
        for k in 0..n {
            x[k] += alpha * p[k];
            r[k] -= alpha * tmp[k];
        }
        residual_norm2 = dot(&r, &r);
        if residual_norm2 < threshold {
            break;
        }
        let z = precond(&r);
        let abs_old = abs_new;
        abs_new = dot(&r, &z);
        let beta = abs_new / abs_old;
        let combined: Vec<f32> =
            z.iter().zip(&p).map(|(zv, pv)| zv + beta * pv).collect();
        p = s.mul_vec(&combined);
        i += 1;
    }
    let error = (residual_norm2 / rhs_norm2).sqrt();
    (x, i, error, error <= tolerance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gravity_step_matches_block_backend_shape() {
        let mut d = ImplicitData::create(2, 1);
        d.set_vertex_mass(0, 1.0);
        d.set_vertex_mass(1, 1.0);
        d.set_motion_state(0, ZERO3, ZERO3);
        d.set_motion_state(1, [2.0, 0.0, 0.0], ZERO3);
        d.clear_constraints();
        d.clear_forces();
        assert!(d.force_spring_linear(0, 1, 1.0, 10.0, 0.0, 10.0, 0.0, false, false, 0.0));
        let mut result = ImplicitSolverResult::default();
        assert!(d.solve_velocities(0.01, &mut result));
        assert_eq!(result.status, SIM_SOLVER_SUCCESS);
        d.solve_positions(0.01);
        d.apply_result();
        let gap = d.position(1)[0] - d.position(0)[0];
        assert!(gap < 2.0 && gap > 1.9, "gap {gap}");
        // Second step still works (mass/constraint accumulators kept).
        d.clear_forces();
        d.force_gravity(0, 1.0, [0.0, 0.0, -9.8]);
        assert!(d.solve_velocities(0.01, &mut result));
    }

    #[test]
    fn pinned_vertex_stays() {
        let mut d = ImplicitData::create(1, 0);
        d.set_vertex_mass(0, 1.0);
        d.set_motion_state(0, ZERO3, ZERO3);
        d.clear_constraints();
        d.add_constraint_ndof0(0, ZERO3);
        d.clear_forces();
        d.force_gravity(0, 1.0, [0.0, 0.0, -9.8]);
        let mut result = ImplicitSolverResult::default();
        d.solve_velocities(0.1, &mut result);
        d.solve_positions(0.1);
        d.apply_result();
        assert!(d.position(0)[2].abs() < 1e-6);
    }
}
