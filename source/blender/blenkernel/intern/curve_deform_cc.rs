//! Curve modifier deformation: map coordinates along a curve path
//! (stretch or arc-length parameterisation, optional path radius,
//! vertex-group weights, six deform axes). DNA Object/Curve, BMesh
//! and the evaluated curve cache are plain data here: the path is a
//! list of samples with quaternions and radii, and object matrices
//! are given directly. Those integrations are the named omission.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curve_deform.cc";
pub const ORIGINAL_LINES: u32 = 447;
pub const STATUS: &str = "written-partial: DNA Object/Curve, BMesh/editmesh and evaluated curve-cache path replaced by plain path samples and matrices; deform math, bounds and weight handling implemented";

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4]; // w, x, y, z
pub type Mat4 = [[f32; 4]; 4];
pub type Mat3 = [[f32; 3]; 3];

pub const FLAG_INVERT_VGROUP: u32 = 1;

fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn normalize(a: Vec3) -> Vec3 {
    let len = length(a);
    if len == 0.0 { [0.0; 3] } else { scale(a, 1.0 / len) }
}
fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 { add(a, scale(sub(b, a), t)) }

pub fn mat4_identity() -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 { m[i][i] = 1.0; }
    m
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}
pub fn mat4_transform_point(m: &Mat4, v: Vec3) -> Vec3 {
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2] + m[i][3];
    }
    out
}
pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    let mut a = *m;
    let mut inv = mat4_identity();
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| {
            a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap_or(std::cmp::Ordering::Equal)
        })?;
        if a[pivot][col].abs() < 1.0e-12 { return None; }
        a.swap(col, pivot);
        inv.swap(col, pivot);
        let d = a[col][col];
        for j in 0..4 {
            a[col][j] /= d;
            inv[col][j] /= d;
        }
        for row in 0..4 {
            if row != col && a[row][col] != 0.0 {
                let f = a[row][col];
                for j in 0..4 {
                    a[row][j] -= f * a[col][j];
                    inv[row][j] -= f * inv[col][j];
                }
            }
        }
    }
    Some(inv)
}

fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}
fn quat_normalize(q: Quat) -> Quat {
    let len = (q.iter().map(|v| v * v).sum::<f32>()).sqrt();
    if len == 0.0 { [1.0, 0.0, 0.0, 0.0] } else { q.map(|v| v / len) }
}
fn quat_rotate(q: Quat, v: Vec3) -> Vec3 {
    let u = [q[1], q[2], q[3]];
    add(add(v, scale(cross(u, v), 2.0 * q[0])),
        scale(cross(u, cross(u, v)), 2.0))
}
fn quat_slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let mut b = b;
    let mut d: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    if d < 0.0 {
        b = b.map(|v| -v);
        d = -d;
    }
    if d > 0.9995 {
        return quat_normalize(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t));
    }
    let theta = d.clamp(-1.0, 1.0).acos();
    let sin = theta.sin();
    let (wa, wb) = (((1.0 - t) * theta).sin() / sin, (t * theta).sin() / sin);
    std::array::from_fn(|i| a[i] * wa + b[i] * wb)
}
fn quat_between(a: Vec3, b: Vec3) -> Quat {
    let (a, b) = (normalize(a), normalize(b));
    let d = dot(a, b);
    if d < -0.99999 {
        let axis = normalize(cross(a, if a[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
        return [0.0, axis[0], axis[1], axis[2]];
    }
    let c = cross(a, b);
    quat_normalize([1.0 + d, c[0], c[1], c[2]])
}
fn quat_to_mat3(q: Quat) -> Mat3 {
    let [w, x, y, z] = quat_normalize(q);
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

fn quat_apply_track(quat: Quat, axis: usize, upflag: usize) -> Quat {
    let s = std::f32::consts::FRAC_1_SQRT_2;
    let track: [Quat; 6] = [
        [s, 0.0, -s, 0.0],
        [0.5, 0.5, 0.5, 0.5],
        [s, 0.0, 0.0, s],
        [s, 0.0, s, 0.0],
        [0.5, -0.5, -0.5, 0.5],
        [0.0, s, s, 0.0],
    ];
    let mut out = quat_mul(quat, track[axis.min(5)]);
    let axis = if axis > 2 { axis - 3 } else { axis };
    if upflag != (2 - axis) >> 1 {
        let mut q = [s, 0.0, 0.0, 0.0];
        q[axis + 1] = if axis == 1 { s } else { -s };
        out = quat_mul(out, q);
    }
    out
}

fn vec_apply_track(vec: Vec3, axis: usize) -> Vec3 {
    match axis {
        0 | 3 => [vec[0], vec[2], -vec[1]],
        4 => [-vec[2], vec[1], vec[0]],
        5 => [-vec[0], -vec[1], vec[2]],
        _ => vec,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PathSample {
    pub loc: Vec3,
    pub dir: Vec3,
    pub quat: Quat,
    pub radius: f32,
}

#[derive(Clone, Debug, Default)]
pub struct CurvePath {
    pub samples: Vec<PathSample>,
    pub accum_length: Vec<f32>,
}

impl CurvePath {
    pub fn from_samples(samples: Vec<PathSample>) -> Self {
        let mut accum = Vec::with_capacity(samples.len());
        let mut total = 0.0f32;
        for i in 0..samples.len() {
            if i > 0 {
                total += length(sub(samples[i].loc, samples[i - 1].loc));
            }
            accum.push(total);
        }
        Self { samples, accum_length: accum }
    }
    pub fn total_length(&self) -> f32 {
        self.accum_length.last().copied().unwrap_or(0.0)
    }
    /// Sample at normalised factor (clamped to the path ends).
    pub fn where_on_path(&self, fac: f32) -> Option<PathSample> {
        if self.samples.is_empty() || self.accum_length.is_empty() {
            return None;
        }
        let target = (fac * self.total_length()).clamp(0.0, self.total_length());
        let upper = self.accum_length.iter()
            .position(|&l| l >= target)
            .unwrap_or(self.samples.len() - 1);
        if upper == 0 {
            return Some(self.samples[0]);
        }
        let (l0, l1) = (self.accum_length[upper - 1], self.accum_length[upper]);
        let t = if l1 > l0 { (target - l0) / (l1 - l0) } else { 0.0 };
        let (a, b) = (self.samples[upper - 1], self.samples[upper]);
        Some(PathSample {
            loc: mix(a.loc, b.loc, t),
            dir: normalize(mix(a.dir, b.dir, t)),
            quat: quat_slerp(a.quat, b.quat, t),
            radius: a.radius + (b.radius - a.radius) * t,
        })
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CurveOptions {
    pub stretch: bool,
    pub path_radius: bool,
    pub deform_bounds_off: bool,
}

#[derive(Clone, Debug)]
pub struct CurveDeform {
    pub dmin: Vec3,
    pub dmax: Vec3,
    pub curvespace: Mat4,
    pub objectspace: Mat4,
    pub objectspace3: Mat3,
    pub no_rot_axis: usize, // 0 = none, else axis + 1
}

pub fn init_curve_deform(curve_object_to_world: &Mat4,
    target_object_to_world: &Mat4) -> Option<CurveDeform> {
    let inverse_target = mat4_invert(target_object_to_world)?;
    let objectspace = mat4_mul(&inverse_target, curve_object_to_world);
    let curvespace = mat4_invert(&objectspace)?;
    let mut objectspace3 = [[0.0; 3]; 3];
    for i in 0..3 {
        objectspace3[i].copy_from_slice(&objectspace[i][..3]);
    }
    Some(CurveDeform {
        dmin: [0.0; 3], dmax: [0.0; 3],
        curvespace, objectspace, objectspace3, no_rot_axis: 0,
    })
}

fn calc_curve_deform(path: &CurvePath, options: CurveOptions, co: &mut Vec3,
    axis: usize, cd: &CurveDeform) -> Option<Quat> {
    let neg = axis > 2;
    let index = if neg { axis - 3 } else { axis };
    let fac = if options.stretch {
        let divisor = cd.dmax[index] - cd.dmin[index];
        if divisor > f32::EPSILON {
            if neg {
                -(co[index] - cd.dmax[index]) / divisor
            } else {
                (co[index] - cd.dmin[index]) / divisor
            }
        } else { 0.0 }
    } else {
        let total = path.total_length();
        if total > f32::EPSILON {
            if neg {
                -(co[index] - cd.dmax[index]) / total
            } else {
                (co[index] - cd.dmin[index]) / total
            }
        } else { 0.0 }
    };
    let sample = path.where_on_path(fac)?;
    let mut quat = sample.quat;
    if cd.no_rot_axis != 0 {
        let mut dir_flat = sample.dir;
        dir_flat[cd.no_rot_axis - 1] = 0.0;
        let q = quat_between(normalize(sample.dir), normalize(dir_flat));
        quat = quat_mul(q, quat);
    }
    quat = quat_apply_track(quat, axis, if axis == 0 || axis == 2 { 1 } else { 0 });
    let mut cent = vec_apply_track(*co, axis);
    cent[index] = 0.0;
    if options.path_radius {
        cent = scale(cent, sample.radius);
    }
    quat = quat_normalize(quat);
    *co = add(quat_rotate(quat, cent), sample.loc);
    Some(quat)
}

/// Deform coordinates in place. `weights` are resolved vertex-group
/// weights (absent = full weight); `axis` is 0..=5 (XYZ, -XYZ).
pub fn deform_coords(path: &CurvePath, options: CurveOptions,
    curve_object_to_world: &Mat4, target_object_to_world: &Mat4,
    coords: &mut [Vec3], weights: Option<&[f32]>, flag: u32, axis: usize) {
    if axis > 5 { return; }
    let Some(mut cd) = init_curve_deform(curve_object_to_world, target_object_to_world)
    else { return };
    let neg = axis > 2;
    if options.deform_bounds_off {
        if neg {
            cd.dmin = [-1.0; 3];
            cd.dmax = [0.0; 3];
        } else {
            cd.dmin = [0.0; 3];
            cd.dmax = [1.0; 3];
        }
    } else {
        cd.dmin = [f32::INFINITY; 3];
        cd.dmax = [f32::NEG_INFINITY; 3];
    }
    let weight_of = |i: usize| -> f32 {
        match weights {
            None => 1.0,
            Some(w) => {
                let base = w.get(i).copied().unwrap_or(0.0);
                if flag & FLAG_INVERT_VGROUP != 0 { 1.0 - base } else { base }
            }
        }
    };
    // First pass: to curve space, gathering bounds when needed.
    for (i, co) in coords.iter_mut().enumerate() {
        if weight_of(i) > 0.0 {
            *co = mat4_transform_point(&cd.curvespace, *co);
            if !options.deform_bounds_off {
                for a in 0..3 {
                    cd.dmin[a] = cd.dmin[a].min(co[a]);
                    cd.dmax[a] = cd.dmax[a].max(co[a]);
                }
            }
        }
    }
    for (i, co) in coords.iter_mut().enumerate() {
        let weight = weight_of(i);
        if weight <= 0.0 { continue; }
        let original_curve_space = *co;
        let mut deformed = *co;
        calc_curve_deform(path, options, &mut deformed, axis, &cd);
        *co = mix(original_curve_space, deformed, weight);
        *co = mat4_transform_point(&cd.objectspace, *co);
    }
}

/// Deform a single coordinate, returning the rotation matrix.
pub fn deform_co(path: &CurvePath, options: CurveOptions,
    curve_object_to_world: &Mat4, target_object_to_world: &Mat4,
    orco: Vec3, vec: &mut Vec3, no_rot_axis: usize, axis: usize) -> Mat3 {
    let identity: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let Some(mut cd) = init_curve_deform(curve_object_to_world, target_object_to_world)
    else { return identity };
    cd.no_rot_axis = no_rot_axis;
    cd.dmin = orco;
    cd.dmax = orco;
    *vec = mat4_transform_point(&cd.curvespace, *vec);
    let result = match calc_curve_deform(path, options, vec, axis, &cd) {
        Some(quat) => {
            let qmat = quat_to_mat3(quat);
            let mut out = [[0.0; 3]; 3];
            for i in 0..3 {
                for j in 0..3 {
                    out[i][j] = (0..3).map(|k| qmat[i][k] * cd.objectspace3[k][j]).sum();
                }
            }
            out
        }
        None => identity,
    };
    *vec = mat4_transform_point(&cd.objectspace, *vec);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn straight_path() -> CurvePath {
        // Path along +Y, identity orientation, radius 2.
        CurvePath::from_samples((0..=4).map(|i| PathSample {
            loc: [0.0, i as f32, 0.0],
            dir: [0.0, 1.0, 0.0],
            quat: [1.0, 0.0, 0.0, 0.0],
            radius: 2.0,
        }).collect())
    }
    #[test]
    fn path_sampling() {
        let path = straight_path();
        assert_eq!(path.total_length(), 4.0);
        let mid = path.where_on_path(0.5).expect("sample");
        assert_eq!(mid.loc, [0.0, 2.0, 0.0]);
        assert_eq!(path.where_on_path(2.0).expect("clamp").loc, [0.0, 4.0, 0.0]);
    }
    #[test]
    fn deform_along_y_stretch() {
        let path = straight_path();
        let identity = mat4_identity();
        let mut coords = vec![[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        deform_coords(&path,
            CurveOptions { stretch: true, ..Default::default() },
            &identity, &identity, &mut coords, None, 0, 1);
        // Bounds 0..1 in Y stretch onto the full 4-unit path.
        assert!((coords[0][1]).abs() < 1e-6, "{:?}", coords[0]);
        assert!((coords[1][1] - 4.0).abs() < 1e-5, "{:?}", coords[1]);
    }
    #[test]
    fn weights_blend() {
        let path = straight_path();
        let identity = mat4_identity();
        let mut coords = vec![[1.0, 0.0, 0.0]];
        deform_coords(&path,
            CurveOptions { stretch: true, deform_bounds_off: true, ..Default::default() },
            &identity, &identity, &mut coords, Some(&[0.0]), 0, 1);
        assert_eq!(coords[0], [1.0, 0.0, 0.0]); // zero weight: untouched
    }
}
