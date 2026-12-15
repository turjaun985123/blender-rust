//! Cycles SVM `ramp_util` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/ramp_util.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/ramp_util.h";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written";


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

fn extrapolate_f(ramp: &[f32], f: f32) -> f32 {
    let n = ramp.len();
    let (t0, dy, d) = if f < 0.0 { (ramp[0], ramp[0]-ramp[1], -f) }
        else { (ramp[n-1], ramp[n-1]-ramp[n-2], f-1.0) };
    t0 + dy * d * (n - 1) as f32
}
/// Table lookup matching the original: optional linear extrapolation outside
/// [0,1], otherwise clamp, optional interpolation between entries. NaN clamps
/// to the first entry (float-to-int clamp in the original).
pub fn float_ramp_lookup(ramp: &[f32], f: f32, interpolate: bool, extrapolate: bool) -> f32 {
    if ramp.is_empty() { return 0.0; }
    if ramp.len() == 1 { return ramp[0]; }
    if (f < 0.0 || f > 1.0) && extrapolate { return extrapolate_f(ramp, f); }
    let x = clampf(if f.is_nan() { 0.0 } else { f }, 0.0, 1.0) * (ramp.len() - 1) as f32;
    let i = (x as i32).clamp(0, ramp.len() as i32 - 1) as usize;
    let t = x - i as f32;
    if interpolate && t > 0.0 && i + 1 < ramp.len() { mixf(ramp[i], ramp[i+1], t) } else { ramp[i] }
}
pub fn rgb_ramp_lookup(ramp: &[Float3], f: f32, interpolate: bool, extrapolate: bool) -> Float3 {
    if ramp.is_empty() { return [0.0; 3]; }
    if ramp.len() == 1 { return ramp[0]; }
    let n = ramp.len();
    if (f < 0.0 || f > 1.0) && extrapolate {
        let (t0, dy, d) = if f < 0.0 { (ramp[0], sub(ramp[0], ramp[1]), -f) }
            else { (ramp[n-1], sub(ramp[n-1], ramp[n-2]), f-1.0) };
        return add(t0, scale(dy, d * (n - 1) as f32));
    }
    let x = clampf(if f.is_nan() { 0.0 } else { f }, 0.0, 1.0) * (n - 1) as f32;
    let i = (x as i32).clamp(0, n as i32 - 1) as usize;
    let t = x - i as f32;
    if interpolate && t > 0.0 && i + 1 < n { mix3(ramp[i], ramp[i+1], t) } else { ramp[i] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { assert_eq!(float_ramp_lookup(&[0.0,1.0],0.25,true,false),0.25); assert_eq!(float_ramp_lookup(&[0.0,1.0],2.0,true,true),2.0); }
}
