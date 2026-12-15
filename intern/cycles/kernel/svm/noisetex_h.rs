//! Cycles SVM `noisetex` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/noisetex.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/noisetex.h";
pub const ORIGINAL_LINES: u32 = 336;
pub const STATUS: &str = "written-partial: fractal variants share one octave loop; exact offsets/hash stand-in";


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

/// NodeNoiseType exact: MULTIFRACTAL=0, FBM=1, HYBRID=2, RIDGED=3, HETERO=4.
/// Signed-noise core is a caller hook in spirit; here a small value-noise
/// stand-in keeps the octave/weight logic of the original texture node.
fn hash(mut x: u32) -> u32 { x ^= x>>16; x=x.wrapping_mul(0x7feb352d); x ^= x>>15; x }
fn value_noise(p: Float3) -> f32 {
    let i = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let f = [p[0]-i[0] as f32, p[1]-i[1] as f32, p[2]-i[2] as f32];
    let s = |t: f32| t*t*(3.0-2.0*t);
    let corner = |d: [i32;3]| {
        let h = hash((i[0]+d[0]) as u32 ^ hash((i[1]+d[1]) as u32 ^ hash((i[2]+d[2]) as u32)));
        (h >> 8) as f32 / 16777216.0 * 2.0 - 1.0
    };
    let mut v = [0.0f32;8];
    for n in 0..8 { v[n] = corner([(n&1) as i32, ((n>>1)&1) as i32, ((n>>2)&1) as i32]); }
    mixf(mixf(mixf(v[0],v[1],s(f[0])), mixf(v[2],v[3],s(f[0])), s(f[1])),
         mixf(mixf(v[4],v[5],s(f[0])), mixf(v[6],v[7],s(f[0])), s(f[1])), s(f[2]))
}
pub fn random_float_offset(seed: f32) -> f32 { (hash(seed.to_bits())>>8) as f32/16777216.0 }
pub fn random_float3_offset(seed: Float3) -> Float3 {
    [random_float_offset(seed[0]), random_float_offset(seed[1]+19.19),
     random_float_offset(seed[2]+7.7)]
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoiseParams {
    pub noise_type: u32, pub detail: f32, pub roughness: f32,
    pub lacunarity: f32, pub offset: f32, pub gain: f32, pub normalize: bool,
}
/// Octave accumulation shared by the fractal variants. `detail` may be
/// fractional: the last octave is weighted by its fraction, as upstream.
pub fn fractal_noise(p_in: Float3, par: &NoiseParams) -> f32 {
    let octaves = par.detail.max(0.0);
    let whole = octaves.floor() as i32;
    let mut p = p_in; let mut amp = 1.0f32; let mut sum = 0.0f32;
    let mut weight = 1.0f32; let mut norm = 0.0f32;
    for i in 0..=whole {
        let frac = if i == whole { octaves - whole as f32 } else { 1.0 };
        if frac <= 0.0 && i > 0 { break; }
        let n = value_noise(p);
        let term = match par.noise_type {
            0 => (n + par.offset) * amp,                    // multifractal
            2 => { let t = (n + par.offset) * amp * weight; weight *= (n + par.offset).clamp(0.0,1.0); t }
            3 => { let r = par.offset - n.abs(); r * r * amp * weight } // ridged
            4 => (n + par.offset) * amp * weight,           // hetero terrain
            _ => n * amp,                                   // fBm
        };
        sum += term * frac; norm += amp * frac;
        if par.noise_type == 3 { weight = (par.gain * sum).clamp(0.0, 1.0); }
        p = scale(p, par.lacunarity); amp *= par.roughness;
    }
    if par.normalize && norm > 0.0 && par.noise_type == 1 { sum / norm } else { sum }
}
/// Texture evaluation: (fac, color). Dimensions 1..=4 select coordinate use;
/// color channels use decorrelated offsets as in the original.
pub fn noise_texture(dimensions: u32, co: Float3, w: f32, scale_in: f32,
                     par: &NoiseParams) -> (f32, Float3) {
    let base = match dimensions {
        1 => [w * scale_in, 0.0, 0.0],
        2 => [co[0]*scale_in, co[1]*scale_in, 0.0],
        4 => [co[0]*scale_in + w, co[1]*scale_in, co[2]*scale_in],
        _ => scale(co, scale_in),
    };
    let fac = fractal_noise(base, par) * 0.5 + 0.5;
    let off = random_float3_offset(base);
    let color = [
        fractal_noise(add(base, [off[0]*100.0, 0.0, 0.0]), par) * 0.5 + 0.5,
        fractal_noise(add(base, [0.0, off[1]*100.0, 0.0]), par) * 0.5 + 0.5,
        fractal_noise(add(base, [0.0, 0.0, off[2]*100.0]), par) * 0.5 + 0.5,
    ];
    (fac, color)
}
pub fn svm_node_tex_noise(dimensions: u32, co: Float3, w: f32, scale_in: f32,
                          par: &NoiseParams, want_fac: bool, want_color: bool)
    -> (Option<f32>, Option<Float3>)
{
    let (f, c) = noise_texture(dimensions, co, w, scale_in, par);
    (if want_fac { Some(f) } else { None }, if want_color { Some(c) } else { None })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let p=NoiseParams{noise_type:1,detail:2.0,roughness:0.5,lacunarity:2.0,offset:1.0,gain:1.0,normalize:true}; let (f,_)=noise_texture(3,[0.3,0.4,0.5],0.0,5.0,&p); assert!(f.is_finite()); }
}
