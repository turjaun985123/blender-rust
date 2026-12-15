//! Conversion of `source/blender/render/intern/texture_common.h`: the
//! shared texture-evaluation types and the brightness/contrast/saturation
//! adjustment macros (`BRICONT` / `BRICONTRGB`) every legacy texture
//! applies to its result, plus the image-sampling declarations.

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/texture_common.h";
pub const ORIGINAL_LINES: u32 = 87;
pub const STATUS: &str = "written";

pub const TEX_NO_CLAMP: i32 = 1 << 0;
pub const TEX_CHECKER_ODD: i32 = 1 << 1;
pub const TEX_CHECKER_EVEN: i32 = 1 << 2;

/// Stand-in for DNA `Tex`: only the adjustment fields used here.
#[derive(Clone, Debug, PartialEq)]
pub struct Tex {
    pub flag: i32,
    pub bright: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub rfac: f32,
    pub gfac: f32,
    pub bfac: f32,
    pub tex_type: i32,
    pub noise_basis: i32,
    pub noise_depth: i32,
    pub turbulence: f32,
}

impl Default for Tex {
    fn default() -> Self {
        Self { flag: 0, bright: 1.0, contrast: 1.0, saturation: 1.0,
               rfac: 1.0, gfac: 1.0, bfac: 1.0, tex_type: 0,
               noise_basis: 0, noise_depth: 2, turbulence: 5.0 }
    }
}

/// Stand-in for `TexResult`: intensity plus RGBA.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TexResult {
    pub tin: f32,
    pub trgba: [f32; 4],
    pub talpha: bool,
}

impl TexResult {
    pub fn from_intensity(tin: f32) -> Self {
        Self { tin, trgba: [tin, tin, tin, 1.0], talpha: false }
    }
    pub fn from_rgba(rgba: [f32; 4]) -> Self {
        Self { tin: (rgba[0] + rgba[1] + rgba[2]) / 3.0, trgba: rgba, talpha: true }
    }
}

pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let h = if delta <= f32::EPSILON {
        0.0
    } else if max == r {
        ((g - b) / delta).rem_euclid(6.0) / 6.0
    } else if max == g {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };
    let s = if max <= f32::EPSILON { 0.0 } else { delta / max };
    (h, s, max)
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    if s <= f32::EPSILON { return (v, v, v); }
    let h6 = h.rem_euclid(1.0) * 6.0;
    let i = h6.floor() as i32;
    let f = h6 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

/// `BRICONT`: brightness/contrast around 0.5 on the intensity, clamped
/// to 0..=1 unless `TEX_NO_CLAMP`.
pub fn bri_cont(tex: &Tex, texres: &mut TexResult) {
    texres.tin = (texres.tin - 0.5) * tex.contrast + tex.bright - 0.5;
    if tex.flag & TEX_NO_CLAMP == 0 {
        texres.tin = texres.tin.clamp(0.0, 1.0);
    }
}

/// `BRICONTRGB`: per-channel factors, brightness/contrast, negative clamp
/// (note: upstream clamps only the low side here), then saturation via HSV.
pub fn bri_cont_rgb(tex: &Tex, texres: &mut TexResult) {
    let facs = [tex.rfac, tex.gfac, tex.bfac];
    for c in 0..3 {
        texres.trgba[c] =
            facs[c] * ((texres.trgba[c] - 0.5) * tex.contrast + tex.bright - 0.5);
        if tex.flag & TEX_NO_CLAMP == 0 && texres.trgba[c] < 0.0 {
            texres.trgba[c] = 0.0;
        }
    }
    if tex.saturation != 1.0 {
        let (h, s, v) = rgb_to_hsv(texres.trgba[0], texres.trgba[1], texres.trgba[2]);
        let (r, g, b) = hsv_to_rgb(h, s * tex.saturation, v);
        texres.trgba[0] = r;
        texres.trgba[1] = g;
        texres.trgba[2] = b;
        if tex.saturation > 1.0 && tex.flag & TEX_NO_CLAMP == 0 {
            for c in 0..3 {
                if texres.trgba[c] < 0.0 { texres.trgba[c] = 0.0; }
            }
        }
    }
    texres.tin = (texres.trgba[0] + texres.trgba[1] + texres.trgba[2]) / 3.0;
}

/// Minimal image stand-in for the sampling declarations.
#[derive(Clone, Debug, Default)]
pub struct Image {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<f32>, // RGBA float, row-major from bottom-left
}

impl Image {
    pub fn pixel(&self, x: i32, y: i32) -> [f32; 4] {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return [0.0; 4];
        }
        let i = ((y * self.width + x) * 4) as usize;
        [self.pixels[i], self.pixels[i + 1], self.pixels[i + 2], self.pixels[i + 3]]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bricont_identity_and_clamp() {
        let tex = Tex::default();
        let mut r = TexResult::from_intensity(0.25);
        bri_cont(&tex, &mut r);
        assert!((r.tin - 0.25).abs() < 1e-6);
        let hot = Tex { bright: 2.0, contrast: 2.0, ..Tex::default() };
        let mut r2 = TexResult::from_intensity(0.9);
        bri_cont(&hot, &mut r2);
        assert_eq!(r2.tin, 1.0);
        let unclamped = Tex { flag: TEX_NO_CLAMP, ..hot.clone() };
        let mut r3 = TexResult::from_intensity(0.9);
        bri_cont(&unclamped, &mut r3);
        assert!(r3.tin > 1.0);
    }

    #[test]
    fn saturation_zero_greys_out() {
        let tex = Tex { saturation: 0.0, ..Tex::default() };
        let mut r = TexResult::from_rgba([1.0, 0.0, 0.0, 1.0]);
        bri_cont_rgb(&tex, &mut r);
        assert!((r.trgba[0] - r.trgba[1]).abs() < 1e-6);
        assert!((r.trgba[1] - r.trgba[2]).abs() < 1e-6);
    }

    #[test]
    fn hsv_roundtrip() {
        for rgb in [(1.0, 0.5, 0.0), (0.2, 0.4, 0.9), (0.3, 0.3, 0.3)] {
            let (h, s, v) = rgb_to_hsv(rgb.0, rgb.1, rgb.2);
            let back = hsv_to_rgb(h, s, v);
            assert!((back.0 - rgb.0).abs() < 1e-5);
            assert!((back.1 - rgb.1).abs() < 1e-5);
            assert!((back.2 - rgb.2).abs() < 1e-5);
        }
    }
}
