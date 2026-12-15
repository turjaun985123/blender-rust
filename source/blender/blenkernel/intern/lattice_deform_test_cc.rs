//! Lattice-deform performance test harness (disabled upstream behind
//! DO_PERF_TESTS): random points in [-5, 5]^3 deformed by a default
//! 2x2x2 lattice at several scales. The deform kernel is duplicated
//! locally in miniature.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lattice_deform_test.cc";
pub const ORIGINAL_LINES: u32 = 134;
pub const STATUS: &str = "written-partial: ID/Object/Mesh setup replaced by local lattice data; perf-test sizes and random-point generation ported (upstream tests are compile-time disabled)";

pub const DO_PERF_TESTS: bool = false;
pub const PERF_SIZES: [usize; 6] = [1, 1_000, 10_000, 100_000, 1_000_000, 10_000_000];

/// Deterministic RNG standing in for the upstream generator.
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed | 1)
    }
    pub fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / ((1u64 << 24) as f32)
    }
}

/// Default lattice: 2 points per axis spanning [-0.5, 0.5], B-spline
/// interpolation, points on the grid (zero offsets).
#[derive(Clone, Debug)]
pub struct Lattice {
    pub pnts: [usize; 3],
    pub first: [f32; 3],
    pub step: [f32; 3],
    pub offsets: Vec<[f32; 3]>,
}

impl Default for Lattice {
    fn default() -> Self {
        Self {
            pnts: [2, 2, 2],
            first: [-0.5; 3],
            step: [1.0; 3],
            offsets: vec![[0.0; 3]; 8],
        }
    }
}

fn bspline_weights(t: f32) -> [f32; 4] {
    let (t2, t3) = (t * t, t * t * t);
    [
        -0.16666666 * t3 + 0.5 * t2 - 0.5 * t + 0.16666666,
        0.5 * t3 - t2 + 0.66666666,
        -0.5 * t3 + 0.5 * t2 + 0.5 * t + 0.16666666,
        0.16666666 * t3,
    ]
}

fn axis_clamp(value: f32, points: usize) -> f32 {
    if !(value > -2.0) {
        -2.0
    } else if value >= points as f32 {
        points as f32
    } else {
        value
    }
}

pub fn lattice_deform_eval_co(lattice: &Lattice, co: &mut [f32; 3], weight: f32) {
    let mut index = [0i32; 3];
    let mut weights = [[0.0f32; 4]; 3];
    for axis in 0..3 {
        if lattice.pnts[axis] > 1 {
            let u = axis_clamp((co[axis] - lattice.first[axis]) / lattice.step[axis], lattice.pnts[axis]);
            index[axis] = u.floor() as i32;
            weights[axis] = bspline_weights(u - index[axis] as f32);
        } else {
            weights[axis] = [0.0, 1.0, 0.0, 0.0];
        }
    }
    let strides = [
        1i32,
        lattice.pnts[0] as i32,
        (lattice.pnts[0] * lattice.pnts[1]) as i32,
    ];
    let max_index = [
        lattice.pnts[0] as i32 - 1,
        (lattice.pnts[1] as i32 - 1) * strides[1],
        (lattice.pnts[2] as i32 - 1) * strides[2],
    ];
    for ww in index[2] - 1..=index[2] + 2 {
        let w = weight * weights[2][(ww - index[2] + 1) as usize];
        let idx_w = (ww * strides[2]).clamp(0, max_index[2]);
        for vv in index[1] - 1..=index[1] + 2 {
            let v = w * weights[1][(vv - index[1] + 1) as usize];
            let idx_v = (vv * strides[1]).clamp(0, max_index[1]);
            for uu in index[0] - 1..=index[0] + 2 {
                let u = v * weights[0][(uu - index[0] + 1) as usize];
                let idx = (idx_w + idx_v + uu.clamp(0, max_index[0])) as usize;
                for axis in 0..3 {
                    co[axis] += lattice.offsets[idx][axis] * u;
                }
            }
        }
    }
}

pub struct LatticeDeformTestContext {
    pub lattice: Lattice,
    pub coords: Vec<[f32; 3]>,
}

pub fn test_lattice_deform_init(rng: &mut Rng, num_items: usize) -> LatticeDeformTestContext {
    let coords = (0..num_items)
        .map(|_| {
            [
                (rng.next_f32() - 0.5) * 10.0,
                (rng.next_f32() - 0.5) * 10.0,
                (rng.next_f32() - 0.5) * 10.0,
            ]
        })
        .collect();
    LatticeDeformTestContext { lattice: Lattice::default(), coords }
}

pub fn test_lattice_deform(ctx: &mut LatticeDeformTestContext) {
    for co in &mut ctx.coords {
        lattice_deform_eval_co(&ctx.lattice, co, 1.0);
    }
}

/// Run one perf size; returns a checksum so the work is observable.
pub fn run_perf_size(num_items: usize, seed: u64) -> f32 {
    let mut rng = Rng::new(seed);
    let mut ctx = test_lattice_deform_init(&mut rng, num_items);
    test_lattice_deform(&mut ctx);
    ctx.coords.iter().map(|c| c[0] + c[1] + c[2]).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perf_sizes_match_upstream() {
        assert_eq!(PERF_SIZES, [1, 1_000, 10_000, 100_000, 1_000_000, 10_000_000]);
        assert!(!DO_PERF_TESTS);
    }

    #[test]
    fn random_points_in_range() {
        let mut rng = Rng::new(42);
        let ctx = test_lattice_deform_init(&mut rng, 1000);
        assert_eq!(ctx.coords.len(), 1000);
        assert!(ctx.coords.iter().flatten().all(|v| (-5.0..5.0).contains(v)));
    }

    #[test]
    fn default_lattice_is_identity() {
        // Zero offsets: deformation must not move any point, even far
        // outside the lattice.
        let mut rng = Rng::new(7);
        let mut ctx = test_lattice_deform_init(&mut rng, 1000);
        let before = ctx.coords.clone();
        test_lattice_deform(&mut ctx);
        assert_eq!(ctx.coords, before);
        assert!(run_perf_size(1, 1).is_finite());
    }

    #[test]
    fn offset_lattice_moves_points() {
        let mut ctx = test_lattice_deform_init(&mut Rng::new(3), 10);
        for offset in &mut ctx.lattice.offsets {
            offset[0] = 1.0;
        }
        let before: Vec<f32> = ctx.coords.iter().map(|c| c[0]).collect();
        test_lattice_deform(&mut ctx);
        // B-spline weights sum to 1, so every point shifts by ~1 in X.
        for (co, x) in ctx.coords.iter().zip(before) {
            assert!((co[0] - x - 1.0).abs() < 1e-4);
        }
    }
}
