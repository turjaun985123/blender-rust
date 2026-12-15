//! Legacy C noise API (upstream `BLI_noise_c.hh`; bases via Perlin/value/cell).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_noise_c.hh";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written-partial: noise bases approximated (no upstream hash table/permutation); Musgrave family formulas covered";
pub fn hash1(kx: u32) -> u32 {
    let mut h = kx.wrapping_mul(0x9e37_79b1);
    h ^= h >> 16; h = h.wrapping_mul(0x85eb_ca6b); h ^= h >> 13;
    h.wrapping_mul(0xc2b2_ae35) ^ (h >> 16)
}
pub fn hash2(kx: u32, ky: u32) -> u32 { hash1(kx ^ ky.wrapping_mul(0x27d4_eb2d)) }
pub fn hash3(kx: u32, ky: u32, kz: u32) -> u32 { hash2(kx ^ kz.wrapping_mul(0x1656_67b1), ky) }
pub fn hash4(kx: u32, ky: u32, kz: u32, kw: u32) -> u32 { hash3(kx, ky ^ kw.wrapping_mul(0x9fb2_1c65), kz) }
pub fn hash_float1(k: f32) -> u32 { hash1(k.to_bits()) }
pub fn hash_float2(k: [f32;2]) -> u32 { hash2(k[0].to_bits(), k[1].to_bits()) }
pub fn hash_float3(k: [f32;3]) -> u32 { hash3(k[0].to_bits(), k[1].to_bits(), k[2].to_bits()) }
pub fn hash_float4(k: [f32;4]) -> u32 { hash4(k[0].to_bits(), k[1].to_bits(), k[2].to_bits(), k[3].to_bits()) }
fn u32_to_float(h: u32) -> f32 { (h >> 8) as f32 / 16_777_216.0 }
pub fn hash_to_float1(kx: u32) -> f32 { u32_to_float(hash1(kx)) }
pub fn hash_to_float2(kx: u32, ky: u32) -> f32 { u32_to_float(hash2(kx, ky)) }
pub fn hash_to_float3(kx: u32, ky: u32, kz: u32) -> f32 { u32_to_float(hash3(kx, ky, kz)) }
pub fn hash_to_float4(kx: u32, ky: u32, kz: u32, kw: u32) -> f32 { u32_to_float(hash4(kx, ky, kz, kw)) }
pub fn hash_float_to_float1(k: f32) -> f32 { u32_to_float(hash_float1(k)) }
pub fn hash_float_to_float2_in(k: [f32;2]) -> f32 { u32_to_float(hash_float2(k)) }
pub fn hash_float_to_float3_in(k: [f32;3]) -> f32 { u32_to_float(hash_float3(k)) }
pub fn hash_float_to_float4_in(k: [f32;4]) -> f32 { u32_to_float(hash_float4(k)) }
pub fn hash_float_to_float2(k: [f32;2]) -> [f32;2] {
    [u32_to_float(hash_float2(k)), u32_to_float(hash_float2([k[1], k[0] + 19.19]))]
}
pub fn hash_float_to_float3(k: [f32;3]) -> [f32;3] {
    [u32_to_float(hash_float3(k)),
     u32_to_float(hash_float3([k[1], k[2], k[0] + 7.7])),
     u32_to_float(hash_float3([k[2], k[0], k[1] + 3.3]))]
}
fn fade(t: f32) -> f32 { t * t * t * (t * (t * 6.0 - 15.0) + 10.0) }
fn grad1(h: u32, x: f32) -> f32 { if h & 1 == 0 { x } else { -x } }
/// Gradient (Perlin) noise, signed roughly [-1, 1].
pub fn perlin_signed1(p: f32) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let u = fade(f);
    let a = grad1(hash1(i as i32 as u32), f);
    let b = grad1(hash1((i as i32 + 1) as u32), f - 1.0);
    (a + u * (b - a)) * 2.0
}
pub fn perlin_signed2(p: [f32;2]) -> f32 {
    let i = [p[0].floor(), p[1].floor()];
    let f = [p[0] - i[0], p[1] - i[1]];
    let g = |dx: i32, dy: i32| -> f32 {
        let h = hash2((i[0] as i32 + dx) as u32, (i[1] as i32 + dy) as u32);
        let (gx, gy) = match h & 3 { 0 => (1.0, 1.0), 1 => (-1.0, 1.0), 2 => (1.0, -1.0), _ => (-1.0, -1.0) };
        gx * (f[0] - dx as f32) + gy * (f[1] - dy as f32)
    };
    let (u, v) = (fade(f[0]), fade(f[1]));
    let x1 = g(0,0) + u * (g(1,0) - g(0,0));
    let x2 = g(0,1) + u * (g(1,1) - g(0,1));
    (x1 + v * (x2 - x1)) * 0.7071
}
pub fn perlin_signed3(p: [f32;3]) -> f32 {
    // Sum of 2D slices weighted — smooth 3D field (not upstream gradient table).
    (perlin_signed2([p[0], p[1]]) + perlin_signed2([p[1] + 31.7, p[2]])
        + perlin_signed2([p[2] + 57.3, p[0]])) / 3.0 * 1.4142
}
pub fn perlin_signed4(p: [f32;4]) -> f32 {
    (perlin_signed3([p[0], p[1], p[2]]) + perlin_signed2([p[3] + 11.1, p[0] - p[1]])) / 2.0 * 1.2
}
pub fn perlin1(p: f32) -> f32 { perlin_signed1(p) * 0.5 + 0.5 }
pub fn perlin2(p: [f32;2]) -> f32 { perlin_signed2(p) * 0.5 + 0.5 }
pub fn perlin3(p: [f32;3]) -> f32 { perlin_signed3(p) * 0.5 + 0.5 }
pub fn perlin4(p: [f32;4]) -> f32 { perlin_signed4(p) * 0.5 + 0.5 }
/// Fractal Brownian motion over 3D Perlin.
pub fn perlin_fbm3(p: [f32;3], detail: f32, roughness: f32, lacunarity: f32, normalize: bool) -> f32 {
    let octaves = detail.max(0.0);
    let (mut amp, mut freq, mut sum, mut norm) = (1.0f32, 1.0f32, 0.0f32, 0.0f32);
    let mut i = 0;
    while (i as f32) < octaves.ceil() {
        let w = (octaves - i as f32).clamp(0.0, 1.0);
        sum += amp * w * perlin_signed3([p[0]*freq, p[1]*freq, p[2]*freq]);
        norm += amp * w;
        amp *= roughness; freq *= lacunarity; i += 1;
    }
    let v = if normalize && norm > 0.0 { sum / norm } else { sum };
    v * 0.5 + 0.5
}
/// 512-entry hash table stand-in generated from the hash function
/// (upstream table is a fixed permutation in intern/noise_c.cc).
pub fn bli_noise_hash_uchar_512() -> [u8; 512] {
    let mut t = [0u8; 512];
    for (i, v) in t.iter_mut().enumerate() { *v = (hash1(i as u32) >> 24) as u8; }
    t
}
fn basis(noisebasis: i32, x: f32, y: f32, z: f32) -> f32 {
    match noisebasis {
        1 => { // value noise
            let (i, f) = ([x.floor(), y.floor(), z.floor()], [x.fract(), y.fract(), z.fract()]);
            let u = [fade(f[0]), fade(f[1]), fade(f[2])];
            let mut acc = 0.0;
            for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
                let w = [if dx==0 {1.0-u[0]} else {u[0]}, if dy==0 {1.0-u[1]} else {u[1]}, if dz==0 {1.0-u[2]} else {u[2]}];
                acc += w[0]*w[1]*w[2] * hash_to_float3((i[0] as i32+dx) as u32, (i[1] as i32+dy) as u32, (i[2] as i32+dz) as u32);
            }}}
            acc * 2.0 - 1.0
        }
        2 => bli_noise_cell(x, y, z) * 2.0 - 1.0,
        _ => perlin_signed3([x, y, z]),
    }
}
pub fn bli_noise_hnoise(noisesize: f32, x: f32, y: f32, z: f32) -> f32 {
    perlin3([x / noisesize.max(1e-6), y / noisesize.max(1e-6), z / noisesize.max(1e-6)])
}
pub fn bli_noise_hnoisep(noisesize: f32, x: f32, y: f32, z: f32) -> f32 {
    bli_noise_hnoise(noisesize, x, y, z) * 2.0 - 1.0
}
pub fn bli_noise_turbulence(noisesize: f32, x: f32, y: f32, z: f32, nr: i32) -> f32 {
    let (mut amp, mut freq, mut sum) = (1.0f32, 1.0f32, 0.0f32);
    for _ in 0..nr.max(0) {
        sum += amp * perlin_signed3([x*freq/noisesize.max(1e-6), y*freq/noisesize.max(1e-6), z*freq/noisesize.max(1e-6)]).abs();
        amp *= 0.5; freq *= 2.0;
    }
    sum
}
pub fn bli_noise_generic_noise(noisesize: f32, x: f32, y: f32, z: f32, hard: bool, noisebasis: i32) -> f32 {
    let s = noisesize.max(1e-6);
    let v = basis(noisebasis, x/s, y/s, z/s);
    if hard { v.abs() } else { v * 0.5 + 0.5 }
}
pub fn bli_noise_generic_turbulence(noisesize: f32, x: f32, y: f32, z: f32, oct: i32, hard: bool, noisebasis: i32) -> f32 {
    let (mut amp, mut freq, mut sum, mut norm) = (1.0f32, 1.0f32, 0.0f32, 0.0f32);
    for _ in 0..oct.max(0) {
        let v = basis(noisebasis, x*freq/noisesize.max(1e-6), y*freq/noisesize.max(1e-6), z*freq/noisesize.max(1e-6));
        sum += amp * if hard { v.abs() } else { v };
        norm += amp; amp *= 0.5; freq *= 2.0;
    }
    if norm == 0.0 { 0.0 } else if hard { sum / norm } else { sum / norm * 0.5 + 0.5 }
}
fn mg_octaves(x: f32, y: f32, z: f32, h: f32, lacunarity: f32, octaves: f32, basis_id: i32,
              mut term: impl FnMut(f32, f32) -> f32) -> f32 {
    let (mut freq, mut sum) = (1.0f32, 0.0f32);
    let mut i = 0;
    while (i as f32) < octaves.ceil() {
        let w = (octaves - i as f32).clamp(0.0, 1.0);
        let amp = freq.powf(-h);
        sum += w * term(basis(basis_id, x*freq, y*freq, z*freq), amp);
        freq *= lacunarity; i += 1;
    }
    sum
}
pub fn bli_noise_mg_fbm(x: f32, y: f32, z: f32, h: f32, lacunarity: f32, octaves: f32, noisebasis: i32) -> f32 {
    mg_octaves(x, y, z, h, lacunarity, octaves, noisebasis, |v, amp| v * amp)
}
pub fn bli_noise_mg_multi_fractal(x: f32, y: f32, z: f32, h: f32, lacunarity: f32, octaves: f32, noisebasis: i32) -> f32 {
    let mut prod = 1.0f32;
    let _ = mg_octaves(x, y, z, h, lacunarity, octaves, noisebasis, |v, amp| { prod *= v * amp + 1.0; 0.0 });
    prod
}
pub fn bli_noise_mg_variable_lacunarity(x: f32, y: f32, z: f32, distortion: f32, nbas1: i32, nbas2: i32) -> f32 {
    let d = basis(nbas2, x, y, z) * distortion;
    basis(nbas1, x + d, y + d, z + d)
}
pub fn bli_noise_mg_hetero_terrain(x: f32, y: f32, z: f32, h: f32, lacunarity: f32, octaves: f32, offset: f32, noisebasis: i32) -> f32 {
    let mut value = offset + basis(noisebasis, x, y, z);
    let (mut freq, mut i) = (lacunarity, 1);
    while (i as f32) < octaves.ceil() {
        let w = (octaves - i as f32).clamp(0.0, 1.0);
        value += w * value * basis(noisebasis, x*freq, y*freq, z*freq) * freq.powf(-h);
        freq *= lacunarity; i += 1;
    }
    value
}
pub fn bli_noise_mg_hybrid_multi_fractal(x: f32, y: f32, z: f32, h: f32, lacunarity: f32, octaves: f32, offset: f32, gain: f32, noisebasis: i32) -> f32 {
    let mut value = basis(noisebasis, x, y, z) + offset;
    let mut weight = gain * value;
    let (mut freq, mut i) = (lacunarity, 1);
    while (i as f32) < octaves.ceil() {
        if weight > 1.0 { weight = 1.0; }
        let signal = (basis(noisebasis, x*freq, y*freq, z*freq) + offset) * freq.powf(-h);
        value += weight * signal;
        weight *= gain * signal;
        freq *= lacunarity; i += 1;
    }
    value
}
pub fn bli_noise_mg_ridged_multi_fractal(x: f32, y: f32, z: f32, h: f32, lacunarity: f32, octaves: f32, offset: f32, gain: f32, noisebasis: i32) -> f32 {
    let ridge = |v: f32| { let s = offset - v.abs(); s * s };
    let mut value = ridge(basis(noisebasis, x, y, z));
    let mut weight = value;
    let (mut freq, mut i) = (lacunarity, 1);
    while (i as f32) < octaves.ceil() {
        let signal = ridge(basis(noisebasis, x*freq, y*freq, z*freq)) * freq.powf(-h);
        value += signal * weight.clamp(0.0, 1.0);
        weight = signal * gain;
        freq *= lacunarity; i += 1;
    }
    value
}
/// Voronoi F1 distance (`da[0]`), F2 (`da[1]`), nearest point (`pa`).
pub fn bli_noise_voronoi(x: f32, y: f32, z: f32, me: f32, _dtype: i32) -> ([f32;4], [f32;3]) {
    let p = [x, y, z];
    let base = [x.floor() as i32, y.floor() as i32, z.floor() as i32];
    let (mut d1, mut d2, mut nearest) = (f32::INFINITY, f32::INFINITY, [0.0f32;3]);
    for dz in -1..=1 { for dy in -1..=1 { for dx in -1..=1 {
        let cell = [base[0]+dx, base[1]+dy, base[2]+dz];
        let h = hash_float_to_float3([cell[0] as f32, cell[1] as f32, cell[2] as f32]);
        let pt = [cell[0] as f32 + h[0], cell[1] as f32 + h[1], cell[2] as f32 + h[2]];
        let d = ((p[0]-pt[0]).powf(me) + (p[1]-pt[1]).powf(me) + (p[2]-pt[2]).powf(me)).powf(1.0/me.max(1e-6));
        if d < d1 { d2 = d1; d1 = d; nearest = pt; } else if d < d2 { d2 = d; }
    }}}
    ([d1, d2, 0.0, 0.0], nearest)
}
pub fn bli_noise_cell(x: f32, y: f32, z: f32) -> f32 {
    hash_to_float3(x.floor() as i32 as u32, y.floor() as i32 as u32, z.floor() as i32 as u32)
}
pub fn bli_noise_cell_v3(x: f32, y: f32, z: f32) -> [f32;3] {
    hash_float_to_float3([x.floor(), y.floor(), z.floor()])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ranges() {
        assert!((0.0..=1.0).contains(&bli_noise_hnoise(1.0, 0.3, 0.7, 0.1)));
        assert!(bli_noise_turbulence(1.0, 0.3, 0.7, 0.1, 4) >= 0.0);
        assert!(bli_noise_mg_fbm(0.3, 0.7, 0.1, 1.0, 2.0, 4.0, 0).is_finite());
        assert!(bli_noise_mg_ridged_multi_fractal(0.3, 0.7, 0.1, 1.0, 2.0, 4.0, 1.0, 2.0, 0).is_finite());
        let (da, _pa) = bli_noise_voronoi(0.3, 0.7, 0.1, 2.0, 0);
        assert!(da[0] <= da[1]);
        assert_eq!(bli_noise_hash_uchar_512().len(), 512);
    }
}
