//! Port of upstream Blender file `intern/sky/source/sky_hosek.cpp`.
//!
//! Hosek-Wilkie sky model implementation as trimmed by Blender: the
//! coefficient "cooking" (quintic Bernstein interpolation over solar
//! elevation, bilinear over albedo/turbidity), the radiance distribution
//! function, wavelength interpolation, and the CIE XYZ allocator. The
//! spectral/alien/RGB/solar functions declared in the header have no
//! definition upstream and none here.
//!
//! The coefficient tables live in the sibling `sky_hosek_data_h` file;
//! until the files are module-wired they are passed in as slices
//! (`datasets_xyz` / `datasets_xyz_rad`, 3 channels each) instead of
//! being duplicated here.
//!
//! Deviation: upstream allocates the state with `malloc` and never
//! initialises the emission correction factors or the unused bands,
//! yet `radiance` multiplies by the sky factor. Here they start at the
//! documented default of 1.0 (and unused bands at 0.0).

pub const ORIGINAL_PATH: &str = "intern/sky/source/sky_hosek.cpp";
pub const ORIGINAL_LINES: u32 = 328;
pub const STATUS: &str = "written-partial: coefficient datasets injected as parameters pending module wiring; uninitialised-malloc fields initialised to documented defaults";

/// SPDX license of the original file.
pub const LICENSE: &str = "BSD-3-Clause";

pub const MATH_PI: f64 = 3.141592653589793;
pub const MATH_DEG_TO_RAD: f64 = MATH_PI / 180.0;
/// Angular radius of the terrestrial sun: half of 0.51 degrees.
pub const TERRESTRIAL_SOLAR_RADIUS: f64 = (0.51 * MATH_DEG_TO_RAD) / 2.0;

pub const NUM_BANDS: usize = 11;
pub type SkyArHosekSkyModelConfiguration = [f64; 9];

/// Stand-in for the state type from `sky_hosek.h` (duplicated until
/// module wiring; identical layout and defaults).
#[derive(Clone, Debug, PartialEq)]
pub struct SkyArHosekSkyModelState {
    pub configs: [SkyArHosekSkyModelConfiguration; NUM_BANDS],
    pub radiances: [f64; NUM_BANDS],
    pub turbidity: f64,
    pub solar_radius: f64,
    pub emission_correction_factor_sky: [f64; NUM_BANDS],
    pub emission_correction_factor_sun: [f64; NUM_BANDS],
    pub albedo: f64,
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

/// Quintic Bernstein basis weights for the 6 solar-elevation control
/// points, at normalised elevation `t` (cube root of elevation/(pi/2)).
fn elevation_weights(t: f64) -> [f64; 6] {
    let u = 1.0 - t;
    [
        u.powi(5),
        5.0 * u.powi(4) * t,
        10.0 * u.powi(3) * t.powi(2),
        10.0 * u.powi(2) * t.powi(3),
        5.0 * u * t.powi(4),
        t.powi(5),
    ]
}

/// One bilinear corner contribution: `weight * sum_k w[k] * matrix[..]`
/// for the 9 configuration parameters starting at `offset`, where the
/// 6 elevation rows are strided by 9.
fn cook_corner(
    dataset: &[f64],
    offset: usize,
    weight: f64,
    w: &[f64; 6],
    config: &mut SkyArHosekSkyModelConfiguration,
) {
    for i in 0..9 {
        let mut sum = 0.0;
        for k in 0..6 {
            sum += w[k] * dataset[offset + i + 9 * k];
        }
        config[i] += weight * sum;
    }
}

/// Original `ArHosekSkyModel_CookConfiguration`: interpolate one
/// channel's 9 parameters from its 1080-entry dataset over albedo
/// (0/1), turbidity (integer part selects the slab, fraction blends to
/// the next; turbidity 10 is the last slab and does not blend) and
/// solar elevation. Valid turbidity range is [1, 10], as upstream.
pub fn cook_configuration(
    dataset: &[f64],
    turbidity: f64,
    albedo: f64,
    solar_elevation: f64,
) -> SkyArHosekSkyModelConfiguration {
    let int_turbidity = turbidity as i32;
    let turbidity_rem = turbidity - int_turbidity as f64;
    let t = (solar_elevation / (MATH_PI / 2.0)).powf(1.0 / 3.0);
    let w = elevation_weights(t);
    let slab = 9 * 6; // entries per (albedo, turbidity) slab
    let low = (int_turbidity - 1) as usize;

    let mut config = [0.0; 9];
    // albedo 0 / 1, low turbidity
    cook_corner(dataset, slab * low, (1.0 - albedo) * (1.0 - turbidity_rem), &w, &mut config);
    cook_corner(dataset, slab * 10 + slab * low, albedo * (1.0 - turbidity_rem), &w, &mut config);
    if int_turbidity == 10 {
        return config;
    }
    // albedo 0 / 1, high turbidity
    cook_corner(dataset, slab * (low + 1), (1.0 - albedo) * turbidity_rem, &w, &mut config);
    cook_corner(
        dataset,
        slab * 10 + slab * (low + 1),
        albedo * turbidity_rem,
        &w,
        &mut config,
    );
    config
}

/// Original `ArHosekSkyModel_CookRadianceConfiguration`: same
/// interpolation for the single radiance scale of one channel
/// (120-entry dataset, 6 elevation values per slab).
pub fn cook_radiance_configuration(
    dataset: &[f64],
    turbidity: f64,
    albedo: f64,
    solar_elevation: f64,
) -> f64 {
    let int_turbidity = turbidity as i32;
    let turbidity_rem = turbidity - int_turbidity as f64;
    let t = (solar_elevation / (MATH_PI / 2.0)).powf(1.0 / 3.0);
    let w = elevation_weights(t);
    let low = (int_turbidity - 1) as usize;

    let corner = |offset: usize, weight: f64| -> f64 {
        weight * (0..6).map(|k| w[k] * dataset[offset + k]).sum::<f64>()
    };

    let mut res = corner(6 * low, (1.0 - albedo) * (1.0 - turbidity_rem));
    res += corner(6 * 10 + 6 * low, albedo * (1.0 - turbidity_rem));
    if int_turbidity == 10 {
        return res;
    }
    res += corner(6 * (low + 1), (1.0 - albedo) * turbidity_rem);
    res += corner(6 * 10 + 6 * (low + 1), albedo * turbidity_rem);
    res
}

/// Original `ArHosekSkyModel_GetRadianceInternal`: the Hosek-Wilkie
/// radiance distribution function (without the radiance scale factor).
/// `theta` is the angle from zenith, `gamma` the angle from the sun.
pub fn get_radiance_internal(
    configuration: &SkyArHosekSkyModelConfiguration,
    theta: f64,
    gamma: f64,
) -> f64 {
    let exp_m = (configuration[4] * gamma).exp();
    let cos_gamma = gamma.cos();
    let ray_m = cos_gamma * cos_gamma;
    let mie_m = (1.0 + cos_gamma * cos_gamma)
        / (1.0 + configuration[8] * configuration[8] - 2.0 * configuration[8] * cos_gamma)
            .powf(1.5);
    let zenith = theta.cos().sqrt();

    (1.0 + configuration[0] * (configuration[1] / (theta.cos() + 0.01)).exp())
        * (configuration[2]
            + configuration[3] * exp_m
            + configuration[5] * ray_m
            + configuration[6] * mie_m
            + configuration[7] * zenith)
}

/// Original `SKY_arhosekskymodelstate_free`: dropping the owned state.
pub fn arhosekskymodelstate_free(state: Box<SkyArHosekSkyModelState>) {
    drop(state);
}

/// Original `SKY_arhosekskymodel_radiance`: sky radiance at (`theta`,
/// `gamma`) for `wavelength` nm. Bands are centred every 40 nm from
/// 320 nm; at/above 760 nm (or below 280 nm) the result is 0, and
/// between bands the result is linearly interpolated (past the last
/// band it fades toward 0). Upstream quirk preserved: the truncating
/// band index maps [280, 320) nm onto band 0 with a negative
/// interpolation factor, which the `< 1e-6` check turns into the plain
/// band-0 value.
pub fn arhosekskymodel_radiance(
    state: &SkyArHosekSkyModelState,
    theta: f64,
    gamma: f64,
    wavelength: f64,
) -> f64 {
    let band = (wavelength - 320.0) / 40.0;
    let low_wl = band as i32;
    if !(0..11).contains(&low_wl) {
        return 0.0;
    }
    let low = low_wl as usize;
    let interp = band % 1.0;

    let val_low = get_radiance_internal(&state.configs[low], theta, gamma)
        * state.radiances[low]
        * state.emission_correction_factor_sky[low];
    if interp < 1e-6 {
        return val_low;
    }

    let mut result = (1.0 - interp) * val_low;
    if low + 1 < NUM_BANDS {
        result += interp
            * get_radiance_internal(&state.configs[low + 1], theta, gamma)
            * state.radiances[low + 1]
            * state.emission_correction_factor_sky[low + 1];
    }
    result
}

/// Original `SKY_arhosek_xyz_skymodelstate_alloc_init`: build a state
/// whose first 3 bands hold the CIE X, Y, Z configurations cooked from
/// the XYZ datasets (passed in; see module docs).
pub fn arhosek_xyz_skymodelstate_alloc_init(
    datasets_xyz: [&[f64]; 3],
    datasets_xyz_rad: [&[f64]; 3],
    turbidity: f64,
    albedo: f64,
    elevation: f64,
) -> Box<SkyArHosekSkyModelState> {
    let mut state = Box::new(SkyArHosekSkyModelState {
        solar_radius: TERRESTRIAL_SOLAR_RADIUS,
        turbidity,
        albedo,
        elevation,
        ..Default::default()
    });
    for channel in 0..3 {
        state.configs[channel] =
            cook_configuration(datasets_xyz[channel], turbidity, albedo, elevation);
        state.radiances[channel] =
            cook_radiance_configuration(datasets_xyz_rad[channel], turbidity, albedo, elevation);
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat_dataset(value: f64, len: usize) -> Vec<f64> {
        vec![value; len]
    }

    #[test]
    fn cooking_a_constant_dataset_is_constant() {
        // Bernstein weights sum to 1 and bilinear weights sum to 1, so a
        // constant table cooks to that constant at any parameters.
        let data = flat_dataset(2.5, 1080);
        for &(turb, alb, elev) in &[(1.0, 0.0, 0.0), (3.7, 0.4, 0.9), (10.0, 1.0, 1.57)] {
            let config = cook_configuration(&data, turb, alb, elev);
            assert!(config.iter().all(|c| (c - 2.5).abs() < 1e-12), "{config:?}");
        }
        let rad = flat_dataset(7.0, 120);
        assert!((cook_radiance_configuration(&rad, 5.25, 0.3, 0.6) - 7.0).abs() < 1e-12);
        assert!((cook_radiance_configuration(&rad, 10.0, 0.3, 0.6) - 7.0).abs() < 1e-12);
    }

    #[test]
    fn radiance_band_selection() {
        let mut state = SkyArHosekSkyModelState::default();
        // Configuration giving internal radiance 1 everywhere:
        // (1 + 0) * (1 + 0 + 0 + 0 + 0) with theta = 0.
        for config in &mut state.configs {
            config[2] = 1.0;
        }
        state.radiances = [2.0; NUM_BANDS];
        assert_eq!(arhosekskymodel_radiance(&state, 0.0, 0.5, 320.0), 2.0);
        assert_eq!(arhosekskymodel_radiance(&state, 0.0, 0.5, 340.0), 2.0);
        // Upstream truncation quirk: [280, 320) nm yields band 0.
        assert_eq!(arhosekskymodel_radiance(&state, 0.0, 0.5, 300.0), 2.0);
        assert_eq!(arhosekskymodel_radiance(&state, 0.0, 0.5, 200.0), 0.0);
        assert_eq!(arhosekskymodel_radiance(&state, 0.0, 0.5, 800.0), 0.0);
    }

    #[test]
    fn xyz_alloc_init_fills_three_channels() {
        let cfg = flat_dataset(1.0, 1080);
        let rad = flat_dataset(3.0, 120);
        let state = arhosek_xyz_skymodelstate_alloc_init(
            [&cfg, &cfg, &cfg],
            [&rad, &rad, &rad],
            4.0,
            0.2,
            0.8,
        );
        assert_eq!(state.solar_radius, TERRESTRIAL_SOLAR_RADIUS);
        assert_eq!(state.radiances[0], 3.0);
        assert_eq!(state.radiances[3], 0.0);
        assert!(state.configs[2].iter().all(|c| (c - 1.0).abs() < 1e-12));
        arhosekskymodelstate_free(state);
    }
}
