//! Cycles SVM `sky` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/sky.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/sky.h";
pub const ORIGINAL_LINES: u32 = 266;
pub const STATUS: &str = "written-partial: Hosek/Nishita coefficient tables omitted; Preetham/Perez structure kept";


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

/// NodeSkyType exact: PREETHAM=0, HOSEK=1, SINGLE_SCATTERING=2,
/// MULTIPLE_SCATTERING=3 (Nishita).
pub fn sky_angle_between(a: Float3, b: Float3) -> f32 {
    clampf(dot(normalize(a), normalize(b)), -1.0, 1.0).acos()
}
/// Perez distribution function used by Preetham.
pub fn sky_perez_function(coeff: [f32;5], theta: f32, gamma: f32) -> f32 {
    (1.0 + coeff[0] * (coeff[1] / theta.cos().max(0.01)).exp())
        * (1.0 + coeff[2] * (coeff[3] * gamma).exp() + coeff[4] * gamma.cos().powi(2))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreethamData {
    pub sun_direction: Float3, pub turbidity: f32,
    pub luminance_coeff: [f32;5], pub chroma_x_coeff: [f32;5], pub chroma_y_coeff: [f32;5],
    pub zenith_luminance: f32, pub zenith_x: f32, pub zenith_y: f32,
}
pub fn sky_radiance_preetham(data: &PreethamData, dir: Float3) -> Float3 {
    let theta = sky_angle_between(dir, [0.0, 0.0, 1.0]).min(1.53);
    let gamma = sky_angle_between(dir, data.sun_direction);
    let theta_sun = sky_angle_between(data.sun_direction, [0.0,0.0,1.0]);
    let lum = data.zenith_luminance
        * sky_perez_function(data.luminance_coeff, theta, gamma)
        / sky_perez_function(data.luminance_coeff, 0.0, theta_sun).max(1e-6);
    let x = data.zenith_x * sky_perez_function(data.chroma_x_coeff, theta, gamma)
        / sky_perez_function(data.chroma_x_coeff, 0.0, theta_sun).max(1e-6);
    let y = data.zenith_y * sky_perez_function(data.chroma_y_coeff, theta, gamma)
        / sky_perez_function(data.chroma_y_coeff, 0.0, theta_sun).max(1e-6);
    // xyY -> XYZ -> linear RGB (sRGB matrix stand-in).
    if y.abs() < 1e-6 { return [0.0;3]; }
    let xyz = [x * lum / y, lum, (1.0 - x - y) * lum / y];
    [ (3.2406*xyz[0]-1.5372*xyz[1]-0.4986*xyz[2]).max(0.0),
      (-0.9689*xyz[0]+1.8758*xyz[1]+0.0415*xyz[2]).max(0.0),
      (0.0557*xyz[0]-0.2040*xyz[1]+1.0570*xyz[2]).max(0.0) ]
}
/// Geographical (elevation/azimuth radians) to direction, Z-up.
pub fn geographical_to_direction(elevation: f32, azimuth: f32) -> Float3 {
    [elevation.cos() * azimuth.sin(), elevation.cos() * azimuth.cos(), elevation.sin()]
}
/// Nishita-style single-scattering approximation: Rayleigh + Mie phase with
/// exponential atmosphere; coefficient tables of the original are omitted.
pub fn sky_radiance_nishita(sun_direction: Float3, dir: Float3,
                            sun_intensity: f32, air_density: f32,
                            dust_density: f32, ozone_density: f32) -> Float3 {
    let mu = clampf(dot(normalize(dir), normalize(sun_direction)), -1.0, 1.0);
    let rayleigh_phase = 3.0 / (16.0 * std::f32::consts::PI) * (1.0 + mu * mu);
    let g = 0.76f32;
    let mie_phase = (1.0 - g*g) / (4.0 * std::f32::consts::PI
        * (1.0 + g*g - 2.0*g*mu).powf(1.5));
    let horizon = clampf(dir[2], 0.0, 1.0);
    let optical = 1.0 / (horizon + 0.15);
    let beta_r = [5.8e-3, 1.35e-2, 3.31e-2];
    let mut out = [0.0f32;3];
    for i in 0..3 {
        let ext = (-(beta_r[i]*air_density + 0.01*dust_density
                     + 0.001*ozone_density) * optical * 10.0).exp();
        out[i] = sun_intensity * ext
            * (beta_r[i]*air_density*rayleigh_phase*40.0
               + 0.01*dust_density*mie_phase);
    }
    out
}
pub fn svm_node_tex_sky(sky_type: u32, dir: Float3, preetham: &PreethamData,
                        sun_direction: Float3, sun_intensity: f32) -> Float3 {
    match sky_type {
        0 => sky_radiance_preetham(preetham, dir),
        _ => sky_radiance_nishita(sun_direction, dir, sun_intensity, 1.0, 1.0, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let d=geographical_to_direction(0.0,0.0); assert!((len(d)-1.0).abs()<1e-6); }
}
