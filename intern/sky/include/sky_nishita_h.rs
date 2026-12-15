//! Port of upstream Blender file `intern/sky/include/sky_nishita.h`.
//!
//! Public API of the Nishita sky model: precompute an equirectangular
//! sky texture (CIE XYZ per pixel) and the sun-disc radiance, in either
//! the single-scattering or the multiple-scattering variant. The C
//! functions are expressed as a trait so implementations in the sibling
//! single/multiple-scattering files can be wired in later; parameter
//! order and meaning match the original.

pub const ORIGINAL_PATH: &str = "intern/sky/include/sky_nishita.h";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

/// SPDX license of the original file.
pub const LICENSE: &str = "GPL-2.0-or-later";

/// The five entry points declared by the original header.
///
/// Texture functions write `width * height` pixels into `pixels`, each
/// pixel occupying `stride` floats of which the first three are CIE XYZ.
/// Angles are in radians, `altitude` in metres, and the three densities
/// are dimensionless multipliers (1.0 = Earth-like defaults).
pub trait NishitaSkyApi {
    /// `SKY_single_scattering_precompute_texture`
    #[allow(clippy::too_many_arguments)]
    fn single_scattering_precompute_texture(
        &self,
        pixels: &mut [f32],
        stride: i32,
        width: i32,
        height: i32,
        sun_elevation: f32,
        altitude: f32,
        air_density: f32,
        aerosol_density: f32,
        ozone_density: f32,
    );

    /// `SKY_single_scattering_precompute_sun`: XYZ radiance at the bottom
    /// and top of the sun disc. Note this variant takes no ozone density.
    #[allow(clippy::too_many_arguments)]
    fn single_scattering_precompute_sun(
        &self,
        sun_elevation: f32,
        angular_diameter: f32,
        altitude: f32,
        air_density: f32,
        aerosol_density: f32,
        r_pixel_bottom: &mut [f32; 3],
        r_pixel_top: &mut [f32; 3],
    );

    /// `SKY_multiple_scattering_precompute_texture`
    #[allow(clippy::too_many_arguments)]
    fn multiple_scattering_precompute_texture(
        &self,
        pixels: &mut [f32],
        stride: i32,
        width: i32,
        height: i32,
        sun_elevation: f32,
        altitude: f32,
        air_density: f32,
        aerosol_density: f32,
        ozone_density: f32,
    );

    /// `SKY_multiple_scattering_precompute_sun`
    #[allow(clippy::too_many_arguments)]
    fn multiple_scattering_precompute_sun(
        &self,
        sun_elevation: f32,
        angular_diameter: f32,
        altitude: f32,
        air_density: f32,
        aerosol_density: f32,
        ozone_density: f32,
        r_pixel_bottom: &mut [f32; 3],
        r_pixel_top: &mut [f32; 3],
    );

    /// `SKY_earth_intersection_angle`: angle (radians) between the local
    /// horizon plane and the line from a viewpoint at `altitude` metres
    /// tangent to the Earth's surface; used to place the horizon.
    fn earth_intersection_angle(&self, altitude: f32) -> f32;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NullSky;

    impl NishitaSkyApi for NullSky {
        fn single_scattering_precompute_texture(
            &self, _p: &mut [f32], _s: i32, _w: i32, _h: i32,
            _e: f32, _a: f32, _air: f32, _aer: f32, _oz: f32,
        ) {
        }
        fn single_scattering_precompute_sun(
            &self, _e: f32, _d: f32, _a: f32, _air: f32, _aer: f32,
            bottom: &mut [f32; 3], top: &mut [f32; 3],
        ) {
            *bottom = [0.0; 3];
            *top = [0.0; 3];
        }
        fn multiple_scattering_precompute_texture(
            &self, _p: &mut [f32], _s: i32, _w: i32, _h: i32,
            _e: f32, _a: f32, _air: f32, _aer: f32, _oz: f32,
        ) {
        }
        fn multiple_scattering_precompute_sun(
            &self, _e: f32, _d: f32, _a: f32, _air: f32, _aer: f32, _oz: f32,
            bottom: &mut [f32; 3], top: &mut [f32; 3],
        ) {
            *bottom = [0.0; 3];
            *top = [0.0; 3];
        }
        fn earth_intersection_angle(&self, _altitude: f32) -> f32 {
            0.0
        }
    }

    #[test]
    fn trait_is_implementable() {
        let mut bottom = [1.0; 3];
        let mut top = [1.0; 3];
        NullSky.single_scattering_precompute_sun(
            0.5, 0.01, 0.0, 1.0, 1.0, &mut bottom, &mut top,
        );
        assert_eq!(bottom, [0.0; 3]);
        assert_eq!(NullSky.earth_intersection_angle(1000.0), 0.0);
    }
}
