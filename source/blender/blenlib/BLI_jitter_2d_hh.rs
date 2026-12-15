//! Rust port of upstream Blender file `source/blender/blenlib/BLI_jitter_2d.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Jitter offset table: well-distributed 2D sample offsets in
//! [-0.5, 0.5)^2, relaxed from a seeded initial layout. Declared
//! operations are implemented here (upstream defines them in
//! `intern/jitter_2d.cc`), including the same seeded LCG upstream's
//! `RandomNumberGenerator` uses, so tables match for a given count.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_jitter_2d.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 17;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Upstream `RandomNumberGenerator` (48-bit LCG, `BLI_rand.hh`):
/// `x = (0x5DEECE66D * x + 0xB) mod 2^48`, seeded `(seed << 16) | 0x330E`.
struct Rng {
    x: u64,
}
impl Rng {
    fn new(seed: u32) -> Self {
        Self { x: ((seed as u64) << 16) | 0x330E }
    }
    fn get_double(&mut self) -> f64 {
        self.x = (0x5DEECE66Du64.wrapping_mul(self.x).wrapping_add(0xB)) & 0x0000_FFFF_FFFF_FFFF;
        ((self.x >> 17) as i32) as f64 / 2_147_483_648.0
    }
}

/// One relaxation pass, radial repulsion (`BLI_jitterate1`): each point
/// is pushed away from neighbours (including the 3x3 toroidal copies,
/// so the table tiles) closer than `radius1`, then wrapped into
/// [0, 1)^2. `jit2` is scratch of the same length; result lands in `jit1`.
pub fn bli_jitterate1(jit1: &mut [[f32; 2]], jit2: &mut [[f32; 2]], radius1: f32) {
    let num = jit1.len();
    for i in (0..num).rev() {
        let (x, y) = (jit1[i][0], jit1[i][1]);
        let (mut dvecx, mut dvecy) = (0.0f32, 0.0f32);
        for j in (0..num).rev() {
            if i == j {
                continue;
            }
            // Neighbour offset, scanned over toroidal copies -1, 0, +1.
            for oy in -1..=1 {
                for ox in -1..=1 {
                    let vecx = jit1[j][0] - x + ox as f32;
                    let vecy = jit1[j][1] - y + oy as f32;
                    if vecx.abs() < radius1 && vecy.abs() < radius1 {
                        let len = (vecx * vecx + vecy * vecy).sqrt();
                        if len > 0.0 && len < radius1 {
                            let scaled = len / radius1;
                            dvecx += vecx / scaled;
                            dvecy += vecy / scaled;
                        }
                    }
                }
            }
        }
        let nx = x - dvecx / 18.0;
        let ny = y - dvecy / 18.0;
        jit2[i] = [nx - nx.floor(), ny - ny.floor()];
    }
    jit1.copy_from_slice(jit2);
}

/// One relaxation pass, per-axis repulsion (`BLI_jitterate2`): like
/// [`bli_jitterate1`] but each axis is pushed independently when a
/// toroidal copy is closer than `radius2` on that axis.
pub fn bli_jitterate2(jit1: &mut [[f32; 2]], jit2: &mut [[f32; 2]], radius2: f32) {
    let num = jit1.len();
    for i in (0..num).rev() {
        let (x, y) = (jit1[i][0], jit1[i][1]);
        let (mut dvecx, mut dvecy) = (0.0f32, 0.0f32);
        for j in (0..num).rev() {
            if i == j {
                continue;
            }
            for o in -1..=1 {
                let vecx = jit1[j][0] - x + o as f32;
                if vecx.abs() < radius2 {
                    dvecx += vecx * radius2;
                }
                let vecy = jit1[j][1] - y + o as f32;
                if vecy.abs() < radius2 {
                    dvecy += vecy * radius2;
                }
            }
        }
        let nx = x - dvecx / 2.0;
        let ny = y - dvecy / 2.0;
        jit2[i] = [nx - nx.floor(), ny - ny.floor()];
    }
    jit1.copy_from_slice(jit2);
}

/// Build a jitter table of `jitarr.len()` offsets (`BLI_jitter_init`):
/// seeded pseudo-random start along a diagonal sweep, 24 rounds of
/// relaxation (two radial passes + one per-axis pass each), finally
/// centred on (0, 0), so offsets lie in [-0.5, 0.5)^2.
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

    let mut rng = Rng::new(31_415_926u32.wrapping_add(num as u32));
    let mut x = 0.0f32;
    for i in 0..num {
        jitarr[i][0] = x + rad1 * (0.5 - rng.get_double()) as f32;
        jitarr[i][1] = i as f32 / number_fl + rad1 * (0.5 - rng.get_double()) as f32;
        x += rad3;
        x -= x.floor();
    }

    let mut jit2 = vec![[0.0f32; 2]; num];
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
    fn jitter_table_properties() {
        let mut table = vec![[0.0f32; 2]; 16];
        bli_jitter_init(&mut table);
        for p in &table {
            assert!((-0.5..0.5).contains(&p[0]) && (-0.5..0.5).contains(&p[1]), "{p:?}");
        }
        // Deterministic for a given count, and points are spread out:
        // no two offsets coincide.
        let mut again = vec![[0.0f32; 2]; 16];
        bli_jitter_init(&mut again);
        assert_eq!(table, again);
        for i in 0..16 {
            for j in i + 1..16 {
                assert_ne!(table[i], table[j]);
            }
        }
        let mut empty: Vec<[f32; 2]> = Vec::new();
        bli_jitter_init(&mut empty);
        let mut one = [[0.0f32; 2]; 1];
        bli_jitter_init(&mut one);
        assert!((-0.5..0.5).contains(&one[0][0]));
    }
}
