//! Port of upstream Blender file `intern/sky/source/sky_multiple_scattering.cpp`.
//!
//! Nishita sky with multiple-scattering approximation (converted from
//! Fernando Garcia Linan's ShaderToy / master's thesis): 4-wavelength
//! spectral rendering (630/560/490/430 nm) with analytical fits for
//! molecular/aerosol/ozone coefficients, a precomputed transmittance
//! LUT (256x64, bilinear), ground-bounce + fitted atmospheric multiple
//! scattering, energy-conserving in-scattering integration (Hillaire),
//! equirectangular texture and sun-disc precomputation.
//!
//! `Float2/3/4` and helpers are stand-ins duplicated from `sky_math.h`
//! until module wiring. LUT/texture rows are computed sequentially
//! with the original grain chunking instead of TBB.

pub const ORIGINAL_PATH: &str = "intern/sky/source/sky_multiple_scattering.cpp";
pub const ORIGINAL_LINES: u32 = 401;
pub const STATUS: &str = "written-partial: TBB row parallelism replaced by sequential chunking; sky_math types duplicated as stand-ins";

use std::ops::{Add, AddAssign, Div, Index, Mul, MulAssign, Neg, Sub};

pub const M_PI_F: f32 = 3.1415926535897932;
pub const M_PI_2_F: f32 = 1.5707963267948966;
pub const M_2PI_F: f32 = 6.2831853071795864;
pub const M_1_PI_F: f32 = 0.3183098861837067;
pub const M_1_4PI_F: f32 = 0.0795774715459476;

fn sqr(a: f32) -> f32 {
    a * a
}
fn safe_sqrtf(f: f32) -> f32 {
    f.max(0.0).sqrt()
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
fn saturate(a: f32) -> f32 {
    clamp(a, 0.0, 1.0)
}
fn mix<T>(x: T, y: T, a: f32) -> T
where
    T: Copy + Add<Output = T> + Sub<Output = T> + Mul<f32, Output = T>,
{
    x + (y - x) * a
}

/// Stand-in vector types from `sky_math.h`, generated with the same
/// operator set the original provides for each arity.
macro_rules! float_vec {
    ($name:ident, $($f:ident),+) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct $name { $(pub $f: f32),+ }
        impl $name {
            pub fn new($($f: f32),+) -> Self { Self { $($f),+ } }
            pub fn splat(value: f32) -> Self { Self { $($f: value),+ } }
            pub fn length_squared(self) -> f32 { 0.0 $(+ self.$f * self.$f)+ }
            pub fn length(self) -> f32 { self.length_squared().sqrt() }
            pub fn dot(a: Self, b: Self) -> f32 { 0.0 $(+ a.$f * b.$f)+ }
        }
        impl Add for $name {
            type Output = Self;
            fn add(self, b: Self) -> Self { Self::new($(self.$f + b.$f),+) }
        }
        impl AddAssign for $name {
            fn add_assign(&mut self, b: Self) { *self = *self + b; }
        }
        impl Sub for $name {
            type Output = Self;
            fn sub(self, b: Self) -> Self { Self::new($(self.$f - b.$f),+) }
        }
        impl Neg for $name {
            type Output = Self;
            fn neg(self) -> Self { Self::new($(-self.$f),+) }
        }
        impl Mul for $name {
            type Output = Self;
            fn mul(self, b: Self) -> Self { Self::new($(self.$f * b.$f),+) }
        }
        impl Mul<f32> for $name {
            type Output = Self;
            fn mul(self, b: f32) -> Self { Self::new($(self.$f * b),+) }
        }
        impl Mul<$name> for f32 {
            type Output = $name;
            fn mul(self, a: $name) -> $name { a * self }
        }
        impl Div<f32> for $name {
            type Output = Self;
            fn div(self, b: f32) -> Self { Self::new($(self.$f / b),+) }
        }
        impl Div for $name {
            type Output = Self;
            fn div(self, b: Self) -> Self { Self::new($(self.$f / b.$f),+) }
        }
    };
}
float_vec!(Float2, x, y);
float_vec!(Float3, x, y, z);
float_vec!(Float4, x, y, z, w);

impl MulAssign for Float4 {
    fn mul_assign(&mut self, b: Self) {
        *self = *self * b;
    }
}
impl Index<usize> for Float4 {
    type Output = f32;
    fn index(&self, i: usize) -> &f32 {
        match i {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            _ => &self.w,
        }
    }
}

fn make_float2(x: f32, y: f32) -> Float2 {
    Float2::new(x, y)
}
fn make_float3(x: f32, y: f32, z: f32) -> Float3 {
    Float3::new(x, y, z)
}
fn make_float4(x: f32, y: f32, z: f32, w: f32) -> Float4 {
    Float4::new(x, y, z, w)
}
fn exp_float4(a: Float4) -> Float4 {
    make_float4(a.x.exp(), a.y.exp(), a.z.exp(), a.w.exp())
}
fn max_float4(a: Float4, b: f32) -> Float4 {
    make_float4(a.x.max(b), a.y.max(b), a.z.max(b), a.w.max(b))
}
fn sun_direction(sun_cos_theta: f32) -> Float3 {
    make_float3(-(1.0 - sun_cos_theta * sun_cos_theta).sqrt(), 0.0, sun_cos_theta)
}
fn ray_sphere_intersection(pos: Float3, dir: Float3, radius: f32) -> f32 {
    let b = Float3::dot(pos, dir);
    let c = Float3::dot(pos, pos) - radius * radius;
    if c > 0.0 && b > 0.0 {
        return -1.0;
    }
    let d = b * b - c;
    if d < 0.0 {
        return -1.0;
    }
    if d >= b * b {
        -b + d.sqrt()
    } else {
        -b - d.sqrt()
    }
}

/* Earth's atmosphere parameters (distances in km). */
pub const GROUND_ALBEDO: Float4 = Float4 { x: 0.3, y: 0.3, z: 0.3, w: 0.3 };
pub const PHASE_ISOTROPIC: f32 = M_1_4PI_F;
pub const RAYLEIGH_PHASE_SCALE: f32 = (3.0 / 16.0) * M_1_PI_F;
pub const G: f32 = 0.8; // Aerosols anisotropy.
pub const SQR_G: f32 = G * G;
pub const EARTH_RADIUS: f32 = 6371.0; // km
pub const ATMOSPHERE_THICKNESS: f32 = 100.0; // km
pub const ATMOSPHERE_RADIUS: f32 = EARTH_RADIUS + ATMOSPHERE_THICKNESS;
pub const TRANSMITTANCE_STEPS: usize = 64;
pub const IN_SCATTERING_STEPS: usize = 64;

/* LUTs. */
pub const TRANSMITTANCE_RES_X: usize = 256;
pub const TRANSMITTANCE_RES_Y: usize = 64;

/* Spectral data sampled at 630, 560, 490, 430 nm for urban area. */
pub const SUN_SPECTRAL_IRRADIANCE: Float4 =
    Float4 { x: 1.679, y: 1.828, z: 1.986, w: 1.307 };
pub const MOLECULAR_SCATTERING_COEFFICIENT_BASE: Float4 =
    Float4 { x: 6.605e-3, y: 1.067e-2, z: 1.842e-2, w: 3.156e-2 };
pub const OZONE_ABSORPTION_CROSS_SECTION: Float4 =
    Float4 { x: 3.472e-25, y: 3.914e-25, z: 1.349e-25, w: 11.03e-27 };
/// Average ozone dobson of monthly mean values.
pub const OZONE_MEAN_DOBSON: f32 = 334.5;
pub const AEROSOL_ABSORPTION_CROSS_SECTION: Float4 =
    Float4 { x: 2.8722e-24, y: 4.6168e-24, z: 7.9706e-24, w: 1.3578e-23 };
pub const AEROSOL_SCATTERING_CROSS_SECTION: Float4 =
    Float4 { x: 1.5908e-22, y: 1.7711e-22, z: 2.0942e-22, w: 2.4033e-22 };
pub const AEROSOL_BASE_DENSITY: f32 = 1.3681e20;
pub const AEROSOL_BACKGROUND_DENSITY: f32 = 2e6;
pub const AEROSOL_HEIGHT_SCALE: f32 = 0.73;
/// Spectral to XYZ space conversion matrix (one column per sample).
pub const SPECTRAL_XYZ: [Float3; 4] = [
    Float3 { x: 53.386917738564668023, y: 22.981337506691024754, z: 0.0 },
    Float3 { x: 43.904844466369358263, y: 71.347795700053393866, z: 0.102506867965741307 },
    Float3 { x: 1.6137278251608962005, y: 18.422960591455485011, z: 31.742921188390805758 },
    Float3 { x: 20.762668673810577145, y: 2.3614213523314368527, z: 110.48009643252140334 },
];

pub fn molecular_phase_function(cos_theta: f32) -> f32 {
    RAYLEIGH_PHASE_SCALE * (1.0 + sqr(cos_theta))
}

pub fn aerosol_phase_function(cos_theta: f32) -> f32 {
    // Note: callers pass cos_theta = dot(-ray_dir, sun_dir), hence the
    // plus sign where the Henyey-Greenstein form usually has a minus.
    let den = 1.0 + SQR_G + 2.0 * G * cos_theta;
    M_1_4PI_F * (1.0 - SQR_G) / (den * den.sqrt())
}

pub fn get_molecular_scattering_coefficient(h: f32) -> Float4 {
    MOLECULAR_SCATTERING_COEFFICIENT_BASE * (-0.07771971 * h.powf(1.16364243)).exp()
}

pub fn get_molecular_absorption_coefficient(h: f32) -> Float4 {
    let log_h = h.max(1e-4).ln();
    let density = 3.78547397e20 * (-sqr(log_h - 3.22261) * 5.55555555 - log_h).exp();
    OZONE_ABSORPTION_CROSS_SECTION * OZONE_MEAN_DOBSON * density
}

pub fn get_aerosol_density(h: f32) -> f32 {
    let division = AEROSOL_BACKGROUND_DENSITY / AEROSOL_BASE_DENSITY;
    AEROSOL_BASE_DENSITY * ((-h / AEROSOL_HEIGHT_SCALE).exp() + division)
}

pub fn spectral_to_xyz(l: Float4) -> Float3 {
    let mut xyz = make_float3(0.0, 0.0, 0.0);
    for i in 0..4 {
        xyz += SPECTRAL_XYZ[i] * l[i];
    }
    xyz
}

/// Precomputed data + evaluation, original `SkyMultipleScattering`.
pub struct SkyMultipleScattering {
    /// Row-major `[TRANSMITTANCE_RES_Y][TRANSMITTANCE_RES_X]` LUT.
    transmittance_lut: Vec<Float4>,
    air_density: f32,
    aerosol_density: f32,
    ozone_density: f32,
}

impl SkyMultipleScattering {
    pub fn new(air_density: f32, aerosol_density: f32, ozone_density: f32) -> Self {
        Self {
            transmittance_lut: vec![
                Float4::splat(0.0);
                TRANSMITTANCE_RES_X * TRANSMITTANCE_RES_Y
            ],
            air_density,
            aerosol_density,
            ozone_density,
        }
    }

    fn lut(&self, x: usize, y: usize) -> Float4 {
        self.transmittance_lut[y * TRANSMITTANCE_RES_X + x]
    }

    /// Atmosphere transmittance from the given altitude to the sun,
    /// ray-marched directly (also used to fill the LUT).
    pub fn get_transmittance(&self, cos_theta: f32, normalized_altitude: f32) -> Float4 {
        let sun_dir = sun_direction(cos_theta);
        let distance_to_earth_center =
            mix(EARTH_RADIUS, ATMOSPHERE_RADIUS, normalized_altitude);
        let ray_origin = make_float3(0.0, 0.0, distance_to_earth_center);
        let t_d = ray_sphere_intersection(ray_origin, sun_dir, ATMOSPHERE_RADIUS);
        let t_step = t_d / TRANSMITTANCE_STEPS as f32;

        let mut result = Float4::splat(0.0);
        for step in 0..TRANSMITTANCE_STEPS {
            let t = (step as f32 + 0.5) * t_step;
            let x_t = ray_origin + sun_dir * t;
            let altitude = (x_t.length() - EARTH_RADIUS).max(0.0);
            let (aerosol_absorption, aerosol_scattering, molecular_absorption, molecular_scattering) =
                self.get_atmosphere_collision_coefficients(altitude);
            let extinction =
                aerosol_absorption + aerosol_scattering + molecular_absorption + molecular_scattering;
            result += extinction * t_step;
        }
        exp_float4(-result)
    }

    /// In-scattered radiance for the given ray. Requires
    /// `precompute_lut` to have been called.
    pub fn get_inscattering(
        &self,
        sun_dir: Float3,
        ray_origin: Float3,
        ray_dir: Float3,
        t_d: f32,
    ) -> Float4 {
        let cos_theta = Float3::dot(-ray_dir, sun_dir);
        let molecular_phase = molecular_phase_function(cos_theta);
        let aerosol_phase = aerosol_phase_function(cos_theta);
        let dt = t_d / IN_SCATTERING_STEPS as f32;
        let mut l_inscattering = Float4::splat(0.0);
        let mut transmittance = Float4::splat(1.0);
        for i in 0..IN_SCATTERING_STEPS {
            let t = (i as f32 + 0.5) * dt;
            let x_t = ray_origin + ray_dir * t;
            let distance_to_earth_center = x_t.length();
            let zenith_dir = x_t / distance_to_earth_center;
            let altitude = (distance_to_earth_center - EARTH_RADIUS).max(0.0);
            let normalized_altitude = altitude / ATMOSPHERE_THICKNESS;
            let sample_cos_theta = Float3::dot(zenith_dir, sun_dir);
            let (aerosol_absorption, aerosol_scattering, molecular_absorption, molecular_scattering) =
                self.get_atmosphere_collision_coefficients(altitude);
            let extinction =
                aerosol_absorption + aerosol_scattering + molecular_absorption + molecular_scattering;
            let transmittance_to_sun =
                self.lookup_transmittance(sample_cos_theta, normalized_altitude);
            let ms = self.lookup_multiscattering(
                sample_cos_theta,
                normalized_altitude,
                distance_to_earth_center,
            );
            let s = SUN_SPECTRAL_IRRADIANCE
                * (molecular_scattering * (molecular_phase * transmittance_to_sun + ms)
                    + aerosol_scattering * (aerosol_phase * transmittance_to_sun + ms));
            let step_transmittance = exp_float4(-dt * extinction);
            // Energy-conserving analytical integration (Hillaire,
            // "Physically Based Sky, Atmosphere and Cloud Rendering
            // in Frostbite").
            let cut_ext = max_float4(extinction, 1e-7);
            let s_int = (s - s * step_transmittance) / cut_ext;
            l_inscattering = l_inscattering + transmittance * s_int;
            transmittance *= step_transmittance;
        }
        l_inscattering
    }

    /// Precompute the transmittance LUT. Must be called before
    /// `get_inscattering`. Sequential chunking, original grain of 4 rows.
    pub fn precompute_lut(&mut self) {
        let mut begin = 0;
        while begin < TRANSMITTANCE_RES_Y {
            let end = (begin + 4).min(TRANSMITTANCE_RES_Y);
            for y in begin..end {
                for x in 0..TRANSMITTANCE_RES_X {
                    let uv = make_float2(
                        x as f32 / (TRANSMITTANCE_RES_X - 1) as f32,
                        y as f32 / (TRANSMITTANCE_RES_Y - 1) as f32,
                    );
                    let value = self.get_transmittance(uv.x * 2.0 - 1.0, uv.y);
                    self.transmittance_lut[y * TRANSMITTANCE_RES_X + x] = value;
                }
            }
            begin = end;
        }
    }

    /// Absorption/scattering coefficients at the given altitude (km):
    /// (aerosol absorption, aerosol scattering, molecular absorption,
    /// molecular scattering).
    fn get_atmosphere_collision_coefficients(
        &self,
        altitude: f32,
    ) -> (Float4, Float4, Float4, Float4) {
        let local_aerosol_density = get_aerosol_density(altitude) * self.aerosol_density;
        (
            AEROSOL_ABSORPTION_CROSS_SECTION * local_aerosol_density,
            AEROSOL_SCATTERING_CROSS_SECTION * local_aerosol_density,
            get_molecular_absorption_coefficient(altitude) * self.ozone_density,
            get_molecular_scattering_coefficient(altitude) * self.air_density,
        )
    }

    fn lookup_multiscattering(
        &self,
        cos_theta: f32,
        normalized_height: f32,
        d: f32,
    ) -> Float4 {
        // Solid angle subtended by the planet from distance d.
        let omega = M_2PI_F * (1.0 - safe_sqrtf(1.0 - sqr(EARTH_RADIUS / d)));
        let t_to_ground = self.lookup_transmittance_at_ground(cos_theta);
        // T(Ground,Sample) from T(Ground,Sun) / T(Sample,Sun) via the LUT.
        let t_ground_to_sample =
            self.lookup_transmittance_to_sun(0.0) / self.lookup_transmittance_to_sun(normalized_height);
        // 2nd order scattering from the ground.
        let l_ground = PHASE_ISOTROPIC
            * omega
            * (GROUND_ALBEDO * M_1_PI_F)
            * t_to_ground
            * t_ground_to_sample
            * cos_theta;
        // Fit of Earth's multiple scattering from the atmosphere.
        let l_ms = 0.02
            * make_float4(0.217, 0.347, 0.594, 1.0)
            * (1.0 / (1.0 + 5.0 * (-17.92 * cos_theta).exp()));
        l_ms + l_ground
    }

    /// Bilinear transmittance LUT lookup.
    fn lookup_transmittance(&self, cos_theta: f32, normalized_altitude: f32) -> Float4 {
        let u = saturate(cos_theta * 0.5 + 0.5);
        let v = saturate(normalized_altitude);
        let x = (TRANSMITTANCE_RES_X - 1) as f32 * u;
        let y = (TRANSMITTANCE_RES_Y - 1) as f32 * v;
        let x1 = x as usize;
        let y1 = y as usize;
        let x2 = (x1 + 1).min(TRANSMITTANCE_RES_X - 1);
        let y2 = (y1 + 1).min(TRANSMITTANCE_RES_Y - 1);
        let fx = x - x1 as f32;
        let fy = y - y1 as f32;
        let bottom = mix(self.lut(x1, y1), self.lut(x2, y1), fx);
        let top = mix(self.lut(x1, y2), self.lut(x2, y2), fx);
        mix(bottom, top, fy)
    }

    /// `lookup_transmittance` specialised to ground level (y = 0).
    fn lookup_transmittance_at_ground(&self, cos_theta: f32) -> Float4 {
        let u = saturate(cos_theta * 0.5 + 0.5);
        let x = (TRANSMITTANCE_RES_X - 1) as f32 * u;
        let x1 = x as usize;
        let x2 = (x1 + 1).min(TRANSMITTANCE_RES_X - 1);
        let fx = x - x1 as f32;
        mix(self.lut(x1, 0), self.lut(x2, 0), fx)
    }

    /// `lookup_transmittance` specialised to the sun direction
    /// (x = last column, cos_theta = 1).
    fn lookup_transmittance_to_sun(&self, normalized_altitude: f32) -> Float4 {
        let v = saturate(normalized_altitude);
        let y = (TRANSMITTANCE_RES_Y - 1) as f32 * v;
        let x = TRANSMITTANCE_RES_X - 1;
        let y1 = y as usize;
        let y2 = (y1 + 1).min(TRANSMITTANCE_RES_Y - 1);
        let fy = y - y1 as f32;
        mix(self.lut(x, y1), self.lut(x, y2), fy)
    }
}

/// Original `SKY_multiple_scattering_precompute_texture`.
#[allow(clippy::too_many_arguments)]
pub fn sky_multiple_scattering_precompute_texture(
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
    let mut sms = SkyMultipleScattering::new(air_density, aerosol_density, ozone_density);
    sms.precompute_lut();

    // Clamp altitude (metres -> km) to avoid numerical issues.
    let altitude = clamp(altitude, 1.0, 99999.0) / 1000.0;
    let half_width = width / 2;
    let sun_zenith_cos_angle = (M_PI_2_F - sun_elevation).cos();
    let sun_dir = sun_direction(sun_zenith_cos_angle);
    let rows_per_task = (1024 / width).max(1);

    let mut begin = 0;
    while begin < height {
        let end = (begin + rows_per_task).min(height);
        for y in begin..end {
            for x in 0..half_width {
                let uv = make_float2(
                    (x as f32 + 0.5) / width as f32,
                    (y as f32 + 0.5) / height as f32,
                );
                let azimuth = M_2PI_F * uv.x;
                // Non-linear elevation mapping: more texels at horizon.
                let l = uv.y * 2.0 - 1.0;
                // [-pi/2, pi/2]
                let elev = sqr(l).copysign(l) * M_PI_2_F;
                let ray_dir = make_float3(
                    elev.cos() * azimuth.cos(),
                    elev.cos() * azimuth.sin(),
                    elev.sin(),
                );
                let ray_origin = make_float3(0.0, 0.0, EARTH_RADIUS + altitude);
                let atmos_dist =
                    ray_sphere_intersection(ray_origin, ray_dir, ATMOSPHERE_RADIUS);
                let ground_dist = ray_sphere_intersection(ray_origin, ray_dir, EARTH_RADIUS);
                let t_d = if ground_dist < 0.0 { atmos_dist } else { ground_dist };
                let sky = spectral_to_xyz(sms.get_inscattering(sun_dir, ray_origin, ray_dir, t_d));

                let row = y * width * stride;
                let pos_x = row + x * stride;
                pixels[pos_x] = sky.x;
                pixels[pos_x + 1] = sky.y;
                pixels[pos_x + 2] = sky.z;
                // Mirror pixels.
                let mirror_x = row + (width - x - 1) * stride;
                pixels[mirror_x] = sky.x;
                pixels[mirror_x + 1] = sky.y;
                pixels[mirror_x + 2] = sky.z;
            }
        }
        begin = end;
    }
}

/// Original `SKY_multiple_scattering_precompute_sun`: XYZ radiance at
/// the bottom and top of the sun disc.
#[allow(clippy::too_many_arguments)]
pub fn sky_multiple_scattering_precompute_sun(
    sun_elevation: f32,
    angular_diameter: f32,
    altitude: f32,
    air_density: f32,
    aerosol_density: f32,
    ozone_density: f32,
    r_pixel_bottom: &mut [f32; 3],
    r_pixel_top: &mut [f32; 3],
) {
    let sms = SkyMultipleScattering::new(air_density, aerosol_density, ozone_density);
    let altitude = clamp(altitude, 1.0, 99999.0) / 1000.0;
    let half_angular = angular_diameter / 2.0;
    let solid_angle = M_2PI_F * (1.0 - half_angular.cos());
    let normalized_altitude = altitude / ATMOSPHERE_THICKNESS;

    let get_sun_xyz = |elevation: f32| -> Float3 {
        let sun_zenith_cos_angle = (M_PI_2_F - elevation).cos();
        let transmittance_to_sun =
            sms.get_transmittance(sun_zenith_cos_angle, normalized_altitude);
        let spectrum = SUN_SPECTRAL_IRRADIANCE * transmittance_to_sun / solid_angle;
        spectral_to_xyz(spectrum)
    };
    let bottom = get_sun_xyz(sun_elevation - half_angular);
    let top = get_sun_xyz(sun_elevation + half_angular);

    *r_pixel_bottom = [bottom.x, bottom.y, bottom.z];
    *r_pixel_top = [top.x, top.y, top.z];
}

/// Original `SKY_earth_intersection_angle`: angle between the horizon
/// plane and the tangent line to Earth from `altitude` metres.
pub fn sky_earth_intersection_angle(altitude: f32) -> f32 {
    M_PI_2_F - (EARTH_RADIUS / (EARTH_RADIUS + altitude / 1000.0)).asin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phases_and_coefficients() {
        assert!(molecular_phase_function(0.0) > 0.0);
        // cos_theta here is dot(-ray, sun): forward scattering is -1.
        assert!(aerosol_phase_function(-1.0) > aerosol_phase_function(1.0));
        assert!(get_aerosol_density(0.0) > get_aerosol_density(10.0));
        let xyz = spectral_to_xyz(Float4::splat(0.0));
        assert_eq!(xyz, make_float3(0.0, 0.0, 0.0));
    }

    #[test]
    fn transmittance_bounds() {
        let sms = SkyMultipleScattering::new(1.0, 1.0, 1.0);
        // Sun at zenith from the ground: most light gets through.
        let t = sms.get_transmittance(1.0, 0.0);
        assert!(t.x > 0.5 && t.x <= 1.0);
        // Blue (430 nm) is attenuated more than red (630 nm).
        assert!(t.w < t.x);
        // From the top of the atmosphere: nearly no attenuation.
        let t_top = sms.get_transmittance(1.0, 1.0);
        assert!(t_top.w > t.w);
    }

    #[test]
    fn texture_sun_and_horizon_angle() {
        let (w, h, stride) = (8usize, 4usize, 4usize);
        let mut pixels = vec![0.0f32; w * h * stride];
        sky_multiple_scattering_precompute_texture(
            &mut pixels, stride as i32, w as i32, h as i32, 0.8, 0.0, 1.0, 1.0, 1.0,
        );
        let row = 3 * w * stride; // near zenith
        assert!(pixels[row + 1] > 0.0);
        assert_eq!(pixels[row], pixels[row + (w - 1) * stride]);

        let mut bottom = [0.0; 3];
        let mut top = [0.0; 3];
        sky_multiple_scattering_precompute_sun(
            0.8, 0.009, 0.0, 1.0, 1.0, 1.0, &mut bottom, &mut top,
        );
        assert!(bottom[1] > 0.0 && top[1] >= bottom[1]);

        assert_eq!(sky_earth_intersection_angle(0.0), 0.0);
        assert!(sky_earth_intersection_angle(10000.0) > 0.0);
    }
}
