//! Rust port of upstream Blender file `intern/cycles/util/color.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/color.h";
pub const ORIGINAL_LINES: u32 = 427;
pub const STATUS: &str = "written-partial: SSE2 fastpow path ported scalar-wise per lane; Spectrum fixed to 3 channels";

//! Color conversions: byte packing, sRGB, HSV/HSL, xyY, highlight
//! compression and safe color division.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Uchar4 { pub x: u8, pub y: u8, pub z: u8, pub w: u8 }
impl Float3 { pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } } }
impl Float4 { pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } } }
pub type Spectrum = Float3;
pub fn float_to_byte(f: f32) -> u8 {
    // Cycles float_to_byte: saturate then scale by 255 with rounding.
    (f.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}
pub fn color_float_to_byte(c: Float3) -> Uchar4 {
    Uchar4 { x: float_to_byte(c.x), y: float_to_byte(c.y), z: float_to_byte(c.z), w: 0 }
}
pub fn color_float4_to_uchar4(c: Float4) -> Uchar4 {
    Uchar4 { x: float_to_byte(c.x), y: float_to_byte(c.y),
             z: float_to_byte(c.z), w: float_to_byte(c.w) }
}
pub fn color_byte_to_float(c: Uchar4) -> Float3 {
    let s = 1.0 / 255.0;
    Float3::new(c.x as f32 * s, c.y as f32 * s, c.z as f32 * s)
}
pub fn color_uchar4_to_float4(c: Uchar4) -> Float4 {
    let s = 1.0 / 255.0;
    Float4::new(c.x as f32 * s, c.y as f32 * s, c.z as f32 * s, c.w as f32 * s)
}
pub fn color_srgb_to_linear(c: f32) -> f32 {
    if c < 0.04045 {
        if c < 0.0 { 0.0 } else { c / 12.92 }
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
pub fn color_linear_to_srgb(c: f32) -> f32 {
    if c < 0.0031308 {
        if c < 0.0 { 0.0 } else { c * 12.92 }
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}
pub fn rgb_to_hsv(rgb: Float3) -> Float3 {
    let cmax = rgb.x.max(rgb.y).max(rgb.z);
    let cmin = rgb.x.min(rgb.y).min(rgb.z);
    let cdelta = cmax - cmin;
    let v = cmax;
    let (mut h, s) = if cmax != 0.0 { (0.0, cdelta / cmax) } else { (0.0, 0.0) };
    if s != 0.0 {
        let c = Float3::new((cmax - rgb.x) / cdelta, (cmax - rgb.y) / cdelta,
                            (cmax - rgb.z) / cdelta);
        h = if rgb.x == cmax { c.z - c.y }
            else if rgb.y == cmax { 2.0 + c.x - c.z }
            else { 4.0 + c.y - c.x };
        h /= 6.0;
        if h < 0.0 { h += 1.0; }
    }
    Float3::new(h, s, v)
}
pub fn hsv_to_rgb(hsv: Float3) -> Float3 {
    let (mut h, s, v) = (hsv.x, hsv.y, hsv.z);
    if s == 0.0 { return Float3::new(v, v, v); }
    if h == 1.0 { h = 0.0; }
    h *= 6.0;
    let i = h.floor();
    let f = h - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i as i32 {
        0 => Float3::new(v, t, p),
        1 => Float3::new(q, v, p),
        2 => Float3::new(p, v, t),
        3 => Float3::new(p, q, v),
        4 => Float3::new(t, p, v),
        _ => Float3::new(v, p, q),
    }
}
pub fn rgb_to_hsl(rgb: Float3) -> Float3 {
    let cmax = rgb.x.max(rgb.y).max(rgb.z);
    let cmin = rgb.x.min(rgb.y).min(rgb.z);
    let l = ((cmax + cmin) / 2.0).min(1.0);
    let (mut h, s) = if cmax == cmin {
        (0.0, 0.0)
    } else {
        let cdelta = cmax - cmin;
        let s = if l > 0.5 { cdelta / (2.0 - cmax - cmin) } else { cdelta / (cmax + cmin) };
        let h = if cmax == rgb.x {
            (rgb.y - rgb.z) / cdelta + if rgb.y < rgb.z { 6.0 } else { 0.0 }
        } else if cmax == rgb.y {
            (rgb.z - rgb.x) / cdelta + 2.0
        } else {
            (rgb.x - rgb.y) / cdelta + 4.0
        };
        (h, s)
    };
    h /= 6.0;
    Float3::new(h, s, l)
}
pub fn hsl_to_rgb(hsl: Float3) -> Float3 {
    let (h, s, l) = (hsl.x, hsl.y, hsl.z);
    let nr = ((h * 6.0 - 3.0).abs() - 1.0).clamp(0.0, 1.0);
    let ng = (2.0 - (h * 6.0 - 2.0).abs()).clamp(0.0, 1.0);
    let nb = (2.0 - (h * 6.0 - 4.0).abs()).clamp(0.0, 1.0);
    let chroma = (1.0 - (2.0 * l - 1.0).abs()) * s;
    Float3::new((nr - 0.5) * chroma + l, (ng - 0.5) * chroma + l, (nb - 0.5) * chroma + l)
}
pub fn xyy_to_xyz(x: f32, y: f32, big_y: f32) -> Float3 {
    let big_x = if y != 0.0 { x / y * big_y } else { 0.0 };
    let big_z = if y != 0.0 && big_y != 0.0 { (1.0 - x - y) / y * big_y } else { 0.0 };
    Float3::new(big_x, big_y, big_z)
}
/// Scalar version of the SSE2 bit-trick pow approximation (x^2.4).
fn fastpow24(arg: f32) -> f32 {
    fn fastpow<const EXP: u32, const E2: u32>(arg: f32) -> f32 {
        let mut ret = arg * f32::from_bits(E2);
        ret = f32::from_bits(ret.to_bits());
        ret *= f32::from_bits(EXP);
        f32::from_bits(ret.to_bits())
    }
    fn improve(old: f32, x: f32) -> f32 {
        let approx2 = old * old;
        let approx4 = approx2 * approx2;
        (4.0f32.mul_add(old, x / approx4)) / 5.0
    }
    let mut x = fastpow::<0x3F4CCCCD, 0x4F55A7FB>(arg);
    let arg2 = arg * arg;
    let arg4 = arg2 * arg2;
    for _ in 0..3 { x = improve(x, arg4); }
    x * (x * x)
}
pub fn color_srgb_to_linear_sse2(c: Float4) -> Float4 {
    let conv = |v: f32| if v < 0.04045 {
        (v / 12.92).max(0.0)
    } else {
        fastpow24((v + 0.055) / 1.055)
    };
    Float4::new(conv(c.x), conv(c.y), conv(c.z), conv(c.w))
}
pub fn color_srgb_to_linear_v3(c: Float3) -> Float3 {
    Float3::new(color_srgb_to_linear(c.x), color_srgb_to_linear(c.y), color_srgb_to_linear(c.z))
}
pub fn color_linear_to_srgb_v3(c: Float3) -> Float3 {
    Float3::new(color_linear_to_srgb(c.x), color_linear_to_srgb(c.y), color_linear_to_srgb(c.z))
}
pub fn color_linear_to_srgb_v4(c: Float4) -> Float4 {
    Float4::new(color_linear_to_srgb(c.x), color_linear_to_srgb(c.y),
                color_linear_to_srgb(c.z), c.w)
}
pub fn color_srgb_to_linear_v4(c: Float4) -> Float4 {
    let mut r = color_srgb_to_linear_sse2(c);
    r.w = c.w;
    r
}
pub fn color_highlight_compress(color: Float3, variance: Option<&mut Float3>) -> Float3 {
    let c = Float3::new(color.x + 1.0, color.y + 1.0, color.z + 1.0);
    if let Some(v) = variance {
        v.x *= (1.0 / c.x).powi(2);
        v.y *= (1.0 / c.y).powi(2);
        v.z *= (1.0 / c.z).powi(2);
    }
    Float3::new(c.x.ln(), c.y.ln(), c.z.ln())
}
pub fn color_highlight_uncompress(c: Float3) -> Float3 {
    Float3::new(c.x.exp() - 1.0, c.y.exp() - 1.0, c.z.exp() - 1.0)
}
pub fn safe_invert_color(a: Spectrum) -> Spectrum {
    let inv = |v: f32| if v != 0.0 { 1.0 / v } else { 0.0 };
    Float3::new(inv(a.x), inv(a.y), inv(a.z))
}
pub fn safe_divide_color(a: Spectrum, b: Spectrum, fallback: f32) -> Spectrum {
    let d = |x: f32, y: f32| if y != 0.0 { x / y } else { fallback };
    Float3::new(d(a.x, b.x), d(a.y, b.y), d(a.z, b.z))
}
pub fn safe_divide_even_color(a: Float3, b: Float3) -> Float3 {
    let (mut x, mut y, mut z) = (
        if b.x != 0.0 { a.x / b.x } else { 0.0 },
        if b.y != 0.0 { a.y / b.y } else { 0.0 },
        if b.z != 0.0 { a.z / b.z } else { 0.0 },
    );
    // Fill zero channels from the others so the result stays gray-ish.
    if b.x == 0.0 {
        if b.y == 0.0 { x = z; y = z; }
        else if b.z == 0.0 { x = y; z = y; }
        else { x = 0.5 * (y + z); }
    } else if b.y == 0.0 {
        if b.z == 0.0 { y = x; z = x; }
        else { y = 0.5 * (x + z); }
    } else if b.z == 0.0 {
        z = 0.5 * (x + y);
    }
    Float3::new(x, y, z)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn round_trips() {
        for v in [0.0f32, 0.18, 0.5, 1.0] {
            assert!((color_linear_to_srgb(color_srgb_to_linear(v)) - v).abs() < 1e-6);
        }
        let rgb = Float3::new(0.3, 0.5, 0.7);
        let back = hsv_to_rgb(rgb_to_hsv(rgb));
        assert!((back.x - rgb.x).abs() < 1e-6 && (back.z - rgb.z).abs() < 1e-6);
        let back2 = hsl_to_rgb(rgb_to_hsl(rgb));
        assert!((back2.y - rgb.y).abs() < 1e-6);
        assert_eq!(safe_divide_even_color(rgb, Float3::new(0.0, 2.0, 0.0)),
                   Float3::new(0.25, 0.25, 0.25));
        let fast = color_srgb_to_linear_v4(Float4::new(0.5, 0.5, 0.5, 0.25));
        assert!((fast.x - color_srgb_to_linear(0.5)).abs() < 1e-5);
        assert_eq!(fast.w, 0.25);
    }
}
