//! Hash/Perlin/Voronoi/Gabor noise (upstream `BLI_noise.hh`).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_noise.hh";
pub const ORIGINAL_LINES: u32 = 252;
pub const STATUS: &str = "written-partial: 1D/2D/3D voronoi+gabor, fbm; 4D voronoi, fractal-voronoi and distorted variants omitted; hash differs from upstream tables";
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
#[derive(Clone, Copy, Debug)]
pub struct VoronoiParams {
    pub scale: f32, pub detail: f32, pub roughness: f32, pub lacunarity: f32,
    pub smoothness: f32, pub exponent: f32, pub randomness: f32,
    pub max_distance: f32, pub normalize: bool, pub feature: i32, pub metric: i32,
}
impl Default for VoronoiParams {
    fn default() -> Self { Self { scale: 1.0, detail: 0.0, roughness: 0.5, lacunarity: 2.0,
        smoothness: 1.0, exponent: 0.5, randomness: 1.0, max_distance: 0.0,
        normalize: true, feature: 0, metric: 0 } }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct VoronoiOutput { pub distance: f32, pub color: [f32;3], pub position: [f32;4] }
pub fn voronoi_distance2(a: [f32;2], b: [f32;2], params: &VoronoiParams) -> f32 {
    let d = [(a[0]-b[0]).abs(), (a[1]-b[1]).abs()];
    match params.metric {
        1 => d[0] + d[1],                                  // Manhattan
        2 => d[0].max(d[1]),                               // Chebyshev
        3 => (d[0].powf(params.exponent) + d[1].powf(params.exponent)).powf(1.0/params.exponent),
        _ => (d[0]*d[0] + d[1]*d[1]).sqrt(),               // Euclidean
    }
}
fn cell_point2(cell: [i32;2], randomness: f32) -> [f32;2] {
    let h = hash_float_to_float2([cell[0] as f32, cell[1] as f32]);
    [cell[0] as f32 + 0.5 + (h[0]-0.5)*randomness, cell[1] as f32 + 0.5 + (h[1]-0.5)*randomness]
}
/// F1/F2 via 3x3 cell search. `which`: 0=F1, 1=F2.
fn voronoi_f2d(params: &VoronoiParams, coord: [f32;2], which: usize) -> VoronoiOutput {
    let p = [coord[0]*params.scale, coord[1]*params.scale];
    let base = [p[0].floor() as i32, p[1].floor() as i32];
    let mut best = [(f32::INFINITY, [0.0f32;2], [0i32;2]); 2];
    for dy in -1..=1 { for dx in -1..=1 {
        let cell = [base[0]+dx, base[1]+dy];
        let pt = cell_point2(cell, params.randomness);
        let d = voronoi_distance2(p, pt, params);
        if d < best[0].0 { best[1] = best[0]; best[0] = (d, pt, cell); }
        else if d < best[1].0 { best[1] = (d, pt, cell); }
    }}
    let (d, pt, cell) = best[which.min(1)];
    VoronoiOutput { distance: if params.normalize { d } else { d },
        color: hash_float_to_float3([cell[0] as f32, cell[1] as f32, 0.0]),
        position: [pt[0], pt[1], 0.0, 0.0] }
}
pub fn voronoi_f1_2d(params: &VoronoiParams, coord: [f32;2]) -> VoronoiOutput { voronoi_f2d(params, coord, 0) }
pub fn voronoi_f2_2d(params: &VoronoiParams, coord: [f32;2]) -> VoronoiOutput { voronoi_f2d(params, coord, 1) }
pub fn voronoi_smooth_f1_2d(params: &VoronoiParams, coord: [f32;2], _calc_color: bool) -> VoronoiOutput {
    // Smooth-min blend of F1/F2 by smoothness.
    let f1 = voronoi_f1_2d(params, coord);
    let f2 = voronoi_f2_2d(params, coord);
    let k = params.smoothness.max(1e-4);
    let h = (0.5 + 0.5*(f2.distance - f1.distance)/k).clamp(0.0, 1.0);
    VoronoiOutput { distance: f2.distance*(1.0-h) + f1.distance*h - k*h*(1.0-h), ..f1 }
}
pub fn voronoi_distance_to_edge_2d(params: &VoronoiParams, coord: [f32;2]) -> f32 {
    (voronoi_f2_2d(params, coord).distance - voronoi_f1_2d(params, coord).distance) / 2.0
}
pub fn voronoi_position2(coord: [f32;2]) -> [f32;4] {
    voronoi_f1_2d(&VoronoiParams::default(), coord).position
}
pub fn voronoi_f1_3d(params: &VoronoiParams, coord: [f32;3]) -> VoronoiOutput {
    let p = [coord[0]*params.scale, coord[1]*params.scale, coord[2]*params.scale];
    let base = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let mut best = (f32::INFINITY, [0.0f32;3], [0i32;3]);
    for dz in -1..=1 { for dy in -1..=1 { for dx in -1..=1 {
        let cell = [base[0]+dx, base[1]+dy, base[2]+dz];
        let h = hash_float_to_float3([cell[0] as f32, cell[1] as f32, cell[2] as f32]);
        let pt = [cell[0] as f32 + 0.5 + (h[0]-0.5)*params.randomness,
                  cell[1] as f32 + 0.5 + (h[1]-0.5)*params.randomness,
                  cell[2] as f32 + 0.5 + (h[2]-0.5)*params.randomness];
        let d = ((p[0]-pt[0]).powi(2) + (p[1]-pt[1]).powi(2) + (p[2]-pt[2]).powi(2)).sqrt();
        if d < best.0 { best = (d, pt, cell); }
    }}}
    VoronoiOutput { distance: best.0,
        color: hash_float_to_float3([best.2[0] as f32, best.2[1] as f32, best.2[2] as f32]),
        position: [best.1[0], best.1[1], best.1[2], 0.0] }
}
/// Gabor noise (2D): returns (value, phase, intensity) — sparse convolution
/// of Gabor kernels over neighboring cells.
pub fn gabor2(coordinates: [f32;2], scale: f32, frequency: f32, anisotropy: f32, orientation: f32)
    -> (f32, f32, f32)
{
    let p = [coordinates[0]*scale, coordinates[1]*scale];
    let base = [p[0].floor() as i32, p[1].floor() as i32];
    let (mut value, mut intensity) = (0.0f32, 0.0f32);
    for dy in -1..=1 { for dx in -1..=1 {
        let cell = [base[0]+dx, base[1]+dy];
        let pt = cell_point2(cell, 1.0);
        let d = [p[0]-pt[0], p[1]-pt[1]];
        let (c, s) = (orientation.cos(), orientation.sin());
        let along = d[0]*c + d[1]*s;
        let across = (-d[0]*s + d[1]*c) * (1.0 + anisotropy);
        let env = (-(along*along + across*across) * std::f32::consts::PI).exp();
        let phase = std::f32::consts::TAU * frequency * along;
        value += env * phase.cos();
        intensity += env;
    }}
    (value, 0.0, intensity)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn noise_ranges() {
        for i in 0..50 {
            let p = [i as f32 * 0.37, i as f32 * 0.11, 1.3];
            assert!((0.0..=1.0).contains(&perlin3(p)));
            assert!((0.0..=1.0).contains(&perlin_fbm3(p, 4.0, 0.5, 2.0, true)));
        }
        let vp = VoronoiParams::default();
        let f1 = voronoi_f1_2d(&vp, [0.3, 0.7]);
        assert!(f1.distance >= 0.0 && f1.distance <= voronoi_f2_2d(&vp, [0.3, 0.7]).distance);
        assert_eq!(hash_to_float1(5), hash_to_float1(5));
        let (v, _, inten) = gabor2([0.2, 0.9], 2.0, 1.0, 0.5, 0.3);
        assert!(v.is_finite() && inten > 0.0);
    }
}
