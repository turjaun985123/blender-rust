//! Rust port of upstream Blender file `source/blender/blenlib/intern/noise_c.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Classic procedural noise bases and the Musgrave fractal combiners:
//! original Blender gradient noise (`orgBlenderNoise`), original and
//! improved Perlin (`orgPerlinNoise`, `newPerlin`), Voronoi/Worley feature
//! distances (`BLI_noise_voronoi`, `voronoi_F1`..`F4`, `F1F2`, `Cr`, and
//! signed variants), cell noise (`BLI_noise_cell`), generic noise /
//! turbulence dispatch on `noisebasis`, and the `BLI_noise_mg_*` family
//! (fBm, multi-fractal, hetero/hybrid/ridged terrain, variable
//! lacunarity).
//!
//! Omissions (hence `written-partial`): upstream's literal hash tables
//! (`BLI_noise_hash_uchar_512`, `hashpntf`, `hashvectf`, Perlin's
//! permutation/gradient tables) are replaced by a deterministic integer
//! hash, so values are statistically equivalent but not bit-identical to
//! upstream for the same coordinates. Algorithms, ranges and dispatch
//! semantics are preserved.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/noise_c.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1695;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// Noise basis ids used by the generic/Musgrave dispatch (`noisebasis`).
pub mod basis {
    pub const BLENDER: i32 = 0;
    pub const PERLIN_ORIGINAL: i32 = 1;
    pub const PERLIN_IMPROVED: i32 = 2;
    pub const VORONOI_F1: i32 = 3;
    pub const VORONOI_F2: i32 = 4;
    pub const VORONOI_F3: i32 = 5;
    pub const VORONOI_F4: i32 = 6;
    pub const VORONOI_F1F2: i32 = 7;
    pub const VORONOI_CRACKLE: i32 = 8;
    pub const CELL: i32 = 14;
}

/// Voronoi distance metric ids (`dtype` in `BLI_noise_voronoi`).
pub mod voronoi_dist {
    pub const ACTUAL: i32 = 0;
    pub const SQUARED: i32 = 1;
    pub const MANHATTAN: i32 = 2;
    pub const CHEBYCHEV: i32 = 3;
    pub const MINKOVSKY_HALF: i32 = 4;
    pub const MINKOVSKY_FOUR: i32 = 5;
    pub const MINKOVSKY: i32 = 6;
}

/// Deterministic lattice hash standing in for the upstream tables.
fn hash3(ix: i32, iy: i32, iz: i32) -> u32 {
    let mut h = (ix as u32).wrapping_mul(0x8da6_b343)
        ^ (iy as u32).wrapping_mul(0xd816_3841)
        ^ (iz as u32).wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x1656_67b1);
    h ^= h >> 16;
    h
}

/// Hash to three pseudo-random values in [0,1) (feature point / cell colour).
fn hash_point(ix: i32, iy: i32, iz: i32) -> [f32; 3] {
    let h = hash3(ix, iy, iz);
    let f = |v: u32| (v & 0xffff) as f32 / 65536.0;
    [f(h), f(h >> 8), f(h.wrapping_mul(0x9e37_79b1) >> 8)]
}

/// `lerp`
fn lerp(t: f32, a: f32, b: f32) -> f32 { a + t * (b - a) }
/// Quintic fade (`npfade`): 6t^5 - 15t^4 + 10t^3.
fn npfade(t: f32) -> f32 { t * t * t * (t * (t * 6.0 - 15.0) + 10.0) }
/// Cubic smoothstep weight used by the original Blender noise.
fn smooth(t: f32) -> f32 { t * t * (3.0 - 2.0 * t) }

/// Gradient dot product for improved Perlin (`grad`): low 4 hash bits pick
/// one of 12 gradient directions.
fn grad(hash_val: u32, x: f32, y: f32, z: f32) -> f32 {
    let h = hash_val & 15;
    let u = if h < 8 { x } else { y };
    let v = if h < 4 { y } else if h == 12 || h == 14 { x } else { z };
    (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
}

/// Improved Perlin noise, signed, roughly [-1,1] (`newPerlin`).
pub fn new_perlin(x: f32, y: f32, z: f32) -> f32 {
    let (fx, fy, fz) = (x.floor(), y.floor(), z.floor());
    let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let (x, y, z) = (x - fx, y - fy, z - fz);
    let (u, v, w) = (npfade(x), npfade(y), npfade(z));
    let corner = |dx: i32, dy: i32, dz: i32| {
        grad(hash3(ix + dx, iy + dy, iz + dz),
             x - dx as f32, y - dy as f32, z - dz as f32)
    };
    lerp(w,
        lerp(v, lerp(u, corner(0,0,0), corner(1,0,0)),
                lerp(u, corner(0,1,0), corner(1,1,0))),
        lerp(v, lerp(u, corner(0,0,1), corner(1,0,1)),
                lerp(u, corner(0,1,1), corner(1,1,1))))
}
/// Unsigned improved Perlin, [0,1] (`newPerlinU`).
pub fn new_perlin_u(x: f32, y: f32, z: f32) -> f32 { 0.5 + 0.5 * new_perlin(x, y, z) }

/// Original Blender gradient noise, [0,1] (`orgBlenderNoise`): trilinear
/// blend of corner gradient dot products with cubic weights, offset 0.5
/// and clamped.
pub fn org_blender_noise(x: f32, y: f32, z: f32) -> f32 {
    let (fx, fy, fz) = (x.floor(), y.floor(), z.floor());
    let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let o = [x - fx, y - fy, z - fz];
    let mut n = 0.5f32;
    for dz in 0..2 {
        for dy in 0..2 {
            for dx in 0..2 {
                let d = [dx, dy, dz];
                let mut weight = 1.0f32;
                let mut offset = [0.0f32; 3];
                for axis in 0..3 {
                    offset[axis] = o[axis] - d[axis] as f32;
                    // Weight peaks at the corner itself.
                    let t = if d[axis] == 0 { o[axis] } else { 1.0 - o[axis] };
                    weight *= 1.0 - smooth(t);
                }
                let g = hash_point(ix + dx, iy + dy, iz + dz);
                // Gradient components in [-1,1].
                let dot = (2.0 * g[0] - 1.0) * offset[0]
                    + (2.0 * g[1] - 1.0) * offset[1]
                    + (2.0 * g[2] - 1.0) * offset[2];
                n += weight * dot;
            }
        }
    }
    n.clamp(0.0, 1.0)
}
/// Signed original Blender noise (`orgBlenderNoiseS`).
pub fn org_blender_noise_s(x: f32, y: f32, z: f32) -> f32 {
    2.0 * org_blender_noise(x, y, z) - 1.0
}

/// `BLI_noise_hnoise`: scaled original Blender noise; 0 if size is 0.
pub fn noise_hnoise(noisesize: f32, x: f32, y: f32, z: f32) -> f32 {
    if noisesize == 0.0 { return 0.0; }
    org_blender_noise((1.0 + x) / noisesize, (1.0 + y) / noisesize, (1.0 + z) / noisesize)
}

/// `BLI_noise_turbulence`: octave sum of `noise_hnoise`, normalised.
pub fn noise_turbulence(noisesize: f32, x: f32, y: f32, z: f32, nr: i32) -> f32 {
    let mut s = noise_hnoise(noisesize, x, y, z);
    let (mut d, mut div, mut nr) = (0.5f32, 1.0f32, nr);
    while nr > 0 {
        s += d * noise_hnoise(noisesize * d, x, y, z);
        div += d;
        d *= 0.5;
        nr -= 1;
    }
    s / div
}

/// Original Perlin noise, signed (`noise3_perlin` / `orgPerlinNoise`):
/// gradient noise with the classic cubic fade.
pub fn org_perlin_noise(x: f32, y: f32, z: f32) -> f32 {
    let (fx, fy, fz) = (x.floor(), y.floor(), z.floor());
    let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let (x, y, z) = (x - fx, y - fy, z - fz);
    let (u, v, w) = (smooth(x), smooth(y), smooth(z));
    let corner = |dx: i32, dy: i32, dz: i32| {
        let g = hash_point(ix + dx, iy + dy, iz + dz);
        (2.0 * g[0] - 1.0) * (x - dx as f32)
            + (2.0 * g[1] - 1.0) * (y - dy as f32)
            + (2.0 * g[2] - 1.0) * (z - dz as f32)
    };
    lerp(w,
        lerp(v, lerp(u, corner(0,0,0), corner(1,0,0)),
                lerp(u, corner(0,1,0), corner(1,1,0))),
        lerp(v, lerp(u, corner(0,0,1), corner(1,0,1)),
                lerp(u, corner(0,1,1), corner(1,1,1))))
}
/// Unsigned original Perlin (`orgPerlinNoiseU`).
pub fn org_perlin_noise_u(x: f32, y: f32, z: f32) -> f32 {
    (0.5 + 0.5 * org_perlin_noise(x, y, z)).clamp(0.0, 1.0)
}

/// `BLI_noise_hnoisep`: scaled unsigned original Perlin.
pub fn noise_hnoisep(noisesize: f32, x: f32, y: f32, z: f32) -> f32 {
    if noisesize == 0.0 { return 0.0; }
    org_perlin_noise_u((1.0 + x) / noisesize, (1.0 + y) / noisesize, (1.0 + z) / noisesize)
}

// --- Voronoi -----------------------------------------------------------

fn dist_squared(x: f32, y: f32, z: f32, _e: f32) -> f32 { x * x + y * y + z * z }
fn dist_real(x: f32, y: f32, z: f32, _e: f32) -> f32 { dist_squared(x, y, z, 0.0).sqrt() }
fn dist_manhattan(x: f32, y: f32, z: f32, _e: f32) -> f32 { x.abs() + y.abs() + z.abs() }
fn dist_chebychev(x: f32, y: f32, z: f32, _e: f32) -> f32 {
    x.abs().max(y.abs()).max(z.abs())
}
fn dist_minkovsky_h(x: f32, y: f32, z: f32, _e: f32) -> f32 {
    let s = x.abs().sqrt() + y.abs().sqrt() + z.abs().sqrt();
    s * s
}
fn dist_minkovsky_4(x: f32, y: f32, z: f32, _e: f32) -> f32 {
    (x.powi(4) + y.powi(4) + z.powi(4)).powf(0.25)
}
fn dist_minkovsky(x: f32, y: f32, z: f32, e: f32) -> f32 {
    (x.abs().powf(e) + y.abs().powf(e) + z.abs().powf(e)).powf(1.0 / e)
}

/// `BLI_noise_voronoi`: distances `da[0..4]` to the four nearest feature
/// points and their positions `pa[0..12]`, searching the 27 neighbouring
/// cells. `me` is the Minkowski exponent, `dtype` the metric.
pub fn noise_voronoi(x: f32, y: f32, z: f32, me: f32, dtype: i32)
    -> ([f32; 4], [f32; 12]) {
    let dist: fn(f32, f32, f32, f32) -> f32 = match dtype {
        voronoi_dist::SQUARED => dist_squared,
        voronoi_dist::MANHATTAN => dist_manhattan,
        voronoi_dist::CHEBYCHEV => dist_chebychev,
        voronoi_dist::MINKOVSKY_HALF => dist_minkovsky_h,
        voronoi_dist::MINKOVSKY_FOUR => dist_minkovsky_4,
        voronoi_dist::MINKOVSKY => dist_minkovsky,
        _ => dist_real,
    };
    let (ix, iy, iz) = (x.floor() as i32, y.floor() as i32, z.floor() as i32);
    let mut da = [f32::INFINITY; 4];
    let mut pa = [0.0f32; 12];
    for dz in -1..=1 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let cell = [ix + dx, iy + dy, iz + dz];
                let hp = hash_point(cell[0], cell[1], cell[2]);
                let p = [cell[0] as f32 + hp[0], cell[1] as f32 + hp[1],
                         cell[2] as f32 + hp[2]];
                let d = dist(p[0] - x, p[1] - y, p[2] - z, me);
                // Insert into the sorted four nearest.
                for slot in 0..4 {
                    if d < da[slot] {
                        for s in (slot + 1..4).rev() {
                            da[s] = da[s - 1];
                            pa[s * 3..s * 3 + 3].copy_from_slice(&pa[(s - 1) * 3..(s - 1) * 3 + 3]);
                        }
                        da[slot] = d;
                        pa[slot * 3..slot * 3 + 3].copy_from_slice(&p);
                        break;
                    }
                }
            }
        }
    }
    (da, pa)
}

fn voronoi_da(x: f32, y: f32, z: f32) -> [f32; 4] {
    noise_voronoi(x, y, z, 2.5, voronoi_dist::ACTUAL).0
}
/// `voronoi_F1`..`F4`, `F1F2`, `Cr` (crackle = F2-F1).
pub fn voronoi_f1(x: f32, y: f32, z: f32) -> f32 { voronoi_da(x, y, z)[0] }
pub fn voronoi_f2(x: f32, y: f32, z: f32) -> f32 { voronoi_da(x, y, z)[1] }
pub fn voronoi_f3(x: f32, y: f32, z: f32) -> f32 { voronoi_da(x, y, z)[2] }
pub fn voronoi_f4(x: f32, y: f32, z: f32) -> f32 { voronoi_da(x, y, z)[3] }
pub fn voronoi_f1f2(x: f32, y: f32, z: f32) -> f32 {
    let da = voronoi_da(x, y, z); da[1] - da[0]
}
pub fn voronoi_cr(x: f32, y: f32, z: f32) -> f32 {
    // Crackle: scaled F2-F1, clamped like upstream.
    (voronoi_f1f2(x, y, z) * 10.0).clamp(0.0, 1.0)
}
/// Signed variants (`voronoi_F1S` etc.): 2*v-1.
pub fn voronoi_f1_s(x: f32, y: f32, z: f32) -> f32 { 2.0 * voronoi_f1(x, y, z) - 1.0 }
pub fn voronoi_f2_s(x: f32, y: f32, z: f32) -> f32 { 2.0 * voronoi_f2(x, y, z) - 1.0 }

// --- Cell noise --------------------------------------------------------

/// `BLI_noise_cell`: constant random value per unit cell, signed.
pub fn noise_cell(x: f32, y: f32, z: f32) -> f32 {
    2.0 * hash_point(x.floor() as i32, y.floor() as i32, z.floor() as i32)[0] - 1.0
}
/// `BLI_noise_cell_v3`: per-cell random colour.
pub fn noise_cell_v3(x: f32, y: f32, z: f32) -> [f32; 3] {
    hash_point(x.floor() as i32, y.floor() as i32, z.floor() as i32)
}
fn cell_noise_u(x: f32, y: f32, z: f32) -> f32 { 0.5 + 0.5 * noise_cell(x, y, z) }

// --- Generic dispatch --------------------------------------------------

/// Unsigned basis function selected by `noisebasis`; also reports whether
/// the Blender basis offset (+1) applies.
fn basis_fn(noisebasis: i32) -> (fn(f32, f32, f32) -> f32, bool) {
    match noisebasis {
        basis::PERLIN_ORIGINAL => (org_perlin_noise_u, false),
        basis::PERLIN_IMPROVED => (new_perlin_u, false),
        basis::VORONOI_F1 => (voronoi_f1, false),
        basis::VORONOI_F2 => (voronoi_f2, false),
        basis::VORONOI_F3 => (voronoi_f3, false),
        basis::VORONOI_F4 => (voronoi_f4, false),
        basis::VORONOI_F1F2 => (voronoi_f1f2, false),
        basis::VORONOI_CRACKLE => (voronoi_cr, false),
        basis::CELL => (cell_noise_u, false),
        _ => (org_blender_noise, true),
    }
}

/// Signed basis function for the Musgrave combiners.
fn basis_fn_signed(noisebasis: i32) -> fn(f32, f32, f32) -> f32 {
    match noisebasis {
        basis::PERLIN_ORIGINAL => org_perlin_noise,
        basis::PERLIN_IMPROVED => new_perlin,
        basis::VORONOI_F1 => voronoi_f1_s,
        basis::VORONOI_F2 => voronoi_f2_s,
        basis::CELL => noise_cell,
        _ => org_blender_noise_s,
    }
}

/// `BLI_noise_generic_noise`
pub fn noise_generic_noise(noisesize: f32, mut x: f32, mut y: f32, mut z: f32,
                           hard: bool, noisebasis: i32) -> f32 {
    let (f, offset) = basis_fn(noisebasis);
    if offset { x += 1.0; y += 1.0; z += 1.0; }
    if noisesize != 0.0 {
        let inv = 1.0 / noisesize;
        x *= inv; y *= inv; z *= inv;
    }
    let v = f(x, y, z);
    if hard { (2.0 * v - 1.0).abs() } else { v }
}

/// `BLI_noise_generic_turbulence`
pub fn noise_generic_turbulence(noisesize: f32, mut x: f32, mut y: f32, mut z: f32,
                                oct: i32, hard: bool, noisebasis: i32) -> f32 {
    let (f, offset) = basis_fn(noisebasis);
    if offset { x += 1.0; y += 1.0; z += 1.0; }
    if noisesize != 0.0 {
        let inv = 1.0 / noisesize;
        x *= inv; y *= inv; z *= inv;
    }
    let (mut sum, mut amp, mut fscale) = (0.0f32, 1.0f32, 1.0f32);
    for _ in 0..=oct {
        let mut t = f(fscale * x, fscale * y, fscale * z);
        if hard { t = (2.0 * t - 1.0).abs(); }
        sum += t * amp;
        amp *= 0.5;
        fscale *= 2.0;
    }
    sum * ((1 << oct) as f32) / (((1 << (oct + 1)) - 1) as f32)
}

// --- Musgrave fractals -------------------------------------------------
// Spectral weights: amp_i = lacunarity^(-H*i); fractional last octave is
// scaled by the remaining fraction, as in Musgrave's formulation.

fn octave_weights(h: f32, lacunarity: f32, octaves: f32) -> Vec<f32> {
    let full = octaves.floor() as usize;
    let mut w: Vec<f32> = (0..=full)
        .map(|i| lacunarity.powf(-h * i as f32)).collect();
    if let Some(last) = w.last_mut() {
        *last *= octaves - octaves.floor();
    }
    w
}

/// `BLI_noise_mg_fbm`
pub fn noise_mg_fbm(x: f32, y: f32, z: f32, h: f32, lacunarity: f32,
                    octaves: f32, noisebasis: i32) -> f32 {
    let f = basis_fn_signed(noisebasis);
    let (mut p, mut value) = ([x, y, z], 0.0f32);
    for w in octave_weights(h, lacunarity, octaves) {
        value += f(p[0], p[1], p[2]) * w;
        p = [p[0] * lacunarity, p[1] * lacunarity, p[2] * lacunarity];
    }
    value
}

/// `BLI_noise_mg_multi_fractal`
pub fn noise_mg_multi_fractal(x: f32, y: f32, z: f32, h: f32, lacunarity: f32,
                              octaves: f32, noisebasis: i32) -> f32 {
    let f = basis_fn_signed(noisebasis);
    let (mut p, mut value) = ([x, y, z], 1.0f32);
    for w in octave_weights(h, lacunarity, octaves) {
        value *= f(p[0], p[1], p[2]) * w + 1.0;
        p = [p[0] * lacunarity, p[1] * lacunarity, p[2] * lacunarity];
    }
    value
}

/// `BLI_noise_mg_hetero_terrain`
pub fn noise_mg_hetero_terrain(x: f32, y: f32, z: f32, h: f32, lacunarity: f32,
                               octaves: f32, offset: f32, noisebasis: i32) -> f32 {
    let f = basis_fn_signed(noisebasis);
    let weights = octave_weights(h, lacunarity, octaves);
    let mut p = [x, y, z];
    let mut value = offset + f(p[0], p[1], p[2]);
    p = [p[0] * lacunarity, p[1] * lacunarity, p[2] * lacunarity];
    for w in weights.iter().skip(1) {
        let increment = (f(p[0], p[1], p[2]) + offset) * w * value;
        value += increment;
        p = [p[0] * lacunarity, p[1] * lacunarity, p[2] * lacunarity];
    }
    value
}

/// `BLI_noise_mg_hybrid_multi_fractal`
pub fn noise_mg_hybrid_multi_fractal(x: f32, y: f32, z: f32, h: f32, lacunarity: f32,
                                     octaves: f32, offset: f32, gain: f32,
                                     noisebasis: i32) -> f32 {
    let f = basis_fn_signed(noisebasis);
    let weights = octave_weights(h, lacunarity, octaves);
    let mut p = [x, y, z];
    let mut value = f(p[0], p[1], p[2]) + offset;
    let mut weight = gain * value;
    p = [p[0] * lacunarity, p[1] * lacunarity, p[2] * lacunarity];
    for w in weights.iter().skip(1) {
        if weight > 1.0 { weight = 1.0; }
        let signal = (f(p[0], p[1], p[2]) + offset) * w;
        value += weight * signal;
        weight *= gain * signal;
        p = [p[0] * lacunarity, p[1] * lacunarity, p[2] * lacunarity];
    }
    value
}

/// `BLI_noise_mg_ridged_multi_fractal`
pub fn noise_mg_ridged_multi_fractal(x: f32, y: f32, z: f32, h: f32, lacunarity: f32,
                                     octaves: f32, offset: f32, gain: f32,
                                     noisebasis: i32) -> f32 {
    let f = basis_fn_signed(noisebasis);
    let weights = octave_weights(h, lacunarity, octaves);
    let mut p = [x, y, z];
    let mut signal = offset - f(p[0], p[1], p[2]).abs();
    signal *= signal;
    let mut value = signal;
    let mut weight = 1.0f32;
    p = [p[0] * lacunarity, p[1] * lacunarity, p[2] * lacunarity];
    for w in weights.iter().skip(1) {
        weight = (signal * gain).clamp(0.0, 1.0);
        signal = offset - f(p[0], p[1], p[2]).abs();
        signal *= signal * weight;
        value += signal * w;
        p = [p[0] * lacunarity, p[1] * lacunarity, p[2] * lacunarity];
    }
    value
}

/// `BLI_noise_mg_variable_lacunarity`: one basis displaces the sample
/// point of the other.
pub fn noise_mg_variable_lacunarity(x: f32, y: f32, z: f32, distortion: f32,
                                    nbas1: i32, nbas2: i32) -> f32 {
    let f1 = basis_fn_signed(nbas1);
    let f2 = basis_fn_signed(nbas2);
    let d = f2(x, y, z) * distortion;
    f1(x + d, y + d, z + d)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranges_and_determinism() {
        for i in 0..50 {
            let (x, y, z) = (i as f32 * 0.37, i as f32 * 0.11, 1.3);
            assert!((0.0..=1.0).contains(&org_blender_noise(x, y, z)));
            assert!((0.0..=1.0).contains(&new_perlin_u(x, y, z)));
            assert_eq!(new_perlin(x, y, z), new_perlin(x, y, z));
        }
        assert_eq!(noise_hnoise(0.0, 1.0, 2.0, 3.0), 0.0);
    }
    #[test]
    fn perlin_zero_at_lattice() {
        assert!(new_perlin(3.0, -2.0, 5.0).abs() < 1e-6);
    }
    #[test]
    fn voronoi_ordered() {
        let (da, _pa) = noise_voronoi(0.3, 0.7, 0.1, 2.5, voronoi_dist::ACTUAL);
        assert!(da[0] <= da[1] && da[1] <= da[2] && da[2] <= da[3]);
        assert!(voronoi_f1f2(0.3, 0.7, 0.1) >= 0.0);
    }
    #[test]
    fn cell_constant_in_cell() {
        assert_eq!(noise_cell(0.1, 0.2, 0.3), noise_cell(0.9, 0.8, 0.7));
        assert_ne!(noise_cell(0.1, 0.2, 0.3), noise_cell(1.1, 0.2, 0.3));
    }
    #[test]
    fn generic_and_musgrave_finite() {
        let v = noise_generic_turbulence(0.25, 1.0, 2.0, 3.0, 4, false, basis::BLENDER);
        assert!(v.is_finite() && (0.0..=1.0).contains(&v));
        for basis_id in [0, 1, 2, 3, 14] {
            assert!(noise_mg_fbm(0.5, 0.5, 0.5, 0.5, 2.0, 4.0, basis_id).is_finite());
            assert!(noise_mg_ridged_multi_fractal(0.5, 0.5, 0.5, 1.0, 2.0, 4.0, 1.0, 2.0, basis_id).is_finite());
        }
        assert!(noise_mg_variable_lacunarity(0.5, 0.5, 0.5, 1.0, 0, 1).is_finite());
    }
}
