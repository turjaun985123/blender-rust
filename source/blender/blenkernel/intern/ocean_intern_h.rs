//! Ocean simulation state (internal layout).
//!
//! Parameter block plus spectral/spatial work arrays. FFTW plans and raw
//! buffers become owned `Vec`s; a read/write lock guards concurrent
//! sampling the way the upstream thread mutex did.

use std::sync::RwLock;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/ocean_intern.h";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written-partial: FFTW plan objects replaced by owned buffers \
    (transform lives in ocean_cc); no-oceansim stub struct folded into Ocean::default";

/// Gravitational acceleration used by the dispersion relation (m/s^2).
pub const GRAVITY: f32 = 9.81;

/// Double-precision complex sample, matching FFTW's `double[2]` layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub const ZERO: Self = Self { re: 0.0, im: 0.0 };
    pub fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }
    pub fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
    pub fn mul(self, o: Self) -> Self {
        Self::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
    pub fn scale(self, f: f64) -> Self {
        Self::new(self.re * f, self.im * f)
    }
    pub fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }
    pub fn exp(self) -> Self {
        let r = self.re.exp();
        Self::new(self.im.cos() * r, self.im.sin() * r)
    }
}

/// Spectral model seeding the initial height field (modifier DNA values).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum OceanSpectrum {
    #[default]
    Phillips = 0,
    PiersonMoskowitz = 1,
    Jonswap = 2,
    TexelMarsenArsloe = 3,
}

impl OceanSpectrum {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::PiersonMoskowitz,
            2 => Self::Jonswap,
            3 => Self::TexelMarsenArsloe,
            _ => Self::Phillips,
        }
    }
}

/// Full ocean state. Grids are row-major with `m` rows; spectral half-grids
/// hold `1 + n / 2` columns (complex-to-real transforms store only
/// non-negative frequencies on the second axis), spatial grids hold `n`.
#[derive(Debug, Default)]
pub struct Ocean {
    pub wind_velocity: f32,
    pub smallest_wave: f32,
    pub wave_direction: f32,
    pub amplitude: f32,
    /// Reflection damping, already inverted (`1 - damp`).
    pub damp_reflections: f32,
    /// Wind alignment exponent, already scaled by 10.
    pub wind_alignment: f32,
    pub depth: f32,
    pub wind_x: f32,
    pub wind_z: f32,
    /// Largest wave for the wind speed, `V^2 / g`.
    pub largest_wave: f32,
    pub m: usize,
    pub n: usize,
    pub lx: f32,
    pub lz: f32,
    pub normalize_factor: f32,
    pub time: f32,
    pub do_disp_y: bool,
    pub do_normals: bool,
    pub do_spray: bool,
    pub do_chop: bool,
    pub do_jacobian: bool,
    pub spectrum: OceanSpectrum,
    pub fetch_jonswap: f32,
    /// Peak sharpening, already scaled by 10.
    pub sharpen_peak_jonswap: f32,
    /// Guards result grids against sampling while simulating.
    pub mutex: RwLock<()>,
    // Spectral work buffers (half grids).
    pub fft_in: Vec<Complex>,
    pub fft_in_x: Vec<Complex>,
    pub fft_in_z: Vec<Complex>,
    pub fft_in_jxx: Vec<Complex>,
    pub fft_in_jzz: Vec<Complex>,
    pub fft_in_jxz: Vec<Complex>,
    pub fft_in_nx: Vec<Complex>,
    pub fft_in_nz: Vec<Complex>,
    /// Time-evolved height spectrum, recomputed each step.
    pub htilda: Vec<Complex>,
    // Spatial result grids.
    pub disp_y: Vec<f64>,
    pub normal_x: Vec<f64>,
    /// Constant over the whole grid, kept as a scalar.
    pub normal_y: f64,
    pub normal_z: Vec<f64>,
    pub disp_x: Vec<f64>,
    pub disp_z: Vec<f64>,
    pub jxx: Vec<f64>,
    pub jzz: Vec<f64>,
    pub jxz: Vec<f64>,
    // Wave vectors and initial spectrum.
    pub kx: Vec<f32>,
    pub kz: Vec<f32>,
    pub h0: Vec<Complex>,
    pub h0_minus: Vec<Complex>,
    /// Wave-number magnitude per half-grid cell.
    pub k: Vec<f32>,
}

impl Ocean {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn half_n(&self) -> usize {
        1 + self.n / 2
    }
    pub fn grid_index(&self, i: usize, j: usize) -> usize {
        i * self.n + j
    }
    pub fn half_index(&self, i: usize, j: usize) -> usize {
        i * self.half_n() + j
    }
    /// True once initialisation filled the wave-number table.
    pub fn is_valid(&self) -> bool {
        !self.k.is_empty()
    }
    /// Drop every work/result buffer, keeping the parameter block.
    pub fn free_data(&mut self) {
        let _guard = self.mutex.write().unwrap_or_else(|e| e.into_inner());
        for buf in [
            &mut self.fft_in,
            &mut self.fft_in_x,
            &mut self.fft_in_z,
            &mut self.fft_in_jxx,
            &mut self.fft_in_jzz,
            &mut self.fft_in_jxz,
            &mut self.fft_in_nx,
            &mut self.fft_in_nz,
            &mut self.htilda,
            &mut self.h0,
            &mut self.h0_minus,
        ] {
            buf.clear();
            buf.shrink_to_fit();
        }
        for buf in [
            &mut self.disp_y,
            &mut self.normal_x,
            &mut self.normal_z,
            &mut self.disp_x,
            &mut self.disp_z,
            &mut self.jxx,
            &mut self.jzz,
            &mut self.jxz,
        ] {
            buf.clear();
            buf.shrink_to_fit();
        }
        self.kx.clear();
        self.kz.clear();
        self.k.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complex_arithmetic() {
        let a = Complex::new(1.0, 2.0);
        let b = Complex::new(3.0, -1.0);
        assert_eq!(a.add(b), Complex::new(4.0, 1.0));
        assert_eq!(a.mul(b), Complex::new(5.0, 5.0));
        assert_eq!(a.conj(), Complex::new(1.0, -2.0));
        let e = Complex::new(0.0, std::f64::consts::FRAC_PI_2).exp();
        assert!(e.re.abs() < 1e-12 && (e.im - 1.0).abs() < 1e-12);
    }

    #[test]
    fn spectrum_and_indices() {
        assert_eq!(OceanSpectrum::from_i32(2), OceanSpectrum::Jonswap);
        assert_eq!(OceanSpectrum::from_i32(99), OceanSpectrum::Phillips);
        let mut oc = Ocean::new();
        oc.m = 4;
        oc.n = 8;
        assert_eq!(oc.half_n(), 5);
        assert_eq!(oc.grid_index(2, 3), 19);
        assert_eq!(oc.half_index(2, 3), 13);
        assert!(!oc.is_valid());
        oc.k = vec![0.0; 20];
        assert!(oc.is_valid());
        oc.free_data();
        assert!(!oc.is_valid());
    }
}
