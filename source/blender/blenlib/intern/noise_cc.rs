//! Rust port of upstream Blender file `source/blender/blenlib/intern/noise.cc`
//! (commit 7d892b4e). Write-only conversion: tests written, not run.
//!
//! Hash, Perlin (1D-4D, fBM and the multifractal family, distorted and
//! colour variants), Voronoi (F1/F2/smooth-F1/distance-to-edge/n-sphere,
//! fractal) and Gabor (2D/3D) noise, following `BLI_noise.hh`.
//! Coordinates are `f32`, `[f32; 2]`, `[f32; 3]`, `[f32; 4]`
//! (upstream `float`/`float2`/`float3`/`float4`); dimension-generic
//! upstream templates become the [`NoiseCoord`] trait.
//!
//! Omissions (hence `written-partial`): the SoA `multi_eval` chunk
//! evaluators (`perlin_*_multi`, `*_chunk`) that exist only to let
//! C++ auto-vectorize; the `*_varray_*` entry points are provided as
//! slice evaluators with identical per-element semantics (including
//! detail/roughness clamping), just without SIMD chunking.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/noise.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 3434;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];

// ---------------------------------------------------------------------
// Jenkins lookup3 hash (`hash_bit_rotate`/`hash_bit_mix`/`hash_bit_final`)

#[inline]
fn hash_bit_rotate(x: u32, k: u32) -> u32 {
    x.rotate_left(k)
}

#[inline]
fn hash_bit_mix(a: &mut u32, b: &mut u32, c: &mut u32) {
    // One lookup3 mix round; wrapping arithmetic matches C++ uint32_t.
    *a = a.wrapping_sub(*c);
    *a ^= hash_bit_rotate(*c, 4);
    *c = c.wrapping_add(*b);
    *b = b.wrapping_sub(*a);
    *b ^= hash_bit_rotate(*a, 6);
    *a = a.wrapping_add(*c);
    *c = c.wrapping_sub(*b);
    *c ^= hash_bit_rotate(*b, 8);
    *b = b.wrapping_add(*a);
    *a = a.wrapping_sub(*c);
    *a ^= hash_bit_rotate(*c, 16);
    *c = c.wrapping_add(*b);
    *b = b.wrapping_sub(*a);
    *b ^= hash_bit_rotate(*a, 19);
    *a = a.wrapping_add(*c);
    *c = c.wrapping_sub(*b);
    *c ^= hash_bit_rotate(*b, 4);
    *b = b.wrapping_add(*a);
}

#[inline]
fn hash_bit_final(a: &mut u32, b: &mut u32, c: &mut u32) {
    *c ^= *b;
    *c = c.wrapping_sub(hash_bit_rotate(*b, 14));
    *a ^= *c;
    *a = a.wrapping_sub(hash_bit_rotate(*c, 11));
    *b ^= *a;
    *b = b.wrapping_sub(hash_bit_rotate(*a, 25));
    *c ^= *b;
    *c = c.wrapping_sub(hash_bit_rotate(*b, 16));
    *a ^= *c;
    *a = a.wrapping_sub(hash_bit_rotate(*c, 4));
    *b ^= *a;
    *b = b.wrapping_sub(hash_bit_rotate(*a, 14));
    *c ^= *b;
    *c = c.wrapping_sub(hash_bit_rotate(*b, 24));
}

/// Upstream `hash(uint32_t)` (1-4 keys selected by arity suffix).
pub fn hash_1(kx: u32) -> u32 {
    let seed = 0xdead_beefu32.wrapping_add((1 << 2) + 13);
    let (mut a, mut b, mut c) = (seed, seed, seed);
    a = a.wrapping_add(kx);
    hash_bit_final(&mut a, &mut b, &mut c);
    c
}
/// Upstream `hash(uint32_t, uint32_t)`.
pub fn hash_2(kx: u32, ky: u32) -> u32 {
    let seed = 0xdead_beefu32.wrapping_add((2 << 2) + 13);
    let (mut a, mut b, mut c) = (seed, seed, seed);
    b = b.wrapping_add(ky);
    a = a.wrapping_add(kx);
    hash_bit_final(&mut a, &mut b, &mut c);
    c
}
/// Upstream `hash(uint32_t, uint32_t, uint32_t)`.
pub fn hash_3(kx: u32, ky: u32, kz: u32) -> u32 {
    let seed = 0xdead_beefu32.wrapping_add((3 << 2) + 13);
    let (mut a, mut b, mut c) = (seed, seed, seed);
    c = c.wrapping_add(kz);
    b = b.wrapping_add(ky);
    a = a.wrapping_add(kx);
    hash_bit_final(&mut a, &mut b, &mut c);
    c
}
/// Upstream `hash(uint32_t, uint32_t, uint32_t, uint32_t)`.
pub fn hash_4(kx: u32, ky: u32, kz: u32, kw: u32) -> u32 {
    let seed = 0xdead_beefu32.wrapping_add((4 << 2) + 13);
    let (mut a, mut b, mut c) = (seed, seed, seed);
    a = a.wrapping_add(kx);
    b = b.wrapping_add(ky);
    c = c.wrapping_add(kz);
    hash_bit_mix(&mut a, &mut b, &mut c);
    a = a.wrapping_add(kw);
    hash_bit_final(&mut a, &mut b, &mut c);
    c
}

/// Upstream `float_as_uint`.
#[inline]
pub fn float_as_uint(f: f32) -> u32 {
    f.to_bits()
}

// PCG hashes (`hash_pcg2d_i`/`hash_pcg3d_i`/`hash_pcg4d_i`), signed
// wrapping arithmetic as upstream's no-signed-overflow-overflow build.
const PCG_MUL: i32 = 1664525;
const PCG_INC: i32 = 1013904223;

fn hash_pcg2d_i(v: [i32; 2]) -> [i32; 2] {
    let mut x = v[0].wrapping_mul(PCG_MUL).wrapping_add(PCG_INC);
    let mut y = v[1].wrapping_mul(PCG_MUL).wrapping_add(PCG_INC);
    x = x.wrapping_add(y.wrapping_mul(PCG_MUL));
    y = y.wrapping_add(x.wrapping_mul(PCG_MUL));
    x ^= x >> 16;
    y ^= y >> 16;
    x = x.wrapping_add(y.wrapping_mul(PCG_MUL));
    y = y.wrapping_add(x.wrapping_mul(PCG_MUL));
    [x, y]
}
fn hash_pcg3d_i(v: [i32; 3]) -> [i32; 3] {
    let mut x = v[0].wrapping_mul(PCG_MUL).wrapping_add(PCG_INC);
    let mut y = v[1].wrapping_mul(PCG_MUL).wrapping_add(PCG_INC);
    let mut z = v[2].wrapping_mul(PCG_MUL).wrapping_add(PCG_INC);
    x = x.wrapping_add(y.wrapping_mul(z));
    y = y.wrapping_add(z.wrapping_mul(x));
    z = z.wrapping_add(x.wrapping_mul(y));
    x ^= x >> 16;
    y ^= y >> 16;
    z ^= z >> 16;
    x = x.wrapping_add(y.wrapping_mul(z));
    y = y.wrapping_add(z.wrapping_mul(x));
    z = z.wrapping_add(x.wrapping_mul(y));
    [x, y, z]
}
fn hash_pcg4d_i(v: [i32; 4]) -> [i32; 4] {
    let mut x = v[0].wrapping_mul(PCG_MUL).wrapping_add(PCG_INC);
    let mut y = v[1].wrapping_mul(PCG_MUL).wrapping_add(PCG_INC);
    let mut z = v[2].wrapping_mul(PCG_MUL).wrapping_add(PCG_INC);
    let mut w = v[3].wrapping_mul(PCG_MUL).wrapping_add(PCG_INC);
    x = x.wrapping_add(y.wrapping_mul(w));
    y = y.wrapping_add(z.wrapping_mul(x));
    z = z.wrapping_add(x.wrapping_mul(y));
    w = w.wrapping_add(y.wrapping_mul(z));
    x ^= x >> 16;
    y ^= y >> 16;
    z ^= z >> 16;
    w ^= w >> 16;
    x = x.wrapping_add(y.wrapping_mul(w));
    y = y.wrapping_add(z.wrapping_mul(x));
    z = z.wrapping_add(x.wrapping_mul(y));
    w = w.wrapping_add(y.wrapping_mul(z));
    [x, y, z, w]
}

/// Upstream `hash_float` overloads.
pub fn hash_float_1(kx: f32) -> u32 {
    hash_1(float_as_uint(kx))
}
pub fn hash_float_2(k: Float2) -> u32 {
    hash_2(float_as_uint(k[0]), float_as_uint(k[1]))
}
pub fn hash_float_3(k: Float3) -> u32 {
    hash_3(float_as_uint(k[0]), float_as_uint(k[1]), float_as_uint(k[2]))
}
pub fn hash_float_4(k: Float4) -> u32 {
    hash_4(
        float_as_uint(k[0]),
        float_as_uint(k[1]),
        float_as_uint(k[2]),
        float_as_uint(k[3]),
    )
}
/// Upstream `hash_float(const float4x4 &)`; columns as in upstream.
pub fn hash_float_4x4(k: [Float4; 4]) -> u32 {
    hash_4(
        hash_float_4(k[0]),
        hash_float_4(k[1]),
        hash_float_4(k[2]),
        hash_float_4(k[3]),
    )
}

#[inline]
fn uint_to_float_01(k: u32) -> f32 {
    k as f32 / u32::MAX as f32
}

/// Upstream `hash_to_float` overloads, result in `[0, 1]`.
pub fn hash_to_float_1(kx: u32) -> f32 {
    uint_to_float_01(hash_1(kx))
}
pub fn hash_to_float_2(kx: u32, ky: u32) -> f32 {
    uint_to_float_01(hash_2(kx, ky))
}
pub fn hash_to_float_3(kx: u32, ky: u32, kz: u32) -> f32 {
    uint_to_float_01(hash_3(kx, ky, kz))
}
pub fn hash_to_float_4(kx: u32, ky: u32, kz: u32, kw: u32) -> f32 {
    uint_to_float_01(hash_4(kx, ky, kz, kw))
}

/// Upstream `hash_float_to_float` overloads, result in `[0, 1]`.
pub fn hash_float_to_float_1(k: f32) -> f32 {
    uint_to_float_01(hash_float_1(k))
}
pub fn hash_float_to_float_2(k: Float2) -> f32 {
    uint_to_float_01(hash_float_2(k))
}
pub fn hash_float_to_float_3(k: Float3) -> f32 {
    uint_to_float_01(hash_float_3(k))
}
pub fn hash_float_to_float_4(k: Float4) -> f32 {
    uint_to_float_01(hash_float_4(k))
}

/// Upstream `hash_float_to_float2` overloads.
pub fn hash_float2_to_float2(k: Float2) -> Float2 {
    [
        hash_float_to_float_2(k),
        hash_float_to_float_3([k[0], k[1], 1.0]),
    ]
}
pub fn hash_float3_to_float2(k: Float3) -> Float2 {
    [
        hash_float_to_float_3(k),
        hash_float_to_float_3([k[2], k[0], k[1]]),
    ]
}
pub fn hash_float4_to_float2(k: Float4) -> Float2 {
    [
        hash_float_to_float_4(k),
        hash_float_to_float_4([k[2], k[0], k[3], k[1]]),
    ]
}
/// Upstream `hash_float_to_float3` overloads.
pub fn hash_float1_to_float3(k: f32) -> Float3 {
    [
        hash_float_to_float_1(k),
        hash_float_to_float_2([k, 1.0]),
        hash_float_to_float_2([k, 2.0]),
    ]
}
pub fn hash_float2_to_float3(k: Float2) -> Float3 {
    [
        hash_float_to_float_2(k),
        hash_float_to_float_3([k[0], k[1], 1.0]),
        hash_float_to_float_3([k[0], k[1], 2.0]),
    ]
}
pub fn hash_float3_to_float3(k: Float3) -> Float3 {
    [
        hash_float_to_float_3(k),
        hash_float_to_float_4([k[0], k[1], k[2], 1.0]),
        hash_float_to_float_4([k[0], k[1], k[2], 2.0]),
    ]
}
pub fn hash_float4_to_float3(k: Float4) -> Float3 {
    [
        hash_float_to_float_4(k),
        hash_float_to_float_4([k[2], k[0], k[3], k[1]]),
        hash_float_to_float_4([k[3], k[2], k[1], k[0]]),
    ]
}
/// Upstream `hash_float_to_float4`.
pub fn hash_float_to_float4(k: Float4) -> Float4 {
    [
        hash_float_to_float_4(k),
        hash_float_to_float_4([k[3], k[0], k[1], k[2]]),
        hash_float_to_float_4([k[2], k[3], k[0], k[1]]),
        hash_float_to_float_4([k[1], k[2], k[3], k[0]]),
    ]
}

#[inline]
fn int_to_float_01(k: i32) -> f32 {
    (k & 0x7fff_ffff) as f32 * (1.0 / 0x7fff_ffffu32 as f32)
}
fn hash_int2_to_float2(k: [i32; 2]) -> Float2 {
    let h = hash_pcg2d_i(k);
    [int_to_float_01(h[0]), int_to_float_01(h[1])]
}
fn hash_int3_to_float3(k: [i32; 3]) -> Float3 {
    let h = hash_pcg3d_i(k);
    [
        int_to_float_01(h[0]),
        int_to_float_01(h[1]),
        int_to_float_01(h[2]),
    ]
}
fn hash_int4_to_float4(k: [i32; 4]) -> Float4 {
    let h = hash_pcg4d_i(k);
    [
        int_to_float_01(h[0]),
        int_to_float_01(h[1]),
        int_to_float_01(h[2]),
        int_to_float_01(h[3]),
    ]
}
fn hash_int2_to_float3(k: [i32; 2]) -> Float3 {
    hash_int3_to_float3([k[0], k[1], 0])
}
fn hash_int4_to_float3(k: [i32; 4]) -> Float3 {
    let h = hash_int4_to_float4(k);
    [h[0], h[1], h[2]]
}

// ---------------------------------------------------------------------
// Coordinate abstraction for upstream's dimension templates.

/// A noise coordinate: `f32` (1D) or `[f32; N]` for N = 2, 3, 4.
pub trait NoiseCoord: Copy {
    const DIM: usize;
    fn comps(self) -> [f32; 4];
    fn from_comps(c: [f32; 4]) -> Self;
    fn add(self, other: Self) -> Self {
        let (a, b) = (self.comps(), other.comps());
        Self::from_comps([a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]])
    }
    fn scale(self, s: f32) -> Self {
        let a = self.comps();
        Self::from_comps([a[0] * s, a[1] * s, a[2] * s, a[3] * s])
    }
    /// Upstream `random_*_offset(seed)`: components in `[100, 200]`.
    fn random_offset(seed: f32) -> Self;
    /// Signed Perlin at this coordinate (`perlin_signed` overload).
    fn perlin_signed(self) -> f32;
    /// Perlin distortion vector (`perlin_distortion` overload).
    fn perlin_distortion(self, strength: f32) -> Self;
}

macro_rules! impl_coord {
    ($ty:ty, $dim:expr, $signed:ident, $distort:ident, $offset:ident) => {
        impl NoiseCoord for $ty {
            const DIM: usize = $dim;
            fn comps(self) -> [f32; 4] {
                let mut c = [0.0; 4];
                c[..$dim].copy_from_slice(&self[..$dim]);
                c
            }
            fn from_comps(c: [f32; 4]) -> Self {
                let mut v: $ty = Default::default();
                v[..$dim].copy_from_slice(&c[..$dim]);
                v
            }
            fn random_offset(seed: f32) -> Self {
                $offset(seed)
            }
            fn perlin_signed(self) -> f32 {
                $signed(self)
            }
            fn perlin_distortion(self, strength: f32) -> Self {
                $distort(self, strength)
            }
        }
    };
}
impl NoiseCoord for f32 {
    const DIM: usize = 1;
    fn comps(self) -> [f32; 4] {
        [self, 0.0, 0.0, 0.0]
    }
    fn from_comps(c: [f32; 4]) -> Self {
        c[0]
    }
    fn random_offset(seed: f32) -> Self {
        random_float_offset(seed)
    }
    fn perlin_signed(self) -> f32 {
        perlin_signed_1d(self)
    }
    fn perlin_distortion(self, strength: f32) -> Self {
        perlin_distortion_1d(self, strength)
    }
}
impl_coord!(Float2, 2, perlin_signed_2d, perlin_distortion_2d, random_float2_offset);
impl_coord!(Float3, 3, perlin_signed_3d, perlin_distortion_3d, random_float3_offset);
impl_coord!(Float4, 4, perlin_signed_4d, perlin_distortion_4d, random_float4_offset);

// ---------------------------------------------------------------------
// Perlin noise (`mix`/`fade`/`noise_grad`/`perlin_noise`)

#[inline]
fn mix(a: f32, b: f32, x: f32) -> f32 {
    (1.0 - x) * a + x * b
}
fn mix2(v: [f32; 4], x: f32, y: f32) -> f32 {
    mix(mix(v[0], v[1], x), mix(v[2], v[3], x), y)
}
fn mix3(v: [f32; 8], x: f32, y: f32, z: f32) -> f32 {
    mix(
        mix2([v[0], v[1], v[2], v[3]], x, y),
        mix2([v[4], v[5], v[6], v[7]], x, y),
        z,
    )
}
#[inline]
fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}
#[inline]
fn negate_if(value: f32, condition: u32) -> f32 {
    f32::from_bits(value.to_bits() ^ (u32::from(condition != 0) << 31))
}
#[inline]
fn select_float(condition: bool, t: f32, f: f32) -> f32 {
    if condition { t } else { f }
}
fn noise_grad_1d(hash: u32, x: f32) -> f32 {
    let h = hash & 15;
    let g = (1 + (h & 7)) as f32;
    negate_if(g, h & 8) * x
}
fn noise_grad_2d(hash: u32, x: f32, y: f32) -> f32 {
    let h = hash & 7;
    let u = select_float(h < 4, x, y);
    let v = 2.0 * select_float(h < 4, y, x);
    negate_if(u, h & 1) + negate_if(v, h & 2)
}
fn noise_grad_3d(hash: u32, x: f32, y: f32, z: f32) -> f32 {
    let h = hash & 15;
    let u = select_float(h < 8, x, y);
    let vt = select_float((h & 13) == 12, x, z);
    let v = select_float(h < 4, y, vt);
    negate_if(u, h & 1) + negate_if(v, h & 2)
}
fn noise_grad_4d(hash: u32, x: f32, y: f32, z: f32, w: f32) -> f32 {
    let h = hash & 31;
    let u = select_float(h < 24, x, y);
    let v = select_float(h < 16, y, z);
    let s = select_float(h < 8, z, w);
    negate_if(u, h & 1) + negate_if(v, h & 2) + negate_if(s, h & 4)
}
#[inline]
fn floor_fraction(x: f32) -> (f32, i32) {
    // Upstream `floor_to_int`/`floor_fraction`.
    let i = x as i32;
    let i = i - i32::from(x < i as f32);
    (x - i as f32, i)
}

fn perlin_noise_1d(position: f32) -> f32 {
    let (fx, x) = floor_fraction(position);
    mix(
        noise_grad_1d(hash_1(x as u32), fx),
        noise_grad_1d(hash_1(x.wrapping_add(1) as u32), fx - 1.0),
        fade(fx),
    )
}
fn perlin_noise_2d(p: Float2) -> f32 {
    let (fx, x) = floor_fraction(p[0]);
    let (fy, y) = floor_fraction(p[1]);
    let mut v = [0.0; 4];
    for (i, (dx, dy)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
        v[i] = noise_grad_2d(
            hash_2(x.wrapping_add(dx) as u32, y.wrapping_add(dy) as u32),
            fx - dx as f32,
            fy - dy as f32,
        );
    }
    mix2(v, fade(fx), fade(fy))
}
fn perlin_noise_3d(p: Float3) -> f32 {
    let (fx, x) = floor_fraction(p[0]);
    let (fy, y) = floor_fraction(p[1]);
    let (fz, z) = floor_fraction(p[2]);
    let mut v = [0.0; 8];
    for i in 0..8 {
        let (dx, dy, dz) = ((i & 1) as i32, ((i >> 1) & 1) as i32, ((i >> 2) & 1) as i32);
        v[i] = noise_grad_3d(
            hash_3(
                x.wrapping_add(dx) as u32,
                y.wrapping_add(dy) as u32,
                z.wrapping_add(dz) as u32,
            ),
            fx - dx as f32,
            fy - dy as f32,
            fz - dz as f32,
        );
    }
    mix3(v, fade(fx), fade(fy), fade(fz))
}
fn perlin_noise_4d(p: Float4) -> f32 {
    let (fx, x) = floor_fraction(p[0]);
    let (fy, y) = floor_fraction(p[1]);
    let (fz, z) = floor_fraction(p[2]);
    let (fw, w) = floor_fraction(p[3]);
    let mut lo = [0.0; 8];
    let mut hi = [0.0; 8];
    for i in 0..16 {
        let d = [
            (i & 1) as i32,
            ((i >> 1) & 1) as i32,
            ((i >> 2) & 1) as i32,
            ((i >> 3) & 1) as i32,
        ];
        let g = noise_grad_4d(
            hash_4(
                x.wrapping_add(d[0]) as u32,
                y.wrapping_add(d[1]) as u32,
                z.wrapping_add(d[2]) as u32,
                w.wrapping_add(d[3]) as u32,
            ),
            fx - d[0] as f32,
            fy - d[1] as f32,
            fz - d[2] as f32,
            fw - d[3] as f32,
        );
        if i < 8 {
            lo[i] = g;
        } else {
            hi[i - 8] = g;
        }
    }
    mix(
        mix3(lo, fade(fx), fade(fy), fade(fz)),
        mix3(hi, fade(fx), fade(fy), fade(fz)),
        fade(fw),
    )
}

/// Upstream `precision_correction`: wrap every 100000 per axis.
fn precision_correction(x: f32) -> f32 {
    let correction = if x.abs() >= 1_000_000.0 { 0.5 } else { 0.0 };
    // math::mod: floored modulo.
    x.rem_euclid(100_000.0) + correction
}
fn precision_correction_n<const N: usize>(p: [f32; N]) -> [f32; N] {
    let mut r = p;
    for v in &mut r {
        *v = precision_correction(*v);
    }
    r
}

/// Upstream `PERLIN_SCALE<DIM>` experimental range remaps.
pub const PERLIN_SCALE_1D: f32 = 0.2500;
pub const PERLIN_SCALE_2D: f32 = 0.6616;
pub const PERLIN_SCALE_3D: f32 = 0.9820;
pub const PERLIN_SCALE_4D: f32 = 0.8344;

/// Upstream `perlin_signed` overloads, range about `[-1, 1]`.
pub fn perlin_signed_1d(position: f32) -> f32 {
    perlin_noise_1d(precision_correction(position)) * PERLIN_SCALE_1D
}
pub fn perlin_signed_2d(position: Float2) -> f32 {
    perlin_noise_2d(precision_correction_n(position)) * PERLIN_SCALE_2D
}
pub fn perlin_signed_3d(position: Float3) -> f32 {
    perlin_noise_3d(precision_correction_n(position)) * PERLIN_SCALE_3D
}
pub fn perlin_signed_4d(position: Float4) -> f32 {
    perlin_noise_4d(precision_correction_n(position)) * PERLIN_SCALE_4D
}
/// Upstream `perlin` overloads, range about `[0, 1]`.
pub fn perlin_1d(position: f32) -> f32 {
    perlin_signed_1d(position) / 2.0 + 0.5
}
pub fn perlin_2d(position: Float2) -> f32 {
    perlin_signed_2d(position) / 2.0 + 0.5
}
pub fn perlin_3d(position: Float3) -> f32 {
    perlin_signed_3d(position) / 2.0 + 0.5
}
pub fn perlin_4d(position: Float4) -> f32 {
    perlin_signed_4d(position) / 2.0 + 0.5
}

// Fractal Perlin family (upstream templates over coordinate type).

/// Upstream `perlin_fbm`.
pub fn perlin_fbm<T: NoiseCoord>(p: T, detail: f32, roughness: f32, lacunarity: f32, normalize: bool) -> f32 {
    let (mut fscale, mut amp, mut maxamp, mut sum) = (1.0f32, 1.0f32, 0.0f32, 0.0f32);
    for _ in 0..=(detail as i32) {
        sum += p.scale(fscale).perlin_signed() * amp;
        maxamp += amp;
        amp *= roughness;
        fscale *= lacunarity;
    }
    let rmd = detail - detail.floor();
    if rmd != 0.0 {
        let sum2 = sum + p.scale(fscale).perlin_signed() * amp;
        if normalize {
            mix(0.5 * sum / maxamp + 0.5, 0.5 * sum2 / (maxamp + amp) + 0.5, rmd)
        } else {
            mix(sum, sum2, rmd)
        }
    } else if normalize {
        0.5 * sum / maxamp + 0.5
    } else {
        sum
    }
}
/// Upstream `perlin_multi_fractal`.
pub fn perlin_multi_fractal<T: NoiseCoord>(mut p: T, detail: f32, roughness: f32, lacunarity: f32) -> f32 {
    let (mut value, mut pwr) = (1.0f32, 1.0f32);
    for _ in 0..=(detail as i32) {
        value *= pwr * p.perlin_signed() + 1.0;
        pwr *= roughness;
        p = p.scale(lacunarity);
    }
    let rmd = detail - detail.floor();
    if rmd != 0.0 {
        value *= rmd * pwr * p.perlin_signed() + 1.0;
    }
    value
}
/// Upstream `perlin_hetero_terrain`.
pub fn perlin_hetero_terrain<T: NoiseCoord>(mut p: T, detail: f32, roughness: f32, lacunarity: f32, offset: f32) -> f32 {
    let mut pwr = roughness;
    let mut value = offset + p.perlin_signed();
    p = p.scale(lacunarity);
    for _ in 1..=(detail as i32) {
        value += (p.perlin_signed() + offset) * pwr * value;
        pwr *= roughness;
        p = p.scale(lacunarity);
    }
    let rmd = detail - detail.floor();
    if rmd != 0.0 {
        value += rmd * (p.perlin_signed() + offset) * pwr * value;
    }
    value
}
/// Upstream `perlin_hybrid_multi_fractal`.
pub fn perlin_hybrid_multi_fractal<T: NoiseCoord>(mut p: T, detail: f32, roughness: f32, lacunarity: f32, offset: f32, gain: f32) -> f32 {
    let (mut pwr, mut value, mut weight) = (1.0f32, 0.0f32, 1.0f32);
    let mut i = 0;
    while weight > 0.001 && i <= detail as i32 {
        weight = weight.min(1.0);
        let signal = (p.perlin_signed() + offset) * pwr;
        pwr *= roughness;
        value += weight * signal;
        weight *= gain * signal;
        p = p.scale(lacunarity);
        i += 1;
    }
    let rmd = detail - detail.floor();
    if rmd != 0.0 && weight > 0.001 {
        weight = weight.min(1.0);
        value += rmd * weight * (p.perlin_signed() + offset) * pwr;
    }
    value
}
/// Upstream `perlin_ridged_multi_fractal`.
pub fn perlin_ridged_multi_fractal<T: NoiseCoord>(mut p: T, detail: f32, roughness: f32, lacunarity: f32, offset: f32, gain: f32) -> f32 {
    let mut pwr = roughness;
    let mut signal = offset - p.perlin_signed().abs();
    signal *= signal;
    let mut value = signal;
    for _ in 1..=(detail as i32) {
        p = p.scale(lacunarity);
        let weight = (signal * gain).clamp(0.0, 1.0);
        signal = offset - p.perlin_signed().abs();
        signal *= signal * weight;
        value += signal * pwr;
        pwr *= roughness;
    }
    value
}

/// Upstream `NOISE_SHD_PERLIN_*` type tags for [`perlin_select`].
pub const NOISE_SHD_PERLIN_MULTIFRACTAL: i32 = 0;
pub const NOISE_SHD_PERLIN_FBM: i32 = 1;
pub const NOISE_SHD_PERLIN_HYBRID_MULTIFRACTAL: i32 = 2;
pub const NOISE_SHD_PERLIN_RIDGED_MULTIFRACTAL: i32 = 3;
pub const NOISE_SHD_PERLIN_HETERO_TERRAIN: i32 = 4;

/// Upstream `perlin_select`.
#[allow(clippy::too_many_arguments)]
pub fn perlin_select<T: NoiseCoord>(p: T, detail: f32, roughness: f32, lacunarity: f32, offset: f32, gain: f32, ty: i32, normalize: bool) -> f32 {
    match ty {
        NOISE_SHD_PERLIN_MULTIFRACTAL => perlin_multi_fractal(p, detail, roughness, lacunarity),
        NOISE_SHD_PERLIN_FBM => perlin_fbm(p, detail, roughness, lacunarity, normalize),
        NOISE_SHD_PERLIN_HYBRID_MULTIFRACTAL => {
            perlin_hybrid_multi_fractal(p, detail, roughness, lacunarity, offset, gain)
        }
        NOISE_SHD_PERLIN_RIDGED_MULTIFRACTAL => {
            perlin_ridged_multi_fractal(p, detail, roughness, lacunarity, offset, gain)
        }
        NOISE_SHD_PERLIN_HETERO_TERRAIN => {
            perlin_hetero_terrain(p, detail, roughness, lacunarity, offset)
        }
        _ => 0.0,
    }
}

fn random_float_offset(seed: f32) -> f32 {
    100.0 + hash_float_to_float_1(seed) * 100.0
}
fn random_float2_offset(seed: f32) -> Float2 {
    [
        100.0 + hash_float_to_float_2([seed, 0.0]) * 100.0,
        100.0 + hash_float_to_float_2([seed, 1.0]) * 100.0,
    ]
}
fn random_float3_offset(seed: f32) -> Float3 {
    [
        100.0 + hash_float_to_float_2([seed, 0.0]) * 100.0,
        100.0 + hash_float_to_float_2([seed, 1.0]) * 100.0,
        100.0 + hash_float_to_float_2([seed, 2.0]) * 100.0,
    ]
}
fn random_float4_offset(seed: f32) -> Float4 {
    [
        100.0 + hash_float_to_float_2([seed, 0.0]) * 100.0,
        100.0 + hash_float_to_float_2([seed, 1.0]) * 100.0,
        100.0 + hash_float_to_float_2([seed, 2.0]) * 100.0,
        100.0 + hash_float_to_float_2([seed, 3.0]) * 100.0,
    ]
}

fn perlin_distortion_1d(position: f32, strength: f32) -> f32 {
    perlin_signed_1d(position + random_float_offset(0.0)) * strength
}
fn perlin_distortion_2d(p: Float2, strength: f32) -> Float2 {
    [
        perlin_signed_2d([p[0] + random_float2_offset(0.0)[0], p[1] + random_float2_offset(0.0)[1]]) * strength,
        perlin_signed_2d([p[0] + random_float2_offset(1.0)[0], p[1] + random_float2_offset(1.0)[1]]) * strength,
    ]
}
fn perlin_distortion_3d(p: Float3, strength: f32) -> Float3 {
    let mut r = [0.0; 3];
    for (i, v) in r.iter_mut().enumerate() {
        let o = random_float3_offset(i as f32);
        *v = perlin_signed_3d([p[0] + o[0], p[1] + o[1], p[2] + o[2]]) * strength;
    }
    r
}
fn perlin_distortion_4d(p: Float4, strength: f32) -> Float4 {
    let mut r = [0.0; 4];
    for (i, v) in r.iter_mut().enumerate() {
        let o = random_float4_offset(i as f32);
        *v = perlin_signed_4d([p[0] + o[0], p[1] + o[1], p[2] + o[2], p[3] + o[3]]) * strength;
    }
    r
}

/// Upstream `perlin_fractal_distorted`.
#[allow(clippy::too_many_arguments)]
pub fn perlin_fractal_distorted<T: NoiseCoord>(position: T, detail: f32, roughness: f32, lacunarity: f32, offset: f32, gain: f32, distortion: f32, ty: i32, normalize: bool) -> f32 {
    let p = position.add(position.perlin_distortion(distortion));
    perlin_select(p, detail, roughness, lacunarity, offset, gain, ty, normalize)
}

/// Upstream `perlin_float3_fractal_distorted` overloads; the arbitrary
/// per-dimension seed offsets match upstream for shading compatibility.
#[allow(clippy::too_many_arguments)]
pub fn perlin_float3_fractal_distorted<T: NoiseCoord>(position: T, detail: f32, roughness: f32, lacunarity: f32, offset: f32, gain: f32, distortion: f32, ty: i32, normalize: bool) -> Float3 {
    let p = position.add(position.perlin_distortion(distortion));
    // Seed bases per dimension upstream: 1D uses 1,2; 2D 2,3; 3D 3,4; 4D 4,5.
    let base = T::DIM as f32;
    [
        perlin_select(p, detail, roughness, lacunarity, offset, gain, ty, normalize),
        perlin_select(p.add(T::random_offset(base)), detail, roughness, lacunarity, offset, gain, ty, normalize),
        perlin_select(p.add(T::random_offset(base + 1.0)), detail, roughness, lacunarity, offset, gain, ty, normalize),
    ]
}

// ---------------------------------------------------------------------
// Voronoi noise

/// Upstream `NOISE_SHD_VORONOI_*` metric tags.
pub const NOISE_SHD_VORONOI_EUCLIDEAN: i32 = 0;
pub const NOISE_SHD_VORONOI_MANHATTAN: i32 = 1;
pub const NOISE_SHD_VORONOI_CHEBYCHEV: i32 = 2;
pub const NOISE_SHD_VORONOI_MINKOWSKI: i32 = 3;
/// Upstream `NOISE_SHD_VORONOI_*` feature tags.
pub const NOISE_SHD_VORONOI_F1: i32 = 0;
pub const NOISE_SHD_VORONOI_F2: i32 = 1;
pub const NOISE_SHD_VORONOI_SMOOTH_F1: i32 = 2;
pub const NOISE_SHD_VORONOI_DISTANCE_TO_EDGE: i32 = 3;
pub const NOISE_SHD_VORONOI_N_SPHERE_RADIUS: i32 = 4;

/// Upstream `VoronoiParams`.
#[derive(Clone, Copy, Debug)]
pub struct VoronoiParams {
    pub scale: f32,
    pub detail: f32,
    pub roughness: f32,
    pub lacunarity: f32,
    pub smoothness: f32,
    pub exponent: f32,
    pub randomness: f32,
    pub max_distance: f32,
    pub normalize: bool,
    pub feature: i32,
    pub metric: i32,
}
/// Upstream `VoronoiOutput`.
#[derive(Clone, Copy, Debug, Default)]
pub struct VoronoiOutput {
    pub distance: f32,
    pub color: Float3,
    pub position: Float4,
}

fn voronoi_distance_dim(a: [f32; 4], b: [f32; 4], dim: usize, params: &VoronoiParams) -> f32 {
    let d: Vec<f32> = (0..dim).map(|i| (a[i] - b[i]).abs()).collect();
    match params.metric {
        NOISE_SHD_VORONOI_EUCLIDEAN => d.iter().map(|v| v * v).sum::<f32>().sqrt(),
        NOISE_SHD_VORONOI_MANHATTAN => d.iter().sum(),
        NOISE_SHD_VORONOI_CHEBYCHEV => d.into_iter().fold(0.0, f32::max),
        NOISE_SHD_VORONOI_MINKOWSKI => {
            d.iter().map(|v| v.powf(params.exponent)).sum::<f32>().powf(1.0 / params.exponent)
        }
        _ => 0.0,
    }
}
/// Upstream `voronoi_distance` overloads.
pub fn voronoi_distance_1d(a: f32, b: f32) -> f32 {
    (b - a).abs()
}
pub fn voronoi_distance_2d(a: Float2, b: Float2, params: &VoronoiParams) -> f32 {
    voronoi_distance_dim([a[0], a[1], 0.0, 0.0], [b[0], b[1], 0.0, 0.0], 2, params)
}
pub fn voronoi_distance_3d(a: Float3, b: Float3, params: &VoronoiParams) -> f32 {
    voronoi_distance_dim([a[0], a[1], a[2], 0.0], [b[0], b[1], b[2], 0.0], 3, params)
}
pub fn voronoi_distance_4d(a: Float4, b: Float4, params: &VoronoiParams) -> f32 {
    voronoi_distance_dim(a, b, 4, params)
}
fn voronoi_distance_bound(a: [f32; 4], b: [f32; 4], dim: usize, params: &VoronoiParams) -> f32 {
    if params.metric == NOISE_SHD_VORONOI_EUCLIDEAN {
        (0..dim).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum()
    } else {
        voronoi_distance_dim(a, b, dim, params)
    }
}

/// Feature point (in `[0,1)^dim`) and colour of an integer cell.
/// 1D upstream hashes the float cell; 2D+ use the PCG integer hashes.
fn voronoi_cell_point(dim: usize, cell: [i32; 4]) -> ([f32; 4], Float3) {
    match dim {
        1 => (
            [hash_float_to_float_1(cell[0] as f32), 0.0, 0.0, 0.0],
            hash_float1_to_float3(cell[0] as f32),
        ),
        2 => {
            let p = hash_int2_to_float2([cell[0], cell[1]]);
            ([p[0], p[1], 0.0, 0.0], hash_int2_to_float3([cell[0], cell[1]]))
        }
        3 => {
            let p = hash_int3_to_float3([cell[0], cell[1], cell[2]]);
            ([p[0], p[1], p[2], 0.0], p)
        }
        _ => (hash_int4_to_float4(cell), hash_int4_to_float3(cell)),
    }
}

/// All cell offsets in `[-r, r]^dim`, outermost axis slowest (upstream
/// loop order: w, z, y, x nesting, x innermost).
fn cell_offsets(dim: usize, r: i32) -> Vec<[i32; 4]> {
    let mut out = vec![[0; 4]];
    for axis in (0..dim).rev() {
        let mut next = Vec::new();
        for o in -r..=r {
            for base in &out {
                let mut v = *base;
                v[axis] = o;
                next.push(v);
            }
        }
        out = next;
    }
    out
}

struct VoronoiFrame {
    cell: [i32; 4],
    cell_f: [f32; 4],
    local: [f32; 4],
}
fn voronoi_frame(dim: usize, coord: [f32; 4]) -> VoronoiFrame {
    let mut f = VoronoiFrame { cell: [0; 4], cell_f: [0.0; 4], local: [0.0; 4] };
    for i in 0..dim {
        f.cell_f[i] = coord[i].floor();
        f.cell[i] = f.cell_f[i] as i32;
        f.local[i] = coord[i] - f.cell_f[i];
    }
    f
}
/// Point position of neighbour cell `off`, relative to the local cell.
fn voronoi_point(dim: usize, frame: &VoronoiFrame, off: [i32; 4], randomness: f32) -> ([f32; 4], Float3, [i32; 4]) {
    let cell = [
        frame.cell[0] + off[0],
        frame.cell[1] + off[1],
        frame.cell[2] + off[2],
        frame.cell[3] + off[3],
    ];
    let (hash_p, color) = voronoi_cell_point(dim, cell);
    let mut p = [0.0; 4];
    for i in 0..dim {
        p[i] = off[i] as f32 + hash_p[i] * randomness;
    }
    (p, color, cell)
}
/// Upstream `voronoi_position` packing into a `float4`.
fn voronoi_position(dim: usize, p: [f32; 4]) -> Float4 {
    match dim {
        1 => [0.0, 0.0, 0.0, p[0]],
        2 => [p[0], p[1], 0.0, 0.0],
        3 => [p[0], p[1], p[2], 0.0],
        _ => p,
    }
}
fn add4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn voronoi_f1_dim(params: &VoronoiParams, dim: usize, coord: [f32; 4]) -> VoronoiOutput {
    let frame = voronoi_frame(dim, coord);
    let (mut best, mut target, mut color) = (f32::MAX, [0.0; 4], [0.0; 3]);
    for off in cell_offsets(dim, 1) {
        let (p, c, _) = voronoi_point(dim, &frame, off, params.randomness);
        let d = if dim == 1 {
            voronoi_distance_1d(p[0], frame.local[0])
        } else {
            voronoi_distance_bound(p, frame.local, dim, params)
        };
        if d < best {
            best = d;
            target = p;
            color = c;
        }
    }
    VoronoiOutput {
        distance: if dim == 1 {
            best
        } else {
            voronoi_distance_dim(target, frame.local, dim, params)
        },
        color,
        position: voronoi_position(dim, add4(target, frame.cell_f)),
    }
}
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn voronoi_smooth_f1_dim(params: &VoronoiParams, dim: usize, coord: [f32; 4], calc_color: bool) -> VoronoiOutput {
    let frame = voronoi_frame(dim, coord);
    let (mut dist, mut pos, mut color) = (0.0f32, [0.0; 4], [0.0; 3]);
    let mut h = -1.0f32;
    for off in cell_offsets(dim, 2) {
        let (p, c, _) = voronoi_point(dim, &frame, off, params.randomness);
        let d = if dim == 1 {
            voronoi_distance_1d(p[0], frame.local[0])
        } else {
            voronoi_distance_dim(p, frame.local, dim, params)
        };
        h = if h == -1.0 {
            1.0
        } else {
            smoothstep(0.0, 1.0, 0.5 + 0.5 * (dist - d) / params.smoothness)
        };
        let mut correction = params.smoothness * h * (1.0 - h);
        dist = mix(dist, d, h) - correction;
        correction /= 1.0 + 3.0 * params.smoothness;
        if calc_color {
            for i in 0..3 {
                color[i] = mix(color[i], c[i], h) - correction;
            }
        }
        for i in 0..dim {
            pos[i] = mix(pos[i], p[i], h) - correction;
        }
    }
    VoronoiOutput {
        distance: dist,
        color,
        position: voronoi_position(dim, add4(frame.cell_f, pos)),
    }
}
fn voronoi_f2_dim(params: &VoronoiParams, dim: usize, coord: [f32; 4]) -> VoronoiOutput {
    let frame = voronoi_frame(dim, coord);
    let (mut d1, mut d2) = (f32::MAX, f32::MAX);
    let (mut pos1, mut pos2, mut col1, mut col2) = ([0.0; 4], [0.0; 4], [0.0; 3], [0.0; 3]);
    for off in cell_offsets(dim, 1) {
        let (p, c, _) = voronoi_point(dim, &frame, off, params.randomness);
        let d = if dim == 1 {
            voronoi_distance_1d(p[0], frame.local[0])
        } else {
            voronoi_distance_dim(p, frame.local, dim, params)
        };
        if d < d1 {
            // Displaced F1 becomes the new F2.
            d2 = d1;
            d1 = d;
            pos2 = pos1;
            pos1 = p;
            col2 = col1;
            col1 = c;
        } else if d < d2 {
            d2 = d;
            pos2 = p;
            col2 = c;
        }
    }
    VoronoiOutput {
        distance: d2,
        color: col2,
        position: voronoi_position(dim, add4(pos2, frame.cell_f)),
    }
}
fn voronoi_distance_to_edge_dim(params: &VoronoiParams, dim: usize, coord: [f32; 4]) -> f32 {
    let frame = voronoi_frame(dim, coord);
    if dim == 1 {
        let mid = hash_float_to_float_1(frame.cell_f[0]) * params.randomness;
        let left = -1.0 + hash_float_to_float_1(frame.cell_f[0] - 1.0) * params.randomness;
        let right = 1.0 + hash_float_to_float_1(frame.cell_f[0] + 1.0) * params.randomness;
        return ((mid + left) / 2.0 - frame.local[0])
            .abs()
            .min(((mid + right) / 2.0 - frame.local[0]).abs());
    }
    let vec_to = |off: [i32; 4]| {
        let (p, _, _) = voronoi_point(dim, &frame, off, params.randomness);
        let mut v = [0.0; 4];
        for i in 0..dim {
            v[i] = p[i] - frame.local[i];
        }
        v
    };
    let dot = |a: [f32; 4], b: [f32; 4]| (0..dim).map(|i| a[i] * b[i]).sum::<f32>();
    let mut closest = [0.0; 4];
    let mut best = f32::MAX;
    for off in cell_offsets(dim, 1) {
        let v = vec_to(off);
        let d = dot(v, v);
        if d < best {
            best = d;
            closest = v;
        }
    }
    let mut min_dist = f32::MAX;
    for off in cell_offsets(dim, 1) {
        let v = vec_to(off);
        let mut perp = [0.0; 4];
        let mut mid = [0.0; 4];
        for i in 0..dim {
            perp[i] = v[i] - closest[i];
            mid[i] = (closest[i] + v[i]) / 2.0;
        }
        let perp_sq = dot(perp, perp);
        if perp_sq > 0.0001 {
            let inv = 1.0 / perp_sq.sqrt();
            let scaled = [perp[0] * inv, perp[1] * inv, perp[2] * inv, perp[3] * inv];
            min_dist = min_dist.min(dot(mid, scaled));
        }
    }
    min_dist
}
fn voronoi_n_sphere_radius_dim(params: &VoronoiParams, dim: usize, coord: [f32; 4]) -> f32 {
    let frame = voronoi_frame(dim, coord);
    let dist_sq = |a: [f32; 4], b: [f32; 4]| {
        (0..dim).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum::<f32>()
    };
    let (mut closest, mut closest_off, mut best) = ([0.0; 4], [0; 4], f32::MAX);
    for off in cell_offsets(dim, 1) {
        let (p, _, _) = voronoi_point(dim, &frame, off, params.randomness);
        let d = dist_sq(p, frame.local);
        if d < best {
            best = d;
            closest = p;
            closest_off = off;
        }
    }
    let (mut other, mut best2) = ([0.0; 4], f32::MAX);
    for off in cell_offsets(dim, 1) {
        if off == [0; 4] {
            continue;
        }
        let shifted = [
            off[0] + closest_off[0],
            off[1] + closest_off[1],
            off[2] + closest_off[2],
            off[3] + closest_off[3],
        ];
        let (p, _, _) = voronoi_point(dim, &frame, shifted, params.randomness);
        let d = dist_sq(closest, p);
        if d < best2 {
            best2 = d;
            other = p;
        }
    }
    dist_sq(other, closest).sqrt() / 2.0
}

macro_rules! voronoi_wrappers {
    ($dim:expr, $ty:ty, $f1:ident, $sf1:ident, $f2:ident, $dte:ident, $nsr:ident, $pos:ident) => {
        /// Upstream `voronoi_position` overload.
        pub fn $pos(coord: $ty) -> Float4 {
            voronoi_position($dim, coord.comps())
        }
        /// Upstream `voronoi_f1` overload.
        pub fn $f1(params: &VoronoiParams, coord: $ty) -> VoronoiOutput {
            voronoi_f1_dim(params, $dim, coord.comps())
        }
        /// Upstream `voronoi_smooth_f1` overload.
        pub fn $sf1(params: &VoronoiParams, coord: $ty, calc_color: bool) -> VoronoiOutput {
            voronoi_smooth_f1_dim(params, $dim, coord.comps(), calc_color)
        }
        /// Upstream `voronoi_f2` overload.
        pub fn $f2(params: &VoronoiParams, coord: $ty) -> VoronoiOutput {
            voronoi_f2_dim(params, $dim, coord.comps())
        }
        /// Upstream `voronoi_distance_to_edge` overload.
        pub fn $dte(params: &VoronoiParams, coord: $ty) -> f32 {
            voronoi_distance_to_edge_dim(params, $dim, coord.comps())
        }
        /// Upstream `voronoi_n_sphere_radius` overload.
        pub fn $nsr(params: &VoronoiParams, coord: $ty) -> f32 {
            voronoi_n_sphere_radius_dim(params, $dim, coord.comps())
        }
    };
}
voronoi_wrappers!(1, f32, voronoi_f1_1d, voronoi_smooth_f1_1d, voronoi_f2_1d, voronoi_distance_to_edge_1d, voronoi_n_sphere_radius_1d, voronoi_position_1d);
voronoi_wrappers!(2, Float2, voronoi_f1_2d, voronoi_smooth_f1_2d, voronoi_f2_2d, voronoi_distance_to_edge_2d, voronoi_n_sphere_radius_2d, voronoi_position_2d);
voronoi_wrappers!(3, Float3, voronoi_f1_3d, voronoi_smooth_f1_3d, voronoi_f2_3d, voronoi_distance_to_edge_3d, voronoi_n_sphere_radius_3d, voronoi_position_3d);
voronoi_wrappers!(4, Float4, voronoi_f1_4d, voronoi_smooth_f1_4d, voronoi_f2_4d, voronoi_distance_to_edge_4d, voronoi_n_sphere_radius_4d, voronoi_position_4d);

/// Upstream `fractal_voronoi_x_fx`.
pub fn fractal_voronoi_x_fx<T: NoiseCoord>(params: &VoronoiParams, coord: T, calc_color: bool) -> VoronoiOutput {
    let (mut amplitude, mut max_amplitude, mut scale) = (1.0f32, 0.0f32, 1.0f32);
    let mut output = VoronoiOutput::default();
    let zero_input = params.detail == 0.0 || params.roughness == 0.0;
    let mut i = 0;
    while i <= params.detail.ceil() as i32 {
        let c = coord.scale(scale).comps();
        let octave = if params.feature == NOISE_SHD_VORONOI_F2 {
            voronoi_f2_dim(params, T::DIM, c)
        } else if params.feature == NOISE_SHD_VORONOI_SMOOTH_F1 && params.smoothness != 0.0 {
            voronoi_smooth_f1_dim(params, T::DIM, c, calc_color)
        } else {
            voronoi_f1_dim(params, T::DIM, c)
        };
        if zero_input {
            max_amplitude = 1.0;
            output = octave;
            break;
        }
        if (i as f32) <= params.detail {
            max_amplitude += amplitude;
            output.distance += octave.distance * amplitude;
            for k in 0..3 {
                output.color[k] += octave.color[k] * amplitude;
            }
            for k in 0..4 {
                output.position[k] = mix(output.position[k], octave.position[k] / scale, amplitude);
            }
            scale *= params.lacunarity;
            amplitude *= params.roughness;
        } else {
            let remainder = params.detail - params.detail.floor();
            if remainder != 0.0 {
                max_amplitude = mix(max_amplitude, max_amplitude + amplitude, remainder);
                output.distance = mix(
                    output.distance,
                    output.distance + octave.distance * amplitude,
                    remainder,
                );
                for k in 0..3 {
                    output.color[k] = mix(
                        output.color[k],
                        output.color[k] + octave.color[k] * amplitude,
                        remainder,
                    );
                }
                for k in 0..4 {
                    let inner = mix(output.position[k], octave.position[k] / scale, amplitude);
                    output.position[k] = mix(output.position[k], inner, remainder);
                }
            }
        }
        i += 1;
    }
    if params.normalize {
        output.distance /= max_amplitude * params.max_distance;
        for k in 0..3 {
            output.color[k] /= max_amplitude;
        }
    }
    output.position = if params.scale != 0.0 {
        [
            output.position[0] / params.scale,
            output.position[1] / params.scale,
            output.position[2] / params.scale,
            output.position[3] / params.scale,
        ]
    } else {
        [0.0; 4]
    };
    output
}

/// Upstream `fractal_voronoi_distance_to_edge`.
pub fn fractal_voronoi_distance_to_edge<T: NoiseCoord>(params: &VoronoiParams, coord: T) -> f32 {
    let (mut amplitude, mut max_amplitude, mut scale) = (1.0f32, params.max_distance, 1.0f32);
    let mut distance = 8.0f32;
    let zero_input = params.detail == 0.0 || params.roughness == 0.0;
    let mut i = 0;
    while i <= params.detail.ceil() as i32 {
        let octave_distance =
            voronoi_distance_to_edge_dim(params, T::DIM, coord.scale(scale).comps());
        if zero_input {
            distance = octave_distance;
            break;
        }
        if (i as f32) <= params.detail {
            max_amplitude = mix(max_amplitude, params.max_distance / scale, amplitude);
            distance = mix(distance, distance.min(octave_distance / scale), amplitude);
            scale *= params.lacunarity;
            amplitude *= params.roughness;
        } else {
            let remainder = params.detail - params.detail.floor();
            if remainder != 0.0 {
                let lerp_amplitude = mix(max_amplitude, params.max_distance / scale, amplitude);
                max_amplitude = mix(max_amplitude, lerp_amplitude, remainder);
                let lerp_distance =
                    mix(distance, distance.min(octave_distance / scale), amplitude);
                distance = mix(distance, distance.min(lerp_distance), remainder);
            }
        }
        i += 1;
    }
    if params.normalize {
        distance /= max_amplitude;
    }
    distance
}

// ---------------------------------------------------------------------
// Gabor noise (`gabor_impulses_count` = 8 stratified impulses/cell)

pub const GABOR_IMPULSES_COUNT: i32 = 8;

fn gabor_kernel(dist_sq: f32, angle: f32) -> Float2 {
    let hann = 0.5 + 0.5 * (std::f32::consts::PI * dist_sq).cos();
    let envelope = (-std::f32::consts::PI * dist_sq).exp() * hann;
    [envelope * angle.cos(), envelope * angle.sin()]
}
fn compute_2d_gabor_kernel(position: Float2, frequency: f32, orientation: f32) -> Float2 {
    let dist_sq = position[0] * position[0] + position[1] * position[1];
    let fv = [frequency * orientation.cos(), frequency * orientation.sin()];
    let angle = 2.0 * std::f32::consts::PI * (position[0] * fv[0] + position[1] * fv[1]);
    gabor_kernel(dist_sq, angle)
}
fn compute_2d_gabor_standard_deviation() -> f32 {
    (GABOR_IMPULSES_COUNT as f32 * 0.5 * 0.25).sqrt()
}
fn compute_2d_gabor_noise_cell(cell: Float2, position: Float2, frequency: f32, isotropy: f32, base_orientation: f32) -> Float2 {
    let mut noise = [0.0; 2];
    for i in 0..GABOR_IMPULSES_COUNT {
        let seed_o = [cell[0], cell[1], (i * 3) as f32];
        let seed_c = [cell[0], cell[1], (i * 3 + 1) as f32];
        let seed_w = [cell[0], cell[1], (i * 3 + 2) as f32];
        let random_orientation =
            (hash_float_to_float_3(seed_o) - 0.5) * std::f32::consts::PI;
        let orientation = base_orientation + random_orientation * isotropy;
        let center = hash_float3_to_float2(seed_c);
        let in_kernel = [position[0] - center[0], position[1] - center[1]];
        if in_kernel[0] * in_kernel[0] + in_kernel[1] * in_kernel[1] >= 1.0 {
            continue;
        }
        let weight = if hash_float_to_float_3(seed_w) < 0.5 { -1.0 } else { 1.0 };
        let k = compute_2d_gabor_kernel(in_kernel, frequency, orientation);
        noise[0] += weight * k[0];
        noise[1] += weight * k[1];
    }
    noise
}
fn compute_2d_gabor_noise(coordinates: Float2, frequency: f32, isotropy: f32, base_orientation: f32) -> Float2 {
    let cell = [coordinates[0].floor(), coordinates[1].floor()];
    let local = [coordinates[0] - cell[0], coordinates[1] - cell[1]];
    let mut sum = [0.0; 2];
    for j in -1..=1 {
        for i in -1..=1 {
            let s = compute_2d_gabor_noise_cell(
                [cell[0] + i as f32, cell[1] + j as f32],
                [local[0] - i as f32, local[1] - j as f32],
                frequency,
                isotropy,
                base_orientation,
            );
            sum[0] += s[0];
            sum[1] += s[1];
        }
    }
    sum
}
fn compute_3d_gabor_kernel(position: Float3, frequency: f32, orientation: Float3) -> Float2 {
    let dist_sq: f32 = position.iter().map(|v| v * v).sum();
    let dot: f32 = position
        .iter()
        .zip(orientation.iter())
        .map(|(p, o)| p * frequency * o)
        .sum();
    gabor_kernel(dist_sq, 2.0 * std::f32::consts::PI * dot)
}
fn compute_3d_gabor_standard_deviation() -> f32 {
    (GABOR_IMPULSES_COUNT as f32 * 0.5 / (4.0 * std::f32::consts::SQRT_2)).sqrt()
}
fn compute_3d_orientation(orientation: Float3, isotropy: f32, seed: Float4) -> Float3 {
    if isotropy == 0.0 {
        return orientation;
    }
    let mut inclination = orientation[2].acos();
    let xy_len = (orientation[0] * orientation[0] + orientation[1] * orientation[1]).sqrt();
    let sign_y = if orientation[1] > 0.0 {
        1.0
    } else if orientation[1] < 0.0 {
        -1.0
    } else {
        0.0
    };
    let mut azimuth = sign_y * (orientation[0] / xy_len).acos();
    let random_angles = hash_float4_to_float2(seed);
    inclination += random_angles[0] * std::f32::consts::PI * isotropy;
    azimuth += random_angles[1] * std::f32::consts::PI * isotropy;
    [
        inclination.sin() * azimuth.cos(),
        inclination.sin() * azimuth.sin(),
        inclination.cos(),
    ]
}
fn compute_3d_gabor_noise_cell(cell: Float3, position: Float3, frequency: f32, isotropy: f32, base_orientation: Float3) -> Float2 {
    let mut noise = [0.0; 2];
    for i in 0..GABOR_IMPULSES_COUNT {
        let seed_o = [cell[0], cell[1], cell[2], (i * 3) as f32];
        let seed_c = [cell[0], cell[1], cell[2], (i * 3 + 1) as f32];
        let seed_w = [cell[0], cell[1], cell[2], (i * 3 + 2) as f32];
        let orientation = compute_3d_orientation(base_orientation, isotropy, seed_o);
        let center = hash_float4_to_float3(seed_c);
        let in_kernel = [
            position[0] - center[0],
            position[1] - center[1],
            position[2] - center[2],
        ];
        if in_kernel.iter().map(|v| v * v).sum::<f32>() >= 1.0 {
            continue;
        }
        let weight = if hash_float_to_float_4(seed_w) < 0.5 { -1.0 } else { 1.0 };
        let k = compute_3d_gabor_kernel(in_kernel, frequency, orientation);
        noise[0] += weight * k[0];
        noise[1] += weight * k[1];
    }
    noise
}
fn compute_3d_gabor_noise(coordinates: Float3, frequency: f32, isotropy: f32, base_orientation: Float3) -> Float2 {
    let cell = [
        coordinates[0].floor(),
        coordinates[1].floor(),
        coordinates[2].floor(),
    ];
    let local = [
        coordinates[0] - cell[0],
        coordinates[1] - cell[1],
        coordinates[2] - cell[2],
    ];
    let mut sum = [0.0; 2];
    for k in -1..=1 {
        for j in -1..=1 {
            for i in -1..=1 {
                let s = compute_3d_gabor_noise_cell(
                    [cell[0] + i as f32, cell[1] + j as f32, cell[2] + k as f32],
                    [local[0] - i as f32, local[1] - j as f32, local[2] - k as f32],
                    frequency,
                    isotropy,
                    base_orientation,
                );
                sum[0] += s[0];
                sum[1] += s[1];
            }
        }
    }
    sum
}

/// Result of upstream `gabor` (nullable out-params become fields;
/// compute only what is needed via the `want_*` flags upstream, here
/// all three are cheap once the phasor is known).
#[derive(Clone, Copy, Debug)]
pub struct GaborOutput {
    pub value: f32,
    pub phase: f32,
    pub intensity: f32,
}
fn gabor_from_phasor(phasor: Float2, standard_deviation: f32) -> GaborOutput {
    let normalization = 6.0 * standard_deviation;
    GaborOutput {
        value: (phasor[1] / normalization) * 0.5 + 0.5,
        phase: (phasor[1].atan2(phasor[0]) + std::f32::consts::PI)
            / (2.0 * std::f32::consts::PI),
        intensity: (phasor[0] * phasor[0] + phasor[1] * phasor[1]).sqrt() / normalization,
    }
}
/// Upstream `gabor` 2D overload.
pub fn gabor_2d(coordinates: Float2, scale: f32, frequency: f32, anisotropy: f32, orientation: f32) -> GaborOutput {
    let scaled = [coordinates[0] * scale, coordinates[1] * scale];
    let isotropy = 1.0 - anisotropy.clamp(0.0, 1.0);
    let phasor = compute_2d_gabor_noise(scaled, frequency.max(0.001), isotropy, orientation);
    gabor_from_phasor(phasor, compute_2d_gabor_standard_deviation())
}
/// Upstream `gabor` 3D overload.
pub fn gabor_3d(coordinates: Float3, scale: f32, frequency: f32, anisotropy: f32, orientation: Float3) -> GaborOutput {
    let scaled = [
        coordinates[0] * scale,
        coordinates[1] * scale,
        coordinates[2] * scale,
    ];
    let isotropy = 1.0 - anisotropy.clamp(0.0, 1.0);
    let len = orientation.iter().map(|v| v * v).sum::<f32>().sqrt();
    let normalized = if len > 0.0 {
        [orientation[0] / len, orientation[1] / len, orientation[2] / len]
    } else {
        orientation
    };
    let phasor = compute_3d_gabor_noise(scaled, frequency.max(0.001), isotropy, normalized);
    gabor_from_phasor(phasor, compute_3d_gabor_standard_deviation())
}

// ---------------------------------------------------------------------
// VArray-style slice evaluators (upstream `white_noise_*`,
// `perlin_*_fractal_distorted_varray_*` with `CommonPerlinVArrayParams`).

/// Upstream `white_noise_float_1d` (mask folded into the slices).
pub fn white_noise_float_1d(ks: &[f32], out: &mut [f32]) {
    for (k, o) in ks.iter().zip(out.iter_mut()) {
        *o = hash_float_to_float_1(*k);
    }
}
/// Upstream `white_noise_float_2d` (input is float3, z ignored).
pub fn white_noise_float_2d(ks: &[Float3], out: &mut [f32]) {
    for (k, o) in ks.iter().zip(out.iter_mut()) {
        *o = hash_float_to_float_2([k[0], k[1]]);
    }
}
/// Upstream `white_noise_float_3d`.
pub fn white_noise_float_3d(ks: &[Float3], out: &mut [f32]) {
    for (k, o) in ks.iter().zip(out.iter_mut()) {
        *o = hash_float_to_float_3(*k);
    }
}
/// Upstream `white_noise_float_4d`.
pub fn white_noise_float_4d(vectors: &[Float3], ws: &[f32], out: &mut [f32]) {
    for ((v, w), o) in vectors.iter().zip(ws.iter()).zip(out.iter_mut()) {
        *o = hash_float_to_float_4([v[0], v[1], v[2], *w]);
    }
}
/// Upstream `white_noise_color_1d`; alpha = 1.
pub fn white_noise_color_1d(ks: &[f32], out: &mut [Float4]) {
    for (k, o) in ks.iter().zip(out.iter_mut()) {
        let c = hash_float1_to_float3(*k);
        *o = [c[0], c[1], c[2], 1.0];
    }
}
/// Upstream `white_noise_color_2d`.
pub fn white_noise_color_2d(ks: &[Float3], out: &mut [Float4]) {
    for (k, o) in ks.iter().zip(out.iter_mut()) {
        let c = hash_float2_to_float3([k[0], k[1]]);
        *o = [c[0], c[1], c[2], 1.0];
    }
}
/// Upstream `white_noise_color_3d`.
pub fn white_noise_color_3d(ks: &[Float3], out: &mut [Float4]) {
    for (k, o) in ks.iter().zip(out.iter_mut()) {
        let c = hash_float3_to_float3(*k);
        *o = [c[0], c[1], c[2], 1.0];
    }
}
/// Upstream `white_noise_color_4d`.
pub fn white_noise_color_4d(vectors: &[Float3], ws: &[f32], out: &mut [Float4]) {
    for ((v, w), o) in vectors.iter().zip(ws.iter()).zip(out.iter_mut()) {
        let c = hash_float4_to_float3([v[0], v[1], v[2], *w]);
        *o = [c[0], c[1], c[2], 1.0];
    }
}

/// Upstream `perlin_clamp_detail` (NaN detail would hang octave loops).
pub fn perlin_clamp_detail(detail: f32) -> f32 {
    if detail.is_nan() {
        0.0
    } else {
        detail.clamp(0.0, 15.0)
    }
}
/// Upstream `perlin_clamp_roughness`.
pub fn perlin_clamp_roughness(roughness: f32) -> f32 {
    roughness.max(0.0)
}

/// Per-element parameters of upstream `CommonPerlinVArrayParams`
/// (scalars broadcast where upstream passes single-value varrays).
#[derive(Clone, Copy, Debug)]
pub struct PerlinVArrayParams {
    pub detail: f32,
    pub roughness: f32,
    pub lacunarity: f32,
    pub offset: f32,
    pub gain: f32,
    pub distortion: f32,
    pub ty: i32,
    pub normalize: bool,
}
impl PerlinVArrayParams {
    fn clamped(&self) -> Self {
        Self {
            detail: perlin_clamp_detail(self.detail),
            roughness: perlin_clamp_roughness(self.roughness),
            ..*self
        }
    }
}
/// Upstream `perlin_float_fractal_distorted_varray_*` (all dimensions).
pub fn perlin_float_fractal_distorted_varray<T: NoiseCoord>(
    params: &PerlinVArrayParams,
    positions: &[T],
    out: &mut [f32],
) {
    let p = params.clamped();
    for (pos, o) in positions.iter().zip(out.iter_mut()) {
        *o = perlin_fractal_distorted(
            *pos,
            p.detail,
            p.roughness,
            p.lacunarity,
            p.offset,
            p.gain,
            p.distortion,
            p.ty,
            p.normalize,
        );
    }
}
/// Upstream `perlin_color_fractal_distorted_varray_*` (all dimensions).
pub fn perlin_color_fractal_distorted_varray<T: NoiseCoord>(
    params: &PerlinVArrayParams,
    positions: &[T],
    out: &mut [Float4],
) {
    let p = params.clamped();
    for (pos, o) in positions.iter().zip(out.iter_mut()) {
        let c = perlin_float3_fractal_distorted(
            *pos,
            p.detail,
            p.roughness,
            p.lacunarity,
            p.offset,
            p.gain,
            p.distortion,
            p.ty,
            p.normalize,
        );
        *o = [c[0], c[1], c[2], 1.0];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> VoronoiParams {
        VoronoiParams {
            scale: 1.0,
            detail: 0.0,
            roughness: 0.5,
            lacunarity: 2.0,
            smoothness: 0.5,
            exponent: 2.0,
            randomness: 1.0,
            max_distance: 1.0,
            normalize: true,
            feature: NOISE_SHD_VORONOI_F1,
            metric: NOISE_SHD_VORONOI_EUCLIDEAN,
        }
    }

    #[test]
    fn hash_deterministic_and_in_range() {
        assert_eq!(hash_2(3, 7), hash_2(3, 7));
        assert_ne!(hash_2(3, 7), hash_2(7, 3));
        for i in 0..100u32 {
            let v = hash_to_float_3(i, i * 3, i * 7);
            assert!((0.0..=1.0).contains(&v));
            let c = hash_float3_to_float3([i as f32, 1.5, -2.5]);
            assert!(c.iter().all(|v| (0.0..=1.0).contains(v)));
        }
    }

    #[test]
    fn perlin_zero_at_lattice_and_bounded() {
        assert_eq!(perlin_signed_3d([2.0, -3.0, 5.0]), 0.0);
        assert_eq!(perlin_2d([0.0, 0.0]), 0.5);
        for i in 0..50 {
            let p = [i as f32 * 0.37, i as f32 * -0.11, 1.25];
            assert!(perlin_signed_3d(p).abs() <= 1.01);
            assert!(perlin_signed_4d([p[0], p[1], p[2], 0.5]).abs() <= 1.01);
            assert!(perlin_signed_1d(p[0]).abs() <= 1.01);
        }
    }

    #[test]
    fn fbm_normalized_near_unit_range() {
        let v = perlin_fbm([0.3, 1.7, -0.6], 4.5, 0.5, 2.0, true);
        assert!((0.0..=1.0).contains(&v), "{v}");
        let c = perlin_float3_fractal_distorted(
            [0.3, 1.7, -0.6],
            2.0,
            0.5,
            2.0,
            1.0,
            1.0,
            0.5,
            NOISE_SHD_PERLIN_FBM,
            true,
        );
        assert!(c.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn voronoi_f2_at_least_f1_and_edge_nonnegative() {
        let p = params();
        for i in 0..20 {
            let coord = [i as f32 * 0.61, 1.3];
            let f1 = voronoi_f1_2d(&p, coord);
            let f2 = voronoi_f2_2d(&p, coord);
            assert!(f1.distance >= 0.0 && f2.distance + 1e-6 >= f1.distance);
            assert!(voronoi_distance_to_edge_2d(&p, coord) >= -1e-6);
            assert!(voronoi_n_sphere_radius_3d(&p, [coord[0], coord[1], 0.7]) > 0.0);
            let smooth = voronoi_smooth_f1_2d(&p, coord, true);
            assert!(smooth.distance.is_finite());
        }
        let frac = fractal_voronoi_x_fx(&p, [0.4, 0.9, 1.1], true);
        assert!(frac.distance.is_finite() && frac.distance >= 0.0);
    }

    #[test]
    fn gabor_finite_and_phase_in_range() {
        let g = gabor_2d([0.3, 1.2], 5.0, 1.0, 0.5, 0.7);
        assert!(g.value.is_finite() && (0.0..=1.0).contains(&g.phase) && g.intensity >= 0.0);
        let g3 = gabor_3d([0.3, 1.2, -0.4], 5.0, 1.0, 1.0, [0.0, 0.0, 1.0]);
        assert!(g3.value.is_finite() && (0.0..=1.0).contains(&g3.phase));
    }

    #[test]
    fn varray_white_noise_matches_scalar() {
        let ks = [0.0f32, 1.5, -3.25];
        let mut out = [0.0; 3];
        white_noise_float_1d(&ks, &mut out);
        for (k, o) in ks.iter().zip(out.iter()) {
            assert_eq!(*o, hash_float_to_float_1(*k));
        }
        assert_eq!(perlin_clamp_detail(f32::NAN), 0.0);
        assert_eq!(perlin_clamp_detail(99.0), 15.0);
    }
}
