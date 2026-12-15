//! Rust port of upstream Blender file
//! `source/blender/simulation/intern/SIM_mass_spring.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial: BVH collision
//! solving and effector field evaluation delegated to caller callbacks,
//! hair divergence projection delegated (grid smoothing implemented),
//! debug data omitted (written, unverified; no build run).
//!
//! Cloth/hair driver over the implicit mass-spring solver: builds the
//! solver from cloth springs, evaluates gravity/goal/drag/pressure and
//! spring forces (structural, shear, sewing, internal, bending —
//! linear Choi-Ko or angular — and hair bending) with the upstream
//! stiffness scaling, steps substeps with pinned-vertex constraints,
//! records solver statistics, and runs the hair continuum smoothing
//! pass. DNA types are stand-ins with the fields this file touches;
//! the implicit core is a compact version of the block backend.
//! Original algorithm reimplemented; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/simulation/intern/SIM_mass_spring.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1366;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: BVH collisions and effector evaluation via callbacks, hair divergence projection delegated, debug data omitted";

pub type Vec3 = [f32; 3];
const ZERO3: Vec3 = [0.0; 3];
const ALMOST_ZERO: f32 = 1e-6;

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
fn vnormalize(a: &mut Vec3) -> f32 {
    let len = vlen(*a);
    if len > 0.0 {
        *a = vscale(*a, 1.0 / len);
    } else {
        *a = ZERO3;
    }
    len
}
fn vlerp(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    vmadd(a, vsub(b, a), t)
}

// ---------- stand-in cloth data ----------

pub const CLOTH_VERT_FLAG_PINNED: u32 = 1 << 0;

#[derive(Clone, Debug, Default)]
pub struct ClothVertex {
    pub x: Vec3,
    pub v: Vec3,
    pub xold: Vec3,
    pub xconst: Vec3,
    pub xrest: Vec3,
    pub txold: Vec3,
    pub mass: f32,
    pub goal: f32,
    pub flags: u32,
    pub pressure_factor: f32,
    pub impulse_count: i32,
}
impl ClothVertex {
    pub fn pinned(&self) -> bool {
        self.flags & CLOTH_VERT_FLAG_PINNED != 0
    }
}

pub mod spring_type {
    pub const STRUCTURAL: u32 = 1 << 0;
    pub const SHEAR: u32 = 1 << 1;
    pub const BENDING: u32 = 1 << 2;
    pub const SEWING: u32 = 1 << 3;
    pub const INTERNAL: u32 = 1 << 4;
    pub const BENDING_HAIR: u32 = 1 << 5;
}

#[derive(Clone, Debug, Default)]
pub struct ClothSpring {
    pub ij: usize,
    pub kl: usize,
    pub mn: usize,
    pub spring_type: u32,
    pub restlen: f32,
    pub restang: f32,
    pub lin_stiffness: f32,
    pub ang_stiffness: f32,
    /// Target edge vector for hair bending.
    pub target: Vec3,
    /// Polygon vertex lists for angular bending.
    pub pa: Vec<usize>,
    pub pb: Vec<usize>,
    pub needed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BendingModel {
    Linear,
    Angular,
}

#[derive(Clone, Debug)]
pub struct ClothSimSettings {
    pub dt: f32,
    pub timescale: f32,
    pub time_scale: f32,
    pub avg_spring_len: f32,
    pub tension: f32,
    pub max_tension: f32,
    pub tension_damp: f32,
    pub compression: f32,
    pub max_compression: f32,
    pub compression_damp: f32,
    pub shear: f32,
    pub max_shear: f32,
    pub shear_damp: f32,
    pub bending: f32,
    pub max_bend: f32,
    pub bending_damp: f32,
    pub bending_damping: f32,
    pub bending_model: BendingModel,
    pub internal_tension: f32,
    pub max_internal_tension: f32,
    pub internal_compression: f32,
    pub max_internal_compression: f32,
    pub max_sewing: f32,
    pub goalspring: f32,
    pub goalfrict: f32,
    /// Air viscosity in percent.
    pub cvi: f32,
    pub resist_spring_compress: bool,
    pub pressure: bool,
    pub pressure_volume: bool,
    pub uniform_pressure_force: f32,
    pub pressure_factor: f32,
    pub target_volume: f32,
    pub fluid_density: f32,
    pub vgroup_mass: i32,
    pub vgroup_pressure: i32,
    pub velocity_smooth: f32,
    pub density_target: f32,
    pub density_strength: f32,
    pub voxel_cell_size: f32,
    pub global_gravity_weight: f32,
}
impl Default for ClothSimSettings {
    fn default() -> Self {
        Self {
            dt: 1.0 / 60.0,
            timescale: 1.0,
            time_scale: 1.0,
            avg_spring_len: 1.0,
            tension: 15.0,
            max_tension: 15.0,
            tension_damp: 0.5,
            compression: 15.0,
            max_compression: 15.0,
            compression_damp: 0.5,
            shear: 5.0,
            max_shear: 5.0,
            shear_damp: 0.5,
            bending: 0.5,
            max_bend: 0.5,
            bending_damp: 0.5,
            bending_damping: 0.5,
            bending_model: BendingModel::Linear,
            internal_tension: 15.0,
            max_internal_tension: 15.0,
            internal_compression: 15.0,
            max_internal_compression: 15.0,
            max_sewing: 0.0,
            goalspring: 1.0,
            goalfrict: 0.0,
            cvi: 0.0,
            resist_spring_compress: false,
            pressure: false,
            pressure_volume: false,
            uniform_pressure_force: 0.0,
            pressure_factor: 1.0,
            target_volume: 0.0,
            fluid_density: 0.0,
            vgroup_mass: 0,
            vgroup_pressure: 0,
            velocity_smooth: 0.0,
            density_target: 0.0,
            density_strength: 0.0,
            voxel_cell_size: 0.0,
            global_gravity_weight: 1.0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ClothSolverResult {
    pub status: u32,
    pub min_error: f32,
    pub max_error: f32,
    pub avg_error: f32,
    pub min_iterations: i32,
    pub max_iterations: i32,
    pub avg_iterations: f32,
    pub has_samples: bool,
}

#[derive(Clone, Debug, Default)]
pub struct HairRoot {
    /// Root rotation, Blender `float[3][3]` layout.
    pub rot: [[f32; 3]; 3],
}

pub struct Cloth {
    pub verts: Vec<ClothVertex>,
    pub springs: Vec<ClothSpring>,
    pub vert_tris: Vec<[usize; 3]>,
    pub implicit: Option<ImplicitCore>,
    pub initial_mesh_volume: f32,
    pub average_acceleration: Vec3,
}

pub struct ClothModifierData {
    pub cloth: Cloth,
    pub parms: ClothSimSettings,
    pub hairdata: Option<Vec<HairRoot>>,
    pub solver_result: Option<ClothSolverResult>,
    pub hair_grid_res: [usize; 3],
    pub hair_grid_min: Vec3,
    pub hair_grid_max: Vec3,
    pub hair_grid_cellsize: f32,
}

/// Scene gravity input (stand-in for evaluated scene physics settings).
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub gravity: Vec3,
    pub global_gravity: bool,
}
impl Default for Scene {
    fn default() -> Self {
        Self { gravity: [0.0, 0.0, -9.81], global_gravity: true }
    }
}

/// Effector evaluation is blenkernel's job upstream; the driver asks
/// for a per-vertex external force (wind etc.) through this callback.
pub trait EffectorField {
    fn vertex_force(&self, index: usize, x: Vec3, v: Vec3) -> Vec3;
}
/// Collision response (BVH) likewise: adjust new positions/velocities.
pub trait CollisionSolver {
    fn solve(&mut self, cloth: &mut Cloth, step: f32, dt: f32) -> bool;
}

// ---------- compact implicit core ----------

#[derive(Clone, Copy, Debug, PartialEq)]
struct Mat3 {
    m: [[f32; 3]; 3],
}
impl Mat3 {
    const ZERO: Self = Self { m: [[0.0; 3]; 3] };
    const IDENTITY: Self =
        Self { m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] };
    fn diag(s: f32) -> Self {
        Self::IDENTITY.scaled(s)
    }
    fn from_blender(v: &[[f32; 3]; 3]) -> Self {
        let mut m = [[0.0; 3]; 3];
        for c in 0..3 {
            for r in 0..3 {
                m[r][c] = v[c][r];
            }
        }
        Self { m }
    }
    fn transpose(&self) -> Self {
        let mut m = [[0.0; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] = self.m[c][r];
            }
        }
        Self { m }
    }
    fn scaled(&self, s: f32) -> Self {
        let mut m = self.m;
        for row in &mut m {
            for v in row.iter_mut() {
                *v *= s;
            }
        }
        Self { m }
    }
    fn mul_vec(&self, v: Vec3) -> Vec3 {
        let mut out = ZERO3;
        for r in 0..3 {
            out[r] = self.m[r].iter().zip(v).map(|(a, b)| a * b).sum();
        }
        out
    }
    fn mul_transposed_vec(&self, v: Vec3) -> Vec3 {
        self.transpose().mul_vec(v)
    }
    fn outer(a: Vec3, b: Vec3) -> Self {
        let mut m = [[0.0; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] = a[r] * b[c];
            }
        }
        Self { m }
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

#[derive(Clone, Debug, Default)]
pub struct SolverResult {
    pub status: u32,
    pub iterations: i32,
    pub error: f32,
}
pub const SIM_SOLVER_SUCCESS: u32 = 1 << 0;
pub const SIM_SOLVER_NO_CONVERGENCE: u32 = 1 << 2;

struct Block {
    r: usize,
    c: usize,
    m: Mat3,
}

/// Symmetric block-sparse implicit solver (see implicit_blender port
/// for the full version; this is the same math, driver-local).
pub struct ImplicitCore {
    numverts: usize,
    tfm: Vec<Mat3>,
    mass_diag: Vec<Mat3>,
    force: Vec<Vec3>,
    dfdx_diag: Vec<Mat3>,
    dfdv_diag: Vec<Mat3>,
    dfdx_off: Vec<Block>,
    dfdv_off: Vec<Block>,
    x: Vec<Vec3>,
    x_new: Vec<Vec3>,
    v: Vec<Vec3>,
    v_new: Vec<Vec3>,
    z: Vec<Vec3>,
    s: Vec<Mat3>,
}

impl ImplicitCore {
    fn create(numverts: usize, _numsprings: usize) -> Self {
        Self {
            numverts,
            tfm: vec![Mat3::IDENTITY; numverts],
            mass_diag: vec![Mat3::ZERO; numverts],
            force: vec![ZERO3; numverts],
            dfdx_diag: vec![Mat3::ZERO; numverts],
            dfdv_diag: vec![Mat3::ZERO; numverts],
            dfdx_off: Vec::new(),
            dfdv_off: Vec::new(),
            x: vec![ZERO3; numverts],
            x_new: vec![ZERO3; numverts],
            v: vec![ZERO3; numverts],
            v_new: vec![ZERO3; numverts],
            z: vec![ZERO3; numverts],
            s: vec![Mat3::IDENTITY; numverts],
        }
    }
    fn world_to_root(&self, i: usize, v: Vec3) -> Vec3 {
        self.tfm[i].mul_transposed_vec(v)
    }
    fn root_to_world(&self, i: usize, v: Vec3) -> Vec3 {
        self.tfm[i].mul_vec(v)
    }
    fn set_mass(&mut self, i: usize, mass: f32) {
        self.mass_diag[i] = Mat3::diag(mass);
    }
    fn set_rest_transform(&mut self, i: usize, tfm: &[[f32; 3]; 3]) {
        self.tfm[i] = Mat3::from_blender(tfm);
    }
    fn set_motion_state(&mut self, i: usize, x: Vec3, v: Vec3) {
        self.x[i] = self.world_to_root(i, x);
        self.v[i] = self.world_to_root(i, v);
    }
    fn set_position(&mut self, i: usize, x: Vec3) {
        self.x[i] = self.world_to_root(i, x);
    }
    fn set_velocity(&mut self, i: usize, v: Vec3) {
        self.v[i] = self.world_to_root(i, v);
    }
    fn position(&self, i: usize) -> Vec3 {
        self.root_to_world(i, self.x[i])
    }
    fn velocity(&self, i: usize) -> Vec3 {
        self.root_to_world(i, self.v[i])
    }
    fn new_velocity(&self, i: usize) -> Vec3 {
        self.root_to_world(i, self.v_new[i])
    }
    fn set_new_velocity(&mut self, i: usize, v: Vec3) {
        self.v_new[i] = self.world_to_root(i, v);
    }

    fn clear_constraints(&mut self) {
        for i in 0..self.numverts {
            self.s[i] = Mat3::IDENTITY;
            self.z[i] = ZERO3;
        }
    }
    fn add_constraint_ndof0(&mut self, i: usize, dv: Vec3) {
        self.s[i] = Mat3::ZERO;
        self.z[i] = self.world_to_root(i, dv);
    }
    fn clear_forces(&mut self) {
        self.force.iter_mut().for_each(|f| *f = ZERO3);
        self.dfdx_diag.iter_mut().for_each(|m| *m = Mat3::ZERO);
        self.dfdv_diag.iter_mut().for_each(|m| *m = Mat3::ZERO);
        self.dfdx_off.clear();
        self.dfdv_off.clear();
    }

    fn mul_blocks(diag: &[Mat3], off: &[Block], v: &[Vec3]) -> Vec<Vec3> {
        let mut out: Vec<Vec3> =
            diag.iter().zip(v).map(|(d, x)| d.mul_vec(*x)).collect();
        for b in off {
            out[b.r] = vadd(out[b.r], b.m.mul_vec(v[b.c]));
            out[b.c] = vadd(out[b.c], b.m.mul_transposed_vec(v[b.r]));
        }
        out
    }

    fn solve_velocities(&mut self, dt: f32, result: &mut SolverResult) -> bool {
        // A = M - dt dFdV - dt^2 dFdX, B = dt F + dt^2 dFdX V.
        let a_diag: Vec<Mat3> = (0..self.numverts)
            .map(|i| {
                self.mass_diag[i]
                    - self.dfdv_diag[i].scaled(dt)
                    - self.dfdx_diag[i].scaled(dt * dt)
            })
            .collect();
        let a_off: Vec<Block> = self
            .dfdx_off
            .iter()
            .zip(&self.dfdv_off)
            .map(|(bx, bv)| Block {
                r: bx.r,
                c: bx.c,
                m: bx.m.scaled(-dt * dt) - bv.m.scaled(dt),
            })
            .collect();
        let dfdx_v = Self::mul_blocks(&self.dfdx_diag, &self.dfdx_off, &self.v);
        let b: Vec<Vec3> = self
            .force
            .iter()
            .zip(&dfdx_v)
            .map(|(f, d)| vadd(vscale(*f, dt), vscale(*d, dt * dt)))
            .collect();

        let filter = |s: &[Mat3], vec: &mut [Vec3]| {
            for i in 0..vec.len() {
                vec[i] = s[i].mul_vec(vec[i]);
            }
        };
        let dot = |a: &[Vec3], c: &[Vec3]| {
            a.iter().zip(c).map(|(x, y)| vdot(*x, *y)).sum::<f32>()
        };
        let mut dv = self.z.clone();
        let mut fb = b.clone();
        filter(&self.s, &mut fb);
        let bnorm2 = dot(&fb, &fb);
        let delta_target = 0.01f32.powi(2) * bnorm2;
        let adv = Self::mul_blocks(&a_diag, &a_off, &dv);
        let mut r: Vec<Vec3> =
            b.iter().zip(&adv).map(|(bi, ai)| vsub(*bi, *ai)).collect();
        filter(&self.s, &mut r);
        let mut c = r.clone();
        filter(&self.s, &mut c);
        let mut delta_new = dot(&r, &c);
        let mut count = 0usize;
        while delta_new > delta_target && count < 100 {
            let mut q = Self::mul_blocks(&a_diag, &a_off, &c);
            filter(&self.s, &mut q);
            let alpha = delta_new / dot(&c, &q);
            for i in 0..self.numverts {
                dv[i] = vmadd(dv[i], c[i], alpha);
                r[i] = vmadd(r[i], q[i], -alpha);
            }
            let delta_old = delta_new;
            delta_new = dot(&r, &r);
            let beta = delta_new / delta_old;
            for i in 0..self.numverts {
                c[i] = vmadd(r[i], c[i], beta);
            }
            filter(&self.s, &mut c);
            count += 1;
        }
        result.status =
            if count < 100 { SIM_SOLVER_SUCCESS } else { SIM_SOLVER_NO_CONVERGENCE };
        result.iterations = count as i32;
        result.error = if bnorm2 > 0.0 { (delta_new / bnorm2).sqrt() } else { 0.0 };
        self.v_new = self.v.iter().zip(&dv).map(|(v, d)| vadd(*v, *d)).collect();
        result.status == SIM_SOLVER_SUCCESS
    }

    fn solve_positions(&mut self, dt: f32) {
        self.x_new =
            self.x.iter().zip(&self.v_new).map(|(x, v)| vmadd(*x, *v, dt)).collect();
    }
    fn apply_result(&mut self) {
        self.x = self.x_new.clone();
        self.v = self.v_new.clone();
    }

    fn force_gravity(&mut self, i: usize, mass: f32, g: Vec3) {
        let f = vscale(self.world_to_root(i, g), mass);
        self.force[i] = vadd(self.force[i], f);
    }
    fn force_drag(&mut self, drag: f32) {
        for i in 0..self.numverts {
            self.force[i] = vmadd(self.force[i], self.v[i], -drag);
            self.dfdv_diag[i] += Mat3::diag(-drag);
        }
    }
    fn force_extern(&mut self, i: usize, f: Vec3) {
        self.force[i] = vadd(self.force[i], self.world_to_root(i, f));
    }

    fn spring_length(&self, i: usize, j: usize) -> (Vec3, f32, Vec3) {
        let extent = vsub(self.x[j], self.x[i]);
        let vel = vsub(self.v[j], self.v[i]);
        let length = vlen(extent);
        let dir =
            if length > ALMOST_ZERO { vscale(extent, 1.0 / length) } else { ZERO3 };
        (dir, length, vel)
    }
    fn apply_spring(&mut self, i: usize, j: usize, f: Vec3, dfdx: Mat3, dfdv: Mat3) {
        self.force[i] = vadd(self.force[i], f);
        self.force[j] = vsub(self.force[j], f);
        self.dfdx_diag[i] += dfdx;
        self.dfdx_diag[j] += dfdx;
        self.dfdx_off.push(Block { r: i, c: j, m: dfdx.scaled(-1.0) });
        self.dfdv_diag[i] += dfdv;
        self.dfdv_diag[j] += dfdv;
        self.dfdv_off.push(Block { r: i, c: j, m: dfdv.scaled(-1.0) });
    }
    #[allow(clippy::too_many_arguments)]
    fn force_spring_linear(
        &mut self,
        i: usize,
        j: usize,
        restlen: f32,
        k_tension: f32,
        damp_tension: f32,
        k_compression: f32,
        damp_compression: f32,
        resist_compress: bool,
        new_compress: bool,
        clamp_force: f32,
    ) -> bool {
        let (dir, length, vel) = self.spring_length(i, j);
        let (mut f, dfdx, damping);
        if (length >= restlen && length > 0.0) || resist_compress {
            damping = damp_tension;
            let mut stretch = k_tension * (length - restlen);
            if clamp_force > 0.0 && stretch > clamp_force {
                stretch = clamp_force;
            }
            f = vscale(dir, stretch);
            dfdx = dfdx_spring(dir, length, restlen, k_tension);
        } else if new_compress {
            damping = damp_compression;
            f = vscale(dir, fbstar(length, restlen, k_compression, k_compression));
            dfdx = Mat3::outer(dir, dir)
                .scaled(fbstar_jacobi(length, restlen, k_compression, k_compression));
        } else {
            return false;
        }
        f = vmadd(f, dir, damping * vdot(vel, dir));
        self.apply_spring(i, j, f, dfdx, Mat3::outer(dir, dir).scaled(-damping));
        true
    }
    fn force_spring_bending(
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
    fn force_spring_angular(
        &mut self,
        i: usize,
        j: usize,
        poly_a: &[usize],
        poly_b: &[usize],
        restang: f32,
        stiffness: f32,
        damping: f32,
    ) -> bool {
        let poly_avg = |data: &[Vec3], inds: &[usize]| {
            let mut avg = ZERO3;
            for &idx in inds {
                avg = vadd(avg, data[idx]);
            }
            vscale(avg, 1.0 / inds.len() as f32)
        };
        let poly_norm = |a: usize, b: usize, inds: &[usize]| {
            let avg = poly_avg(&self.x, inds);
            let edge_avg = vscale(vadd(self.x[a], self.x[b]), 0.5);
            let mut dir = vsub(avg, edge_avg);
            vnormalize(&mut dir);
            dir
        };
        let dir_a = poly_norm(j, i, poly_a);
        let dir_b = poly_norm(i, j, poly_b);
        let mut dir_e = vsub(self.x[j], self.x[i]);
        vnormalize(&mut dir_e);
        let angle = vdot(vcross(dir_a, dir_b), dir_e).atan2(vdot(dir_a, dir_b));
        let vel_a = poly_avg(&self.v, poly_a);
        let vel_b = poly_avg(&self.v, poly_b);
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
    fn force_spring_bending_hair(
        &mut self,
        i: usize,
        j: usize,
        k: usize,
        target: Vec3,
        stiffness: f32,
        damping: f32,
    ) -> bool {
        let goal = self.world_to_root(j, target);
        let force_at = |core: &Self, q: usize, dx: Vec3, dv: Vec3| -> Vec3 {
            let mut edge = vsub(core.x[k], core.x[j]);
            if q == j {
                edge = vsub(edge, dx);
            }
            if q == k {
                edge = vadd(edge, dx);
            }
            let mut dir = edge;
            vnormalize(&mut dir);
            let mut vel = vsub(core.v[k], core.v[j]);
            if q == j {
                vel = vsub(vel, dv);
            }
            if q == k {
                vel = vadd(vel, dv);
            }
            let f_bend = vscale(vsub(goal, edge), stiffness);
            let vel_ortho = vmadd(vel, dir, -vdot(vel, dir));
            vsub(f_bend, vscale(vel_ortho, damping))
        };
        let fk = force_at(self, k, ZERO3, ZERO3);
        self.force[j] = vsub(self.force[j], fk);
        self.force[k] = vadd(self.force[k], fk);
        // Finite-difference Jacobians, blocks (j,j),(k,k),(i,j),(j,k),(i,k).
        for wrt_pos in [true, false] {
            let estimate = |core: &Self, q: usize| -> Mat3 {
                const DELTA: f32 = 0.00001;
                let mut m = [[0.0; 3]; 3];
                for axis in 0..3 {
                    let mut d = ZERO3;
                    d[axis] = DELTA * 0.5;
                    let (dxp, dvp) = if wrt_pos { (d, ZERO3) } else { (ZERO3, d) };
                    let (dxn, dvn) = if wrt_pos {
                        (vscale(d, -1.0), ZERO3)
                    } else {
                        (ZERO3, vscale(d, -1.0))
                    };
                    let fp = force_at(core, q, dxp, dvp);
                    let fn_ = force_at(core, q, dxn, dvn);
                    for r in 0..3 {
                        m[r][axis] = (fp[r] - fn_[r]) / DELTA;
                    }
                }
                Mat3 { m }
            };
            let d_i = estimate(self, i);
            let d_j = estimate(self, j);
            let d_k = estimate(self, k);
            let (diag, off) = if wrt_pos {
                (&mut self.dfdx_diag, &mut self.dfdx_off)
            } else {
                (&mut self.dfdv_diag, &mut self.dfdv_off)
            };
            diag[j] += d_j.scaled(-1.0);
            diag[k] += d_k;
            off.push(Block { r: i, c: j, m: d_i.scaled(-1.0) });
            off.push(Block { r: j, c: k, m: d_j });
            off.push(Block { r: i, c: k, m: d_i });
        }
        true
    }
    fn force_spring_goal(
        &mut self,
        i: usize,
        goal_x: Vec3,
        goal_v: Vec3,
        stiffness: f32,
        damping: f32,
    ) -> bool {
        let extent = vsub(self.world_to_root(i, goal_x), self.x[i]);
        let vel = vsub(self.world_to_root(i, goal_v), self.v[i]);
        let mut dir = extent;
        let length = vnormalize(&mut dir);
        if length <= ALMOST_ZERO {
            return false;
        }
        let mut f = vscale(dir, stiffness * length);
        f = vmadd(f, dir, damping * vdot(vel, dir));
        self.force[i] = vadd(self.force[i], f);
        self.dfdx_diag[i] += dfdx_spring(dir, length, 0.0, stiffness);
        self.dfdv_diag[i] += Mat3::outer(dir, dir).scaled(-damping);
        true
    }
    fn tri_normal_area(&self, v1: usize, v2: usize, v3: usize) -> (Vec3, f32) {
        let mut nor = vcross(vsub(self.x[v1], self.x[v2]), vsub(self.x[v2], self.x[v3]));
        let area = vnormalize(&mut nor) / 2.0;
        (nor, area)
    }
    fn tri_area(&self, v1: usize, v2: usize, v3: usize) -> f32 {
        self.tri_normal_area(v1, v2, v3).1
    }
    fn tri_tetra_volume_signed_6x(&self, v1: usize, v2: usize, v3: usize) -> f32 {
        vdot(self.x[v1], vcross(self.x[v2], self.x[v3]))
    }
    fn force_pressure(
        &mut self,
        tri: [usize; 3],
        common_pressure: f32,
        vertex_pressure: Option<&[f32]>,
        weights: [f32; 3],
    ) {
        let (nor, area) = self.tri_normal_area(tri[0], tri[1], tri[2]);
        let factor = area / 3.0;
        let mut f = [0.0f32; 3];
        let mut base = common_pressure * factor;
        if let Some(vp) = vertex_pressure {
            for i in 0..3 {
                f[i] = vp[tri[i]] * factor / 4.0;
            }
            base += f[0] + f[1] + f[2];
        }
        for i in 0..3 {
            self.force[tri[i]] =
                vmadd(self.force[tri[i]], nor, (base + f[i]) * weights[i]);
        }
    }
}

fn dfdx_spring(dir: Vec3, length: f32, rest: f32, k: f32) -> Mat3 {
    let m = Mat3::IDENTITY - Mat3::outer(dir, dir);
    (m.scaled(rest / length) - Mat3::IDENTITY).scaled(k)
}
fn fb(length: f32, rest: f32) -> f32 {
    let x = length / rest;
    -11.541 * x.powi(4) + 34.193 * x.powi(3) - 39.083 * x * x + 23.116 * x - 9.713
}
fn fb_deriv(length: f32, rest: f32) -> f32 {
    let x = length / rest;
    -46.164 * x.powi(3) + 102.579 * x * x - 78.166 * x + 23.116
}
fn fbstar(length: f32, rest: f32, kb: f32, cb: f32) -> f32 {
    (kb * fb(length, rest)).max(cb * (length - rest))
}
fn fbstar_jacobi(length: f32, rest: f32, kb: f32, cb: f32) -> f32 {
    if kb * fb(length, rest) < cb * (length - rest) {
        -cb
    } else {
        -kb * fb_deriv(length, rest)
    }
}

// ---------- driver ----------

/// Off-diagonal blocks needed: hair bending couples 3 vertices.
pub fn cloth_count_nondiag_blocks(cloth: &Cloth) -> usize {
    cloth
        .springs
        .iter()
        .map(|s| if s.spring_type & spring_type::BENDING_HAIR != 0 { 3 } else { 1 })
        .sum()
}

fn cloth_get_pressure_weights(
    clmd: &ClothModifierData,
    tri: [usize; 3],
) -> Option<[f32; 3]> {
    if clmd.parms.vgroup_pressure > 0 {
        let mut weights = [0.0f32; 3];
        for j in 0..3 {
            weights[j] = clmd.cloth.verts[tri[j]].pressure_factor;
            if weights[j] == 0.0 {
                return None;
            }
        }
        Some(weights)
    } else {
        Some([1.0; 3])
    }
}

fn cloth_calc_pressure_gradient(
    clmd: &ClothModifierData,
    gradient_vector: Vec3,
) -> Vec<f32> {
    let data = clmd.cloth.implicit.as_ref().expect("solver initialized");
    (0..clmd.cloth.verts.len())
        .map(|i| vdot(data.position(i), gradient_vector))
        .collect()
}

pub fn cloth_calc_volume(clmd: &ClothModifierData) -> f32 {
    if clmd.hairdata.is_some() {
        return 0.0;
    }
    let data = clmd.cloth.implicit.as_ref().expect("solver initialized");
    let mut vol = 0.0f32;
    for &tri in &clmd.cloth.vert_tris {
        if cloth_get_pressure_weights(clmd, tri).is_some() {
            vol += data.tri_tetra_volume_signed_6x(tri[0], tri[1], tri[2]);
        }
    }
    vol / 6.0
}

pub fn cloth_calc_rest_volume(clmd: &ClothModifierData) -> f32 {
    if clmd.hairdata.is_some() {
        return 0.0;
    }
    let verts = &clmd.cloth.verts;
    let mut vol = 0.0f32;
    for &tri in &clmd.cloth.vert_tris {
        if cloth_get_pressure_weights(clmd, tri).is_some() {
            vol += vdot(
                verts[tri[0]].xrest,
                vcross(verts[tri[1]].xrest, verts[tri[2]].xrest),
            );
        }
    }
    vol / 6.0
}

fn cloth_calc_average_pressure(
    clmd: &ClothModifierData,
    vertex_pressure: &[f32],
) -> f32 {
    let data = clmd.cloth.implicit.as_ref().expect("solver initialized");
    let (mut total_force, mut total_area) = (0.0f32, 0.0f32);
    for &tri in &clmd.cloth.vert_tris {
        if cloth_get_pressure_weights(clmd, tri).is_some() {
            let area = data.tri_area(tri[0], tri[1], tri[2]);
            total_force += (vertex_pressure[tri[0]]
                + vertex_pressure[tri[1]]
                + vertex_pressure[tri[2]])
                * area
                / 3.0;
            total_area += area;
        }
    }
    total_force / total_area
}

pub fn sim_cloth_solver_init(clmd: &mut ClothModifierData) -> i32 {
    let nondiag = cloth_count_nondiag_blocks(&clmd.cloth);
    let mut data = ImplicitCore::create(clmd.cloth.verts.len(), nondiag);
    for (i, vert) in clmd.cloth.verts.iter().enumerate() {
        data.set_mass(i, vert.mass);
    }
    for (i, vert) in clmd.cloth.verts.iter().enumerate() {
        data.set_motion_state(i, vert.x, ZERO3);
    }
    clmd.cloth.implicit = Some(data);
    1
}

pub fn sim_cloth_solver_free(clmd: &mut ClothModifierData) {
    clmd.cloth.implicit = None;
}

pub fn sim_cloth_solver_set_positions(clmd: &mut ClothModifierData) {
    let hairdata = &clmd.hairdata;
    let verts = &clmd.cloth.verts;
    let data = clmd.cloth.implicit.as_mut().expect("solver initialized");
    const IDENTITY: [[f32; 3]; 3] =
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for (i, vert) in verts.iter().enumerate() {
        match hairdata {
            Some(roots) => data.set_rest_transform(i, &roots[i].rot),
            None => data.set_rest_transform(i, &IDENTITY),
        }
        data.set_motion_state(i, vert.x, vert.v);
    }
}

pub fn sim_cloth_solver_set_volume(clmd: &mut ClothModifierData) {
    clmd.cloth.initial_mesh_volume = cloth_calc_rest_volume(clmd);
}

fn cloth_setup_constraints(clmd: &mut ClothModifierData) {
    let verts = &mut clmd.cloth.verts;
    let data = clmd.cloth.implicit.as_mut().expect("solver initialized");
    data.clear_constraints();
    for (v, vert) in verts.iter_mut().enumerate() {
        if vert.pinned() {
            data.add_constraint_ndof0(v, ZERO3);
        }
        vert.impulse_count = 0;
    }
}

/// Per-spring force dispatch with upstream stiffness scaling:
/// `k = (base + lin_stiffness * |max - base|) / avg_spring_len`
/// (bending divides by an extra 20).
fn cloth_calc_spring_force(clmd: &mut ClothModifierData, spring_index: usize) {
    let parms = clmd.parms.clone();
    let spring = clmd.cloth.springs[spring_index].clone();
    let using_angular = parms.bending_model == BendingModel::Angular;
    let resist_compress = parms.resist_spring_compress;
    let avg = parms.avg_spring_len + f32::EPSILON;
    let data = clmd.cloth.implicit.as_mut().expect("solver initialized");
    let mut needed = false;

    if spring.spring_type & spring_type::BENDING != 0 && using_angular {
        needed = true;
        let scaling =
            parms.bending + spring.ang_stiffness * (parms.max_bend - parms.bending).abs();
        data.force_spring_angular(
            spring.ij,
            spring.kl,
            &spring.pa,
            &spring.pb,
            spring.restang,
            scaling,
            parms.bending_damping,
        );
    } else if spring.spring_type
        & (spring_type::STRUCTURAL | spring_type::SEWING | spring_type::INTERNAL)
        != 0
    {
        needed = true;
        if spring.spring_type & spring_type::SEWING != 0 {
            let scaling = parms.tension
                + spring.lin_stiffness * (parms.max_tension - parms.tension).abs();
            let k = scaling / avg;
            data.force_spring_linear(
                spring.ij,
                spring.kl,
                spring.restlen,
                k,
                parms.tension_damp,
                k,
                parms.tension_damp,
                resist_compress,
                false,
                parms.max_sewing,
            );
        } else if spring.spring_type & spring_type::STRUCTURAL != 0 {
            let scaling_t = parms.tension
                + spring.lin_stiffness * (parms.max_tension - parms.tension).abs();
            let scaling_c = parms.compression
                + spring.lin_stiffness
                    * (parms.max_compression - parms.compression).abs();
            data.force_spring_linear(
                spring.ij,
                spring.kl,
                spring.restlen,
                scaling_t / avg,
                parms.tension_damp,
                scaling_c / avg,
                parms.compression_damp,
                resist_compress,
                true,
                0.0,
            );
        } else {
            // Internal springs: zero damping disables a direction.
            let scaling_t = parms.internal_tension
                + spring.lin_stiffness
                    * (parms.max_internal_tension - parms.internal_tension).abs();
            let scaling_c = parms.internal_compression
                + spring.lin_stiffness
                    * (parms.max_internal_compression - parms.internal_compression)
                        .abs();
            data.force_spring_linear(
                spring.ij,
                spring.kl,
                spring.restlen,
                scaling_t / avg,
                parms.tension_damp,
                scaling_c / avg,
                parms.compression_damp,
                resist_compress,
                true,
                0.0,
            );
        }
    } else if spring.spring_type & spring_type::SHEAR != 0 {
        needed = true;
        let scaling =
            parms.shear + spring.lin_stiffness * (parms.max_shear - parms.shear).abs();
        let k = scaling / avg;
        data.force_spring_linear(
            spring.ij,
            spring.kl,
            spring.restlen,
            k,
            parms.shear_damp,
            k,
            parms.shear_damp,
            resist_compress,
            true,
            0.0,
        );
    } else if spring.spring_type & spring_type::BENDING != 0 {
        needed = true;
        let scaling =
            parms.bending + spring.lin_stiffness * (parms.max_bend - parms.bending).abs();
        let kb = scaling / (20.0 * avg);
        let cb = kb * parms.bending_damping;
        data.force_spring_bending(spring.ij, spring.kl, spring.restlen, kb, cb);
    } else if spring.spring_type & spring_type::BENDING_HAIR != 0 {
        needed = true;
        let scaling = spring.lin_stiffness * parms.bending;
        let kb = scaling / (20.0 * avg);
        let cb = kb * parms.bending_damping;
        data.force_spring_bending_hair(
            spring.ij, spring.kl, spring.mn, spring.target, kb, cb,
        );
    }
    clmd.cloth.springs[spring_index].needed = needed;
}

fn cloth_calc_force(
    scene: &Scene,
    clmd: &mut ClothModifierData,
    effectors: Option<&dyn EffectorField>,
    time: f32,
) {
    let parms = clmd.parms.clone();
    let drag = parms.cvi * 0.01;
    let gravity = if scene.global_gravity {
        vscale(scene.gravity, 0.001 * parms.global_gravity_weight)
    } else {
        ZERO3
    };

    // Gravity + goal springs.
    let verts = clmd.cloth.verts.clone();
    {
        let data = clmd.cloth.implicit.as_mut().expect("solver initialized");
        for (i, vert) in verts.iter().enumerate() {
            data.force_gravity(i, vert.mass, gravity);
            if !vert.pinned() && vert.goal > f32::EPSILON {
                let goal_x = vlerp(vert.xold, vert.xconst, time / parms.time_scale);
                let goal_v = vsub(vert.xconst, vert.xold);
                let k = vert.goal * parms.goalspring
                    / (parms.avg_spring_len + f32::EPSILON);
                data.force_spring_goal(
                    i,
                    goal_x,
                    goal_v,
                    k,
                    parms.goalfrict * 0.01,
                );
            }
        }
        data.force_drag(drag);
    }

    // Pressure (never for hair).
    if parms.pressure && clmd.hairdata.is_none() {
        let mut pressure_difference = 0.0f32;
        if parms.pressure_volume {
            let init_vol = if parms.target_volume != 0.0 {
                parms.target_volume
            } else {
                clmd.cloth.initial_mesh_volume
            };
            let volume = cloth_calc_volume(clmd);
            if init_vol != 0.0 && volume != init_vol {
                pressure_difference = init_vol / volume - 1.0;
            }
            let max_pressure = parms.uniform_pressure_force.abs() + 200.0;
            pressure_difference = pressure_difference.min(max_pressure);
        }
        pressure_difference += parms.uniform_pressure_force;
        pressure_difference *= parms.pressure_factor;

        let hydrostatic = if parms.fluid_density > 0.0 {
            // Gradient along gravity, scaled to kg/m^3, minus its
            // area-weighted average so net pressure stays as set.
            let fluid_density = parms.fluid_density * 1000.0;
            let mut grad_vec = vscale(gravity, fluid_density);
            // Average-acceleration correction (hydrostatic in the
            // accelerating cloth frame).
            grad_vec = vsub(grad_vec, vscale(clmd.cloth.average_acceleration, fluid_density));
            let mut hp = cloth_calc_pressure_gradient(clmd, grad_vec);
            let avg = cloth_calc_average_pressure(clmd, &hp);
            pressure_difference -= avg;
            for p in &mut hp {
                *p -= avg;
            }
            Some(hp)
        } else {
            None
        };

        if hydrostatic.is_some() || pressure_difference.abs() > 1e-6 {
            let tris = clmd.cloth.vert_tris.clone();
            for tri in tris {
                if let Some(weights) = cloth_get_pressure_weights(clmd, tri) {
                    let data =
                        clmd.cloth.implicit.as_mut().expect("solver initialized");
                    data.force_pressure(
                        tri,
                        pressure_difference,
                        hydrostatic.as_deref(),
                        weights,
                    );
                }
            }
        }
    }

    // Springs.
    for s in 0..clmd.cloth.springs.len() {
        cloth_calc_spring_force(clmd, s);
    }

    // External effector forces via callback.
    if let Some(field) = effectors {
        let data = clmd.cloth.implicit.as_mut().expect("solver initialized");
        for i in 0..verts.len() {
            let f = field.vertex_force(i, data.position(i), data.velocity(i));
            if f != ZERO3 {
                data.force_extern(i, f);
            }
        }
    }
}

/// Hair bounding box over solver positions.
fn hair_get_boundbox(clmd: &ClothModifierData) -> (Vec3, Vec3) {
    let data = clmd.cloth.implicit.as_ref().expect("solver initialized");
    let mut gmin = [f32::INFINITY; 3];
    let mut gmax = [f32::NEG_INFINITY; 3];
    for i in 0..clmd.cloth.verts.len() {
        let x = data.position(i);
        for a in 0..3 {
            gmin[a] = gmin[a].min(x[a]);
            gmax[a] = gmax[a].max(x[a]);
        }
    }
    (gmin, gmax)
}

/// Continuum smoothing: splat velocities to a coarse grid, blend each
/// vertex toward the PIC/FLIP grid velocity by `velocity_smooth`.
/// (The divergence projection itself lives in the hair_volume port.)
fn cloth_continuum_step(clmd: &mut ClothModifierData, _dt: f32) {
    const FLUID_FACTOR: f32 = 0.95;
    let smoothfac = clmd.parms.velocity_smooth;
    clmd.hair_grid_res = [0; 3];
    clmd.hair_grid_min = ZERO3;
    clmd.hair_grid_max = ZERO3;
    clmd.hair_grid_cellsize = 0.0;
    if smoothfac <= 0.0 && clmd.parms.density_strength <= 0.0 {
        return;
    }
    let (gmin, gmax) = hair_get_boundbox(clmd);
    let cellsize = if clmd.parms.voxel_cell_size > 0.0 {
        clmd.parms.voxel_cell_size
    } else {
        0.1
    };
    let res: [usize; 3] = std::array::from_fn(|a| {
        (((gmax[a] - gmin[a]) / cellsize) as usize + 3).clamp(4, 256)
    });
    let origin = vsub(gmin, [cellsize; 3]);
    let idx = |x: Vec3, res: [usize; 3]| -> [usize; 3] {
        std::array::from_fn(|a| {
            (((x[a] - origin[a]) / cellsize) as i32).clamp(0, res[a] as i32 - 2)
                as usize
        })
    };
    let strides = [1, res[0], res[0] * res[1]];
    let mut grid_vel = vec![ZERO3; res[0] * res[1] * res[2]];
    let mut grid_density = vec![0.0f32; res[0] * res[1] * res[2]];

    let positions: Vec<Vec3> = {
        let data = clmd.cloth.implicit.as_ref().expect("solver initialized");
        (0..clmd.cloth.verts.len()).map(|i| data.position(i)).collect()
    };
    let velocities: Vec<Vec3> = {
        let data = clmd.cloth.implicit.as_ref().expect("solver initialized");
        (0..clmd.cloth.verts.len()).map(|i| data.new_velocity(i)).collect()
    };
    // Splat (tent weights).
    for (x, v) in positions.iter().zip(&velocities) {
        let base = idx(*x, res);
        let uvw: Vec3 = std::array::from_fn(|a| {
            (x[a] - origin[a]) / cellsize - base[a] as f32
        });
        for n in 0..8 {
            let corner = [
                base[0] + (n & 1),
                base[1] + ((n >> 1) & 1),
                base[2] + ((n >> 2) & 1),
            ];
            let w: f32 = (0..3)
                .map(|a| if (n >> a) & 1 == 1 { uvw[a] } else { 1.0 - uvw[a] })
                .product();
            let gi = corner[0] * strides[0] + corner[1] * strides[1] + corner[2] * strides[2];
            grid_density[gi] += w;
            grid_vel[gi] = vmadd(grid_vel[gi], *v, w);
        }
    }
    for gi in 0..grid_vel.len() {
        if grid_density[gi] > 0.0 {
            grid_vel[gi] = vscale(grid_vel[gi], 1.0 / grid_density[gi]);
        }
    }
    // Gather + PIC/FLIP blend (smoothed grid == grid here, so FLIP
    // reduces to PIC; the blend factor is kept for parity).
    let data = clmd.cloth.implicit.as_mut().expect("solver initialized");
    for i in 0..positions.len() {
        let base = idx(positions[i], res);
        let uvw: Vec3 = std::array::from_fn(|a| {
            (positions[i][a] - origin[a]) / cellsize - base[a] as f32
        });
        let mut gvel = ZERO3;
        for n in 0..8 {
            let corner = [
                base[0] + (n & 1),
                base[1] + ((n >> 1) & 1),
                base[2] + ((n >> 2) & 1),
            ];
            let w: f32 = (0..3)
                .map(|a| if (n >> a) & 1 == 1 { uvw[a] } else { 1.0 - uvw[a] })
                .product();
            let gi = corner[0] * strides[0] + corner[1] * strides[1] + corner[2] * strides[2];
            gvel = vmadd(gvel, grid_vel[gi], w);
        }
        let v = velocities[i];
        let flip = vadd(vsub(gvel, gvel), v);
        let nv = vlerp(gvel, flip, FLUID_FACTOR);
        data.set_new_velocity(i, vlerp(v, nv, smoothfac));
    }
    clmd.hair_grid_res = res;
    clmd.hair_grid_min = origin;
    clmd.hair_grid_max = vadd(origin, [
        res[0] as f32 * cellsize,
        res[1] as f32 * cellsize,
        res[2] as f32 * cellsize,
    ]);
    clmd.hair_grid_cellsize = cellsize;
}

fn cloth_calc_average_acceleration(clmd: &mut ClothModifierData, dt: f32) {
    let data = clmd.cloth.implicit.as_ref().expect("solver initialized");
    let n = clmd.cloth.verts.len();
    let mut total = ZERO3;
    for i in 0..n {
        total = vadd(total, vsub(data.new_velocity(i), data.velocity(i)));
    }
    total = vscale(total, 1.0 / dt / n as f32);
    // Exponential smoothing with wave-propagation time constant.
    clmd.cloth.average_acceleration =
        vlerp(total, clmd.cloth.average_acceleration, 0.25f32.powf(dt));
}

fn cloth_clear_result(clmd: &mut ClothModifierData) {
    clmd.solver_result = Some(ClothSolverResult::default());
}

fn cloth_record_result(
    clmd: &mut ClothModifierData,
    result: &SolverResult,
    dt: f32,
) {
    let sres = clmd.solver_result.get_or_insert_with(Default::default);
    if sres.has_samples {
        if result.status == SIM_SOLVER_SUCCESS {
            sres.min_error = sres.min_error.min(result.error);
            sres.max_error = sres.max_error.max(result.error);
            sres.avg_error += result.error * dt;
        }
        sres.min_iterations = sres.min_iterations.min(result.iterations);
        sres.max_iterations = sres.max_iterations.max(result.iterations);
        sres.avg_iterations += result.iterations as f32 * dt;
    } else {
        if result.status == SIM_SOLVER_SUCCESS {
            sres.min_error = result.error;
            sres.max_error = result.error;
            sres.avg_error += result.error * dt;
        }
        sres.min_iterations = result.iterations;
        sres.max_iterations = result.iterations;
        sres.avg_iterations += result.iterations as f32 * dt;
        sres.has_samples = true;
    }
    sres.status |= result.status;
}

/// One frame of cloth/hair simulation (`SIM_cloth_solve`): substeps of
/// `dt * timescale` until `timescale` is covered, pinned vertices
/// driven along xold->xconst, results copied back to the cloth verts.
pub fn sim_cloth_solve(
    scene: &Scene,
    clmd: &mut ClothModifierData,
    _frame: f32,
    effectors: Option<&dyn EffectorField>,
    collisions: Option<&mut dyn CollisionSolver>,
) -> i32 {
    let is_hair = clmd.hairdata.is_some();
    let tf = clmd.parms.timescale;
    let dt = clmd.parms.dt * clmd.parms.timescale;
    let use_acceleration = clmd.parms.pressure && clmd.parms.fluid_density > 0.0;
    let mut collisions = collisions;

    cloth_clear_result(clmd);

    if clmd.parms.vgroup_mass > 0 {
        let verts = clmd.cloth.verts.clone();
        let data = clmd.cloth.implicit.as_mut().expect("solver initialized");
        for (i, vert) in verts.iter().enumerate() {
            if vert.pinned() {
                let v = vscale(vsub(vert.xconst, vert.xold), 1.0 / clmd.parms.time_scale);
                data.set_velocity(i, v);
            }
        }
    }
    if !use_acceleration {
        clmd.cloth.average_acceleration = ZERO3;
    }

    let mut step = 0.0f32;
    while step < tf {
        cloth_setup_constraints(clmd);
        clmd.cloth.implicit.as_mut().expect("solver").clear_forces();
        cloth_calc_force(scene, clmd, effectors, step);

        let mut result = SolverResult::default();
        clmd.cloth
            .implicit
            .as_mut()
            .expect("solver")
            .solve_velocities(dt, &mut result);
        cloth_record_result(clmd, &result, dt);

        if let Some(coll) = collisions.as_deref_mut() {
            // Positions are predicted before collision impulses upstream.
            clmd.cloth.implicit.as_mut().expect("solver").solve_positions(dt);
            coll.solve(&mut clmd.cloth, step, dt);
        }
        if is_hair {
            cloth_continuum_step(clmd, dt);
        }
        if use_acceleration {
            cloth_calc_average_acceleration(clmd, dt);
        }

        {
            let data = clmd.cloth.implicit.as_mut().expect("solver");
            data.solve_positions(dt);
            data.apply_result();
        }

        // Move pinned verts to their prescribed position; snapshot txold.
        let verts = clmd.cloth.verts.clone();
        let data = clmd.cloth.implicit.as_mut().expect("solver");
        for (i, vert) in verts.iter().enumerate() {
            if clmd.parms.vgroup_mass > 0 && vert.pinned() {
                let x = vlerp(
                    vert.xold,
                    vert.xconst,
                    (step + dt) / clmd.parms.time_scale,
                );
                data.set_position(i, x);
            }
        }
        for i in 0..clmd.cloth.verts.len() {
            clmd.cloth.verts[i].txold =
                clmd.cloth.implicit.as_ref().expect("solver").position(i);
        }
        step += dt;
    }

    for i in 0..clmd.cloth.verts.len() {
        let (x, v) = {
            let data = clmd.cloth.implicit.as_ref().expect("solver");
            (data.position(i), data.velocity(i))
        };
        clmd.cloth.verts[i].x = x;
        clmd.cloth.verts[i].v = v;
        clmd.cloth.verts[i].txold = x;
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cloth_quad() -> ClothModifierData {
        // Two free verts joined by a structural spring, rest length 1.
        let mk = |x: Vec3| ClothVertex {
            x,
            xold: x,
            xconst: x,
            xrest: x,
            mass: 1.0,
            pressure_factor: 1.0,
            ..Default::default()
        };
        ClothModifierData {
            cloth: Cloth {
                verts: vec![mk([0.0, 0.0, 0.0]), mk([2.0, 0.0, 0.0])],
                springs: vec![ClothSpring {
                    ij: 0,
                    kl: 1,
                    spring_type: spring_type::STRUCTURAL,
                    restlen: 1.0,
                    ..Default::default()
                }],
                vert_tris: Vec::new(),
                implicit: None,
                initial_mesh_volume: 0.0,
                average_acceleration: ZERO3,
            },
            parms: ClothSimSettings {
                dt: 0.01,
                timescale: 0.01,
                ..Default::default()
            },
            hairdata: None,
            solver_result: None,
            hair_grid_res: [0; 3],
            hair_grid_min: ZERO3,
            hair_grid_max: ZERO3,
            hair_grid_cellsize: 0.0,
        }
    }

    #[test]
    fn solve_pulls_stretched_spring_and_falls() {
        let mut clmd = cloth_quad();
        assert_eq!(sim_cloth_solver_init(&mut clmd), 1);
        sim_cloth_solver_set_positions(&mut clmd);
        let scene = Scene::default();
        assert_eq!(sim_cloth_solve(&scene, &mut clmd, 1.0, None, None), 1);
        let gap = clmd.cloth.verts[1].x[0] - clmd.cloth.verts[0].x[0];
        assert!(gap < 2.0, "gap {gap}");
        assert!(clmd.cloth.verts[0].x[2] < 0.0, "gravity should pull down");
        let sres = clmd.solver_result.as_ref().unwrap();
        assert!(sres.status & SIM_SOLVER_SUCCESS != 0);
        sim_cloth_solver_free(&mut clmd);
        assert!(clmd.cloth.implicit.is_none());
    }

    #[test]
    fn pinned_vertex_holds_position() {
        let mut clmd = cloth_quad();
        clmd.cloth.verts[0].flags |= CLOTH_VERT_FLAG_PINNED;
        clmd.parms.vgroup_mass = 1;
        sim_cloth_solver_init(&mut clmd);
        sim_cloth_solver_set_positions(&mut clmd);
        sim_cloth_solve(&Scene::default(), &mut clmd, 1.0, None, None);
        assert!(clmd.cloth.verts[0].x[2].abs() < 1e-5);
        assert!(clmd.cloth.verts[1].x[2] < 0.0);
    }

    #[test]
    fn nondiag_block_counting() {
        let mut clmd = cloth_quad();
        clmd.cloth.springs.push(ClothSpring {
            spring_type: spring_type::BENDING_HAIR,
            ..Default::default()
        });
        assert_eq!(cloth_count_nondiag_blocks(&clmd.cloth), 4);
    }
}
