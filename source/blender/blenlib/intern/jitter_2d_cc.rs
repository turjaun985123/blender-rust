//! Rust port of upstream Blender file `source/blender/blenlib/intern/jitter_2d.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/jitter_2d.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 176;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Jitter offset table generation: points in the unit square are relaxed
//! away from each other (considering the 3x3 toroidal neighborhood) so
//! sampling patterns look blue-noise-ish, then centered on (0, 0).
//!
//! Omission: the initial scatter uses a local xorshift RNG seeded like
//! upstream (`31415926 + num`) instead of `BLI_rng`, so the exact table
//! differs from upstream while the relaxation math is faithful.

/// Small deterministic RNG standing in for `BLI_rng` (see module note).
struct Rng(u64);
impl Rng {
    fn new(seed: u32) -> Self {
        Self((seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn get_double(&mut self) -> f64 {
        // xorshift64*
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        (v >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn wrap01(v: f32) -> f32 {
    v - v.floor()
}

/// First relaxation pass (`BLI_jitterate1`): radial repulsion within
/// `radius1`, over all 9 toroidal copies of each other point.
pub fn bli_jitterate1(jit1: &mut [[f32; 2]], jit2: &mut [[f32; 2]], radius1: f32) {
    let num = jit1.len();
    debug_assert!(jit2.len() >= num);
    for i in (0..num).rev() {
        let (x, y) = (jit1[i][0], jit1[i][1]);
        let (mut dvecx, mut dvecy) = (0.0f32, 0.0f32);
        for j in (0..num).rev() {
            if i == j {
                continue;
            }
            let base_x = jit1[j][0] - x - 1.0;
            let mut vecy = jit1[j][1] - y - 1.0;
            for _ in 0..3 {
                let mut vecx = base_x;
                for _ in 0..3 {
                    if vecx.abs() < radius1 && vecy.abs() < radius1 {
                        let len = (vecx * vecx + vecy * vecy).sqrt();
                        if len > 0.0 && len < radius1 {
                            let scaled = len / radius1;
                            dvecx += vecx / scaled;
                            dvecy += vecy / scaled;
                        }
                    }
                    vecx += 1.0;
                }
                vecy += 1.0;
            }
        }
        jit2[i] = [wrap01(x - dvecx / 18.0), wrap01(y - dvecy / 18.0)];
    }
    jit1.copy_from_slice(&jit2[..num]);
}

/// Second relaxation pass (`BLI_jitterate2`): per-axis repulsion.
pub fn bli_jitterate2(jit1: &mut [[f32; 2]], jit2: &mut [[f32; 2]], radius2: f32) {
    let num = jit1.len();
    debug_assert!(jit2.len() >= num);
    for i in (0..num).rev() {
        let (x, y) = (jit1[i][0], jit1[i][1]);
        let (mut dvecx, mut dvecy) = (0.0f32, 0.0f32);
        for j in (0..num).rev() {
            if i == j {
                continue;
            }
            let mut vecx = jit1[j][0] - x - 1.0;
            let mut vecy = jit1[j][1] - y - 1.0;
            for _ in 0..3 {
                if vecx.abs() < radius2 {
                    dvecx += vecx * radius2;
                }
                vecx += 1.0;
                if vecy.abs() < radius2 {
                    dvecy += vecy * radius2;
                }
                vecy += 1.0;
            }
        }
        jit2[i] = [wrap01(x - dvecx / 2.0), wrap01(y - dvecy / 2.0)];
    }
    jit1.copy_from_slice(&jit2[..num]);
}

/// Build a jitter table of `jitarr.len()` points centered on (0, 0)
/// (`BLI_jitter_init`).
pub fn bli_jitter_init(jitarr: &mut [[f32; 2]]) {
    let num = jitarr.len();
    if num == 0 {
        return;
    }
    let number_fl = num as f32;
    let number_fl_sqrt = number_fl.sqrt();
    let rad1 = 1.0 / number_fl_sqrt;
    let rad2 = 1.0 / number_fl;
    let rad3 = number_fl_sqrt / number_fl;
    let mut rng = Rng::new(31415926 + num as u32);
    let mut x = 0.0f32;
    for i in 0..num {
        jitarr[i][0] = x + rad1 * (0.5 - rng.get_double()) as f32;
        jitarr[i][1] = i as f32 / number_fl + rad1 * (0.5 - rng.get_double()) as f32;
        x = wrap01(x + rad3);
    }
    let mut jit2 = vec![[0.0f32; 2]; num + 2];
    for _ in 0..24 {
        bli_jitterate1(jitarr, &mut jit2, rad1);
        bli_jitterate1(jitarr, &mut jit2, rad1);
        bli_jitterate2(jitarr, &mut jit2, rad2);
    }
    for p in jitarr.iter_mut() {
        p[0] -= 0.5;
        p[1] -= 0.5;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_is_centered_and_spread() {
        let mut table = vec![[0.0f32; 2]; 16];
        bli_jitter_init(&mut table);
        for p in &table {
            assert!(p[0] >= -0.5 && p[0] < 0.5, "{p:?}");
            assert!(p[1] >= -0.5 && p[1] < 0.5, "{p:?}");
        }
        // Deterministic for a given size.
        let mut again = vec![[0.0f32; 2]; 16];
        bli_jitter_init(&mut again);
        assert_eq!(table, again);
        // Points are not all clustered: min pairwise distance is sane.
        let mut min_d2 = f32::MAX;
        for i in 0..16 {
            for j in i + 1..16 {
                let d2 = (table[i][0] - table[j][0]).powi(2)
                    + (table[i][1] - table[j][1]).powi(2);
                min_d2 = min_d2.min(d2);
            }
        }
        assert!(min_d2 > 0.001, "min_d2={min_d2}");
    }
    #[test]
    fn empty_and_single() {
        bli_jitter_init(&mut []);
        let mut one = [[0.0f32; 2]; 1];
        bli_jitter_init(&mut one);
        assert!(one[0][0].abs() <= 0.5 && one[0][1].abs() <= 0.5);
    }
}
