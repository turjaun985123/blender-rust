//! Rust equivalent of upstream Blender `source/blender/blenlib/BLI_color_mix.hh`
//! (commit 7d892b4e), namespace `blender::color`.
//! Omissions/deviations: computation is done in `f32` blend units for both traits, so
//! byte results may differ by 1 from upstream integer `divide_round_i` paths;
//! `get_luminance` uses Rec.709 coefficients instead of IMB colormanagement;
//! upstream `mix_saturation` leaving alpha 0 is preserved.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_color_mix.hh";
pub const ORIGINAL_LINES: u32 = 1064;
pub const STATUS: &str = "written-partial";
const EPS_SATURATION: f32 = 0.0005;

fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = if d == 0.0 { 0.0 } else if max == r {
        ((g - b) / d).rem_euclid(6.0) / 6.0
    } else if max == g { ((b - r) / d + 2.0) / 6.0 } else { ((r - g) / d + 4.0) / 6.0 };
    (h, if max == 0.0 { 0.0 } else { d / max }, max)
}
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - f * s), v * (1.0 - (1.0 - f) * s));
    match (i as i32).rem_euclid(6) {
        0 => (v, t, p), 1 => (q, v, p), 2 => (p, v, t),
        3 => (p, q, v), 4 => (t, p, v), _ => (v, p, q),
    }
}

/// Original: `ColorPaint4b` (byte paint color).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColorPaint4b { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }
/// Original: `ColorPaint4f` (float paint color).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorPaint4f { pub r: f32, pub g: f32, pub b: f32, pub a: f32 }
impl ColorPaint4b { pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self { Self { r, g, b, a } } }
impl ColorPaint4f { pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self { Self { r, g, b, a } } }

/// Original: `ByteTraits` / `FloatTraits` + `TraitsType<T>` selection.
pub trait PaintColor: Copy {
    type BlendType: Copy;
    const RANGE: f32; const CMP_RANGE: f32; const EXPANDED_RANGE: f32; const BYTES: usize;
    fn to_blend(self) -> [f32; 4];
    fn from_blend(v: [f32; 4]) -> Self;
    fn fac_to_f32(fac: Self::BlendType) -> f32;
}
pub struct ByteTraits; pub struct FloatTraits;
impl PaintColor for ColorPaint4b {
    type BlendType = i32;
    const RANGE: f32 = 255.0; const CMP_RANGE: f32 = 254.0;
    const EXPANDED_RANGE: f32 = 256.0; const BYTES: usize = 1;
    fn to_blend(self) -> [f32; 4] { [self.r as f32, self.g as f32, self.b as f32, self.a as f32] }
    fn from_blend(v: [f32; 4]) -> Self {
        let c = |x: f32| x.clamp(0.0, 255.0) as u8;
        Self::new(c(v[0]), c(v[1]), c(v[2]), c(v[3]))
    }
    fn fac_to_f32(fac: i32) -> f32 { fac as f32 }
}
impl PaintColor for ColorPaint4f {
    type BlendType = f32;
    const RANGE: f32 = 1.0; const CMP_RANGE: f32 = 0.9999;
    const EXPANDED_RANGE: f32 = 1.0; const BYTES: usize = 4;
    fn to_blend(self) -> [f32; 4] { [self.r, self.g, self.b, self.a] }
    fn from_blend(v: [f32; 4]) -> Self { Self::new(v[0], v[1], v[2], v[3]) }
    fn fac_to_f32(fac: f32) -> f32 { fac }
}
/// Original: `get_luminance` (see header note on coefficients).
pub fn get_luminance<C: PaintColor>(c: C) -> f32 {
    let v = c.to_blend();
    (0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2]) / C::RANGE
}
fn channels<C: PaintColor>(src: C, dst: C, fac: C::BlendType, n: usize,
                           temp: impl Fn(f32, f32, f32) -> f32) -> C {
    let fac = C::fac_to_f32(fac);
    if fac == 0.0 { return src; }
    let (s, d, range) = (src.to_blend(), dst.to_blend(), C::RANGE);
    let mfac = range - fac;
    let mut out = [0.0; 4];
    for i in 0..n { out[i] = (temp(s[i], d[i], range) * fac + s[i] * mfac) / range; }
    if n == 3 { out[3] = s[3]; }
    C::from_blend(out)
}
fn hsv_mix<C: PaintColor>(src: C, dst: C, fac: C::BlendType,
                          pick: impl Fn((f32,f32,f32),(f32,f32,f32)) -> (f32,f32,f32),
                          alpha: AlphaMode) -> C {
    let fac = C::fac_to_f32(fac);
    if fac == 0.0 { return src; }
    let (s, d, range) = (src.to_blend(), dst.to_blend(), C::RANGE);
    let mfac = range - fac;
    let a = rgb_to_hsv(s[0] / range, s[1] / range, s[2] / range);
    let b = rgb_to_hsv(d[0] / range, d[1] / range, d[2] / range);
    let (h, sat, v) = pick(a, b);
    let (r, g, bl) = hsv_to_rgb(h, sat, v);
    let mix = |c: f32, s: f32| ((c * range) as i32 as f32 * fac + mfac * s) / range;
    let out_a = match alpha {
        AlphaMode::Blend => (d[3] * fac + mfac * s[3]) / range,
        AlphaMode::Src => s[3],
        AlphaMode::Zero => 0.0,
    };
    C::from_blend([mix(r, s[0]), mix(g, s[1]), mix(bl, s[2]), out_a])
}
#[derive(Clone, Copy)] enum AlphaMode { Blend, Src, Zero }

/// Original: `mix_blend` (squared-RGB blend, all 4 channels).
pub fn mix_blend<C: PaintColor>(src: C, dst: C, fac: C::BlendType) -> C {
    let fac = C::fac_to_f32(fac);
    if fac == 0.0 { return src; }
    if fac >= C::RANGE { return dst; }
    let (s, d, range) = (src.to_blend(), dst.to_blend(), C::RANGE);
    let mfac = range - fac;
    let mut out = [0.0; 4];
    for i in 0..4 {
        out[i] = ((mfac * s[i] * s[i] + fac * d[i] * d[i]) / range).sqrt();
        if C::BYTES == 1 { out[i] = out[i].round(); }
    }
    C::from_blend(out)
}
/// Original: `mix_add`.
pub fn mix_add<C: PaintColor>(src: C, dst: C, fac: C::BlendType) -> C {
    let fac = C::fac_to_f32(fac);
    if fac == 0.0 { return src; }
    let (s, d) = (src.to_blend(), dst.to_blend());
    let mut out = [0.0; 4];
    for i in 0..4 {
        let t = s[i] + fac * d[i] / C::RANGE;
        out[i] = if t > C::CMP_RANGE { C::RANGE } else { t };
    }
    C::from_blend(out)
}
/// Original: `mix_sub`.
pub fn mix_sub<C: PaintColor>(src: C, dst: C, fac: C::BlendType) -> C {
    let fac = C::fac_to_f32(fac);
    let (s, d) = (src.to_blend(), dst.to_blend());
    let mut out = [0.0; 4];
    for i in 0..4 { out[i] = (s[i] - fac * d[i] / C::RANGE).max(0.0); }
    C::from_blend(out)
}
/// Original: `mix_mul`.
pub fn mix_mul<C: PaintColor>(src: C, dst: C, fac: C::BlendType) -> C {
    let fac = C::fac_to_f32(fac);
    if fac == 0.0 { return src; }
    let (s, d, range) = (src.to_blend(), dst.to_blend(), C::RANGE);
    let mfac = range - fac;
    let mut out = [0.0; 4];
    for i in 0..4 { out[i] = (mfac * s[i] * range + fac * d[i] * s[i]) / (range * range); }
    C::from_blend(out)
}
fn lighten_darken<C: PaintColor>(src: C, dst: C, fac: C::BlendType, lighten: bool) -> C {
    let f = C::fac_to_f32(fac);
    if f == 0.0 { return src; }
    if f >= C::RANGE { return dst; }
    let (ls, ld) = (get_luminance(src), get_luminance(dst));
    if (lighten && ls > ld) || (!lighten && ls < ld) { return src; }
    let (s, d, range) = (src.to_blend(), dst.to_blend(), C::RANGE);
    let mfac = range - f;
    let mut out = [0.0; 4];
    for i in 0..4 { out[i] = (mfac * s[i] + f * d[i]) / range; }
    C::from_blend(out)
}
/// Original: `mix_lighten` (whole-color luminance gate, then blend).
pub fn mix_lighten<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C { lighten_darken(s, d, fac, true) }
/// Original: `mix_darken`.
pub fn mix_darken<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C { lighten_darken(s, d, fac, false) }
/// Original: `mix_colordodge` (dodge factor 0.885 * range).
pub fn mix_colordodge<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    channels(s, d, fac, 4, |a, b, range| if b == range { range }
             else { (a * (range * 0.885) / (range - b)).min(range) }) }
/// Original: `mix_difference`.
pub fn mix_difference<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    channels(s, d, fac, 4, |a, b, _| (a - b).abs()) }
/// Original: `mix_screen`.
pub fn mix_screen<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    channels(s, d, fac, 4, |a, b, range| (range - (range - a) * (range - b) / range).max(0.0)) }
/// Original: `mix_hardlight`.
pub fn mix_hardlight<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    channels(s, d, fac, 4, |a, b, range| {
        let half = range / 2.0;
        (if b > half { range - (range - 2.0 * (b - half)) * (range - a) / range }
         else { 2.0 * b * a / C::EXPANDED_RANGE }).min(range)
    }) }
/// Original: `mix_overlay`.
pub fn mix_overlay<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    channels(s, d, fac, 4, |a, b, range| {
        let half = range / 2.0;
        (if a > half { range - (range - 2.0 * (a - half)) * (range - b) / range }
         else { 2.0 * b * a / C::EXPANDED_RANGE }).min(range)
    }) }
/// Original: `mix_softlight`.
pub fn mix_softlight<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    channels(s, d, fac, 4, |a, b, range| {
        let half = range / 2.0;
        let add = range / 4.0;
        if a < half { 2.0 * (b / 2.0 + add) * a / range }
        else { range - 2.0 * (range - (b / 2.0 + add)) * (range - a) / range }
    }) }
/// Original: `mix_exclusion`.
pub fn mix_exclusion<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    channels(s, d, fac, 4, |a, b, range| {
        let half = range / 2.0;
        half - 2.0 * (a - half) * (b - half) / range
    }) }
/// Original: `mix_luminosity`.
pub fn mix_luminosity<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    hsv_mix(s, d, fac, |a, b| (a.0, a.1, b.2), AlphaMode::Blend) }
/// Original: `mix_saturation` (alpha left 0 upstream).
pub fn mix_saturation<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    hsv_mix(s, d, fac, |a, b| (a.0, if a.1 > EPS_SATURATION { b.1 } else { a.1 }, a.2),
            AlphaMode::Zero) }
/// Original: `mix_hue`.
pub fn mix_hue<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    hsv_mix(s, d, fac, |a, b| (b.0, a.1, a.2), AlphaMode::Blend) }
/// Original: `mix_alpha_add`.
pub fn mix_alpha_add<C: PaintColor>(src: C, fac: C::BlendType) -> C {
    let fac = C::fac_to_f32(fac);
    if fac == 0.0 { return src; }
    let mut v = src.to_blend();
    let t = v[3] + fac;
    v[3] = if t > C::CMP_RANGE { C::RANGE } else { t };
    C::from_blend(v)
}
/// Original: `mix_alpha_sub`.
pub fn mix_alpha_sub<C: PaintColor>(src: C, fac: C::BlendType) -> C {
    let fac = C::fac_to_f32(fac);
    if fac == 0.0 { return src; }
    let mut v = src.to_blend();
    v[3] = (v[3] - fac).max(0.0);
    C::from_blend(v)
}
/// Original: `mix_pinlight`.
pub fn mix_pinlight<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    channels(s, d, fac, 3, |a, b, range| {
        let cmp = range / 2.0;
        (if b > cmp { (2.0 * (b - cmp)).max(a) } else { (2.0 * b).min(a) }).min(range)
    }) }
/// Original: `mix_linearlight`.
pub fn mix_linearlight<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    channels(s, d, fac, 3, |a, b, range| {
        let cmp = range / 2.0;
        if b > cmp { (a + 2.0 * (b - cmp)).min(range) } else { (a + 2.0 * b - range).max(0.0) }
    }) }
/// Original: `mix_vividlight`.
pub fn mix_vividlight<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    channels(s, d, fac, 3, |a, b, range| {
        let cmp = range / 2.0;
        if b == range { if a == 0.0 { cmp } else { range } }
        else if b == 0.0 { if a == range { cmp } else { 0.0 } }
        else if b > cmp { (a * range / (2.0 * (range - b))).min(range) }
        else { (range - (range - a) * range / (2.0 * b)).max(0.0) }
    }) }
/// Original: `mix_color`.
pub fn mix_color<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    hsv_mix(s, d, fac, |a, b| (b.0, b.1, a.2), AlphaMode::Src) }
/// Original: `mix_colorburn`.
pub fn mix_colorburn<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    channels(s, d, fac, 3, |a, b, range| if b == 0.0 { 0.0 }
             else { (range - (range - a) * range / b).max(0.0) }) }
/// Original: `mix_linearburn`.
pub fn mix_linearburn<C: PaintColor>(s: C, d: C, fac: C::BlendType) -> C {
    channels(s, d, fac, 3, |a, b, range| (a + b - range).max(0.0)) }

/// Original: `IMB_BlendMode` values handled by `BLI_mix_colors`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendMode { Mix, Add, Sub, Mul, Lighten, Darken, ColorDodge, ColorBurn, LinearBurn,
                     Difference, Screen, HardLight, Overlay, SoftLight, Exclusion, Luminosity,
                     Saturation, Hue, EraseAlpha, AddAlpha, PinLight, LinearLight, VividLight,
                     Color }
/// Original: `BLI_mix_colors`.
pub fn bli_mix_colors<C: PaintColor>(tool: BlendMode, a: C, b: C, alpha: C::BlendType) -> C {
    match tool {
        BlendMode::Mix => mix_blend(a, b, alpha),
        BlendMode::Add => mix_add(a, b, alpha),
        BlendMode::Sub => mix_sub(a, b, alpha),
        BlendMode::Mul => mix_mul(a, b, alpha),
        BlendMode::Lighten => mix_lighten(a, b, alpha),
        BlendMode::Darken => mix_darken(a, b, alpha),
        BlendMode::ColorDodge => mix_colordodge(a, b, alpha),
        BlendMode::ColorBurn => mix_colorburn(a, b, alpha),
        BlendMode::LinearBurn => mix_linearburn(a, b, alpha),
        BlendMode::Difference => mix_difference(a, b, alpha),
        BlendMode::Screen => mix_screen(a, b, alpha),
        BlendMode::HardLight => mix_hardlight(a, b, alpha),
        BlendMode::Overlay => mix_overlay(a, b, alpha),
        BlendMode::SoftLight => mix_softlight(a, b, alpha),
        BlendMode::Exclusion => mix_exclusion(a, b, alpha),
        BlendMode::Luminosity => mix_luminosity(a, b, alpha),
        BlendMode::Saturation => mix_saturation(a, b, alpha),
        BlendMode::Hue => mix_hue(a, b, alpha),
        BlendMode::EraseAlpha => mix_alpha_sub(a, alpha),
        BlendMode::AddAlpha => mix_alpha_add(a, alpha),
        BlendMode::PinLight => mix_pinlight(a, b, alpha),
        BlendMode::LinearLight => mix_linearlight(a, b, alpha),
        BlendMode::VividLight => mix_vividlight(a, b, alpha),
        BlendMode::Color => mix_color(a, b, alpha),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn byte_and_float() {
        let black = ColorPaint4b::new(0, 0, 0, 255);
        let white = ColorPaint4b::new(255, 255, 255, 255);
        assert_eq!(mix_blend(black, white, 255), white);
        assert_eq!(mix_blend(black, white, 0), black);
        assert_eq!(bli_mix_colors(BlendMode::Add, black, white, 255), white);
        let f = mix_blend(ColorPaint4f::new(0.0, 0.0, 0.0, 1.0),
                          ColorPaint4f::new(1.0, 1.0, 1.0, 1.0), 1.0);
        assert_eq!(f.r, 1.0);
        assert_eq!(mix_alpha_sub(white, 255).a, 0);
    }
}
