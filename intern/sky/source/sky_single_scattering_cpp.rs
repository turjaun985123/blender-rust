//! Port of upstream Blender file `intern/sky/source/sky_single_scattering.cpp`.
//!
//! Nishita single-scattering sky model: spectral ray marching (21
//! wavelengths, 380-780 nm) through a Rayleigh + Mie + ozone
//! atmosphere, with Gauss-Laguerre quadrature for the sun-ray optical
//! depth, CIE XYZ output, an equirectangular texture precompute
//! (mirrored halves, horizon fade below) and sun-disc radiance.
//!
//! `Float3` and helpers are stand-ins duplicated from `sky_math.h`
//! until module wiring. Texture rows are computed sequentially with
//! the same grain chunking the original passes to its parallel-for.

pub const ORIGINAL_PATH: &str = "intern/sky/source/sky_single_scattering.cpp";
pub const ORIGINAL_LINES: u32 = 423;
pub const STATUS: &str = "written-partial: TBB row parallelism replaced by sequential chunking; sky_math types duplicated as stand-ins";

use std::ops::{Add, AddAssign, Mul, Sub};

pub const M_PI_F: f32 = 3.1415926535897932;
pub const M_PI_2_F: f32 = 1.5707963267948966;
pub const M_2PI_F: f32 = 6.2831853071795864;
pub const M_1_PI_F: f32 = 0.3183098861837067;

fn sqr(a: f32) -> f32 {
    a * a
}
fn clamp(x: f32, min: f32, max: f32) -> f32 {
    if x < min {
        min
    } else if x > max {
        max
    } else {
        x
    }
}

/// Stand-in for `float3` from `sky_math.h`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn length_squared(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }
    pub fn distance(a: Self, b: Self) -> f32 {
        (a - b).length()
    }
    pub fn dot(a: Self, b: Self) -> f32 {
        a.x * b.x + a.y * b.y + a.z * b.z
    }
    pub fn reduce_add(self) -> f32 {
        self.x + self.y + self.z
    }
}

impl Add for Float3 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.x + b.x, self.y + b.y, self.z + b.z)
    }
}
impl AddAssign for Float3 {
    fn add_assign(&mut self, b: Self) {
        *self = *self + b;
    }
}
impl Sub for Float3 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.x - b.x, self.y - b.y, self.z - b.z)
    }
}
impl Mul for Float3 {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self::new(self.x * b.x, self.y * b.y, self.z * b.z)
    }
}
impl Mul<f32> for Float3 {
    type Output = Self;
    fn mul(self, b: f32) -> Self {
        Self::new(self.x * b, self.y * b, self.z * b)
    }
}
impl Mul<Float3> for f32 {
    type Output = Float3;
    fn mul(self, a: Float3) -> Float3 {
        a * self
    }
}

fn make_float3(x: f32, y: f32, z: f32) -> Float3 {
    Float3::new(x, y, z)
}

/* Constants. */
pub const RAYLEIGH_SCALE: f32 = 8e3; // Rayleigh scale height (m).
pub const MIE_SCALE: f32 = 1.2e3; // Mie scale height (m).
pub const MIE_COEFF: f32 = 2e-5; // Mie scattering coefficient (m^-1).
pub const MIE_G: f32 = 0.76; // Aerosols anisotropy.
pub const SQR_G: f32 = MIE_G * MIE_G;
pub const EARTH_RADIUS: f32 = 6360e3; // Radius of Earth (m).
pub const ATMOSPHERE_RADIUS: f32 = 6420e3; // Radius of atmosphere (m).
pub const STEPS: usize = 32; // Segments of primary ray.
pub const NUM_WAVELENGTHS: usize = 21;
pub const MIN_WAVELENGTH: i32 = 380; // Lowest sampled wavelength (nm).
pub const MAX_WAVELENGTH: i32 = 780; // Highest sampled wavelength (nm).
/// Step between each sampled wavelength (nm).
pub const STEP_LAMBDA: f32 = (MAX_WAVELENGTH - MIN_WAVELENGTH) as f32 / (NUM_WAVELENGTHS - 1) as f32;

/// Sun irradiance on top of the atmosphere (W*m^-2*nm^-1).
pub const IRRADIANCE: [f32; NUM_WAVELENGTHS] = [
    1.45756829855592995315, 1.56596305559738380175, 1.65148449067670455293,
    1.71496242737209314555, 1.75797983805020541226, 1.78256407885924539336,
    1.79095108475838560302, 1.78541550133410664714, 1.76815554864306845317,
    1.74122069647250410362, 1.70647127164943679389, 1.66556087452739887134,
    1.61993437242451854274, 1.57083597368892080581, 1.51932335059305478886,
    1.46628494965214395407, 1.41245852740172450623, 1.35844961970384092709,
    1.30474913844739281998, 1.25174963272610817455, 1.19975998755420620867,
];
/// Rayleigh scattering coefficient (m^-1).
pub const RAYLEIGH_COEFF: [f32; NUM_WAVELENGTHS] = [
    0.00005424820087636473, 0.00004418549866505454, 0.00003635151910165377,
    0.00003017929012024763, 0.00002526320226989157, 0.00002130859310621843,
    0.00001809838025320633, 0.00001547057129129042, 0.00001330284977336850,
    0.00001150184784075764, 0.00000999557429990163, 0.00000872799973630707,
    0.00000765513700977967, 0.00000674217203751443, 0.00000596134125832052,
    0.00000529034598065810, 0.00000471115687557433, 0.00000420910481110487,
    0.00000377218381260133, 0.00000339051255477280, 0.00000305591531679811,
];
/// Ozone absorption coefficient (m^-1).
pub const OZONE_COEFF: [f32; NUM_WAVELENGTHS] = [
    0.00000000325126849861, 0.00000000585395365047, 0.00000001977191155085,
    0.00000007309568762914, 0.00000020084561514287, 0.00000040383958096161,
    0.00000063551335912363, 0.00000096707041180970, 0.00000154797400424410,
    0.00000209038647223331, 0.00000246128056164565, 0.00000273551299461512,
    0.00000215125863128643, 0.00000159051840791988, 0.00000112356197979857,
    0.00000073527551487574, 0.00000046450130357806, 0.00000033096079921048,
    0.00000022512612292678, 0.00000014879129266490, 0.00000016828623364192,
];
/// CIE XYZ color matching functions.
pub const CMF_XYZ: [[f32; 3]; NUM_WAVELENGTHS] = [
    [0.001368, 0.000039, 0.006450001],
    [0.01431, 0.000396, 0.06785001],
    [0.13438, 0.004, 0.6456],
    [0.34828, 0.023, 1.74706],
    [0.2908, 0.06, 1.6692],
    [0.09564, 0.13902, 0.8129501],
    [0.0049, 0.323, 0.272],
    [0.06327, 0.71, 0.07824999],
    [0.2904, 0.954, 0.0203],
    [0.5945, 0.995, 0.0039],
    [0.9163, 0.87, 0.001650001],
    [1.0622, 0.631, 0.0008],
    [0.8544499, 0.381, 0.00019],
    [0.4479, 0.175, 0.00002],
    [0.1649, 0.061, 0.0],
    [0.04677, 0.017, 0.0],
    [0.01135916, 0.004102, 0.0],
    [0.002899327, 0.001047, 0.0],
    [0.0006900786, 0.0002492, 0.0],
    [0.0001661505, 0.00006, 0.0],
    [0.00004150994, 0.00001499, 0.0],
];

/* Parameters for optical depth quadrature (Gauss-Laguerre, n=8,
 * nodes/weights rescaled so the last node stays in the atmosphere;
 * see `ray_optical_depth`). */
pub const QUADRATURE_STEPS: usize = 8;
pub const QUADRATURE_NODES: [f32; QUADRATURE_STEPS] = [
    0.006811185292, 0.03614807107, 0.09004346519, 0.1706680068,
    0.2818362161, 0.4303406404, 0.6296271457, 0.9145252695,
];
pub const QUADRATURE_WEIGHTS: [f32; QUADRATURE_STEPS] = [
    0.01750893642, 0.04135477391, 0.06678839063, 0.09507698807,
    0.1283416365, 0.1707430204, 0.2327233347, 0.3562490486,
];

pub fn geographical_to_direction(lat: f32, lon: f32) -> Float3 {
    make_float3(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin())
}

pub fn spec_to_xyz(spectrum: &[f32; NUM_WAVELENGTHS]) -> Float3 {
    let mut xyz = make_float3(0.0, 0.0, 0.0);
    for i in 0..NUM_WAVELENGTHS {
        xyz.x += CMF_XYZ[i][0] * spectrum[i];
        xyz.y += CMF_XYZ[i][1] * spectrum[i];
        xyz.z += CMF_XYZ[i][2] * spectrum[i];
    }
    xyz * STEP_LAMBDA
}

/* Atmosphere volume models */
pub fn density_rayleigh(height: f32) -> f32 {
    (-height / RAYLEIGH_SCALE).exp()
}

pub fn density_mie(height: f32) -> f32 {
    (-height / MIE_SCALE).exp()
}

pub fn density_ozone(height: f32) -> f32 {
    (1.0f32 - ((height - 25000.0).abs() / 15000.0)).max(0.0)
}

pub fn phase_rayleigh(mu: f32) -> f32 {
    (0.1875 * M_1_PI_F) * (1.0 + sqr(mu))
}

pub fn phase_mie(mu: f32) -> f32 {
    (3.0 * (1.0 - SQR_G) * (1.0 + sqr(mu)))
        / (8.0 * M_PI_F * (2.0 + SQR_G) * (1.0 + SQR_G - 2.0 * MIE_G * mu).powf(1.5))
}

/* Intersection helpers. */
/// Does the ray from `pos` toward `dir` hit the Earth's surface?
/// (Only downward rays can, given positions above the surface.)
pub fn surface_intersection(pos: Float3, dir: Float3) -> bool {
    if dir.z >= 0.0 {
        return false;
    }
    let b = -2.0 * Float3::dot(dir, make_float3(-pos.x, -pos.y, -pos.z));
    let c = pos.length_squared() - sqr(EARTH_RADIUS);
    b * b - 4.0 * c >= 0.0
}

/// Point where the ray exits the atmosphere sphere.
pub fn atmosphere_intersection(pos: Float3, dir: Float3) -> Float3 {
    let b = -2.0 * Float3::dot(dir, make_float3(-pos.x, -pos.y, -pos.z));
    let c = pos.length_squared() - sqr(ATMOSPHERE_RADIUS);
    let t = (-b + (b * b - 4.0 * c).sqrt()) / 2.0;
    make_float3(pos.x + dir.x * t, pos.y + dir.y * t, pos.z + dir.z * t)
}

/// Optical depth along a ray, split into (Rayleigh, Mie, ozone)
/// density factors. Gauss-Laguerre quadrature: designed for integrals
/// of `f(x) * exp(-x)` to infinity, matching the exponential falloff
/// of density along the ray; the `exp(x)` factor is folded into the
/// weights and the parametrisation scaled to the atmosphere exit.
pub fn ray_optical_depth(ray_origin: Float3, ray_dir: Float3) -> Float3 {
    let ray_end = atmosphere_intersection(ray_origin, ray_dir);
    let ray_length = Float3::distance(ray_origin, ray_end);
    let segment = ray_length * ray_dir;

    let mut optical_depth = make_float3(0.0, 0.0, 0.0);
    for i in 0..QUADRATURE_STEPS {
        let p = ray_origin + QUADRATURE_NODES[i] * segment;
        let height = p.length() - EARTH_RADIUS;
        let density = make_float3(
            density_rayleigh(height),
            density_mie(height),
            density_ozone(height),
        );
        optical_depth += density * QUADRATURE_WEIGHTS[i];
    }
    optical_depth * ray_length
}

/// Single in-scattering along a ray through the atmosphere, evaluated
/// spectrally into `r_spectrum`. Density spectra are constant per
/// scattering type, so optical depth is tracked as three factors.
#[allow(clippy::too_many_arguments)]
pub fn single_scattering(
    ray_dir: Float3,
    sun_dir: Float3,
    ray_origin: Float3,
    air_density: f32,
    aerosol_density: f32,
    ozone_density: f32,
    r_spectrum: &mut [f32; NUM_WAVELENGTHS],
) {
    let ray_end = atmosphere_intersection(ray_origin, ray_dir);
    let ray_length = Float3::distance(ray_origin, ray_end);
    let segment_length = ray_length / STEPS as f32;
    let segment = segment_length * ray_dir;

    let mut optical_depth = make_float3(0.0, 0.0, 0.0);
    *r_spectrum = [0.0; NUM_WAVELENGTHS];

    let mu = Float3::dot(ray_dir, sun_dir);
    let phase_function = make_float3(phase_rayleigh(mu), phase_mie(mu), 0.0);
    let density_scale = make_float3(air_density, aerosol_density, ozone_density);

    // Density/in-scattering of each segment is evaluated at its middle.
    let mut p = ray_origin + 0.5 * segment;
    for _ in 0..STEPS {
        let height = p.length() - EARTH_RADIUS;
        let density = density_scale
            * make_float3(
                density_rayleigh(height),
                density_mie(height),
                density_ozone(height),
            );
        optical_depth += segment_length * density;

        // If the Earth isn't in the way, evaluate in-scattering.
        if !surface_intersection(p, sun_dir) {
            let light_optical_depth = density_scale * ray_optical_depth(p, sun_dir);
            let total_optical_depth = optical_depth + light_optical_depth;

            for wl in 0..NUM_WAVELENGTHS {
                let extinction_density = total_optical_depth
                    * make_float3(RAYLEIGH_COEFF[wl], 1.11 * MIE_COEFF, OZONE_COEFF[wl]);
                let attenuation = (-extinction_density.reduce_add()).exp();
                let scattering_density =
                    density * make_float3(RAYLEIGH_COEFF[wl], MIE_COEFF, 0.0);
                // Tr(start<->p) * Tr(p<->sun) * sigma_s * phase * L * segment_length
                r_spectrum[wl] += attenuation
                    * (phase_function * scattering_density).reduce_add()
                    * IRRADIANCE[wl]
                    * segment_length;
            }
        }
        p += segment;
    }
}

/// Original `SKY_single_scattering_precompute_texture`.
#[allow(clippy::too_many_arguments)]
pub fn sky_single_scattering_precompute_texture(
    pixels: &mut [f32],
    stride: i32,
    width: i32,
    height: i32,
    sun_elevation: f32,
    altitude: f32,
    air_density: f32,
    aerosol_density: f32,
    ozone_density: f32,
) {
    if width <= 0 || height <= 0 || stride < 3 {
        return;
    }
    let (width, height, stride) = (width as usize, height as usize, stride as usize);
    // Clamp altitude to avoid numerical issues.
    let altitude = clamp(altitude, 1.0, 59999.0);
    let half_width = width / 2;
    let half_height = height / 2;
    let cam_pos = make_float3(0.0, 0.0, EARTH_RADIUS + altitude);
    let sun_dir = geographical_to_direction(sun_elevation, 0.0);
    let longitude_step = M_2PI_F / width as f32;
    let rows_per_task = (1024 / width).max(1);

    // Compute sky in the upper hemisphere (sequential chunking with the
    // original grain size; see module docs).
    let mut begin = half_height;
    while begin < height {
        let end = (begin + rows_per_task).min(height);
        for y in begin..end {
            // Sample more pixels toward the horizon.
            let latitude = M_PI_2_F * sqr(y as f32 / half_height as f32 - 1.0);
            for x in 0..half_width {
                let longitude = longitude_step * x as f32 - M_PI_F;
                let dir = geographical_to_direction(latitude, longitude);
                let mut spectrum = [0.0; NUM_WAVELENGTHS];
                single_scattering(
                    dir,
                    sun_dir,
                    cam_pos,
                    air_density,
                    aerosol_density,
                    ozone_density,
                    &mut spectrum,
                );
                let xyz = spec_to_xyz(&spectrum);
                let row = y * width * stride;
                let pos_x = row + x * stride;
                pixels[pos_x] = xyz.x;
                pixels[pos_x + 1] = xyz.y;
                pixels[pos_x + 2] = xyz.z;
                // Mirror sky.
                let mirror_x = row + (width - x - 1) * stride;
                pixels[mirror_x] = xyz.x;
                pixels[mirror_x + 1] = xyz.y;
                pixels[mirror_x + 2] = xyz.z;
            }
        }
        begin = end;
    }

    // Fill in the lower hemisphere by fading out the horizon.
    for y in 0..half_height {
        let latitude = M_PI_2_F * sqr(y as f32 / half_height as f32 - 1.0);
        let dir = geographical_to_direction(latitude, 0.0);
        let mut fade = 0.0;
        if dir.z < 0.4 {
            fade = 1.0 - dir.z * 2.5;
            fade = sqr(fade) * fade;
        }
        let row = y * width * stride;
        let horizon_row = half_height * width * stride;
        for x in 0..width {
            let offset = x * stride;
            for c in 0..3 {
                pixels[row + offset + c] = pixels[horizon_row + offset + c] * fade;
            }
        }
    }
}

/*********** Sun ***********/
pub fn sun_radiation(
    cam_dir: Float3,
    altitude: f32,
    air_density: f32,
    aerosol_density: f32,
    solid_angle: f32,
    r_spectrum: &mut [f32; NUM_WAVELENGTHS],
) {
    let cam_pos = make_float3(0.0, 0.0, EARTH_RADIUS + altitude);
    let optical_depth = ray_optical_depth(cam_pos, cam_dir);
    for i in 0..NUM_WAVELENGTHS {
        let transmittance = RAYLEIGH_COEFF[i] * optical_depth.x * air_density
            + 1.11 * MIE_COEFF * optical_depth.y * aerosol_density;
        r_spectrum[i] = IRRADIANCE[i] * (-transmittance).exp() / solid_angle;
    }
}

/// Original `SKY_single_scattering_precompute_sun`: XYZ radiance at the
/// lowest and highest points of the sun disc (black below the horizon).
#[allow(clippy::too_many_arguments)]
pub fn sky_single_scattering_precompute_sun(
    sun_elevation: f32,
    angular_diameter: f32,
    altitude: f32,
    air_density: f32,
    aerosol_density: f32,
    r_pixel_bottom: &mut [f32; 3],
    r_pixel_top: &mut [f32; 3],
) {
    let altitude = clamp(altitude, 1.0, 59999.0);
    let half_angular = angular_diameter / 2.0;
    let solid_angle = M_2PI_F * (1.0 - half_angular.cos());
    let bottom = sun_elevation - half_angular;
    let top = sun_elevation + half_angular;
    let elevation_bottom = if bottom > 0.0 { bottom } else { 0.0 };
    let elevation_top = if top > 0.0 { top } else { 0.0 };

    let (pix_bottom, pix_top) = if elevation_top > 0.0 {
        let mut spectrum = [0.0; NUM_WAVELENGTHS];
        let sun_dir = geographical_to_direction(elevation_bottom, 0.0);
        sun_radiation(sun_dir, altitude, air_density, aerosol_density, solid_angle, &mut spectrum);
        let pix_bottom = spec_to_xyz(&spectrum);
        let sun_dir = geographical_to_direction(elevation_top, 0.0);
        sun_radiation(sun_dir, altitude, air_density, aerosol_density, solid_angle, &mut spectrum);
        (pix_bottom, spec_to_xyz(&spectrum))
    } else {
        (make_float3(0.0, 0.0, 0.0), make_float3(0.0, 0.0, 0.0))
    };

    *r_pixel_bottom = [pix_bottom.x, pix_bottom.y, pix_bottom.z];
    *r_pixel_top = [pix_top.x, pix_top.y, pix_top.z];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn densities_and_phases() {
        assert_eq!(density_rayleigh(0.0), 1.0);
        assert_eq!(density_mie(0.0), 1.0);
        assert_eq!(density_ozone(25000.0), 1.0);
        assert_eq!(density_ozone(0.0), 0.0);
        assert!(phase_rayleigh(0.0) > 0.0);
        // Mie phase is strongly forward-peaked.
        assert!(phase_mie(1.0) > phase_mie(-1.0));
    }

    #[test]
    fn zenith_sky_is_positive_and_blue() {
        let mut spectrum = [0.0; NUM_WAVELENGTHS];
        let sun_dir = geographical_to_direction(1.0, 0.0);
        single_scattering(
            make_float3(0.0, 0.0, 1.0),
            sun_dir,
            make_float3(0.0, 0.0, EARTH_RADIUS + 1.0),
            1.0,
            1.0,
            1.0,
            &mut spectrum,
        );
        assert!(spectrum.iter().all(|&v| v >= 0.0));
        let xyz = spec_to_xyz(&spectrum);
        assert!(xyz.y > 0.0 && xyz.z > xyz.x);
    }

    #[test]
    fn texture_and_sun() {
        let (w, h, stride) = (8usize, 4usize, 4usize);
        let mut pixels = vec![0.0f32; w * h * stride];
        sky_single_scattering_precompute_texture(
            &mut pixels, stride as i32, w as i32, h as i32, 0.8, 0.0, 1.0, 1.0, 1.0,
        );
        // Mirrored halves agree.
        let row = 3 * w * stride;
        assert_eq!(pixels[row], pixels[row + (w - 1) * stride]);
        assert!(pixels[row + 1] > 0.0);

        let mut bottom = [0.0; 3];
        let mut top = [0.0; 3];
        sky_single_scattering_precompute_sun(0.8, 0.009, 0.0, 1.0, 1.0, &mut bottom, &mut top);
        assert!(bottom[1] > 0.0 && top[1] > 0.0);
        // Sun fully below the horizon: black.
        sky_single_scattering_precompute_sun(-0.5, 0.009, 0.0, 1.0, 1.0, &mut bottom, &mut top);
        assert_eq!(bottom, [0.0; 3]);
        assert_eq!(top, [0.0; 3]);
    }
}
