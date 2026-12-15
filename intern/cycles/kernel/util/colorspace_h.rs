//! Rust mirror of upstream `intern/cycles/kernel/util/colorspace.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/util/colorspace.h";
pub const ORIGINAL_LINES: u32 = 99;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn mul(self, o: Self) -> Self { Self::new(self.x*o.x, self.y*o.y, self.z*o.z) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self { Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalize(self) -> Self { let l=self.len(); if l>0.0 { self.scale(1.0/l) } else { self } }
    pub fn max(self, o: Self) -> Self { Self::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z)) }
    pub fn lerp(self, o: Self, t: f32) -> Self { self.scale(1.0-t).add(o.scale(t)) }
    pub fn floor(self) -> Self { Self::new(self.x.floor(), self.y.floor(), self.z.floor()) }
}

/// Film colour-conversion rows (stand-in for `kernel_data.film` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilmColorSpace {
    pub xyz_to_r: Float3, pub xyz_to_g: Float3, pub xyz_to_b: Float3,
    pub rec709_to_r: Float3, pub rec709_to_g: Float3, pub rec709_to_b: Float3,
    pub rgb_to_y: Float3, pub is_rec709: bool,
}
impl Default for FilmColorSpace {
    fn default() -> Self { Self {
        xyz_to_r: Float3::new(1.0,0.0,0.0), xyz_to_g: Float3::new(0.0,1.0,0.0),
        xyz_to_b: Float3::new(0.0,0.0,1.0), rec709_to_r: Float3::new(1.0,0.0,0.0),
        rec709_to_g: Float3::new(0.0,1.0,0.0), rec709_to_b: Float3::new(0.0,0.0,1.0),
        rgb_to_y: Float3::new(0.2126,0.7152,0.0722), is_rec709: true } }
}
fn apply_rows(r: Float3, g: Float3, b: Float3, v: Float3) -> Float3 {
    Float3::new(r.dot(v), g.dot(v), b.dot(v))
}
pub fn xyz_to_rgb(film: &FilmColorSpace, xyz: Float3) -> Float3 {
    apply_rows(film.xyz_to_r, film.xyz_to_g, film.xyz_to_b, xyz)
}
pub fn xyz_to_rgb_clamped(film: &FilmColorSpace, xyz: Float3) -> Float3 {
    xyz_to_rgb(film, xyz).max(Float3::default())
}
pub fn rec709_to_rgb(film: &FilmColorSpace, c: Float3) -> Float3 {
    if film.is_rec709 { c } else { apply_rows(film.rec709_to_r, film.rec709_to_g, film.rec709_to_b, c) }
}
pub fn linear_rgb_to_gray(film: &FilmColorSpace, c: Float3) -> f32 { c.dot(film.rgb_to_y) }
pub type Spectrum = Float3;
pub fn rgb_to_spectrum(rgb: Float3) -> Spectrum { rgb }
pub fn spectrum_to_rgb(s: Spectrum) -> Float3 { s }
pub fn spectrum_to_gray(film: &FilmColorSpace, s: Spectrum) -> f32 {
    linear_rgb_to_gray(film, spectrum_to_rgb(s))
}
pub const WAVELENGTH_CIE_MIN: f32 = 0.38;
pub const WAVELENGTH_CIE_MAX: f32 = 0.78;
pub const WAVELENGTH_DLAMBDA: f32 = 0.005;
pub const WAVELENGTH_RESOLUTION: usize = 80;
pub const CIE_D65_NORMALIZATION: f32 = 0.03785528242588043;
/// `cie` rows are `[x,y,z, next_x,next_y,next_z]` per step; `d65` has resolution+1 entries.
pub fn wavelength_to_rgb_d65(film: &FilmColorSpace, lambda_um: f32,
                             cie: &[[f32; 6]], d65: &[f32]) -> Float3 {
    let pos = (lambda_um - WAVELENGTH_CIE_MIN) / WAVELENGTH_DLAMBDA;
    let i = pos.floor();
    if i < 0.0 || i as usize >= WAVELENGTH_RESOLUTION { return Float3::default(); }
    let (i, f) = (i as usize, pos - i);
    let (Some(row), Some(&s0), Some(&s1)) = (cie.get(i), d65.get(i), d65.get(i + 1)) else {
        return Float3::default();
    };
    let a = Float3::new(row[0], row[1], row[2]);
    let b = Float3::new(row[3], row[4], row[5]);
    let xyz = a.lerp(b, f).scale(s0 + (s1 - s0) * f);
    xyz_to_rgb(film, xyz.scale(CIE_D65_NORMALIZATION))
}
/// Logistic wavelength sampler; returns (wavelength_um, probability density factor).
pub fn sample_wavelength(rand: f32) -> (f32, f32) {
    const A: f32 = 21.71348444564851;
    const X0: f32 = 0.5554867905834258;
    const Y0: f32 = 0.021659159132699574;
    const N: f32 = 0.9707633294863183;
    let r = N * rand + Y0;
    let prob = A * r * (1.0 - r) * (WAVELENGTH_CIE_MAX - WAVELENGTH_CIE_MIN) / N;
    let wl = (-(1.0 / r - 1.0).ln() / A + X0).clamp(WAVELENGTH_CIE_MIN, WAVELENGTH_CIE_MAX);
    (wl, prob)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn identity_and_clamp() {
        let f = FilmColorSpace::default();
        assert_eq!(xyz_to_rgb(&f, Float3::new(1.0,2.0,3.0)), Float3::new(1.0,2.0,3.0));
        assert_eq!(xyz_to_rgb_clamped(&f, Float3::new(-1.0,2.0,-3.0)), Float3::new(0.0,2.0,0.0));
        assert!((linear_rgb_to_gray(&f, Float3::splat(1.0)) - 1.0).abs() < 1e-6);
    }
    #[test] fn wavelength_sampler_bounds() {
        for r in [0.0, 0.5, 1.0] {
            let (wl, p) = sample_wavelength(r);
            assert!((WAVELENGTH_CIE_MIN..=WAVELENGTH_CIE_MAX).contains(&wl) && p >= 0.0);
        }
        let f = FilmColorSpace::default();
        assert_eq!(wavelength_to_rgb_d65(&f, 0.1, &[], &[]), Float3::default());
    }
}
