//! Ocean wave spectra: Pierson-Moskowitz, JONSWAP and TMA models.
//!
//! All three share an alpha/beta spectral shape; JONSWAP adds peak
//! sharpening and TMA adds a shallow-water depth correction on top of
//! JONSWAP. A common wind-alignment/reflection-damping factor is applied
//! last. Self-contained: the few ocean parameters used are duplicated here.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/ocean_spectrum.cc";
pub const ORIGINAL_LINES: u32 = 207;
pub const STATUS: &str = "written";

const GRAVITY: f32 = 9.81;

/// Parameters the spectra read from the ocean state.
#[derive(Clone, Copy, Debug)]
pub struct SpectrumParams {
    /// Wind speed.
    pub wind_velocity: f32,
    pub depth: f32,
    /// Unit wind direction.
    pub wind_x: f32,
    pub wind_z: f32,
    pub wind_alignment: f32,
    pub damp_reflections: f32,
    /// JONSWAP fetch distance.
    pub fetch_jonswap: f32,
    /// JONSWAP peak sharpening (already scaled by 10 upstream).
    pub sharpen_peak_jonswap: f32,
}

impl Default for SpectrumParams {
    fn default() -> Self {
        Self {
            wind_velocity: 10.0,
            depth: 200.0,
            wind_x: 1.0,
            wind_z: 0.0,
            wind_alignment: 0.0,
            damp_reflections: 0.5,
            fetch_jonswap: 100_000.0,
            sharpen_peak_jonswap: 33.0,
        }
    }
}

/// Shared alpha/beta shape behind the PM, JONSWAP and TMA models.
fn alpha_beta_spectrum(alpha: f32, beta: f32, gamma: f32, omega: f32, peak_omega: f32) -> f32 {
    (alpha * gamma.sqrt() / omega.powf(5.0)) * (-beta * (peak_omega / omega).powf(4.0)).exp()
}

/// JONSWAP peak-sharpening factor; width differs below/above the peak.
fn peak_sharpen(omega: f32, peak_omega: f32, gamma: f32) -> f32 {
    let sigma = if omega < peak_omega { 0.07 } else { 0.09 };
    let ratio = (omega - peak_omega) / (sigma * peak_omega);
    gamma.powf((-ratio * ratio / 2.0).exp())
}

/// Bias energy toward the wind direction and damp reflected waves.
fn wind_and_damp(p: &SpectrumParams, kx: f32, kz: f32, value: f32) -> f32 {
    let k2 = kx * kx + kz * kz;
    let inv_k2 = 1.0 / k2;
    // Note: upstream divides by k^2, not |k|, so this is not a true cosine.
    let k_dot_w = kx * inv_k2 * p.wind_x + kz * inv_k2 * p.wind_z;
    let mut result = value * k_dot_w.abs().powf(p.wind_alignment);
    if k_dot_w < 0.0 && p.wind_alignment > 0.0 {
        result *= p.damp_reflections;
    }
    result
}

/// Angular frequency from the finite-depth dispersion relation.
fn omega_for(p: &SpectrumParams, k_mag: f32) -> f32 {
    (GRAVITY * k_mag * (k_mag * p.depth).tanh()).sqrt()
}

/// Raw JONSWAP value (before wind/damping) at squared wave number `k2`.
fn jonswap(p: &SpectrumParams, k2: f32) -> f32 {
    let omega = omega_for(p, k2.sqrt());
    let gamma = p.sharpen_peak_jonswap.clamp(1.0, 6.0);
    // Dimensionless fetch; upstream deliberately uses sqrt(wind speed).
    let dimensionless_fetch = (GRAVITY * p.fetch_jonswap / p.wind_velocity.sqrt()).abs();
    let alpha = 0.076 * dimensionless_fetch.powf(-0.22);
    let peak_omega = std::f32::consts::TAU
        * 3.5
        * (GRAVITY / p.wind_velocity).abs()
        * dimensionless_fetch.powf(-0.33);
    let value = alpha_beta_spectrum(alpha, 1.25, GRAVITY, omega, peak_omega);
    value * peak_sharpen(omega, peak_omega, gamma)
}

/// Pierson-Moskowitz spectrum (fully developed sea).
pub fn spectrum_pierson_moskowitz(p: &SpectrumParams, kx: f32, kz: f32) -> f32 {
    let k2 = kx * kx + kz * kz;
    if k2 == 0.0 {
        return 0.0; // no DC component
    }
    let peak_omega = 0.87 * GRAVITY / p.wind_velocity;
    let omega = omega_for(p, k2.sqrt());
    let value = alpha_beta_spectrum(0.0081, 1.291, GRAVITY, omega, peak_omega);
    wind_and_damp(p, kx, kz, value)
}

/// JONSWAP spectrum (fetch-limited sea).
pub fn spectrum_jonswap(p: &SpectrumParams, kx: f32, kz: f32) -> f32 {
    let k2 = kx * kx + kz * kz;
    if k2 == 0.0 {
        return 0.0;
    }
    wind_and_damp(p, kx, kz, jonswap(p, k2))
}

/// Texel-Marsen-Arsloe (TMA) spectrum: JONSWAP with a depth correction.
/// Upstream applies the wind/damping factor twice here; preserved.
pub fn spectrum_texel_marsen_arsloe(p: &SpectrumParams, kx: f32, kz: f32) -> f32 {
    let k2 = kx * kx + kz * kz;
    if k2 == 0.0 {
        return 0.0;
    }
    let mut value = wind_and_damp(p, kx, kz, jonswap(p, k2));
    let omega = omega_for(p, k2.sqrt());
    let depth_arg = omega * (p.depth / GRAVITY).sqrt();
    let kitaigorodskii = 0.5 + 0.5 * (1.8 * (depth_arg - 1.125)).tanh();
    value *= kitaigorodskii;
    wind_and_damp(p, kx, kz, value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> SpectrumParams {
        SpectrumParams {
            wind_alignment: 1.0,
            ..Default::default()
        }
    }

    #[test]
    fn dc_component_is_zero() {
        let p = params();
        assert_eq!(spectrum_pierson_moskowitz(&p, 0.0, 0.0), 0.0);
        assert_eq!(spectrum_jonswap(&p, 0.0, 0.0), 0.0);
        assert_eq!(spectrum_texel_marsen_arsloe(&p, 0.0, 0.0), 0.0);
    }

    #[test]
    fn spectra_positive_and_finite() {
        let p = params();
        for (kx, kz) in [(0.05, 0.0), (0.1, 0.03), (0.5, -0.2), (2.0, 1.0)] {
            for v in [
                spectrum_pierson_moskowitz(&p, kx, kz),
                spectrum_jonswap(&p, kx, kz),
                spectrum_texel_marsen_arsloe(&p, kx, kz),
            ] {
                assert!(v.is_finite() && v >= 0.0, "kx={kx} kz={kz} v={v}");
            }
        }
    }

    #[test]
    fn reflected_waves_are_damped() {
        let p = params();
        let downwind = spectrum_jonswap(&p, 0.1, 0.0);
        let upwind = spectrum_jonswap(&p, -0.1, 0.0);
        assert!(downwind > 0.0);
        assert!((upwind / downwind - p.damp_reflections).abs() < 1e-5);
    }

    #[test]
    fn peak_sharpen_peaks_at_peak() {
        let at = peak_sharpen(1.0, 1.0, 3.3);
        let off = peak_sharpen(2.0, 1.0, 3.3);
        assert!(at > off && off >= 1.0);
    }
}
