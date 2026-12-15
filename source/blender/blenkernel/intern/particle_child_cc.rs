// Child-particle path deformation: kink, clump, rough and twist.
//
// Rust counterpart of Blender's `particle_child.cc`. A child strand is a
// polyline of cache keys derived from a parent strand; the functions here
// displace those keys in place. Everything is self-contained: the small
// vector/quaternion/curve/noise kernels the original borrows from BLI and
// BKE_colortools are duplicated locally (module wiring is a later phase).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/particle_child.cc";
pub const ORIGINAL_LINES: usize = 900;
pub const STATUS: &str = "written-partial: guide-effector evaluation (do_guides/depsgraph) is a caller-supplied callback; BLI voronoi/turbulence noise replaced by deterministic hash-noise kernels with the same interface and range, not bit-identical; CurveMapping is a piecewise-linear local copy, not the full BKE curve table";

// ---------------------------------------------------------------------------
// DNA constants (verified against DNA_particle_types.h)
// ---------------------------------------------------------------------------

/// `ParticleSettings::kink`
pub mod kink_type {
    pub const NO: i16 = 0;
    pub const CURL: i16 = 1;
    pub const RADIAL: i16 = 2;
    pub const WAVE: i16 = 3;
    pub const BRAID: i16 = 4;
    pub const SPIRAL: i16 = 5;
}
/// `ParticleSettings::childtype`
pub mod child_type {
    pub const PARTICLES: i16 = 1;
    pub const FACES: i16 = 2;
}
/// `ParticleSettings::child_flag`
pub mod child_flag {
    pub const USE_CLUMP_NOISE: i32 = 1 << 0;
    pub const USE_CLUMP_CURVE: i32 = 1 << 1;
    pub const USE_ROUGH_CURVE: i32 = 1 << 2;
    pub const USE_TWIST_CURVE: i32 = 1 << 3;
}
/// `ParticleSettings::flag` bits used here.
pub mod part_flag {
    pub const CHILD_EFFECT: i32 = 1 << 27;
}

// ---------------------------------------------------------------------------
// Small math kernels
// ---------------------------------------------------------------------------

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4]; // w, x, y, z
pub type Mat4 = [[f32; 4]; 4]; // column-major, like Blender

pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn madd(a: Vec3, b: Vec3, s: f32) -> Vec3 { add(a, scale(b, s)) }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { [0.0; 3] }
}
pub fn interp(a: Vec3, b: Vec3, t: f32) -> Vec3 { madd(a, sub(b, a), t) }
/// Component of `a` parallel to `b` (zero when `b` is degenerate).
pub fn project(a: Vec3, b: Vec3) -> Vec3 {
    let d = dot(b, b);
    if d > 0.0 { scale(b, dot(a, b) / d) } else { [0.0; 3] }
}
pub fn clamp_f(v: f32, lo: f32, hi: f32) -> f32 { v.max(lo).min(hi) }

pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}
pub fn quat_rotate(q: Quat, v: Vec3) -> Vec3 {
    let u = [q[1], q[2], q[3]];
    let t = scale(cross(u, v), 2.0);
    add(add(v, scale(t, q[0])), cross(u, t))
}
pub fn axis_angle_to_quat(axis: Vec3, angle: f32) -> Quat {
    let n = normalize(axis);
    if length(n) == 0.0 { return [1.0, 0.0, 0.0, 0.0]; }
    let s = (angle * 0.5).sin();
    [(angle * 0.5).cos(), n[0] * s, n[1] * s, n[2] * s]
}
pub fn quat_interp(a: Quat, b: Quat, t: f32) -> Quat {
    let sign = if a.iter().zip(&b).map(|(x, y)| x * y).sum::<f32>() < 0.0 { -1.0 } else { 1.0 };
    let mut r = [0.0f32; 4];
    for i in 0..4 { r[i] = a[i] + (sign * b[i] - a[i]) * t; }
    let l = r.iter().map(|x| x * x).sum::<f32>().sqrt();
    if l > 0.0 { for x in &mut r { *x /= l; } }
    r
}
/// Rotate `v` around `axis` by `angle` (Rodrigues).
pub fn rotate_axis_angle(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let n = normalize(axis);
    if length(n) == 0.0 { return v; }
    let (s, c) = angle.sin_cos();
    add(add(scale(v, c), scale(cross(n, v), s)), scale(n, dot(n, v) * (1.0 - c)))
}
/// Direction part of a column-major 4x4 applied to a vector.
pub fn mat4_dir(m: &Mat4, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}
pub const IDENTITY_MAT4: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];

// ---------------------------------------------------------------------------
// Local stand-ins for neighbouring types
// ---------------------------------------------------------------------------

/// Piecewise-linear curve (local copy of the CurveMapping idea).
#[derive(Clone, Debug, PartialEq)]
pub struct CurveMapping {
    /// Sorted (x, y) control points.
    pub points: Vec<(f32, f32)>,
}
impl CurveMapping {
    pub fn flat_one() -> Self { Self { points: vec![(0.0, 1.0), (1.0, 1.0)] } }
    pub fn evaluate(&self, x: f32) -> f32 {
        if self.points.is_empty() { return 0.0; }
        if x <= self.points[0].0 { return self.points[0].1; }
        for w in self.points.windows(2) {
            if x <= w[1].0 {
                let span = w[1].0 - w[0].0;
                let t = if span > 0.0 { (x - w[0].0) / span } else { 0.0 };
                return w[0].1 + (w[1].1 - w[0].1) * t;
            }
        }
        self.points[self.points.len() - 1].1
    }
}

/// One key of a cached strand path (`ParticleCacheKey`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleCacheKey {
    pub co: Vec3,
    pub vel: Vec3,
    pub rot: Quat,
    pub col: [f32; 3],
    pub time: f32,
    /// Only meaningful on the first key of a path.
    pub segments: i32,
}
impl Default for ParticleCacheKey {
    fn default() -> Self {
        Self { co: [0.0; 3], vel: [0.0; 3], rot: [1.0, 0.0, 0.0, 0.0], col: [0.0; 3], time: 0.0, segments: 0 }
    }
}

/// The subset of `ParticleSettings` the child modifiers read.
#[derive(Clone, Debug)]
pub struct ChildSettings {
    pub flag: i32,
    pub child_flag: i32,
    pub childtype: i16,
    pub draw_step: i16,
    pub kink: i16,
    pub kink_axis: i16,
    pub kink_amp: f32,
    pub kink_freq: f32,
    pub kink_shape: f32,
    pub kink_flat: f32,
    pub kink_amp_clump: f32,
    pub kink_axis_random: f32,
    pub kink_amp_random: f32,
    pub clumpfac: f32,
    pub clumppow: f32,
    pub clump_noise_size: f32,
    pub rough1: f32,
    pub rough1_size: f32,
    pub rough2: f32,
    pub rough2_size: f32,
    pub rough2_thres: f32,
    pub rough_end: f32,
    pub rough_end_shape: f32,
    pub twist: f32,
    pub clumpcurve: Option<CurveMapping>,
    pub roughcurve: Option<CurveMapping>,
    pub twistcurve: Option<CurveMapping>,
}
impl Default for ChildSettings {
    fn default() -> Self {
        // Defaults mirror DNA_particle_types.h.
        Self {
            flag: 0, child_flag: 0, childtype: child_type::PARTICLES, draw_step: 2,
            kink: kink_type::NO, kink_axis: 2, kink_amp: 0.2, kink_freq: 2.0,
            kink_shape: 0.0, kink_flat: 0.0, kink_amp_clump: 1.0,
            kink_axis_random: 0.0, kink_amp_random: 0.0,
            clumpfac: 0.0, clumppow: 0.0, clump_noise_size: 1.0,
            rough1: 0.0, rough1_size: 1.0, rough2: 0.0, rough2_size: 1.0,
            rough2_thres: 0.0, rough_end: 0.0, rough_end_shape: 1.0, twist: 0.0,
            clumpcurve: None, roughcurve: None, twistcurve: None,
        }
    }
}

/// Texture-driven multipliers (`ParticleTexture`), all neutral at 1.
#[derive(Clone, Copy, Debug)]
pub struct ParticleTexture {
    pub length: f32,
    pub clump: f32,
    pub kink_amp: f32,
    pub kink_freq: f32,
    pub rough1: f32,
    pub rough2: f32,
    pub roughe: f32,
    pub twist: f32,
    pub exist: f32,
}
impl Default for ParticleTexture {
    fn default() -> Self {
        Self { length: 1.0, clump: 1.0, kink_amp: 1.0, kink_freq: 1.0, rough1: 1.0,
               rough2: 1.0, roughe: 1.0, twist: 1.0, exist: 1.0 }
    }
}

/// Deterministic per-particle random source standing in for `psys_frand`.
/// The caller seeds it; values are in [0, 1).
#[derive(Clone, Copy, Debug)]
pub struct Frand {
    pub seed: i32,
    pub child_seed: i32,
}
impl Frand {
    pub fn get(&self, n: i32) -> f32 {
        let mut h = (self.seed as u32).wrapping_mul(0x9E37_79B1)
            ^ (n as u32).wrapping_mul(0x85EB_CA6B);
        h ^= h >> 13;
        h = h.wrapping_mul(0xC2B2_AE35);
        h ^= h >> 16;
        (h >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn vec(&self, n: i32) -> Vec3 { [self.get(n), self.get(n + 1), self.get(n + 2)] }
}

// Hash noise: value noise with smooth interpolation, range [0, 1).
fn hash3(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343)
        ^ (y as u32).wrapping_mul(0xD816_3841)
        ^ (z as u32).wrapping_mul(0xCB1A_B31F);
    h ^= h >> 13;
    h = h.wrapping_mul(0x1656_67B1);
    h ^= h >> 16;
    (h >> 8) as f32 / (1u32 << 24) as f32
}
fn value_noise(p: Vec3) -> f32 {
    let base = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let f = [p[0] - base[0] as f32, p[1] - base[1] as f32, p[2] - base[2] as f32];
    let s = [f[0] * f[0] * (3.0 - 2.0 * f[0]), f[1] * f[1] * (3.0 - 2.0 * f[1]),
             f[2] * f[2] * (3.0 - 2.0 * f[2])];
    let mut acc = 0.0;
    for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
        let w = (if dx == 1 { s[0] } else { 1.0 - s[0] })
            * (if dy == 1 { s[1] } else { 1.0 - s[1] })
            * (if dz == 1 { s[2] } else { 1.0 - s[2] });
        acc += w * hash3(base[0] + dx, base[1] + dy, base[2] + dz);
    } } }
    acc
}
/// Two-octave turbulence in [0, 1), scaled by `size` like the BLI original.
pub fn noise_turbulence(size: f32, p: Vec3) -> f32 {
    let q = scale(p, if size != 0.0 { 1.0 / size } else { 1.0 });
    0.6667 * value_noise(q) + 0.3333 * value_noise(scale(q, 2.03))
}
/// Offset of the nearest jittered cell centre (voronoi F1 point), used to
/// shift clump centres. Searches the 27 neighbouring cells.
pub fn voronoi_nearest_offset(p: Vec3) -> Vec3 {
    let base = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let mut best = [0.0f32; 3];
    let mut best_d = f32::MAX;
    for dz in -1..=1 { for dy in -1..=1 { for dx in -1..=1 {
        let cell = [base[0] + dx, base[1] + dy, base[2] + dz];
        let centre = [
            cell[0] as f32 + hash3(cell[0], cell[1], cell[2]),
            cell[1] as f32 + hash3(cell[1], cell[2], cell[0] + 57),
            cell[2] as f32 + hash3(cell[2], cell[0], cell[1] + 113),
        ];
        let d = length(sub(centre, p));
        if d < best_d { best_d = d; best = sub(centre, p); }
    } } }
    best
}

// ---------------------------------------------------------------------------
// Path iteration
// ---------------------------------------------------------------------------

/// Cursor over one child path plus its parent path.
#[derive(Clone, Copy, Debug)]
pub struct ParticlePathIterator {
    pub index: usize,
    pub time: f32,
    pub parent_rotation: Quat,
    pub has_parent: bool,
}

/// Fill `iter` for key `index` of `totkeys`. The parent rotation is the
/// parent's incremental rotation composed with its root rotation, matching
/// how path caches store rotations.
pub fn psys_path_iter_get(
    keys_len: usize,
    parent: Option<&[ParticleCacheKey]>,
    index: usize,
) -> ParticlePathIterator {
    debug_assert!(index < keys_len);
    let time = if keys_len > 1 { index as f32 / (keys_len - 1) as f32 } else { 0.0 };
    match parent {
        Some(par) if index < par.len() => {
            let parent_rotation = if index > 0 {
                quat_mul(par[index].rot, par[0].rot)
            } else {
                par[0].rot
            };
            ParticlePathIterator { index, time, parent_rotation, has_parent: true }
        }
        _ => ParticlePathIterator {
            index, time, parent_rotation: [1.0, 0.0, 0.0, 0.0], has_parent: false,
        },
    }
}

// ---------------------------------------------------------------------------
// Kink
// ---------------------------------------------------------------------------

/// Displace one key by the kink deformation of the given type.
/// `par_co/par_vel/par_rot` describe the parent strand at the same time.
#[allow(clippy::too_many_arguments)]
pub fn do_kink(
    state_co: &mut Vec3,
    par_co: Vec3,
    par_vel: Vec3,
    par_rot: Quat,
    time_in: f32,
    freq: f32,
    shape_in: f32,
    amplitude: f32,
    flat: f32,
    kink: i16,
    axis: i16,
    obmat: Option<&Mat4>,
    smooth_start: bool,
) {
    if kink == kink_type::NO || kink == kink_type::SPIRAL {
        return;
    }
    let mut time = clamp_f(time_in, 0.0, 1.0);
    let mut shape = shape_in;
    if shape != 0.0 && kink != kink_type::BRAID {
        time = if shape < 0.0 {
            time.powf(1.0 + shape)
        } else {
            time.powf(1.0 / (1.0 - shape))
        };
    }
    let t = time * freq * std::f32::consts::PI;
    let mut dt = 1.0f32;
    if smooth_start {
        dt = (clamp_f(t.abs(), 0.0, std::f32::consts::PI) * 0.5).sin();
    }

    // Kink direction: chosen object axis, rotated into strand space and
    // made perpendicular to the strand tangent.
    let mut kink_vec = [1.0f32, 0.0, 0.0];
    if kink != kink_type::RADIAL {
        kink_vec = [0.0; 3];
        kink_vec[(axis.clamp(0, 2)) as usize] = 1.0;
        if let Some(m) = obmat {
            kink_vec = mat4_dir(m, kink_vec);
        }
        kink_vec = quat_rotate(par_rot, kink_vec);
        kink_vec = normalize(sub(kink_vec, project(kink_vec, par_vel)));
    }

    let mut result = *state_co;
    let mut par_vec = sub(par_co, *state_co);

    match kink {
        kink_type::CURL => {
            let mut offset = scale(kink_vec, amplitude);
            offset = quat_rotate(axis_angle_to_quat(par_vel, t), offset);
            result = add(interp(*state_co, par_co, flat), offset);
        }
        kink_type::RADIAL => {
            if flat > 0.0 {
                result = madd(result, project(par_vec, par_vel), flat);
            }
            result = madd(result, par_vec, -amplitude * t.sin());
        }
        kink_type::WAVE => {
            result = madd(result, kink_vec, amplitude * t.sin());
            if flat > 0.0 {
                result = madd(result, project(par_vec, kink_vec), flat);
                result = madd(result, project(par_vec, par_vel), flat);
            }
        }
        kink_type::BRAID => {
            // Three intertwined strands, 120 degrees apart.
            let mut y_vec = quat_rotate(par_rot, [0.0, 1.0, 0.0]);
            let mut z_vec = quat_rotate(par_rot, [0.0, 0.0, 1.0]);
            par_vec = scale(par_vec, -1.0);
            let vec_one = normalize(par_vec);
            let inp_y = dot(y_vec, vec_one);
            let inp_z = dot(z_vec, vec_one);
            let third = std::f32::consts::PI / 3.0;
            let mut state_co2;
            if inp_y > 0.5 {
                state_co2 = y_vec;
                y_vec = scale(y_vec, amplitude * t.cos());
                z_vec = scale(z_vec, amplitude * 0.5 * (2.0 * t).sin());
            } else if inp_z > 0.0 {
                state_co2 = madd(scale(z_vec, third.sin()), y_vec, -0.5);
                y_vec = scale(y_vec, -amplitude * (t + third).cos());
                z_vec = scale(z_vec, amplitude * 0.5 * (2.0 * t + third * 0.5).cos());
            } else {
                state_co2 = madd(scale(z_vec, -third.sin()), y_vec, -0.5);
                y_vec = scale(y_vec, -amplitude * (t + third * 0.5).sin());
                z_vec = scale(z_vec, -amplitude * 0.5 * (2.0 * t + third).sin());
            }
            state_co2 = add(scale(state_co2, amplitude), par_co);
            let mut off = sub(*state_co, state_co2);
            let len = length(off);
            off = scale(normalize(off), len.min(amplitude * 0.5));
            state_co2 = add(add(add(par_co, y_vec), z_vec), off);

            shape = 2.0 * std::f32::consts::PI * (1.0 + shape);
            if t < shape {
                let f = ((t / shape) as f64).sqrt() as f32;
                result = interp(result, state_co2, f);
            } else {
                result = state_co2;
            }
        }
        _ => {}
    }

    *state_co = if dt < 1.0 { interp(*state_co, result, dt) } else { result };
}

/// One point of a logarithmic spiral strand.
#[allow(clippy::too_many_arguments)]
pub fn do_kink_spiral_deform(
    state_co: &mut Vec3,
    dir: Vec3,
    kink: Vec3,
    time_in: f32,
    freq: f32,
    shape: f32,
    amplitude: f32,
    spiral_start: Vec3,
) {
    let time = clamp_f(time_in, 0.0, 1.0);
    // Density chosen so shape = 1 gives the golden spiral growth rate.
    let b = shape * (1.0 + 5.0f32.sqrt()) / std::f32::consts::PI * 0.25;
    let start_angle = (if b != 0.0 { (1.0 / b).atan() } else { -std::f32::consts::FRAC_PI_2 })
        + if b > 0.0 { -std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 };

    let mut theta = freq * time * 2.0 * std::f32::consts::PI;
    let radius = amplitude * (b * theta).exp();
    if amplitude < 0.0 {
        theta = -theta;
    }
    let spiral_axis = normalize(cross(dir, kink));
    let mut vec = scale(kink, -radius);
    vec = rotate_axis_angle(vec, spiral_axis, theta);
    vec = madd(vec, kink, amplitude);
    vec = rotate_axis_angle(vec, spiral_axis, -start_angle);
    *state_co = add(spiral_start, vec);
}

// ---------------------------------------------------------------------------
// Clump
// ---------------------------------------------------------------------------

fn do_clump_level(
    co: Vec3,
    par_co: Vec3,
    time: f32,
    clumpfac: f32,
    clumppow: f32,
    pa_clump: f32,
    curve: Option<&CurveMapping>,
) -> (Vec3, f32) {
    if let Some(curve) = curve {
        let clump = pa_clump * (1.0 - clamp_f(curve.evaluate(time), 0.0, 1.0));
        return (interp(co, par_co, clump), clump);
    }
    if clumpfac != 0.0 {
        let cpow = if clumppow < 0.0 { 1.0 + clumppow } else { 1.0 + 9.0 * clumppow };
        let clump = if clumpfac < 0.0 {
            // Negative factor clumps the roots instead of the tips.
            -clumpfac * pa_clump * (1.0 - time as f64).powf(cpow as f64) as f32
        } else {
            clumpfac * pa_clump * (time as f64).powf(cpow as f64) as f32
        };
        return (interp(co, par_co, clump), clump);
    }
    (co, 0.0)
}

/// Pull a child key toward its parent (or a noise-shifted centre first).
/// Returns the clump amount, which also dampens kink amplitude.
#[allow(clippy::too_many_arguments)]
pub fn do_clump(
    state_co: &mut Vec3,
    par_co: Vec3,
    time: f32,
    orco_offset: Vec3,
    clumpfac: f32,
    clumppow: f32,
    pa_clump: f32,
    use_clump_noise: bool,
    clump_noise_size: f32,
    curve: Option<&CurveMapping>,
) -> f32 {
    if use_clump_noise && clump_noise_size != 0.0 {
        let sample = scale(orco_offset, 1.0 / clump_noise_size);
        let centre = add(par_co, scale(voronoi_nearest_offset(sample), clump_noise_size));
        let (co, _) = do_clump_level(*state_co, centre, time, clumpfac, clumppow, pa_clump, curve);
        *state_co = co;
    }
    let (co, clump) = do_clump_level(*state_co, par_co, time, clumpfac, clumppow, pa_clump, curve);
    *state_co = co;
    clump
}

// ---------------------------------------------------------------------------
// Rough
// ---------------------------------------------------------------------------

fn rough_offset(loc: Vec3, t: f32, fac: f32, size: f32) -> Vec3 {
    let rco = scale(loc, t);
    [
        fac * (-1.0 + 2.0 * noise_turbulence(size, rco)),
        fac * (-1.0 + 2.0 * noise_turbulence(size, [rco[1], rco[2], rco[0]])),
        fac * (-1.0 + 2.0 * noise_turbulence(size, [rco[2], rco[0], rco[1]])),
    ]
}
fn apply_hairmat_offset(state_co: &mut Vec3, mat: &Mat4, off: Vec3) {
    // mat columns 0..2 are the strand frame axes.
    for axis in 0..3 {
        let col = [mat[axis][0], mat[axis][1], mat[axis][2]];
        *state_co = madd(*state_co, col, off[axis]);
    }
}

pub fn do_rough(loc: Vec3, mat: &Mat4, t: f32, fac: f32, size: f32, thres: f32, state_co: &mut Vec3) {
    if thres != 0.0 && (-1.5 + loc[0] + loc[1] + loc[2]).abs() < 1.5 * thres {
        return; // inside the protected threshold band
    }
    let off = rough_offset(loc, t, fac, size);
    apply_hairmat_offset(state_co, mat, off);
}

pub fn do_rough_end(loc: Vec3, mat: &Mat4, t: f32, fac: f32, shape: f32, state_co: &mut Vec3) {
    let roughfac = fac * (t as f64).powf(shape as f64) as f32;
    let off = [(2.0 * loc[0] - 1.0) * roughfac, (2.0 * loc[1] - 1.0) * roughfac, 0.0];
    apply_hairmat_offset(state_co, mat, off);
}

pub fn do_rough_curve(
    loc: Vec3, mat: &Mat4, time: f32, fac: f32, size: f32,
    curve: Option<&CurveMapping>, state_co: &mut Vec3,
) {
    let Some(curve) = curve else { return };
    let fac = fac * clamp_f(curve.evaluate(time), 0.0, 1.0);
    let off = rough_offset(loc, time, fac, size);
    apply_hairmat_offset(state_co, mat, off);
}

// ---------------------------------------------------------------------------
// Twist
// ---------------------------------------------------------------------------

/// Numerical integral of the clamped curve between `start` and `end`.
pub fn curvemapping_integrate_clamped(curve: &CurveMapping, start: f32, end: f32, step: f32) -> f32 {
    if step <= 0.0 { return 0.0; }
    let mut integral = 0.0;
    let mut x = start;
    while x < end {
        integral += clamp_f(curve.evaluate(x), 0.0, 1.0) * step;
        x += step;
    }
    integral
}

fn twist_axis(parent_keys: &[ParticleCacheKey], segments: usize, time: f32) -> Vec3 {
    if parent_keys.len() < 2 { return [0.0, 0.0, 1.0]; }
    let index = ((time * segments as f32) as i32).clamp(0, segments as i32) as usize;
    let index = index.min(parent_keys.len() - 1);
    if index > 0 {
        sub(parent_keys[index].co, parent_keys[index - 1].co)
    } else {
        sub(parent_keys[1].co, parent_keys[0].co)
    }
}

// ---------------------------------------------------------------------------
// Combined child modifiers
// ---------------------------------------------------------------------------

/// Everything `do_child_modifiers` needs for one key. The guide-effector
/// hook replaces the original's depsgraph walk: return true when a guide
/// fully determined the position (clump/kink are then skipped).
pub struct ChildModifierContext<'a> {
    pub settings: &'a ChildSettings,
    pub ptex: Option<&'a ParticleTexture>,
    /// Index of this child in the system (drives random offsets).
    pub child_index: i32,
    pub frand: Frand,
    pub segments: usize,
    pub orco: Vec3,
    pub par_orco: Vec3,
    pub par_co: Vec3,
    pub par_vel: Vec3,
    pub par_rot: Quat,
    pub parent_keys: Option<&'a [ParticleCacheKey]>,
    pub object_to_world: Mat4,
}

pub fn do_twist(ctx: &ChildModifierContext, state_co: &mut Vec3, time: f32) {
    let part = ctx.settings;
    let Some(parent_keys) = ctx.parent_keys else { return };
    if part.childtype != child_type::PARTICLES || part.twist == 0.0 {
        return;
    }
    let axis = twist_axis(parent_keys, ctx.segments, time);
    let mut angle = part.twist;
    if let Some(ptex) = ctx.ptex {
        angle *= (ptex.twist - 0.5) * 2.0;
    }
    if part.child_flag & child_flag::USE_TWIST_CURVE != 0 {
        if let Some(curve) = &part.twistcurve {
            let step = 1.0 / ctx.segments.max(1) as f32;
            angle *= curvemapping_integrate_clamped(curve, 0.0, time, step);
        } else {
            angle *= time;
        }
    } else {
        angle *= time;
    }
    let vec = sub(*state_co, ctx.par_co);
    *state_co = add(rotate_axis_angle(vec, axis, angle * 2.0 * std::f32::consts::PI), ctx.par_co);
}

/// Apply twist, optional guide, clump, kink and rough to one child key.
/// `guide` receives (position, time) and reports whether it took over.
pub fn do_child_modifiers<G>(
    ctx: &ChildModifierContext,
    hairmat: &Mat4,
    state_co: &mut Vec3,
    t: f32,
    guide: &mut G,
) where
    G: FnMut(&mut Vec3, f32) -> bool,
{
    let part = ctx.settings;
    let clumpcurve = if part.child_flag & child_flag::USE_CLUMP_CURVE != 0 {
        part.clumpcurve.as_ref()
    } else { None };
    let roughcurve = if part.child_flag & child_flag::USE_ROUGH_CURVE != 0 {
        part.roughcurve.as_ref()
    } else { None };

    let mut kink_amp = part.kink_amp;
    let mut kink_freq = part.kink_freq;
    let mut rough1 = part.rough1;
    let mut rough2 = part.rough2;
    let mut rough_end = part.rough_end;
    if let Some(ptex) = ctx.ptex {
        kink_amp *= ptex.kink_amp;
        kink_freq *= ptex.kink_freq;
        rough1 *= ptex.rough1;
        rough2 *= ptex.rough2;
        rough_end *= ptex.roughe;
    }
    let smooth_start = part.childtype == child_type::FACES;

    do_twist(ctx, state_co, t);

    let guided = part.flag & part_flag::CHILD_EFFECT != 0 && guide(state_co, t);
    if !guided {
        let orco_offset = sub(ctx.orco, ctx.par_orco);
        let clump = do_clump(
            state_co, ctx.par_co, t, orco_offset, part.clumpfac, part.clumppow,
            ctx.ptex.map_or(1.0, |p| p.clump),
            part.child_flag & child_flag::USE_CLUMP_NOISE != 0,
            part.clump_noise_size, clumpcurve,
        );
        if kink_freq != 0.0 {
            kink_amp *= 1.0 - part.kink_amp_clump * clump;
            do_kink(
                state_co, ctx.par_co, ctx.par_vel, ctx.par_rot, t, kink_freq,
                part.kink_shape, kink_amp, part.kink_flat, part.kink, part.kink_axis,
                Some(&ctx.object_to_world), smooth_start,
            );
        }
    }

    if roughcurve.is_some() {
        do_rough_curve(ctx.orco, hairmat, t, rough1, part.rough1_size, roughcurve, state_co);
    } else {
        if rough1 > 0.0 {
            do_rough(ctx.orco, hairmat, t, rough1, part.rough1_size, 0.0, state_co);
        }
        if rough2 > 0.0 {
            let vec = ctx.frand.vec(ctx.child_index + 27);
            do_rough(vec, hairmat, t, rough2, part.rough2_size, part.rough2_thres, state_co);
        }
        if rough_end > 0.0 {
            let vec = ctx.frand.vec(ctx.child_index + 27);
            do_rough_end(vec, hairmat, t, rough_end, part.rough_end_shape, state_co);
        }
    }
}

// ---------------------------------------------------------------------------
// Whole-path application
// ---------------------------------------------------------------------------

/// Cut the path at `max_length` (in normalised step units). Returns false
/// when this key became the truncated end.
fn check_path_length(
    k: usize,
    keys: &mut [ParticleCacheKey],
    max_length: f32,
    step_length: f32,
    cur_length: &mut f32,
) -> bool {
    if *cur_length + step_length > max_length {
        let prev = keys[k - 1].co;
        let dvec = scale(sub(keys[k].co, prev), (max_length - *cur_length) / step_length);
        keys[k].co = add(prev, dvec);
        keys[0].segments = k as i32;
        return false;
    }
    *cur_length += step_length;
    true
}

/// Spiral variant: the strand follows the parent until `ptex.length`, then
/// continues as extra spiral keys. Returns (key count, total length).
#[allow(clippy::too_many_arguments)]
pub fn do_kink_spiral<G>(
    settings: &ChildSettings,
    ptex: &ParticleTexture,
    frand: Frand,
    child_index: i32,
    segments: usize,
    extra_segments: usize,
    orco: Vec3,
    parent_orco: Vec3,
    hairmat: &Mat4,
    object_to_world: &Mat4,
    keys: &mut [ParticleCacheKey],
    parent_keys: &[ParticleCacheKey],
    guide: &mut G,
) -> (usize, f32)
where
    G: FnMut(&mut Vec3, f32) -> bool,
{
    let seed = frand.child_seed + child_index;
    let totkeys = segments + 1;
    let mut kink_amp = settings.kink_amp
        * (1.0 - settings.kink_amp_random * frand.get(93541 + seed));
    let mut kink_freq = settings.kink_freq;
    kink_amp *= ptex.kink_amp;
    kink_freq *= ptex.kink_freq;

    let cut_time = (totkeys - 1) as f32 * ptex.length;
    let mut spiral_start = [0.0f32; 3];
    let mut spiral_start_time = 0.0f32;
    let mut spiral_par = ParticleCacheKey::default();
    let mut start_index = 0usize;
    let mut end_index = 0usize;
    for k in 0..totkeys.saturating_sub(1) {
        if (k + 1) as f32 >= cut_time {
            let fac = cut_time - k as f32;
            start_index = k + 1;
            end_index = (start_index + extra_segments).min(keys.len());
            spiral_start_time = (k as f32 + fac) / (totkeys - 1) as f32;
            spiral_start = interp(keys[k].co, keys[k + 1].co, fac);
            spiral_par.co = interp(parent_keys[k].co, parent_keys[k + 1].co, fac);
            spiral_par.vel = interp(parent_keys[k].vel, parent_keys[k + 1].vel, fac);
            spiral_par.rot = quat_interp(parent_keys[k].rot, parent_keys[k + 1].rot, fac);
            break;
        }
    }
    if end_index == 0 {
        end_index = totkeys.min(keys.len());
        start_index = end_index;
    }

    let mut kink_base = [0.0f32; 3];
    kink_base[settings.kink_axis.clamp(0, 2) as usize] = 1.0;
    kink_base = mat4_dir(object_to_world, kink_base);

    let mut dir = [0.0f32; 3];
    for k in 0..end_index {
        let (par_time, par) = if k < start_index {
            if k + 1 < keys.len() {
                dir = normalize(sub(keys[k + 1].co, keys[k].co));
            }
            (k as f32 / (totkeys - 1) as f32, parent_keys[k])
        } else {
            let spiral_time = if extra_segments > 1 {
                (k - start_index) as f32 / (extra_segments - 1) as f32
            } else { 0.0 };
            let mut kink = normalize(sub(kink_base, project(kink_base, dir)));
            if settings.kink_axis_random > 0.0 {
                let a = settings.kink_axis_random
                    * (frand.get(7112 + seed) * 2.0 - 1.0) * std::f32::consts::PI;
                kink = rotate_axis_angle(kink, dir, a);
            }
            do_kink_spiral_deform(
                &mut keys[k].co, dir, kink, spiral_time, kink_freq,
                settings.kink_shape, kink_amp, spiral_start,
            );
            (spiral_start_time, spiral_par)
        };
        let ctx = ChildModifierContext {
            settings, ptex: Some(ptex), child_index, frand, segments, orco,
            par_orco: parent_orco, par_co: par.co, par_vel: par.vel, par_rot: par.rot,
            parent_keys: Some(parent_keys), object_to_world: *object_to_world,
        };
        // Kink already applied for spiral keys; modifiers still run (the
        // spiral type makes do_kink itself a no-op).
        do_child_modifiers(&ctx, hairmat, &mut keys[k].co, par_time, guide);
    }

    let mut totlen = 0.0;
    for k in 0..end_index.saturating_sub(1) {
        totlen += length(sub(keys[k + 1].co, keys[k].co));
    }
    (end_index, totlen)
}

/// Apply all child modifiers to a whole path, then repair velocities,
/// enforce the length cut and stamp the material colour.
#[allow(clippy::too_many_arguments)]
pub fn psys_apply_child_modifiers<G>(
    settings: &ChildSettings,
    ptex: &ParticleTexture,
    frand: Frand,
    child_index: i32,
    segments: usize,
    extra_segments: usize,
    orco: Vec3,
    parent_orco: Vec3,
    hairmat: &Mat4,
    object_to_world: &Mat4,
    material_color: Option<[f32; 3]>,
    keys: &mut [ParticleCacheKey],
    parent_keys: &[ParticleCacheKey],
    guide: &mut G,
) where
    G: FnMut(&mut Vec3, f32) -> bool,
{
    let use_length_check = settings.kink != kink_type::SPIRAL;
    let (mut totkeys, max_length) = if settings.kink == kink_type::SPIRAL {
        let (n, len) = do_kink_spiral(
            settings, ptex, frand, child_index, segments, extra_segments, orco,
            parent_orco, hairmat, object_to_world, keys, parent_keys, guide,
        );
        keys[0].segments = n as i32 - 1;
        (n, len)
    } else {
        let totkeys = (segments + 1).min(keys.len());
        for k in 0..totkeys {
            let iter = psys_path_iter_get(totkeys, Some(parent_keys), k);
            let par = parent_keys[k.min(parent_keys.len() - 1)];
            let ctx = ChildModifierContext {
                settings, ptex: Some(ptex), child_index, frand, segments, orco,
                par_orco: parent_orco, par_co: par.co, par_vel: par.vel,
                par_rot: iter.parent_rotation, parent_keys: Some(parent_keys),
                object_to_world: *object_to_world,
            };
            do_child_modifiers(&ctx, hairmat, &mut keys[k].co, iter.time, guide);
        }
        (totkeys, ptex.length)
    };

    if totkeys < 2 {
        return;
    }
    let step_length = 1.0 / (totkeys - 1) as f32;
    let mut cur_length = 0.0f32;
    if max_length <= 0.0 {
        keys[0].segments = -1;
        totkeys = 0;
    }
    for k in 0..totkeys {
        if k >= 2 {
            // Central difference keeps velocity consistent after deforming.
            keys[k - 1].vel = scale(sub(keys[k].co, keys[k - 2].co), 0.5);
        }
        if use_length_check && k > 0
            && !check_path_length(k, keys, max_length, step_length, &mut cur_length)
        {
            keys[k].vel = sub(keys[k].co, keys[k - 1].co);
            if let Some(col) = material_color { keys[k].col = col; }
            break;
        }
        if k == totkeys - 1 {
            keys[k].vel = sub(keys[k].co, keys[k - 1].co);
        }
        if let Some(col) = material_color {
            keys[k].col = col;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn straight_path(n: usize) -> Vec<ParticleCacheKey> {
        (0..n).map(|i| ParticleCacheKey {
            co: [0.0, 0.0, i as f32], vel: [0.0, 0.0, 1.0],
            time: i as f32 / (n - 1) as f32, segments: (n - 1) as i32,
            ..Default::default()
        }).collect()
    }

    #[test]
    fn kink_wave_displaces_sideways() {
        let mut co = [0.0, 0.0, 0.5];
        do_kink(&mut co, [0.0, 0.0, 0.5], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 0.0],
                0.25, 1.0, 0.0, 0.2, 0.0, kink_type::WAVE, 0, None, false);
        assert!(co[0].abs() > 0.1);
    }

    #[test]
    fn kink_no_and_spiral_are_noops() {
        for kind in [kink_type::NO, kink_type::SPIRAL] {
            let mut co = [1.0, 2.0, 3.0];
            do_kink(&mut co, [0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 0.0],
                    0.5, 2.0, 0.0, 1.0, 0.0, kind, 2, None, false);
            assert_eq!(co, [1.0, 2.0, 3.0]);
        }
    }

    #[test]
    fn clump_pulls_tip_to_parent() {
        let mut co = [1.0, 0.0, 1.0];
        let amount = do_clump(&mut co, [0.0, 0.0, 1.0], 1.0, [0.0; 3],
                              1.0, 0.0, 1.0, false, 1.0, None);
        assert!((amount - 1.0).abs() < 1e-6);
        assert!(co[0].abs() < 1e-6);
    }

    #[test]
    fn spiral_deform_moves_off_axis() {
        // Half a turn (theta = pi): upstream formula rotates
        // -amplitude*kink to +amplitude*kink, then adds amplitude*kink.
        // (time 0.5 at freq 2 is a full turn, theta = 2*pi, where the
        // shape-0 spiral provably returns to the start point.)
        let mut co = [0.0; 3];
        do_kink_spiral_deform(&mut co, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0],
                              0.25, 2.0, 0.0, 0.3, [0.0; 3]);
        assert!(length(co) > 0.01);
        assert!((co[0] - 0.6).abs() < 1e-6, "{co:?}");
        assert!(co[1].abs() < 1e-6 && co[2].abs() < 1e-6, "{co:?}");
    }

    #[test]
    fn apply_modifiers_cuts_long_path() {
        let settings = ChildSettings::default();
        let ptex = ParticleTexture { length: 0.5, ..Default::default() };
        let parent = straight_path(5);
        let mut keys = straight_path(5);
        let mut no_guide = |_: &mut Vec3, _: f32| false;
        psys_apply_child_modifiers(
            &settings, &ptex, Frand { seed: 1, child_seed: 0 }, 0, 4, 0,
            [0.0; 3], [0.0; 3], &IDENTITY_MAT4, &IDENTITY_MAT4, Some([1.0, 0.0, 0.0]),
            &mut keys, &parent, &mut no_guide,
        );
        // Upstream check_path_length cuts only on strict `>`:
        // step 0.25 reaches max_length 0.5 exactly at k=2 (kept), so
        // the cut lands at k=3, truncated back onto keys[2].
        assert_eq!(keys[0].segments, 3);
        assert_eq!(keys[3].col, [1.0, 0.0, 0.0]);
        assert_eq!(keys[3].co, keys[2].co);
    }

    #[test]
    fn curve_integral_of_flat_curve() {
        let curve = CurveMapping::flat_one();
        assert!((curvemapping_integrate_clamped(&curve, 0.0, 0.5, 0.25) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn rough_threshold_band_skips() {
        let mut co = [0.0; 3];
        do_rough([0.5, 0.5, 0.5], &IDENTITY_MAT4, 1.0, 1.0, 1.0, 1.0, &mut co);
        assert_eq!(co, [0.0; 3]);
    }
}
