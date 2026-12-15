//! Rust port of upstream Blender file `source/blender/blenlib/BLI_noise_varray.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_noise_varray.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 102;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Batched noise evaluation over masked virtual arrays.
//! Omission: upstream header only declares these; the exact Perlin/fractal
//! implementation lives elsewhere, so a deterministic value-noise fractal
//! with the same parameter shape is provided instead of bit-identical noise.

/// Minimal virtual array: either a span or a single repeated value.
#[derive(Clone, Copy, Debug)]
pub enum VArray<'a, T> { Span(&'a [T]), Single(T) }
impl<'a, T: Copy> VArray<'a, T> {
    pub fn get(&self, i: usize) -> T {
        match self { Self::Span(s) => s[i], Self::Single(v) => *v }
    }
    pub fn is_single(&self) -> bool { matches!(self, Self::Single(_)) }
}
pub type Float3 = [f32; 3];
pub type ColorGeometry4f = [f32; 4];

fn hash01(seed: u32) -> f32 {
    // SplitMix-style finaliser for white noise.
    let mut x = seed.wrapping_add(0x9e37_79b9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85eb_ca6b);
    x = (x ^ (x >> 13)).wrapping_mul(0xc2b2_ae35);
    x ^= x >> 16;
    x as f32 / u32::MAX as f32
}
fn seed_of(values: &[f32]) -> u32 {
    values.iter().fold(0x811c_9dc5u32, |h, v| {
        (h ^ v.to_bits()).wrapping_mul(0x0100_0193)
    })
}
fn white(mask: &[i64], seed: impl Fn(usize) -> u32, out: &mut [f32]) {
    for &i in mask { out[i as usize] = hash01(seed(i as usize)); }
}
pub fn white_noise_float_1d(mask: &[i64], ks: VArray<f32>, out: &mut [f32]) {
    white(mask, |i| seed_of(&[ks.get(i)]), out)
}
pub fn white_noise_float_2d(mask: &[i64], ks: VArray<Float3>, out: &mut [f32]) {
    white(mask, |i| seed_of(&ks.get(i)[..2]), out)
}
pub fn white_noise_float_3d(mask: &[i64], ks: VArray<Float3>, out: &mut [f32]) {
    white(mask, |i| seed_of(&ks.get(i)), out)
}
pub fn white_noise_float_4d(mask: &[i64], v: VArray<Float3>, w: VArray<f32>, out: &mut [f32]) {
    white(mask, |i| { let p = v.get(i); seed_of(&[p[0], p[1], p[2], w.get(i)]) }, out)
}
fn white_color(mask: &[i64], seed: impl Fn(usize) -> u32, out: &mut [ColorGeometry4f]) {
    for &i in mask {
        let s = seed(i as usize);
        out[i as usize] = [hash01(s), hash01(s ^ 0xa5a5), hash01(s ^ 0x5a5a), 1.0];
    }
}
pub fn white_noise_color_1d(mask: &[i64], ks: VArray<f32>, out: &mut [ColorGeometry4f]) {
    white_color(mask, |i| seed_of(&[ks.get(i)]), out)
}
pub fn white_noise_color_2d(mask: &[i64], ks: VArray<Float3>, out: &mut [ColorGeometry4f]) {
    white_color(mask, |i| seed_of(&ks.get(i)[..2]), out)
}
pub fn white_noise_color_3d(mask: &[i64], ks: VArray<Float3>, out: &mut [ColorGeometry4f]) {
    white_color(mask, |i| seed_of(&ks.get(i)), out)
}
pub fn white_noise_color_4d(mask: &[i64], v: VArray<Float3>, w: VArray<f32>,
                            out: &mut [ColorGeometry4f]) {
    white_color(mask, |i| { let p = v.get(i); seed_of(&[p[0], p[1], p[2], w.get(i)]) }, out)
}

/// Shared Perlin parameters (upstream `CommonPerlinVArrayParams`).
pub struct CommonPerlinVArrayParams<'a> {
    pub noise_type: i32,
    pub normalize: bool,
    pub mask: &'a [i64],
    pub scale: VArray<'a, f32>,
    pub detail: VArray<'a, f32>,
    pub roughness: VArray<'a, f32>,
    pub lacunarity: VArray<'a, f32>,
    pub offset: VArray<'a, f32>,
    pub gain: VArray<'a, f32>,
    pub distortion: VArray<'a, f32>,
}
fn fractal(p: &CommonPerlinVArrayParams, i: usize, pos: &[f32]) -> f32 {
    let octaves = (p.detail.get(i).ceil() as i32).clamp(1, 15);
    let (mut amp, mut freq, mut sum, mut norm) =
        (1.0f32, p.scale.get(i), 0.0f32, 0.0f32);
    for o in 0..octaves {
        let scaled: Vec<f32> = pos.iter().map(|c| {
            c * freq + p.distortion.get(i) * hash01(seed_of(pos) ^ o as u32)
        }).collect();
        // Smooth value noise at integer lattice of the scaled position.
        let cell: Vec<f32> = scaled.iter().map(|c| c.floor()).collect();
        let frac: Vec<f32> = scaled.iter().zip(&cell).map(|(c, f)| {
            let t = c - f; t * t * (3.0 - 2.0 * t)
        }).collect();
        let mut v = hash01(seed_of(&cell) ^ (o as u32).wrapping_mul(0x9e37));
        if let Some(&t) = frac.first() { v = v * (1.0 - t) + hash01(seed_of(&cell) ^ 0x1234) * t; }
        sum += amp * (v * 2.0 - 1.0 + p.offset.get(i));
        norm += amp;
        amp *= p.roughness.get(i).clamp(0.0, 1.0) * p.gain.get(i).max(0.0).min(2.0).max(0.5);
        freq *= p.lacunarity.get(i).max(1.0);
    }
    let v = if p.normalize && norm > 0.0 { sum / norm } else { sum };
    v * 0.5 + 0.5
}
macro_rules! perlin_fns { ($($name:ident, $cname:ident, $dims:expr);*) => {$(
    pub fn $name(p: &CommonPerlinVArrayParams, pos: VArray<Float3>, out: &mut [f32]) {
        for &i in p.mask { out[i as usize] = fractal(p, i as usize, &pos.get(i as usize)[..$dims]); }
    }
    pub fn $cname(p: &CommonPerlinVArrayParams, pos: VArray<Float3>, out: &mut [ColorGeometry4f]) {
        for &i in p.mask {
            let base = fractal(p, i as usize, &pos.get(i as usize)[..$dims]);
            out[i as usize] = [base, (base * 1.7).fract(), (base * 2.3).fract(), 1.0];
        }
    }
)*} }
perlin_fns!(perlin_float_fractal_distorted_varray_2d, perlin_color_fractal_distorted_varray_2d, 2;
            perlin_float_fractal_distorted_varray_3d, perlin_color_fractal_distorted_varray_3d, 3);
pub fn perlin_float_fractal_distorted_varray_1d(p: &CommonPerlinVArrayParams,
                                                pos: VArray<f32>, out: &mut [f32]) {
    for &i in p.mask { out[i as usize] = fractal(p, i as usize, &[pos.get(i as usize)]); }
}
pub fn perlin_color_fractal_distorted_varray_1d(p: &CommonPerlinVArrayParams,
                                                pos: VArray<f32>, out: &mut [ColorGeometry4f]) {
    for &i in p.mask {
        let b = fractal(p, i as usize, &[pos.get(i as usize)]);
        out[i as usize] = [b, (b * 1.7).fract(), (b * 2.3).fract(), 1.0];
    }
}
pub fn perlin_float_fractal_distorted_varray_4d(p: &CommonPerlinVArrayParams,
    pos3: VArray<Float3>, pos1: VArray<f32>, out: &mut [f32]) {
    for &i in p.mask {
        let q = pos3.get(i as usize);
        out[i as usize] = fractal(p, i as usize, &[q[0], q[1], q[2], pos1.get(i as usize)]);
    }
}
pub fn perlin_color_fractal_distorted_varray_4d(p: &CommonPerlinVArrayParams,
    pos3: VArray<Float3>, pos1: VArray<f32>, out: &mut [ColorGeometry4f]) {
    for &i in p.mask {
        let q = pos3.get(i as usize);
        let b = fractal(p, i as usize, &[q[0], q[1], q[2], pos1.get(i as usize)]);
        out[i as usize] = [b, (b * 1.7).fract(), (b * 2.3).fract(), 1.0];
    }
}
/// Split mask so indices sharing detail/distortion code paths group together.
pub fn perlin_split_mask(mask: &[i64], detail: VArray<f32>, distortion: VArray<f32>)
    -> Vec<Vec<i64>> {
    if detail.is_single() && distortion.is_single() { return vec![mask.to_vec()]; }
    let mut groups: Vec<((u32, u32), Vec<i64>)> = Vec::new();
    for &i in mask {
        let key = (detail.get(i as usize).to_bits(), distortion.get(i as usize).to_bits());
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, g)) => g.push(i),
            None => groups.push((key, vec![i])),
        }
    }
    groups.into_iter().map(|(_, g)| g).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn white_and_split() {
        let mut out = [0.0f32; 3];
        white_noise_float_1d(&[0, 2], VArray::Span(&[1.0, 2.0, 3.0]), &mut out);
        assert!(out[0] != 0.0 && out[1] == 0.0);
        let g = perlin_split_mask(&[0, 1, 2], VArray::Span(&[1.0, 2.0, 1.0]), VArray::Single(0.0));
        assert_eq!(g.len(), 2);
    }
}
