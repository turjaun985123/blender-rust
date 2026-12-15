//! Cycles SVM `wave` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/wave.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/wave.h";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written-partial: distortion fBm supplied by caller instead of fractal_noise.h";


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

/// NodeWaveType / direction / profile values (exact).
pub const NODE_WAVE_BANDS: u32 = 0; pub const NODE_WAVE_RINGS: u32 = 1;
pub const NODE_WAVE_PROFILE_SIN: u32 = 0;
pub const NODE_WAVE_PROFILE_SAW: u32 = 1;
pub const NODE_WAVE_PROFILE_TRI: u32 = 2;
/// fBm stand-in hook: distortion uses caller-supplied noise value in [0,1]
/// (original: noise_fbm(p*dscale, detail, droughness, 2.0, true)).
pub fn svm_wave(wave_type: u32, bands_dir: u32, rings_dir: u32, profile: u32,
                p_in: Float3, distortion: f32, phase: f32, distortion_noise: f32) -> f32 {
    let p = scale(add(p_in, [0.000001; 3]), 0.999999);
    let mut n = if wave_type == NODE_WAVE_BANDS {
        match bands_dir { 0 => p[0]*20.0, 1 => p[1]*20.0, 2 => p[2]*20.0,
                          _ => (p[0]+p[1]+p[2])*10.0 }
    } else {
        let rp = match rings_dir {
            0 => [0.0, p[1], p[2]], 1 => [p[0], 0.0, p[2]],
            2 => [p[0], p[1], 0.0], _ => p,
        };
        len(rp) * 20.0
    };
    n += phase;
    if distortion != 0.0 { n += distortion * (distortion_noise * 2.0 - 1.0); }
    match profile {
        NODE_WAVE_PROFILE_SIN => 0.5 + 0.5 * (n - std::f32::consts::FRAC_PI_2).sin(),
        NODE_WAVE_PROFILE_SAW => { let x = n / std::f32::consts::TAU; x - x.floor() }
        _ => { let x = n / std::f32::consts::TAU; (x - (x + 0.5).floor()).abs() * 2.0 }
    }
}
/// (fac, color) outputs.
pub fn svm_node_tex_wave(wave_type: u32, bands_dir: u32, rings_dir: u32, profile: u32,
                         co: Float3, scale_in: f32, distortion: f32, phase: f32,
                         distortion_noise: f32, want_fac: bool, want_color: bool)
    -> (Option<f32>, Option<Float3>)
{
    let f = svm_wave(wave_type, bands_dir, rings_dir, profile, scale(co, scale_in),
                     distortion, phase, distortion_noise);
    (if want_fac { Some(f) } else { None },
     if want_color { Some([f, f, f]) } else { None })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { assert!((svm_wave(0,0,0,0,[0.0;3],0.0,0.0,0.5)).abs()<1e-4); }
}
