//! Rust port of upstream Blender file
//! `source/blender/simulation/intern/hair_volume.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial: disabled
//! upstream code omitted (Bresenham segment rasterizer, box filter,
//! collision grid — all `#if 0`) (written, unverified; no build run).
//!
//! Volumetric hair interaction after Petrovic et al. and McAdams &
//! Selle: hair vertices/segments splat density and velocity onto a
//! regular grid, a pressure projection makes the grid velocity
//! divergence-free (with a target-density term), and vertices then
//! blend toward the grid velocity (PIC/FLIP). Grid coordinates in the
//! splat/sample paths are in cell units offset by `gmin`, matching
//! upstream. Original algorithm reimplemented; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/simulation/intern/hair_volume.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1262;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: disabled upstream code omitted (Bresenham segment rasterizer, box filter, collision grid)";

pub type Vec3 = [f32; 3];
const ZERO3: Vec3 = [0.0; 3];
pub const MAX_HAIR_GRID_RES: usize = 256;
/// Cells with density below this are considered empty.
const DENSITY_THRESHOLD: f32 = 0.001;

fn floor_int(value: f32) -> i32 {
    // Upstream: value > 0 ? int(value) : int(value) - 1 (note the
    // off-by-one at exact negative integers, preserved).
    if value > 0.0 {
        value as i32
    } else {
        value as i32 - 1
    }
}
fn floor_mod(value: f32) -> f32 {
    value - value.floor()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HairGridVert {
    pub samples: i32,
    pub velocity: Vec3,
    pub density: f32,
    pub velocity_smooth: Vec3,
}

#[derive(Clone, Debug)]
pub struct HairGrid {
    pub verts: Vec<HairGridVert>,
    pub res: [usize; 3],
    pub gmin: Vec3,
    pub gmax: Vec3,
    pub cellsize: f32,
    pub inv_cellsize: f32,
}

/// Interpolated sample (density, velocity, smoothed velocity, gradients).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HairGridSample {
    pub density: f32,
    pub velocity: Vec3,
    pub velocity_smooth: Vec3,
    pub density_gradient: Vec3,
    /// Always zero upstream (XXX TODO there).
    pub velocity_gradient: [[f32; 3]; 3],
}

impl HairGrid {
    /// `SIM_hair_volume_create_vertex_grid`: one cell of margin around
    /// the bounds, resolution clamped to [4, MAX_HAIR_GRID_RES].
    pub fn create_vertex_grid(mut cellsize: f32, gmin_in: Vec3, gmax_in: Vec3) -> Self {
        if cellsize <= 0.0 {
            cellsize = 1.0;
        }
        let scale = 1.0 / cellsize;
        let mut res = [0usize; 3];
        let mut gmin = ZERO3;
        let mut gmax = ZERO3;
        for axis in 0..3 {
            let resmin = floor_int(gmin_in[axis] * scale) - 1;
            let mut resmax = floor_int(gmax_in[axis] * scale) + 1 + 1;
            let mut r = resmax - resmin + 1;
            if r < 4 {
                r = 4;
                resmax = resmin + 4;
            }
            if r > MAX_HAIR_GRID_RES as i32 {
                r = MAX_HAIR_GRID_RES as i32;
                resmax = resmin + MAX_HAIR_GRID_RES as i32;
            }
            res[axis] = r as usize;
            gmin[axis] = resmin as f32 * cellsize;
            gmax[axis] = resmax as f32 * cellsize;
        }
        Self {
            verts: vec![HairGridVert::default(); res[0] * res[1] * res[2]],
            res,
            gmin,
            gmax,
            cellsize,
            inv_cellsize: scale,
        }
    }

    /// (cellsize, res, gmin, gmax).
    pub fn grid_geometry(&self) -> (f32, [usize; 3], Vec3, Vec3) {
        (self.cellsize, self.res, self.gmin, self.gmax)
    }

    pub fn grid_clear(&mut self) {
        for v in &mut self.verts {
            *v = HairGridVert::default();
        }
    }

    fn strides(&self) -> [usize; 3] {
        [1, self.res[0], self.res[0] * self.res[1]]
    }

    /// Cell index along one axis, clamped so the +1 neighbour exists
    /// (`HAIR_GRID_INDEX_AXIS`).
    fn index_axis(&self, vec: Vec3, axis: usize) -> usize {
        let raw = ((vec[axis] - self.gmin[axis]) * self.inv_cellsize) as i32;
        raw.clamp(0, self.res[axis] as i32 - 2) as usize
    }

    fn offset(&self, vec: Vec3) -> usize {
        let s = self.strides();
        (0..3).map(|axis| self.index_axis(vec, axis) * s[axis]).sum()
    }

    /// Trilinear interpolation of density/velocity/smoothed velocity
    /// plus the (negated, cell-unit) density gradient, as upstream.
    pub fn interpolate(&self, vec: Vec3) -> HairGridSample {
        let s = self.strides();
        let base: [usize; 3] = [self.index_axis(vec, 0), self.index_axis(vec, 1), self.index_axis(vec, 2)];
        let offset: usize = (0..3).map(|a| base[a] * s[a]).sum();
        let uvw: Vec3 = [
            (vec[0] - self.gmin[0]) * self.inv_cellsize - base[0] as f32,
            (vec[1] - self.gmin[1]) * self.inv_cellsize - base[1] as f32,
            (vec[2] - self.gmin[2]) * self.inv_cellsize - base[2] as f32,
        ];
        let corners: [HairGridVert; 8] = std::array::from_fn(|n| {
            self.verts[offset + (n & 1) * s[0] + ((n >> 1) & 1) * s[1] + ((n >> 2) & 1) * s[2]]
        });
        let weight = |n: usize| -> f32 {
            (0..3)
                .map(|axis| {
                    if (n >> axis) & 1 == 1 {
                        uvw[axis]
                    } else {
                        1.0 - uvw[axis]
                    }
                })
                .product()
        };
        let mut sample = HairGridSample::default();
        for n in 0..8 {
            let w = weight(n);
            sample.density += w * corners[n].density;
            for k in 0..3 {
                sample.velocity[k] += w * corners[n].velocity[k];
                sample.velocity_smooth[k] += w * corners[n].velocity_smooth[k];
            }
        }
        // Density gradient: differences across each axis, weighted by
        // the other two axes; upstream's sign convention (low - high).
        for axis in 0..3 {
            let mut grad = 0.0f32;
            for n in 0..8 {
                if (n >> axis) & 1 == 0 {
                    let w: f32 = (0..3)
                        .filter(|&a| a != axis)
                        .map(|a| if (n >> a) & 1 == 1 { uvw[a] } else { 1.0 - uvw[a] })
                        .product();
                    grad += w * (corners[n].density - corners[n | (1 << axis)].density);
                }
            }
            sample.density_gradient[axis] = grad;
        }
        sample
    }

    /// Grid effect as a force: velocity smoothing toward the grid plus
    /// a density-gradient pressure term above `minpressure`.
    pub fn vertex_grid_forces(
        &self,
        x: Vec3,
        v: Vec3,
        smoothfac: f32,
        pressurefac: f32,
        minpressure: f32,
    ) -> (Vec3, [[f32; 3]; 3], [[f32; 3]; 3]) {
        let sample = self.interpolate(x);
        let mut f = ZERO3;
        for k in 0..3 {
            f[k] = (sample.velocity[k] - v[k]) * smoothfac;
        }
        let mut grad = sample.density_gradient;
        let gradlen_raw = (grad.iter().map(|g| g * g).sum::<f32>()).sqrt();
        let gradlen = gradlen_raw - minpressure;
        if gradlen > 0.0 && gradlen_raw > 0.0 {
            for k in 0..3 {
                grad[k] = grad[k] / gradlen_raw * gradlen;
                f[k] += grad[k] * pressurefac;
            }
        }
        let dfdx = [[0.0; 3]; 3];
        // dfdv = (velocity_gradient - I) * smoothfac; gradient is zero.
        let mut dfdv = [[0.0; 3]; 3];
        for k in 0..3 {
            dfdv[k][k] = -smoothfac;
        }
        (f, dfdx, dfdv)
    }

    /// PIC/FLIP blended velocity: PIC takes the smoothed grid velocity,
    /// FLIP adds the grid velocity change to the particle velocity.
    pub fn grid_velocity(&self, x: Vec3, v: Vec3, fluid_factor: f32) -> Vec3 {
        let sample = self.interpolate(x);
        let mut out = ZERO3;
        for k in 0..3 {
            let pic = sample.velocity_smooth[k];
            let flip = sample.velocity_smooth[k] - sample.velocity[k] + v[k];
            out[k] = pic + (flip - pic) * fluid_factor;
        }
        out
    }

    fn point_valid(&self, vec: Vec3) -> bool {
        (0..3).all(|a| vec[a] >= self.gmin[a] && vec[a] <= self.gmax[a])
    }

    /// Tent (trilinear) splat weights for the 8 surrounding vertices.
    fn weights(&self, vec: Vec3) -> (usize, [f32; 8]) {
        let base: [usize; 3] =
            [self.index_axis(vec, 0), self.index_axis(vec, 1), self.index_axis(vec, 2)];
        let s = self.strides();
        let offset: usize = (0..3).map(|a| base[a] * s[a]).sum();
        let uvw: Vec3 = [
            (vec[0] - self.gmin[0]) * self.inv_cellsize,
            (vec[1] - self.gmin[1]) * self.inv_cellsize,
            (vec[2] - self.gmin[2]) * self.inv_cellsize,
        ];
        let mut w = [0.0f32; 8];
        for n in 0..8 {
            w[n] = (0..3)
                .map(|axis| {
                    let corner = base[axis] as f32 + ((n >> axis) & 1) as f32;
                    1.0 - (uvw[axis] - corner).abs()
                })
                .product();
        }
        (offset, w)
    }

    pub fn add_vertex(&mut self, x: Vec3, v: Vec3) {
        if !self.point_valid(x) {
            return;
        }
        let (offset, weights) = self.weights(x);
        let s = self.strides();
        for n in 0..8 {
            let idx = offset + (n & 1) * s[0] + ((n >> 1) & 1) * s[1] + ((n >> 2) & 1) * s[2];
            self.verts[idx].density += weights[n];
            for k in 0..3 {
                self.verts[idx].velocity[k] += v[k] * weights[n];
            }
        }
    }

    /// Active upstream implementation: 10 samples along segment x2-x3,
    /// each splatting to grid vertices within radius 1.5 cells with a
    /// linear falloff. Positions here are converted to cell units
    /// first (upstream callers pass grid-space coordinates).
    #[allow(clippy::too_many_arguments)]
    pub fn add_segment(
        &mut self,
        _x1: Vec3,
        _v1: Vec3,
        x2: Vec3,
        v2: Vec3,
        x3: Vec3,
        v3: Vec3,
        _x4: Vec3,
        _v4: Vec3,
        _dir1: Vec3,
        _dir2: Vec3,
        _dir3: Vec3,
    ) {
        const RADIUS: f32 = 1.5;
        const NUM_SAMPLES: usize = 10;
        let to_grid = |p: Vec3| -> Vec3 {
            [
                (p[0] - self.gmin[0]) * self.inv_cellsize,
                (p[1] - self.gmin[1]) * self.inv_cellsize,
                (p[2] - self.gmin[2]) * self.inv_cellsize,
            ]
        };
        let (g2, g3) = (to_grid(x2), to_grid(x3));
        let s = self.strides();
        for sample in 0..NUM_SAMPLES {
            let f = sample as f32 / (NUM_SAMPLES - 1) as f32;
            let mut x = ZERO3;
            let mut v = ZERO3;
            for k in 0..3 {
                x[k] = g2[k] + (g3[k] - g2[k]) * f;
                v[k] = v2[k] + (v3[k] - v2[k]) * f;
            }
            let lo: [i32; 3] =
                std::array::from_fn(|a| (floor_int(x[a]) - 2).max(0));
            let hi: [i32; 3] = std::array::from_fn(|a| {
                (floor_int(x[a]) + 2).min(self.res[a] as i32 - 1)
            });
            for kk in lo[2]..=hi[2] {
                for jj in lo[1]..=hi[1] {
                    for ii in lo[0]..=hi[0] {
                        let loc = [ii as f32, jj as f32, kk as f32];
                        let dist = (0..3)
                            .map(|a| (x[a] - loc[a]).powi(2))
                            .sum::<f32>()
                            .sqrt();
                        let weight = (RADIUS - dist) * self.inv_cellsize;
                        if weight > 0.0 {
                            let idx = ii as usize * s[0]
                                + jj as usize * s[1]
                                + kk as usize * s[2];
                            for k in 0..3 {
                                self.verts[idx].velocity[k] += v[k] * weight;
                            }
                            self.verts[idx].density += weight;
                            self.verts[idx].samples += 1;
                        }
                    }
                }
            }
        }
    }

    /// Divide accumulated velocity by density where density > 0.
    pub fn normalize_vertex_grid(&mut self) {
        for vert in &mut self.verts {
            if vert.density > 0.0 {
                let inv = 1.0 / vert.density;
                for k in 0..3 {
                    vert.velocity[k] *= inv;
                }
            }
        }
    }

    /// Pressure projection: solve the Poisson equation for pressure on
    /// the padded grid (margin cells pinned to zero) with CG
    /// (100 iterations, tolerance 0.01, as upstream), then subtract the
    /// pressure gradient from the velocity into `velocity_smooth`.
    /// The Laplacian uses diagonal 6 with -1 for each occupied
    /// neighbour; empty/margin cells get identity rows.
    pub fn solve_divergence(
        &mut self,
        _dt: f32,
        target_density: f32,
        target_strength: f32,
    ) -> bool {
        let flowfac = self.cellsize;
        let inv_flowfac = 1.0 / self.cellsize;
        let res = self.res;
        let res_a = [res[0] + 2, res[1] + 2, res[2] + 2];
        let stride = self.strides();
        let stride_a = [1, res_a[0], res_a[0] * res_a[1]];
        let num_a = res_a[0] * res_a[1] * res_a[2];

        // Map padded index -> grid index (None on the margin shell).
        let grid_index = |i: usize, j: usize, k: usize| -> Option<usize> {
            if i == 0 || j == 0 || k == 0 || i >= res_a[0] - 1 || j >= res_a[1] - 1
                || k >= res_a[2] - 1
            {
                None
            } else {
                Some((i - 1) * stride[0] + (j - 1) * stride[1] + (k - 1) * stride[2])
            }
        };
        // Neighbour coupling is skipped within one cell of the padded
        // boundary (upstream NEIGHBOR_MARGIN): lower neighbour needs
        // coord >= 2, upper needs coord + 2 < res_a.

        // Right-hand side: -0.5 * cellsize * divergence - density target.
        let mut b = vec![0.0f32; num_a];
        for k in 0..res_a[2] {
            for j in 0..res_a[1] {
                for i in 0..res_a[0] {
                    let Some(gi) = grid_index(i, j, k) else { continue };
                    let v0 = self.verts[gi].velocity;
                    let coords = [i, j, k];
                    let mut div = 0.0f32;
                    for axis in 0..3 {
                        if coords[axis] >= 2 {
                            div += v0[axis] - self.verts[gi - stride[axis]].velocity[axis];
                        }
                        if coords[axis] + 2 < res_a[axis] {
                            div += self.verts[gi + stride[axis]].velocity[axis] - v0[axis];
                        }
                    }
                    let divergence = -0.5 * flowfac * div;
                    let target = density_divergence(
                        self.verts[gi].density,
                        target_density,
                        target_strength,
                    );
                    b[i * stride_a[0] + j * stride_a[1] + k * stride_a[2]] =
                        divergence - target;
                }
            }
        }

        // Matrix operator.
        let verts = &self.verts;
        let apply = |p: &[f32], out: &mut [f32]| {
            for k in 0..res_a[2] {
                for j in 0..res_a[1] {
                    for i in 0..res_a[0] {
                        let u = i * stride_a[0] + j * stride_a[1] + k * stride_a[2];
                        let Some(gi) = grid_index(i, j, k) else {
                            out[u] = p[u];
                            continue;
                        };
                        if verts[gi].density <= DENSITY_THRESHOLD {
                            out[u] = p[u];
                            continue;
                        }
                        let coords = [i, j, k];
                        let mut sum = 6.0 * p[u];
                        for axis in 0..3 {
                            // lower neighbour
                            if coords[axis] >= 2
                                && verts[gi - stride[axis]].density > DENSITY_THRESHOLD
                            {
                                sum -= p[u - stride_a[axis]];
                            }
                            if coords[axis] + 2 < res_a[axis]
                                && verts[gi + stride[axis]].density > DENSITY_THRESHOLD
                            {
                                sum -= p[u + stride_a[axis]];
                            }
                        }
                        out[u] = sum;
                    }
                }
            }
        };

        let (pressure, converged) = conjugate_gradient(&apply, &b, 100, 0.01);
        if !converged {
            return false;
        }

        for k in 0..res_a[2] {
            for j in 0..res_a[1] {
                for i in 0..res_a[0] {
                    let Some(gi) = grid_index(i, j, k) else { continue };
                    if self.verts[gi].density > DENSITY_THRESHOLD {
                        let u = i * stride_a[0] + j * stride_a[1] + k * stride_a[2];
                        let mut dvel = ZERO3;
                        for axis in 0..3 {
                            dvel[axis] =
                                pressure[u + stride_a[axis]] - pressure[u - stride_a[axis]];
                        }
                        for axis in 0..3 {
                            self.verts[gi].velocity_smooth[axis] =
                                self.verts[gi].velocity[axis]
                                    - 0.5 * inv_flowfac * dvel[axis];
                        }
                    } else {
                        self.verts[gi].velocity_smooth = ZERO3;
                    }
                }
            }
        }
        true
    }

    /// Grid-space to world-space point (`grid_to_world`).
    pub fn grid_to_world(&self, vec: Vec3) -> Vec3 {
        [
            vec[0] * self.cellsize + self.gmin[0],
            vec[1] * self.cellsize + self.gmin[1],
            vec[2] * self.cellsize + self.gmin[2],
        ]
    }

    pub fn offset_of(&self, vec: Vec3) -> usize {
        self.offset(vec)
    }
}

/// Target-density pressure contribution (Losasso et al. model):
/// active only where density exceeds both the empty threshold and the
/// target.
pub fn density_divergence(density: f32, target_density: f32, strength: f32) -> f32 {
    if density > DENSITY_THRESHOLD && density > target_density {
        strength * (target_density / density).ln()
    } else {
        0.0
    }
}

/// Plain CG with diagonal-free operator, Eigen-style stopping:
/// relative residual norm <= tolerance, capped iterations.
fn conjugate_gradient(
    apply: &dyn Fn(&[f32], &mut [f32]),
    b: &[f32],
    max_iters: usize,
    tolerance: f32,
) -> (Vec<f32>, bool) {
    let n = b.len();
    let dot = |a: &[f32], c: &[f32]| a.iter().zip(c).map(|(x, y)| x * y).sum::<f32>();
    let mut x = vec![0.0f32; n];
    let mut r = b.to_vec();
    let bnorm2 = dot(b, b);
    if bnorm2 == 0.0 {
        return (x, true);
    }
    let threshold = tolerance * tolerance * bnorm2;
    let mut p = r.clone();
    let mut rs = dot(&r, &r);
    let mut ap = vec![0.0f32; n];
    for _ in 0..max_iters {
        if rs < threshold {
            return (x, true);
        }
        apply(&p, &mut ap);
        let alpha = rs / dot(&p, &ap);
        for i in 0..n {
            x[i] += alpha * p[i];
            r[i] -= alpha * ap[i];
        }
        let rs_new = dot(&r, &r);
        let beta = rs_new / rs;
        for i in 0..n {
            p[i] = r[i] + beta * p[i];
        }
        rs = rs_new;
    }
    (x, rs < threshold)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_creation_clamps_resolution() {
        let g = HairGrid::create_vertex_grid(0.1, [0.0, 0.0, 0.0], [0.05, 0.05, 0.05]);
        assert!(g.res.iter().all(|&r| r >= 4));
        let big = HairGrid::create_vertex_grid(0.001, [0.0; 3], [10.0; 3]);
        assert!(big.res.iter().all(|&r| r <= MAX_HAIR_GRID_RES));
        let bad = HairGrid::create_vertex_grid(0.0, [0.0; 3], [1.0; 3]);
        assert_eq!(bad.cellsize, 1.0);
    }

    #[test]
    fn splat_and_interpolate_roundtrip() {
        let mut g = HairGrid::create_vertex_grid(0.5, [-1.0; 3], [1.0; 3]);
        g.add_vertex([0.0, 0.0, 0.0], [1.0, 2.0, 3.0]);
        g.normalize_vertex_grid();
        let s = g.interpolate([0.0, 0.0, 0.0]);
        assert!(s.density > 0.0);
        // Normalized velocity at the splat centre recovers the input.
        assert!((s.velocity[0] - 1.0).abs() < 0.6, "{:?}", s.velocity);
    }

    #[test]
    fn divergence_solve_smooths_velocity() {
        let mut g = HairGrid::create_vertex_grid(0.25, [-1.0; 3], [1.0; 3]);
        for x in [-0.5, 0.0, 0.5] {
            g.add_vertex([x, 0.0, 0.0], [x, 0.0, 0.0]); // expanding field
        }
        g.normalize_vertex_grid();
        assert!(g.solve_divergence(0.01, 0.0, 0.0));
        let s = g.interpolate([0.0, 0.0, 0.0]);
        assert!(s.velocity_smooth.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn density_target_only_when_overfull() {
        assert_eq!(density_divergence(0.5, 1.0, 2.0), 0.0);
        assert!(density_divergence(2.0, 1.0, 2.0) < 0.0);
        assert_eq!(floor_mod(2.25), 0.25);
    }
}
