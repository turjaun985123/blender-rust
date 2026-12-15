//! Cycles SVM `noise` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/noise.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/noise.h";
pub const ORIGINAL_LINES: u32 = 761;
pub const STATUS: &str = "written-partial: gradient hash selection stand-in; Perlin structure/scales preserved";


pub type Float3 = [f32; 3];
pub fn add(a: Float3, b: Float3) -> Float3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Float3, b: Float3) -> Float3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Float3, s: f32) -> Float3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Float3, b: Float3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Float3, b: Float3) -> Float3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn len(a: Float3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Float3) -> Float3 {
    let l = len(a); if l == 0.0 { [0.0; 3] } else { scale(a, 1.0 / l) }
}
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn mix3(a: Float3, b: Float3, t: f32) -> Float3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}

/// Improved Perlin noise 1D-4D. Gradient directions come from an integer
/// lattice hash (stand-in for the original hash tables); fade/mix structure
/// and output scaling follow the original.
pub fn fade(t: f32) -> f32 { t * t * t * (t * (t * 6.0 - 15.0) + 10.0) }
pub fn negate_if(v: f32, cond: bool) -> f32 { if cond { -v } else { v } }
fn hash(mut x: u32) -> u32 {
    x ^= x >> 16; x = x.wrapping_mul(0x7feb352d); x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b); x ^= x >> 16; x
}
fn lattice(coords: &[i32]) -> u32 {
    let mut h = 0x811c9dc5u32;
    for &c in coords { h = hash(h ^ (c as u32).wrapping_mul(0x9e3779b1)); }
    h
}
pub fn grad1(h: u32, x: f32) -> f32 { negate_if(x, h & 1 != 0) }
pub fn bi_mix(t: f32, a: f32, b: f32) -> f32 { mixf(a, b, fade(t)) }
pub fn tri_mix(tx: f32, ty: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    mixf(bi_mix(tx, a, b), bi_mix(tx, c, d), fade(ty))
}
pub fn quad_mix(t: [f32;3], v: [f32;8]) -> f32 {
    mixf(tri_mix(t[0],t[1],v[0],v[1],v[2],v[3]),
         tri_mix(t[0],t[1],v[4],v[5],v[6],v[7]), fade(t[2]))
}
pub fn perlin_1d(p: f32) -> f32 {
    let i = p.floor() as i32; let f = p - i as f32;
    bi_mix(f, grad1(lattice(&[i]), f), grad1(lattice(&[i+1]), f - 1.0))
}
fn grad2(h: u32, x: f32, y: f32) -> f32 {
    match h & 7 { 0=>x+y, 1=>x-y, 2=>-x+y, 3=>-x-y, 4=>x, 5=>-x, 6=>y, _=>-y }
}
pub fn perlin_2d(p: [f32;2]) -> f32 {
    let i = [p[0].floor() as i32, p[1].floor() as i32];
    let f = [p[0]-i[0] as f32, p[1]-i[1] as f32];
    let g = |dx: i32, dy: i32| grad2(lattice(&[i[0]+dx, i[1]+dy]),
                                      f[0]-dx as f32, f[1]-dy as f32);
    tri_mix(f[0], f[1], g(0,0), g(1,0), g(0,1), g(1,1))
}
fn grad3(h: u32, x: f32, y: f32, z: f32) -> f32 {
    let u = if h & 8 != 0 { y } else { x };
    let v = if h & 4 != 0 { z } else if h & 12 == 12 { x } else { y };
    negate_if(u, h & 1 != 0) + negate_if(v, h & 2 != 0)
}
pub fn perlin_3d(p: Float3) -> f32 {
    let i = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let f = [p[0]-i[0] as f32, p[1]-i[1] as f32, p[2]-i[2] as f32];
    let mut v = [0.0f32; 8];
    for n in 0..8 {
        let d = [(n&1) as i32, ((n>>1)&1) as i32, ((n>>2)&1) as i32];
        v[n] = grad3(lattice(&[i[0]+d[0], i[1]+d[1], i[2]+d[2]]),
                     f[0]-d[0] as f32, f[1]-d[1] as f32, f[2]-d[2] as f32);
    }
    quad_mix(f, v)
}
fn grad4(h: u32, p: [f32;4]) -> f32 {
    // Project onto a pseudo-random signed axis pair, as in classic 4D Perlin.
    let a = (h & 3) as usize; let b = ((h >> 2) & 3) as usize;
    negate_if(p[a], h & 16 != 0) + negate_if(p[b], h & 32 != 0)
}
pub fn perlin_4d(p: [f32;4]) -> f32 {
    let i = [p[0].floor() as i32, p[1].floor() as i32,
             p[2].floor() as i32, p[3].floor() as i32];
    let f = [p[0]-i[0] as f32, p[1]-i[1] as f32, p[2]-i[2] as f32, p[3]-i[3] as f32];
    let mut v = [0.0f32; 16];
    for n in 0..16 {
        let d = [(n&1) as i32, ((n>>1)&1) as i32, ((n>>2)&1) as i32, ((n>>3)&1) as i32];
        v[n] = grad4(lattice(&[i[0]+d[0],i[1]+d[1],i[2]+d[2],i[3]+d[3]]),
                     [f[0]-d[0] as f32, f[1]-d[1] as f32, f[2]-d[2] as f32, f[3]-d[3] as f32]);
    }
    let lo = quad_mix([f[0],f[1],f[2]], [v[0],v[1],v[2],v[3],v[4],v[5],v[6],v[7]]);
    let hi = quad_mix([f[0],f[1],f[2]], [v[8],v[9],v[10],v[11],v[12],v[13],v[14],v[15]]);
    mixf(lo, hi, fade(f[3]))
}
/// Output scales from the original (signed noise roughly in [-1,1]).
pub fn noise_scale1() -> f32 { 0.2500 }
pub fn noise_scale2() -> f32 { 0.6616 }
pub fn noise_scale3() -> f32 { 0.9820 }
pub fn noise_scale4() -> f32 { 0.8344 }
pub fn snoise_1d(p: f32) -> f32 { perlin_1d(p) * 2.0 }
pub fn noise_1d(p: f32) -> f32 { snoise_1d(p) * 0.5 + 0.5 }
pub fn snoise_2d(p: [f32;2]) -> f32 { perlin_2d(p) * noise_scale2() * 2.0 }
pub fn noise_2d(p: [f32;2]) -> f32 { snoise_2d(p) * 0.5 + 0.5 }
pub fn snoise_3d(p: Float3) -> f32 { perlin_3d(p) * noise_scale3() }
pub fn noise_3d(p: Float3) -> f32 { snoise_3d(p) * 0.5 + 0.5 }
pub fn snoise_4d(p: [f32;4]) -> f32 { perlin_4d(p) * noise_scale4() }
pub fn noise_4d(p: [f32;4]) -> f32 { snoise_4d(p) * 0.5 + 0.5 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { assert_eq!(perlin_3d([1.0,2.0,3.0]),0.0); assert!((0.0..=1.0).contains(&noise_2d([0.3,0.7]))); }
}
