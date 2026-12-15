//! Port of upstream Blender file `intern/sky/include/sky_hosek.h`.
//!
//! Hosek-Wilkie analytic sky-dome model (SIGGRAPH 2012 / IEEE CG&A
//! 2013, version 1.4a): state type plus the declared API. Most of the
//! original header is usage documentation, summarised here:
//!
//! * One state per spectral band (or 3 for CIE XYZ / linear sRGB).
//!   Initialise with turbidity, ground albedo in [0, 1] and solar
//!   elevation in radians; sample radiance for a view direction given
//!   by `theta` (angle from zenith) and `gamma` (angle from the sun).
//! * Spectral output is in W/(m^2 sr nm); XYZ is a CIE 2-degree
//!   conversion of the spectral data (Y * 683 = luminance in lm).
//! * The solar-radiance function returns direct sun emission plus
//!   in-scattered light over the disc, including limb darkening; it
//!   needs several samples across the disc for a correct power estimate
//!   and was spectral-only in this release.
//! * "Alien world" initialisation rescales the wavebands to a blackbody
//!   star of a given temperature/intensity and derives a plausible
//!   solar radius (read back from the state); sky luminance patterns
//!   themselves are not re-parameterised by solar radius, so very large
//!   suns are outside the model's validity.
//!
//! Upstream Blender trims the implementation: only the XYZ allocator,
//! the spectral radiance sampler and the free function are defined in
//! `sky_hosek.cpp`; the spectral/alien/RGB/tristim/solar entry points
//! below are declared but have no definition there. They are kept as
//! trait methods to mirror the header faithfully.

pub const ORIGINAL_PATH: &str = "intern/sky/include/sky_hosek.h";
pub const ORIGINAL_LINES: u32 = 400;
pub const STATUS: &str = "written";

/// SPDX license of the original file.
pub const LICENSE: &str = "BSD-3-Clause";

/// Number of spectral bands in the full model (320..720 nm, 40 nm steps).
pub const NUM_BANDS: usize = 11;

/// Original `SKY_ArHosekSkyModelConfiguration`: the 9 fitted parameters
/// (A..I) of the radiance distribution function for one band.
pub type SkyArHosekSkyModelConfiguration = [f64; 9];

/// Original `SKY_ArHosekSkyModelState`: precomputed model data.
///
/// `emission_correction_factor_sky` / `_sun` rescale each band when the
/// illuminating star differs from the Sun (1.0 in normal terrestrial
/// use); separate factors exist because the solar disc may have a
/// different angular size. Users should only manipulate this through
/// the alloc-init / free functions.
#[derive(Clone, Debug, PartialEq)]
pub struct SkyArHosekSkyModelState {
    pub configs: [SkyArHosekSkyModelConfiguration; NUM_BANDS],
    pub radiances: [f64; NUM_BANDS],
    pub turbidity: f64,
    /// Angular radius of the sun (radians).
    pub solar_radius: f64,
    pub emission_correction_factor_sky: [f64; NUM_BANDS],
    pub emission_correction_factor_sun: [f64; NUM_BANDS],
    pub albedo: f64,
    /// Solar elevation (radians).
    pub elevation: f64,
}

impl Default for SkyArHosekSkyModelState {
    fn default() -> Self {
        Self {
            configs: [[0.0; 9]; NUM_BANDS],
            radiances: [0.0; NUM_BANDS],
            turbidity: 0.0,
            solar_radius: 0.0,
            emission_correction_factor_sky: [1.0; NUM_BANDS],
            emission_correction_factor_sun: [1.0; NUM_BANDS],
            albedo: 0.0,
            elevation: 0.0,
        }
    }
}

/// The functions declared by the original header. Allocation returns an
/// owned boxed state (the C `alloc_init`/`free` pair); radiance
/// functions take the state by reference.
pub trait HosekSkyApi {
    /// `SKY_arhosekskymodelstate_alloc_init` (spectral, terrestrial).
    /// Declared upstream, not defined in Blender's trimmed `.cpp`.
    fn alloc_init(
        &self,
        solar_elevation: f64,
        atmospheric_turbidity: f64,
        ground_albedo: f64,
    ) -> Box<SkyArHosekSkyModelState>;

    /// `SKY_arhosekskymodelstate_alienworld_alloc_init`: like
    /// `alloc_init` but for a star of the given surface temperature
    /// (kelvin) and intensity relative to Earth's solar irradiance.
    /// Declared upstream, not defined in Blender's trimmed `.cpp`.
    fn alienworld_alloc_init(
        &self,
        solar_elevation: f64,
        solar_intensity: f64,
        solar_surface_temperature_kelvin: f64,
        atmospheric_turbidity: f64,
        ground_albedo: f64,
    ) -> Box<SkyArHosekSkyModelState>;

    /// `SKY_arhosekskymodelstate_free`: in Rust, dropping the box.
    fn free(&self, state: Box<SkyArHosekSkyModelState>) {
        drop(state);
    }

    /// `SKY_arhosekskymodel_radiance`: sky-dome radiance at (`theta`,
    /// `gamma`) for `wavelength` nm, interpolated between bands.
    fn radiance(
        &self,
        state: &SkyArHosekSkyModelState,
        theta: f64,
        gamma: f64,
        wavelength: f64,
    ) -> f64;

    /// `SKY_arhosek_xyz_skymodelstate_alloc_init` (CIE XYZ, 3 channels).
    /// Note the argument order differs from the spectral allocator.
    fn xyz_alloc_init(
        &self,
        turbidity: f64,
        albedo: f64,
        elevation: f64,
    ) -> Box<SkyArHosekSkyModelState>;

    /// `SKY_arhosek_rgb_skymodelstate_alloc_init` (linear sRGB).
    /// Declared upstream, not defined in Blender's trimmed `.cpp`.
    fn rgb_alloc_init(
        &self,
        turbidity: f64,
        albedo: f64,
        elevation: f64,
    ) -> Box<SkyArHosekSkyModelState>;

    /// `SKY_arhosek_tristim_skymodel_radiance`: XYZ/RGB channel radiance.
    /// Declared upstream, not defined in Blender's trimmed `.cpp`.
    fn tristim_radiance(
        &self,
        state: &SkyArHosekSkyModelState,
        theta: f64,
        gamma: f64,
        channel: i32,
    ) -> f64;

    /// `SKY_arhosekskymodel_solar_radiance`: complete sky + sun radiance
    /// including limb darkening (spectral only; see module docs).
    /// Declared upstream, not defined in Blender's trimmed `.cpp`.
    fn solar_radiance(
        &self,
        state: &SkyArHosekSkyModelState,
        theta: f64,
        gamma: f64,
        wavelength: f64,
    ) -> f64;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_state_correction_factors_are_unity() {
        let state = SkyArHosekSkyModelState::default();
        assert_eq!(state.configs.len(), 11);
        assert!(state.emission_correction_factor_sky.iter().all(|&f| f == 1.0));
        assert!(state.emission_correction_factor_sun.iter().all(|&f| f == 1.0));
    }
}
