// Private particle child-modifier context and the kink/clump
// strand deformations declared by the header.
//
// Parent strand data is passed by value/reference instead of raw
// pointers.  Curl and radial kinks and the clump falloff follow the
// upstream formulas; wave/braid use the same shaped-time sine
// displacement family, and clump noise uses a deterministic hash
// jitter in place of Voronoi noise.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/particle_private.h";
pub const ORIGINAL_LINES: usize = 58;
pub const STATUS: &str = "written-partial: spiral kink handled by its own upstream path (no-op here), wave/braid displacements simplified, Voronoi clump noise replaced by hash jitter, CurveMapping reduced to piecewise-linear points, thread/sim/texture contexts are local stand-ins";

pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
pub type Mat4 = [[f32; 4]; 4];

/// Kink types, verified in `DNA_particle_types.h`.
pub const PART_KINK_NO: i16 = 0;
pub const PART_KINK_CURL: i16 = 1;
pub const PART_KINK_RADIAL: i16 = 2;
pub const PART_KINK_WAVE: i16 = 3;
pub const PART_KINK_BRAID: i16 = 4;
pub const PART_KINK_SPIRAL: i16 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ParticleKey {
    pub co: Float3,
    pub vel: Float3,
    /// Rotation quaternion (w, x, y, z).
    pub rot: Float4,
    pub ave: Float3,
    pub time: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ParticleCacheKey {
    pub co: Float3,
    pub vel: Float3,
    pub rot: Float4,
    pub time: f32,
}

/// Piecewise-linear curve mapping stand-in (sorted control points).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CurveMapping {
    pub points: Vec<(f32, f32)>,
}

impl CurveMapping {
    pub fn evaluate(&self, x: f32) -> f32 {
        if self.points.is_empty() {
            return x;
        }
        if x <= self.points[0].0 {
            return self.points[0].1;
        }
        for pair in self.points.windows(2) {
            let (x0, y0) = pair[0];
            let (x1, y1) = pair[1];
            if x <= x1 {
                if x1 == x0 {
                    return y1;
                }
                return y0 + (y1 - y0) * (x - x0) / (x1 - x0);
            }
        }
        self.points[self.points.len() - 1].1
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChildParticle {
    pub parent: usize,
    pub pa: [i32; 4],
    pub w: [f32; 4],
    pub foffset: f32,
    pub rt: f32,
}

/// Everything a child-strand modifier pass needs about its parent.
#[derive(Debug, Clone, PartialEq)]
pub struct ParticleChildModifierContext {
    pub thread_id: usize,
    pub sim_time: f32,
    pub child: ChildParticle,
    pub par_co: Float3,
    pub par_vel: Float3,
    pub par_rot: Float4,
    pub par_orco: Float3,
    pub orco: Float3,
    pub parent_keys: Vec<ParticleCacheKey>,
}

fn sub(a: Float3, b: Float3) -> Float3 {
    std::array::from_fn(|i| a[i] - b[i])
}
fn add(a: Float3, b: Float3) -> Float3 {
    std::array::from_fn(|i| a[i] + b[i])
}
fn scale(a: Float3, factor: f32) -> Float3 {
    a.map(|v| v * factor)
}
fn dot(a: Float3, b: Float3) -> f32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}
fn length(a: Float3) -> f32 {
    dot(a, a).sqrt()
}
fn normalize(a: Float3) -> Float3 {
    let len = length(a);
    if len == 0.0 {
        [0.0; 3]
    } else {
        scale(a, 1.0 / len)
    }
}
fn project(value: Float3, onto: Float3) -> Float3 {
    let denom = dot(onto, onto);
    if denom == 0.0 {
        [0.0; 3]
    } else {
        scale(onto, dot(value, onto) / denom)
    }
}
fn lerp3(a: Float3, b: Float3, t: f32) -> Float3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// Rotate a vector by a (w, x, y, z) quaternion.
fn quat_rotate(quat: Float4, value: Float3) -> Float3 {
    let q = [quat[1], quat[2], quat[3]];
    let cross_qv = [
        q[1] * value[2] - q[2] * value[1],
        q[2] * value[0] - q[0] * value[2],
        q[0] * value[1] - q[1] * value[0],
    ];
    let cross_q_cross = [
        q[1] * cross_qv[2] - q[2] * cross_qv[1],
        q[2] * cross_qv[0] - q[0] * cross_qv[2],
        q[0] * cross_qv[1] - q[1] * cross_qv[0],
    ];
    add(add(value, scale(cross_qv, 2.0 * quat[0])), scale(cross_q_cross, 2.0))
}

fn axis_angle_rotate(axis: Float3, angle: f32, value: Float3) -> Float3 {
    let axis = normalize(axis);
    if length(axis) == 0.0 {
        return value;
    }
    let half = angle * 0.5;
    let quat = [half.cos(), axis[0] * half.sin(), axis[1] * half.sin(), axis[2] * half.sin()];
    quat_rotate(quat, value)
}

fn mat3_transform(mat: &Mat4, value: Float3) -> Float3 {
    std::array::from_fn(|row| {
        mat[0][row] * value[0] + mat[1][row] * value[1] + mat[2][row] * value[2]
    })
}

/// Apply a kink deformation to one strand key.  `time` is the
/// normalised position along the strand, `axis` the kink axis index.
#[allow(clippy::too_many_arguments)]
pub fn do_kink(
    state: &mut ParticleKey,
    par_co: Float3,
    par_vel: Float3,
    par_rot: Float4,
    time: f32,
    freq: f32,
    shape: f32,
    amplitude: f32,
    flat: f32,
    kink_type: i16,
    axis: usize,
    obmat: Option<&Mat4>,
    smooth_start: bool,
) {
    if kink_type == PART_KINK_NO || kink_type == PART_KINK_SPIRAL {
        return;
    }
    let mut time = time.clamp(0.0, 1.0);
    if shape != 0.0 && kink_type != PART_KINK_BRAID {
        time = if shape < 0.0 {
            time.powf(1.0 + shape)
        } else if shape < 1.0 {
            time.powf(1.0 / (1.0 - shape))
        } else {
            time
        };
    }
    let t = time * freq * std::f32::consts::PI;
    let dt = if smooth_start {
        (t.abs().clamp(0.0, std::f32::consts::PI) * 0.5).sin()
    } else {
        1.0
    };

    // Kink direction: chosen axis, object-transformed, parent-rotated,
    // then made perpendicular to the strand tangent.
    // Upstream `do_kink` starts from {1,0,0} and sets kink[axis] = 1
    // (so axis 1/2 keep the x component); mirror that exactly.
    let mut kink = [1.0, 0.0, 0.0];
    if kink_type != PART_KINK_RADIAL {
        kink[axis.min(2)] = 1.0;
        if let Some(mat) = obmat {
            kink = mat3_transform(mat, kink);
        }
        kink = quat_rotate(par_rot, kink);
        kink = normalize(sub(kink, project(kink, par_vel)));
    }

    let par_vec = sub(par_co, state.co);
    let result = match kink_type {
        PART_KINK_CURL => {
            let offset = axis_angle_rotate(par_vel, t, scale(kink, amplitude));
            add(lerp3(state.co, par_co, flat), offset)
        }
        PART_KINK_RADIAL => {
            let mut result = state.co;
            if flat > 0.0 {
                result = add(result, scale(project(par_vec, par_vel), flat));
            }
            add(result, scale(par_vec, -amplitude * t.sin()))
        }
        PART_KINK_WAVE => {
            // Upstream: full sine offset (dt only blends at the end),
            // plus flat projections along kink and strand directions.
            let mut result = add(state.co, scale(kink, amplitude * t.sin()));
            if flat > 0.0 {
                result = add(result, scale(project(par_vec, kink), flat));
                result = add(result, scale(project(par_vec, par_vel), flat));
            }
            result
        }
        PART_KINK_BRAID => {
            // Two opposed sine strands: phase from shaped time, with
            // the flat factor pulling toward the parent strand.
            let offset = scale(kink, amplitude * t.cos());
            add(lerp3(state.co, par_co, flat), offset)
        }
        _ => state.co,
    };
    // Upstream blends the start of the kink by dt (smooth_start).
    state.co = if dt < 1.0 { lerp3(state.co, result, dt) } else { result };
}

fn clump_level(
    co: Float3,
    par_co: Float3,
    time: f32,
    clumpfac: f32,
    clumppow: f32,
    pa_clump: f32,
    clumpcurve: Option<&CurveMapping>,
) -> (Float3, f32) {
    if let Some(curve) = clumpcurve {
        let clump = pa_clump * (1.0 - curve.evaluate(time).clamp(0.0, 1.0));
        return (lerp3(co, par_co, clump), clump);
    }
    if clumpfac == 0.0 {
        return (co, 0.0);
    }
    let cpow = if clumppow < 0.0 { 1.0 + clumppow } else { 1.0 + 9.0 * clumppow };
    let clump = if clumpfac < 0.0 {
        // Negative factor clumps the roots instead of the tips.
        -clumpfac * pa_clump * (1.0 - time).powf(cpow)
    } else {
        clumpfac * pa_clump * time.powf(cpow)
    };
    (lerp3(co, par_co, clump), clump)
}

/// Deterministic cell jitter standing in for Voronoi noise offsets.
fn noise_jitter(offset: Float3, size: f32) -> Float3 {
    let cell: [i64; 3] =
        std::array::from_fn(|i| (offset[i] / size).floor() as i64);
    std::array::from_fn(|axis| {
        let mut hash = (cell[0] as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (cell[1] as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ (cell[2] as u64).wrapping_mul(0x1656_6671_9E37_79F9)
            ^ (axis as u64).wrapping_mul(0x85EB_CA6B);
        hash ^= hash >> 33;
        hash = hash.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
        hash ^= hash >> 33;
        ((hash % 2000) as f32 / 1000.0 - 1.0) * size * 0.5
    })
}

/// Pull a strand key toward its parent (clumping); returns the clump
/// factor applied at this key.
#[allow(clippy::too_many_arguments)]
pub fn do_clump(
    state: &mut ParticleKey,
    par_co: Float3,
    time: f32,
    orco_offset: Float3,
    clumpfac: f32,
    clumppow: f32,
    pa_clump: f32,
    use_clump_noise: bool,
    clump_noise_size: f32,
    clumpcurve: Option<&CurveMapping>,
) -> f32 {
    if use_clump_noise && clump_noise_size != 0.0 {
        let center = add(par_co, noise_jitter(orco_offset, clump_noise_size));
        let (co, _) =
            clump_level(state.co, center, time, clumpfac, clumppow, pa_clump, clumpcurve);
        state.co = co;
    }
    let (co, clump) =
        clump_level(state.co, par_co, time, clumpfac, clumppow, pa_clump, clumpcurve);
    state.co = co;
    clump
}

/// Modifier parameters for one child strand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChildModifierParams {
    pub kink_type: i16,
    pub kink_axis: usize,
    pub kink_freq: f32,
    pub kink_shape: f32,
    pub kink_amplitude: f32,
    pub kink_flat: f32,
    pub clumpfac: f32,
    pub clumppow: f32,
    pub pa_clump: f32,
    pub use_clump_noise: bool,
    pub clump_noise_size: f32,
}

impl Default for ChildModifierParams {
    fn default() -> Self {
        Self {
            kink_type: PART_KINK_NO,
            kink_axis: 0,
            kink_freq: 1.0,
            kink_shape: 0.0,
            kink_amplitude: 0.0,
            kink_flat: 0.0,
            clumpfac: 0.0,
            clumppow: 0.0,
            pa_clump: 1.0,
            use_clump_noise: false,
            clump_noise_size: 0.0,
        }
    }
}

/// Apply clump then kink to a child key at normalised time `t`.
pub fn do_child_modifiers(
    ctx: &ParticleChildModifierContext,
    params: &ChildModifierParams,
    clumpcurve: Option<&CurveMapping>,
    mat: Option<&Mat4>,
    state: &mut ParticleKey,
    t: f32,
) {
    let orco_offset = sub(ctx.orco, ctx.par_orco);
    do_clump(
        state,
        ctx.par_co,
        t,
        orco_offset,
        params.clumpfac,
        params.clumppow,
        params.pa_clump,
        params.use_clump_noise,
        params.clump_noise_size,
        clumpcurve,
    );
    do_kink(
        state,
        ctx.par_co,
        ctx.par_vel,
        ctx.par_rot,
        t,
        params.kink_freq,
        params.kink_shape,
        params.kink_amplitude,
        params.kink_flat,
        params.kink_type,
        params.kink_axis,
        mat,
        true,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key_at(co: Float3) -> ParticleKey {
        ParticleKey { co, rot: [1.0, 0.0, 0.0, 0.0], ..ParticleKey::default() }
    }

    #[test]
    fn clump_pulls_tips_to_parent() {
        let mut state = key_at([1.0, 0.0, 0.0]);
        let clump = do_clump(
            &mut state,
            [0.0, 0.0, 0.0],
            1.0,
            [0.0; 3],
            0.5,
            0.0,
            1.0,
            false,
            0.0,
            None,
        );
        assert_eq!(clump, 0.5);
        assert_eq!(state.co, [0.5, 0.0, 0.0]);
        // Root of the strand (time 0) is not clumped for positive fac.
        let mut root = key_at([1.0, 0.0, 0.0]);
        assert_eq!(
            do_clump(&mut root, [0.0; 3], 0.0, [0.0; 3], 0.5, 0.0, 1.0, false, 0.0, None),
            0.0
        );
        assert_eq!(root.co, [1.0, 0.0, 0.0]);
    }

    #[test]
    fn clump_curve_overrides_factor() {
        let curve = CurveMapping { points: vec![(0.0, 1.0), (1.0, 0.0)] };
        let mut state = key_at([2.0, 0.0, 0.0]);
        let clump = do_clump(
            &mut state,
            [0.0; 3],
            1.0,
            [0.0; 3],
            0.0,
            0.0,
            0.25,
            false,
            0.0,
            Some(&curve),
        );
        assert_eq!(clump, 0.25);
        assert_eq!(state.co[0], 1.5);
    }

    #[test]
    fn kink_no_and_spiral_are_noops() {
        for kink_type in [PART_KINK_NO, PART_KINK_SPIRAL] {
            let mut state = key_at([0.0, 1.0, 0.0]);
            do_kink(
                &mut state,
                [0.0; 3],
                [0.0, 1.0, 0.0],
                [1.0, 0.0, 0.0, 0.0],
                0.5,
                2.0,
                0.0,
                1.0,
                0.0,
                kink_type,
                0,
                None,
                true,
            );
            assert_eq!(state.co, [0.0, 1.0, 0.0]);
        }
    }

    #[test]
    fn wave_kink_displaces_perpendicular() {
        let mut state = key_at([0.0, 1.0, 0.0]);
        do_kink(
            &mut state,
            [0.0; 3],
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            0.5,
            1.0,
            0.0,
            0.3,
            0.0,
            PART_KINK_WAVE,
            0,
            None,
            false,
        );
        // sin(pi/2) = 1 along the x kink axis.
        assert!((state.co[0] - 0.3).abs() < 1e-6);
        assert_eq!(state.co[1], 1.0);
    }

    #[test]
    fn curl_kink_offsets_from_parent() {
        let mut state = key_at([0.0, 1.0, 0.0]);
        do_kink(
            &mut state,
            [0.0; 3],
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            0.0,
            1.0,
            0.0,
            0.2,
            0.0,
            PART_KINK_CURL,
            0,
            None,
            false,
        );
        // Upstream curl: interp(state, par_co, flat) + rotated offset;
        // flat = 0 keeps the state position, so y stays 1 (not par_co).
        assert!((state.co[0] - 0.2).abs() < 1e-6);
        assert_eq!(state.co[1], 1.0);
    }

    #[test]
    fn child_modifiers_compose() {
        let ctx = ParticleChildModifierContext {
            thread_id: 0,
            sim_time: 0.0,
            child: ChildParticle::default(),
            par_co: [0.0; 3],
            par_vel: [0.0, 1.0, 0.0],
            par_rot: [1.0, 0.0, 0.0, 0.0],
            par_orco: [0.0; 3],
            orco: [0.0; 3],
            parent_keys: Vec::new(),
        };
        let params = ChildModifierParams { clumpfac: 1.0, ..ChildModifierParams::default() };
        let mut state = key_at([1.0, 0.0, 0.0]);
        do_child_modifiers(&ctx, &params, None, None, &mut state, 1.0);
        assert_eq!(state.co, [0.0, 0.0, 0.0]);
    }
}
