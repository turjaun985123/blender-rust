//! Rust port of `intern/cycles/doc/precompute/thin_film_table.py`: the
//! offline precomputation that turns spectral sensitivity curves into
//! the Fourier-space table used for thin-film iridescence. The embedded
//! CIE data table and SciPy spline are replaced by analytic curve
//! stand-ins; the resampling and transform pipeline is modelled.
pub const ORIGINAL_PATH: &str = "intern/cycles/doc/precompute/thin_film_table.py";
pub const ORIGINAL_LINES: u32 = 514;
pub const STATUS: &str = "written-partial: embedded CIE XYZ spectral data table and SciPy cubic-spline interpolation omitted; resampling, frequency-domain transform and table generation modelled over analytic sensitivity curves";

/// Real datapoints in the precompute; yields half as many complex
/// Fourier values.
pub const N: usize = 1022;
pub const NUM_FOURIER_VALUES: usize = 512;
/// Wavelength range covered, in nanometres.
pub const WAVELENGTH_MIN_NM: f64 = 380.0;
pub const WAVELENGTH_MAX_NM: f64 = 780.0;

/// One spectral sample: wavelength and XYZ sensitivity weights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpectralSample {
    pub wavelength_nm: f64,
    pub xyz: [f64; 3],
}

/// Analytic stand-in for a colour-matching curve: a Gaussian bump.
/// (The original interpolates measured CIE data with a cubic spline.)
pub fn sensitivity_curve(center_nm: f64, width_nm: f64, wavelength_nm: f64) -> f64 {
    let d = (wavelength_nm - center_nm) / width_nm.max(1.0);
    (-0.5 * d * d).exp()
}

/// Approximate XYZ sensitivities from three Gaussian lobes.
pub fn cie_xyz_approx(wavelength_nm: f64) -> [f64; 3] {
    let x = sensitivity_curve(600.0, 55.0, wavelength_nm)
        + 0.35 * sensitivity_curve(445.0, 25.0, wavelength_nm);
    let y = sensitivity_curve(555.0, 45.0, wavelength_nm);
    let z = 1.6 * sensitivity_curve(450.0, 30.0, wavelength_nm);
    [x, y, z]
}

/// Resample a function of wavelength at frequencies `freq` (cycles per
/// micrometre): evaluate at wavelength 1000/freq nm, scale by 1/freq^2,
/// and map non-finite results to zero — the original one-liner's
/// semantics.
pub fn resample(func: impl Fn(f64) -> f64, freq: &[f64]) -> Vec<f64> {
    freq.iter()
        .map(|f| {
            if *f == 0.0 {
                return 0.0;
            }
            let value = func(1000.0 / f) / (f * f);
            if value.is_finite() { value } else { 0.0 }
        })
        .collect()
}

/// Linear interpolation over sorted samples (spline stand-in), clamped
/// at the ends.
pub fn interpolate(samples: &[SpectralSample], wavelength_nm: f64, channel: usize) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    if wavelength_nm <= samples[0].wavelength_nm {
        return samples[0].xyz[channel];
    }
    if wavelength_nm >= samples[samples.len() - 1].wavelength_nm {
        return samples[samples.len() - 1].xyz[channel];
    }
    for pair in samples.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if wavelength_nm >= a.wavelength_nm && wavelength_nm <= b.wavelength_nm {
            let t = (wavelength_nm - a.wavelength_nm)
                / (b.wavelength_nm - a.wavelength_nm).max(f64::EPSILON);
            return a.xyz[channel] + t * (b.xyz[channel] - a.xyz[channel]);
        }
    }
    0.0
}

/// Build the dense spectral samples over the visible range.
pub fn build_samples(count: usize) -> Vec<SpectralSample> {
    if count < 2 {
        return Vec::new();
    }
    (0..count)
        .map(|i| {
            let t = i as f64 / (count - 1) as f64;
            let wavelength = WAVELENGTH_MIN_NM + t * (WAVELENGTH_MAX_NM - WAVELENGTH_MIN_NM);
            SpectralSample { wavelength_nm: wavelength, xyz: cie_xyz_approx(wavelength) }
        })
        .collect()
}

/// Discrete Fourier transform (naive O(n^2); the precompute runs
/// offline) returning (real, imaginary) pairs.
pub fn dft(input: &[f64]) -> Vec<(f64, f64)> {
    let n = input.len();
    if n == 0 {
        return Vec::new();
    }
    (0..n)
        .map(|k| {
            let mut re = 0.0;
            let mut im = 0.0;
            for (i, value) in input.iter().enumerate() {
                let angle = -2.0 * std::f64::consts::PI * (k * i) as f64 / n as f64;
                re += value * angle.cos();
                im += value * angle.sin();
            }
            (re, im)
        })
        .collect()
}

/// One channel of the generated table: Fourier coefficients for X, Y
/// and Z sensitivities at one frequency index.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableEntry {
    pub xyz_fourier: [(f64, f64); 3],
}

/// Generate the thin-film table: resample each XYZ channel on the
/// frequency grid, transform, and keep the first `NUM_FOURIER_VALUES`
/// coefficients (scaled down in tests via `count`).
pub fn generate_table(count: usize) -> Vec<TableEntry> {
    let samples = build_samples(256);
    // Frequency grid in cycles per micrometre, spanning the visible
    // range reciprocal wavelengths.
    let freq: Vec<f64> = (0..N)
        .map(|i| {
            let t = i as f64 / (N - 1) as f64;
            1000.0 / WAVELENGTH_MAX_NM + t * (1000.0 / WAVELENGTH_MIN_NM - 1000.0 / WAVELENGTH_MAX_NM)
        })
        .collect();
    let mut channels: Vec<Vec<(f64, f64)>> = Vec::new();
    for channel in 0..3 {
        let values = resample(|wl| interpolate(&samples, wl, channel), &freq);
        channels.push(dft(&values));
    }
    (0..count.min(NUM_FOURIER_VALUES))
        .map(|i| TableEntry {
            xyz_fourier: [channels[0][i], channels[1][i], channels[2][i]],
        })
        .collect()
}

/// Format the table as a C-style array initialiser text block, the
/// artefact the original script prints for pasting into the kernel.
pub fn format_table(entries: &[TableEntry]) -> String {
    let mut out = String::from("static const float thin_film_table[] = {\n");
    for entry in entries {
        let parts: Vec<String> = entry
            .xyz_fourier
            .iter()
            .flat_map(|(re, im)| [format!("{:.6}f", re), format!("{:.6}f", im)])
            .collect();
        out.push_str(&format!("  {},\n", parts.join(", ")));
    }
    out.push_str("};\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resample_semantics() {
        let values = resample(|wl| wl, &[2.0, 0.0, 4.0]);
        assert_eq!(values[0], 500.0 / 4.0);
        assert_eq!(values[1], 0.0);
        assert_eq!(values[2], 250.0 / 16.0);
        let nan = resample(|_| f64::NAN, &[1.0]);
        assert_eq!(nan[0], 0.0);
    }
    #[test]
    fn interpolation_and_curves() {
        let samples = build_samples(64);
        assert_eq!(samples.len(), 64);
        let mid = interpolate(&samples, 555.0, 1);
        assert!(mid > 0.9);
        assert_eq!(interpolate(&samples, 100.0, 1), samples[0].xyz[1]);
    }
    #[test]
    fn dft_of_constant_is_dc_only() {
        let coeffs = dft(&[1.0, 1.0, 1.0, 1.0]);
        assert!((coeffs[0].0 - 4.0).abs() < 1e-9);
        assert!(coeffs[1].0.abs() < 1e-9 && coeffs[1].1.abs() < 1e-9);
    }
    #[test]
    fn table_generation_small() {
        let table = generate_table(4);
        assert_eq!(table.len(), 4);
        let text = format_table(&table);
        assert!(text.contains("thin_film_table"));
        assert_eq!(N, 1022);
        assert_eq!(NUM_FOURIER_VALUES, 512);
    }
}
