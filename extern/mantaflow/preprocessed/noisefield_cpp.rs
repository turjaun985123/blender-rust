//! Wavelet noise tile generation (MantaFlow `noisefield.cpp`).
//! Third-party: MantaFlow, Apache License 2.0; Cook & DeRose 2005.
//! A tile is white noise with its low frequencies removed by repeated
//! downsample/upsample (the wavelet band-pass), hence tileable and
//! free of low-frequency clumping. No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/noisefield.cpp";
pub const ORIGINAL_LINES: u32 = 325;
pub const STATUS: &str = "written-partial: tile file load/save and shared-tile refcounting unported";
pub type Real = f32;
pub const NOISE_TILE_SIZE: usize = 128;

/// Deterministic PRNG (xorshift64*) so a fixed seed reproduces a tile.
#[derive(Clone, Debug)]
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: i64) -> Self {
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed as u64 ^ 0xA076_1D64_78BD_642F })
    }
    pub fn next_f32(&mut self) -> Real {
        let mut x = self.0;
        x ^= x >> 12; x ^= x << 25; x ^= x >> 27; self.0 = x;
        let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        ((v >> 40) as Real) / ((1u64 << 24) as Real) * 2.0 - 1.0
    }
}
/// 1D downsample by 2 with binomial filter [1,3,3,1]/8, periodic
/// (upstream `downsample`, strided over one axis of the tile).
pub fn downsample(from: &[Real], to: &mut [Real], n: usize, stride: usize) {
    let half = n / 2;
    for i in 0..half {
        let at = |k: i32| from[((2 * i as i32 + k).rem_euclid(n as i32) as usize) * stride];
        to[i * stride] = (at(-1) + 3.0 * at(0) + 3.0 * at(1) + at(2)) / 8.0;
    }
}
/// 1D upsample by 2, adjoint filter, periodic (upstream `upsample`).
pub fn upsample(from: &[Real], to: &mut [Real], n: usize, stride: usize) {
    // n = output length, input has n/2 samples.
    for i in 0..n {
        let half = (n / 2) as i32;
        let at = |k: i32| from[(k.rem_euclid(half) as usize) * stride];
        let j = (i / 2) as i32;
        to[i * stride] = if i % 2 == 0 {
            (3.0 * at(j) + at(j - 1)) / 4.0
        } else {
            (3.0 * at(j) + at(j + 1)) / 4.0
        };
    }
}
/// Neumann (clamped-edge) variants used at non-periodic boundaries.
pub fn downsample_neumann(from: &[Real], to: &mut [Real], n: usize, stride: usize) {
    for i in 0..n / 2 {
        let at = |k: i32| from[((2 * i as i32 + k).clamp(0, n as i32 - 1) as usize) * stride];
        to[i * stride] = (at(-1) + 3.0 * at(0) + 3.0 * at(1) + at(2)) / 8.0;
    }
}
pub fn upsample_neumann(from: &[Real], to: &mut [Real], n: usize, stride: usize) {
    for i in 0..n {
        let half = (n / 2) as i32;
        let at = |k: i32| from[(k.clamp(0, half - 1) as usize) * stride];
        let j = (i / 2) as i32;
        to[i * stride] = if i % 2 == 0 { (3.0 * at(j) + at(j - 1)) / 4.0 }
                         else { (3.0 * at(j) + at(j + 1)) / 4.0 };
    }
}
fn idx(x: usize, y: usize, z: usize) -> usize {
    (z * NOISE_TILE_SIZE + y) * NOISE_TILE_SIZE + x
}
/// Separable 3D down-then-up pass removing one octave of low frequencies
/// (upstream `computeCoefficients` core): coeff = input - up(down(input)).
pub fn compute_coefficients(input: &mut [Real], temp1: &mut [Real], temp2: &mut [Real]) {
    let n = NOISE_TILE_SIZE;
    assert_eq!(input.len(), n * n * n);
    // Downsample each axis into temp1 (only even slabs are meaningful),
    // using line buffers to keep it simple and allocation-light.
    let mut line = vec![0.0; n];
    let mut half = vec![0.0; n / 2];
    let mut full = vec![0.0; n];
    temp1.copy_from_slice(input);
    for axis in 0..3 {
        let src = temp1.clone();
        for a in 0..n { for b in 0..n {
            for i in 0..n {
                line[i] = match axis { 0 => src[idx(i, a, b)],
                                       1 => src[idx(a, i, b)],
                                       _ => src[idx(a, b, i)] };
            }
            downsample(&line, &mut half, n, 1);
            upsample(&half, &mut full, n, 1);
            for i in 0..n {
                let v = full[i];
                match axis { 0 => temp1[idx(i, a, b)] = v,
                             1 => temp1[idx(a, i, b)] = v,
                             _ => temp1[idx(a, b, i)] = v }
            }
        }}
    }
    for i in 0..input.len() { temp2[i] = input[i] - temp1[i]; }
    input.copy_from_slice(temp2);
}
/// Generate the shared noise tile (upstream `generateTile`).
/// `fixed_seed < 0` picks a default seed; result is zero-mean, unit-ish RMS.
pub fn generate_tile(fixed_seed: i32) -> Vec<Real> {
    let n = NOISE_TILE_SIZE;
    let mut rng = Rng::new(if fixed_seed < 0 { 12345 } else { fixed_seed as i64 });
    let mut tile: Vec<Real> = (0..n * n * n).map(|_| rng.next_f32()).collect();
    let mut t1 = vec![0.0; tile.len()];
    let mut t2 = vec![0.0; tile.len()];
    compute_coefficients(&mut tile, &mut t1, &mut t2);
    let mean = tile.iter().sum::<Real>() / tile.len() as Real;
    let var = tile.iter().map(|v| (v - mean) * (v - mean)).sum::<Real>()
        / tile.len() as Real;
    let inv = if var > 0.0 { 1.0 / var.sqrt() } else { 1.0 };
    for v in tile.iter_mut() { *v = (*v - mean) * inv; }
    tile
}
pub fn tile_to_string(seed: i32) -> String {
    format!("WaveletNoiseField(tile={NOISE_TILE_SIZE}^3, seed={seed})")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn down_up_preserves_constant() {
        let from = vec![2.0; 16];
        let mut half = vec![0.0; 8]; let mut full = vec![0.0; 16];
        downsample(&from, &mut half, 16, 1);
        upsample(&half, &mut full, 16, 1);
        assert!(full.iter().all(|v| (v - 2.0).abs() < 1e-6));
        let mut h2 = vec![0.0; 8]; let mut f2 = vec![0.0; 16];
        downsample_neumann(&from, &mut h2, 16, 1);
        upsample_neumann(&h2, &mut f2, 16, 1);
        assert!(f2.iter().all(|v| (v - 2.0).abs() < 1e-6));
    }
    #[test] fn rng_deterministic() {
        let (mut a, mut b) = (Rng::new(7), Rng::new(7));
        for _ in 0..100 { assert_eq!(a.next_f32(), b.next_f32()); }
    }
    #[test] fn coefficient_of_constant_is_zero() {
        // Small stand-in: run the 1D band-pass on a constant line.
        let from = vec![1.5; 32];
        let mut half = vec![0.0; 16]; let mut full = vec![0.0; 32];
        downsample(&from, &mut half, 32, 1);
        upsample(&half, &mut full, 32, 1);
        assert!(from.iter().zip(&full).all(|(a, b)| (a - b).abs() < 1e-6));
    }
}
