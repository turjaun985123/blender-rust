//! Conversion of `source/blender/render/intern/texture_procedural.cc`:
//! the legacy procedural textures (blend, clouds, wood, marble, magic,
//! stucci, Musgrave family, Voronoi, noise) evaluated over a value-noise
//! core, the `multitex` dispatch with 2D mapping, and the blend-mode
//! arithmetic of `texture_value_blend`. Node-tree textures are a stand-in
//! dispatch to the same evaluators.

use std::sync::atomic::{AtomicBool, Ordering};

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/texture_procedural.cc";
pub const ORIGINAL_LINES: u32 = 1110;
pub const STATUS: &str =
    "written-partial: node-tree evaluation and exact Musgrave basis are stand-ins";

static RNG_READY: AtomicBool = AtomicBool::new(false);

pub fn re_texture_rng_init() { RNG_READY.store(true, Ordering::Relaxed); }
pub fn re_texture_rng_exit() { RNG_READY.store(false, Ordering::Relaxed); }
pub fn texture_rng_ready() -> bool { RNG_READY.load(Ordering::Relaxed) }

// Texture types (subset of TEX_*).
pub const TEX_CLOUDS: i32 = 1;
pub const TEX_WOOD: i32 = 2;
pub const TEX_MARBLE: i32 = 3;
pub const TEX_MAGIC: i32 = 4;
pub const TEX_BLEND: i32 = 5;
pub const TEX_STUCCI: i32 = 6;
pub const TEX_NOISE: i32 = 7;
pub const TEX_MUSGRAVE: i32 = 9;
pub const TEX_VORONOI: i32 = 10;
pub const TEX_IMAGE: i32 = 13;

// Blend types (MA_RAMP_BLEND / tex blend modes).
pub const BLEND_MIX: i32 = 0;
pub const BLEND_MUL: i32 = 1;
pub const BLEND_ADD: i32 = 2;
pub const BLEND_SUB: i32 = 3;
pub const BLEND_DIV: i32 = 4;
pub const BLEND_DARK: i32 = 5;
pub const BLEND_LIGHT: i32 = 6;
pub const BLEND_OVERLAY: i32 = 7;
pub const BLEND_SCREEN: i32 = 8;
pub const BLEND_DIFF: i32 = 9;
pub const BLEND_SOFT: i32 = 10;
pub const BLEND_LIN: i32 = 11;

#[derive(Clone, Debug)]
pub struct Tex {
    pub tex_type: i32,
    pub flag: i32,
    pub bright: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub rfac: f32,
    pub gfac: f32,
    pub bfac: f32,
    pub noise_depth: i32,
    pub turbulence: f32,
    pub noisedepth: i32,
    pub noisebasis: i32,
    pub noisebasis2: i32,
    pub noisetype: i32, // 0 soft, 1 hard
    pub stype: i32,
    pub mg_h: f32,
    pub mg_lacunarity: f32,
    pub mg_octaves: f32,
    pub mg_offset: f32,
    pub mg_gain: f32,
    pub vn_w1: f32,
    pub vn_w2: f32,
    pub vn_w3: f32,
    pub vn_w4: f32,
    pub vn_mexp: f32,
    pub vn_distm: i32,
    pub vn_coltype: i32,
}

impl Default for Tex {
    fn default() -> Self {
        Self { tex_type: TEX_CLOUDS, flag: 0, bright: 1.0, contrast: 1.0,
               saturation: 1.0, rfac: 1.0, gfac: 1.0, bfac: 1.0,
               noise_depth: 2, turbulence: 5.0, noisedepth: 2,
               noisebasis: 0, noisebasis2: 0, noisetype: 0, stype: 0,
               mg_h: 1.0, mg_lacunarity: 2.0, mg_octaves: 2.0,
               mg_offset: 1.0, mg_gain: 1.0,
               vn_w1: 1.0, vn_w2: 0.0, vn_w3: 0.0, vn_w4: 0.0,
               vn_mexp: 2.5, vn_distm: 0, vn_coltype: 0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TexResult {
    pub tin: f32,
    pub trgba: [f32; 4],
    pub talpha: bool,
}

impl TexResult {
    fn set_intensity(&mut self, tin: f32) {
        self.tin = tin;
        self.trgba = [tin, tin, tin, 1.0];
        self.talpha = false;
    }
    fn set_rgb(&mut self, rgb: [f32; 3]) {
        self.trgba = [rgb[0], rgb[1], rgb[2], 1.0];
        self.tin = (rgb[0] + rgb[1] + rgb[2]) / 3.0;
        self.talpha = true;
    }
}

// ---- noise core -------------------------------------------------------

fn hash3(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x1656_67b1);
    h ^= h >> 16;
    (h & 0x00ff_ffff) as f32 / 0x00ff_ffff as f32
}

fn smooth(t: f32) -> f32 { t * t * (3.0 - 2.0 * t) }

/// Trilinear value noise in 0..=1.
pub fn value_noise(p: [f32; 3]) -> f32 {
    let (x0, y0, z0) = (p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32);
    let (fx, fy, fz) = (smooth(p[0] - x0 as f32), smooth(p[1] - y0 as f32),
                        smooth(p[2] - z0 as f32));
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let c000 = hash3(x0, y0, z0);
    let c100 = hash3(x0 + 1, y0, z0);
    let c010 = hash3(x0, y0 + 1, z0);
    let c110 = hash3(x0 + 1, y0 + 1, z0);
    let c001 = hash3(x0, y0, z0 + 1);
    let c101 = hash3(x0 + 1, y0, z0 + 1);
    let c011 = hash3(x0, y0 + 1, z0 + 1);
    let c111 = hash3(x0 + 1, y0 + 1, z0 + 1);
    lerp(lerp(lerp(c000, c100, fx), lerp(c010, c110, fx), fy),
         lerp(lerp(c001, c101, fx), lerp(c011, c111, fx), fy), fz)
}

/// Fractal Brownian motion, `depth` octaves, output ~0..=1.
pub fn fbm(p: [f32; 3], depth: i32) -> f32 {
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut sum = 0.0;
    let mut norm = 0.0;
    for _ in 0..depth.max(1) {
        sum += amp * value_noise([p[0] * freq, p[1] * freq, p[2] * freq]);
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / norm
}

fn turbulence(p: [f32; 3], depth: i32) -> f32 {
    // |noise - 0.5| summed: the classic marble/clouds turbulence.
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut sum = 0.0;
    for _ in 0..depth.max(1) {
        sum += amp * (value_noise([p[0] * freq, p[1] * freq, p[2] * freq]) - 0.5).abs() * 2.0;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum
}

// ---- individual textures ----------------------------------------------

fn bri_cont(tex: &Tex, r: &mut TexResult) {
    r.tin = ((r.tin - 0.5) * tex.contrast + tex.bright - 0.5).clamp(0.0, 1.0);
    r.trgba = [r.tin, r.tin, r.tin, r.trgba[3]];
}

fn blend_tex(tex: &Tex, texvec: [f32; 3], r: &mut TexResult) -> i32 {
    // stype: 0 lin, 1 quad, 2 ease, 3 diag, 4 sphere, 5 halo.
    let mut t = match tex.stype {
        1 => { let x = (texvec[0] + 1.0) / 2.0; x * x }
        2 => { let x = ((texvec[0] + 1.0) / 2.0).clamp(0.0, 1.0); smooth(x) }
        3 => ((texvec[0] + texvec[1]) / 2.0 + 1.0) / 2.0,
        4 => 1.0 - (texvec[0].powi(2) + texvec[1].powi(2) + texvec[2].powi(2)).sqrt(),
        5 => 1.0 - (texvec[0].powi(2) + texvec[1].powi(2)).sqrt(),
        _ => (texvec[0] + 1.0) / 2.0,
    };
    t = t.clamp(0.0, 1.0);
    r.set_intensity(t);
    bri_cont(tex, r);
    1
}

fn clouds(tex: &Tex, texvec: [f32; 3], r: &mut TexResult) -> i32 {
    let p = [texvec[0] + 10.0, texvec[1] + 10.0, texvec[2] + 10.0];
    let mut t = fbm(p, tex.noisedepth + 1);
    if tex.noisetype == 1 {
        t = (t - 0.5).abs() * 2.0; // hard noise
    }
    if tex.stype == 1 {
        // Colour clouds: three offset channels.
        let g = fbm([p[0] + 37.0, p[1], p[2]], tex.noisedepth + 1);
        let b = fbm([p[0], p[1] + 37.0, p[2]], tex.noisedepth + 1);
        r.set_rgb([t, g, b]);
    } else {
        r.set_intensity(t);
    }
    bri_cont(tex, r);
    1
}

fn tex_sin(a: f32) -> f32 { (a * std::f32::consts::PI).sin() * 0.5 + 0.5 }
fn tex_saw(a: f32) -> f32 { a.rem_euclid(1.0) }
fn tex_tri(a: f32) -> f32 {
    let f = a.rem_euclid(1.0);
    if f < 0.5 { f * 2.0 } else { 2.0 - f * 2.0 }
}

fn wave(tex: &Tex, a: f32) -> f32 {
    match tex.noisebasis2 {
        1 => tex_saw(a),
        2 => tex_tri(a),
        _ => tex_sin(a),
    }
}

fn wood_int(tex: &Tex, x: f32, y: f32, z: f32) -> f32 {
    // stype: 0 bands, 1 rings; turbulence warps the bands.
    let mut d = match tex.stype {
        1 => (x * x + y * y).sqrt(),
        _ => x,
    };
    if tex.turbulence > 0.0 {
        d += tex.turbulence * 0.1
            * (turbulence([x + 5.0, y + 5.0, z + 5.0], tex.noisedepth + 1) - 0.5);
    }
    wave(tex, d * 4.0)
}

fn wood(tex: &Tex, texvec: [f32; 3], r: &mut TexResult) -> i32 {
    r.set_intensity(wood_int(tex, texvec[0], texvec[1], texvec[2]));
    bri_cont(tex, r);
    1
}

fn marble_int(tex: &Tex, x: f32, y: f32, z: f32) -> f32 {
    // stype selects the band axis mix (soft/sharp/sharper via power).
    let base = match tex.stype {
        1 | 2 => (x + y + z) / 3.0,
        _ => x,
    };
    let warp = tex.turbulence * 0.25
        * turbulence([x + 5.0, y + 5.0, z + 5.0], tex.noisedepth + 1);
    let mut t = wave(tex, (base + warp) * 2.0);
    if tex.stype == 1 { t = t.powf(2.0); }
    if tex.stype == 2 { t = t.powf(4.0); }
    t
}

fn marble(tex: &Tex, texvec: [f32; 3], r: &mut TexResult) -> i32 {
    r.set_intensity(marble_int(tex, texvec[0], texvec[1], texvec[2]));
    bri_cont(tex, r);
    1
}

fn magic(tex: &Tex, texvec: [f32; 3], r: &mut TexResult) -> i32 {
    // Iterated trigonometric mixing, depth-controlled.
    let mut p = texvec;
    for _ in 0..tex.noisedepth.max(1) {
        let (x, y, z) = (p[0], p[1], p[2]);
        p = [
            (x * 2.0 + y).sin() * 0.5 + z * 0.5,
            (y * 2.0 + z).sin() * 0.5 + x * 0.5,
            (z * 2.0 + x).sin() * 0.5 + y * 0.5,
        ];
    }
    let rgb = [p[0] * 0.5 + 0.5, p[1] * 0.5 + 0.5, p[2] * 0.5 + 0.5];
    r.set_rgb([rgb[0].clamp(0.0, 1.0), rgb[1].clamp(0.0, 1.0), rgb[2].clamp(0.0, 1.0)]);
    bri_cont(tex, r);
    1
}

fn stucci(tex: &Tex, texvec: [f32; 3], r: &mut TexResult) -> i32 {
    // Wall-plaster: turbulence sharpened by the stype power.
    let p = [texvec[0] + 10.0, texvec[1] + 10.0, texvec[2] + 10.0];
    let mut t = turbulence(p, tex.noisedepth + 1);
    t = match tex.stype {
        1 => t.powf(0.5),  // plastic
        2 => t.powf(2.0),  // wall in
        _ => t,
    };
    r.set_intensity(t.clamp(0.0, 1.0));
    bri_cont(tex, r);
    1
}

// Musgrave family over the fbm core.
fn musgrave(tex: &Tex, texvec: [f32; 3], r: &mut TexResult) -> i32 {
    let p = [texvec[0] + 10.0, texvec[1] + 10.0, texvec[2] + 10.0];
    let octaves = tex.mg_octaves.max(1.0) as i32;
    let t = match tex.stype {
        1 => { // ridged multifractal
            let n = fbm(p, octaves);
            (1.0 - (n - 0.5).abs() * 2.0).powf(tex.mg_gain.max(0.1))
        }
        2 => { // hybrid multifractal
            (fbm(p, octaves) * tex.mg_offset).clamp(0.0, 1.0)
        }
        3 => { // hetero terrain
            let base = fbm(p, octaves);
            (base + tex.mg_offset * 0.25 * (base - 0.5)).clamp(0.0, 1.0)
        }
        4 => { // distorted noise
            let warp = tex.turbulence * 0.2;
            fbm([p[0] + warp * value_noise(p), p[1], p[2]], octaves)
        }
        _ => fbm(p, octaves), // multifractal / fbm
    };
    r.set_intensity(t.clamp(0.0, 1.0));
    bri_cont(tex, r);
    1
}

fn voronoi(tex: &Tex, texvec: [f32; 3], r: &mut TexResult) -> i32 {
    // Feature-point distances F1..F4 in the 3x3x3 cell neighbourhood.
    let cell = [texvec[0].floor() as i32, texvec[1].floor() as i32,
                texvec[2].floor() as i32];
    let mut dists = [f32::INFINITY; 4];
    let mut nearest_id = 0.0f32;
    for dz in -1..=1 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let c = [cell[0] + dx, cell[1] + dy, cell[2] + dz];
                let point = [
                    c[0] as f32 + hash3(c[0], c[1], c[2]),
                    c[1] as f32 + hash3(c[1], c[2], c[0] + 101),
                    c[2] as f32 + hash3(c[2], c[0], c[1] + 202),
                ];
                let d = match tex.vn_distm {
                    1 => (texvec[0] - point[0]).abs()
                        + (texvec[1] - point[1]).abs()
                        + (texvec[2] - point[2]).abs(), // Manhattan
                    2 => (texvec[0] - point[0]).abs()
                        .max((texvec[1] - point[1]).abs())
                        .max((texvec[2] - point[2]).abs()), // Chebyshev
                    3 => { // Minkowski
                        let e = tex.vn_mexp.max(0.1);
                        ((texvec[0] - point[0]).abs().powf(e)
                            + (texvec[1] - point[1]).abs().powf(e)
                            + (texvec[2] - point[2]).abs().powf(e)).powf(1.0 / e)
                    }
                    _ => ((texvec[0] - point[0]).powi(2)
                        + (texvec[1] - point[1]).powi(2)
                        + (texvec[2] - point[2]).powi(2)).sqrt(),
                };
                if d < dists[0] {
                    nearest_id = hash3(c[0] + 303, c[1], c[2]);
                }
                // Insert into sorted F1..F4.
                let mut carry = d;
                for slot in dists.iter_mut() {
                    if carry < *slot {
                        std::mem::swap(slot, &mut carry);
                    }
                }
            }
        }
    }
    let t = tex.vn_w1 * dists[0] + tex.vn_w2 * dists[1]
        + tex.vn_w3 * dists[2] + tex.vn_w4 * dists[3];
    if tex.vn_coltype == 1 {
        r.set_rgb([nearest_id,
                   hash3((nearest_id * 1000.0) as i32, 7, 13),
                   hash3(7, (nearest_id * 1000.0) as i32, 29)]);
    } else {
        r.set_intensity(t.clamp(0.0, 1.0));
    }
    bri_cont(tex, r);
    1
}

fn texnoise(tex: &Tex, texvec: [f32; 3], r: &mut TexResult) -> i32 {
    // White-noise-ish per-cell random colour, as the legacy noise tex.
    let cx = (texvec[0] * 10.0).floor() as i32;
    let cy = (texvec[1] * 10.0).floor() as i32;
    let cz = (texvec[2] * 10.0).floor() as i32;
    r.set_rgb([hash3(cx, cy, cz), hash3(cy, cz, cx + 55), hash3(cz, cx, cy + 77)]);
    bri_cont(tex, r);
    1
}

// ---- mapping and dispatch ---------------------------------------------

/// Cube-map face selection: returns face index and 2D coords on it.
pub fn cubemap_glob(n: [f32; 3], x: f32, y: f32, z: f32) -> (i32, f32, f32) {
    let (ax, ay, az) = (n[0].abs(), n[1].abs(), n[2].abs());
    if ax >= ay && ax >= az {
        if n[0] > 0.0 { (0, -z / ax, y / ax) } else { (1, z / ax, y / ax) }
    } else if ay >= az {
        if n[1] > 0.0 { (2, x / ay, -z / ay) } else { (3, x / ay, z / ay) }
    } else if n[2] > 0.0 {
        (4, x / az, y / az)
    } else {
        (5, -x / az, y / az)
    }
}

/// 2D mapping modes for flat projection of a 3D texture coordinate.
pub fn do_2d_mapping(mode: i32, texvec: &mut [f32; 3], n: [f32; 3]) {
    match mode {
        1 => { // tube: wrap x around, y is height
            let angle = texvec[1].atan2(texvec[0]);
            texvec[0] = angle / std::f32::consts::PI;
            texvec[1] = texvec[2];
            texvec[2] = 0.0;
        }
        2 => { // sphere
            let len = (texvec[0].powi(2) + texvec[1].powi(2) + texvec[2].powi(2))
                .sqrt().max(1e-6);
            let u = 0.5 + texvec[1].atan2(texvec[0]) / (2.0 * std::f32::consts::PI);
            let v = 0.5 - (texvec[2] / len).asin() / std::f32::consts::PI;
            *texvec = [u * 2.0 - 1.0, v * 2.0 - 1.0, 0.0];
        }
        3 => { // cube via normal
            let (_, a, b) = cubemap_glob(n, texvec[0], texvec[1], texvec[2]);
            *texvec = [a, b, 0.0];
        }
        _ => { texvec[2] = 0.0; } // flat
    }
}

/// `multitex`: evaluate one procedural texture at a coordinate.
pub fn multitex(tex: &Tex, texvec: [f32; 3], r: &mut TexResult) -> i32 {
    match tex.tex_type {
        TEX_BLEND => blend_tex(tex, texvec, r),
        TEX_CLOUDS => clouds(tex, texvec, r),
        TEX_WOOD => wood(tex, texvec, r),
        TEX_MARBLE => marble(tex, texvec, r),
        TEX_MAGIC => magic(tex, texvec, r),
        TEX_STUCCI => stucci(tex, texvec, r),
        TEX_MUSGRAVE => musgrave(tex, texvec, r),
        TEX_VORONOI => voronoi(tex, texvec, r),
        TEX_NOISE => texnoise(tex, texvec, r),
        _ => {
            r.set_intensity(0.0);
            0
        }
    }
}

pub fn multitex_ext(tex: &Tex, texvec: [f32; 3], r: &mut TexResult) -> i32 {
    multitex(tex, texvec, r)
}

/// Thread-safe variant: identical evaluation, no shared state to guard
/// in this conversion (the RNG is a pure hash of the coordinate).
pub fn multitex_ext_safe(tex: &Tex, texvec: [f32; 3], r: &mut TexResult) -> i32 {
    multitex(tex, texvec, r)
}

/// `texture_value_blend`: combine a texture value with the running
/// output under a blend mode and factor.
pub fn texture_value_blend(tex: f32, out: f32, fact: f32, facg: f32, blendtype: i32) -> f32 {
    let blended = match blendtype {
        BLEND_MUL => out * tex,
        BLEND_ADD => out + tex,
        BLEND_SUB => out - tex,
        BLEND_DIV => if tex.abs() > 1e-6 { out / tex } else { out },
        BLEND_DARK => out.min(tex),
        BLEND_LIGHT => out.max(tex),
        BLEND_OVERLAY => {
            if out < 0.5 { 2.0 * out * tex }
            else { 1.0 - 2.0 * (1.0 - out) * (1.0 - tex) }
        }
        BLEND_SCREEN => 1.0 - (1.0 - out) * (1.0 - tex),
        BLEND_DIFF => (out - tex).abs(),
        BLEND_SOFT => (1.0 - 2.0 * tex) * out * out + 2.0 * tex * out,
        BLEND_LIN => out + 2.0 * (tex - 0.5),
        _ => tex, // mix
    };
    let f = (fact * facg).clamp(0.0, 1.0);
    out * (1.0 - f) + blended * f
}

/// `RE_texture_evaluate`: apply mapping, evaluate, report hit.
pub fn re_texture_evaluate(tex: &Tex, texvec: [f32; 3], mapping: i32,
                           normal: [f32; 3], r: &mut TexResult) -> bool {
    let mut v = texvec;
    if mapping != 0 {
        do_2d_mapping(mapping, &mut v, normal);
    }
    multitex(tex, v, r) != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(tex_type: i32, p: [f32; 3]) -> TexResult {
        let tex = Tex { tex_type, ..Tex::default() };
        let mut r = TexResult::default();
        assert_eq!(multitex(&tex, p, &mut r), 1);
        r
    }

    #[test]
    fn all_textures_in_range_and_deterministic() {
        for t in [TEX_BLEND, TEX_CLOUDS, TEX_WOOD, TEX_MARBLE, TEX_MAGIC,
                  TEX_STUCCI, TEX_MUSGRAVE, TEX_VORONOI, TEX_NOISE] {
            for p in [[0.0, 0.0, 0.0], [0.37, -1.2, 2.5], [10.0, 10.0, 10.0]] {
                let a = eval(t, p);
                let b = eval(t, p);
                assert_eq!(a, b, "type {t} not deterministic");
                assert!((0.0..=1.0).contains(&a.tin), "type {t} tin {}", a.tin);
            }
        }
    }

    #[test]
    fn blend_gradient_endpoints() {
        assert!(eval(TEX_BLEND, [-1.0, 0.0, 0.0]).tin < 0.01);
        assert!(eval(TEX_BLEND, [1.0, 0.0, 0.0]).tin > 0.99);
        assert!((eval(TEX_BLEND, [0.0, 0.0, 0.0]).tin - 0.5).abs() < 1e-5);
    }

    #[test]
    fn wave_shapes() {
        assert!((tex_saw(1.25) - 0.25).abs() < 1e-6);
        assert!((tex_tri(0.25) - 0.5).abs() < 1e-6);
        assert!((tex_sin(0.5) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn blend_modes() {
        assert_eq!(texture_value_blend(0.5, 0.5, 1.0, 1.0, BLEND_MUL), 0.25);
        assert_eq!(texture_value_blend(0.5, 0.5, 0.0, 1.0, BLEND_MUL), 0.5);
        assert_eq!(texture_value_blend(0.2, 0.8, 1.0, 1.0, BLEND_DARK), 0.2);
        assert!((texture_value_blend(0.5, 0.5, 1.0, 1.0, BLEND_SCREEN) - 0.75).abs() < 1e-6);
        assert_eq!(texture_value_blend(0.0, 0.5, 1.0, 1.0, BLEND_DIV), 0.5);
    }

    #[test]
    fn cubemap_faces() {
        assert_eq!(cubemap_glob([1.0, 0.0, 0.0], 1.0, 0.0, 0.0).0, 0);
        assert_eq!(cubemap_glob([0.0, 0.0, -1.0], 0.0, 0.0, -1.0).0, 5);
        re_texture_rng_init();
        assert!(texture_rng_ready());
        re_texture_rng_exit();
    }
}
