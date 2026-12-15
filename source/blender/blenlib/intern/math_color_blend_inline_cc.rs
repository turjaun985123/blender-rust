//! Rust equivalent of upstream Blender
//! `source/blender/blenlib/intern/math_color_blend_inline.cc` (commit 7d892b4e).
//! Byte colors are straight-alpha; float colors are pre-multiplied alpha.
//! Where upstream leaves `dst[3]` untouched, the returned alpha is `src1[3]`.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_color_blend_inline.cc";
pub const ORIGINAL_LINES: u32 = 1139;
pub const STATUS: &str = "written";
const EPS_SATURATION: f32 = 0.0005;
const EPS_ALPHA: f32 = 0.0005;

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

fn divide_round_i(a: i32, b: i32) -> i32 { if a >= 0 { (a + b / 2) / b } else { (a - b / 2) / b } }
fn clamp_byte(v: i32) -> u8 { v.clamp(0, 255) as u8 }
/// Per-RGB-channel byte blend: `temp(src1, src2)` mixed by src2 alpha (upstream pattern).
fn byte_channels(src1: [u8; 4], src2: [u8; 4], temp: impl Fn(i32, i32) -> i32) -> [u8; 4] {
    let fac = src2[3] as i32;
    if fac == 0 { return src1; }
    let mfac = 255 - fac;
    let mut dst = src1;
    for i in 0..3 {
        dst[i] = clamp_byte((temp(src1[i] as i32, src2[i] as i32) * fac
                             + src1[i] as i32 * mfac) / 255);
    }
    dst
}
fn byte_hsv(src1: [u8; 4], src2: [u8; 4], pick: impl Fn((f32,f32,f32),(f32,f32,f32)) -> (f32,f32,f32))
    -> [u8; 4] {
    let fac = src2[3] as i32;
    if fac == 0 { return src1; }
    let mfac = 255 - fac;
    let a = rgb_to_hsv(src1[0] as f32 / 255.0, src1[1] as f32 / 255.0, src1[2] as f32 / 255.0);
    let b = rgb_to_hsv(src2[0] as f32 / 255.0, src2[1] as f32 / 255.0, src2[2] as f32 / 255.0);
    let (h, s, v) = pick(a, b);
    let (r, g, bl) = hsv_to_rgb(h, s, v);
    let mix = |c: f32, s: u8| clamp_byte(((c * 255.0) as i32 * fac + s as i32 * mfac) / 255);
    [mix(r, src1[0]), mix(g, src1[1]), mix(bl, src1[2]), src1[3]]
}
/// Original: `blend_color_mix_byte` (straight-alpha "over").
pub fn blend_color_mix_byte(src1: [u8; 4], src2: [u8; 4]) -> [u8; 4] {
    if src2[3] == 0 { return src1; }
    let (t, mt) = (src2[3] as i32, 255 - src2[3] as i32);
    let a = mt * src1[3] as i32 + t * 255;
    let ch = |i: usize| clamp_byte(divide_round_i(
        mt * src1[3] as i32 * src1[i] as i32 + t * 255 * src2[i] as i32, a));
    [ch(0), ch(1), ch(2), clamp_byte(divide_round_i(a, 255))]
}
/// Original: `blend_color_add_byte`.
pub fn blend_color_add_byte(src1: [u8; 4], src2: [u8; 4]) -> [u8; 4] {
    if src2[3] == 0 { return src1; }
    let t = src2[3] as i32;
    let ch = |i: usize| clamp_byte(divide_round_i(src1[i] as i32 * 255 + src2[i] as i32 * t, 255).min(255));
    [ch(0), ch(1), ch(2), src1[3]]
}
/// Original: `blend_color_sub_byte`.
pub fn blend_color_sub_byte(src1: [u8; 4], src2: [u8; 4]) -> [u8; 4] {
    if src2[3] == 0 { return src1; }
    let t = src2[3] as i32;
    let ch = |i: usize| clamp_byte(divide_round_i(src1[i] as i32 * 255 - src2[i] as i32 * t, 255).max(0));
    [ch(0), ch(1), ch(2), src1[3]]
}
/// Original: `blend_color_mul_byte`.
pub fn blend_color_mul_byte(src1: [u8; 4], src2: [u8; 4]) -> [u8; 4] {
    if src2[3] == 0 { return src1; }
    let (t, mt) = (src2[3] as i32, 255 - src2[3] as i32);
    let ch = |i: usize| clamp_byte(divide_round_i(
        mt * src1[i] as i32 * 255 + t * src1[i] as i32 * src2[i] as i32, 255 * 255));
    [ch(0), ch(1), ch(2), src1[3]]
}
/// Original: `blend_color_lighten_byte`.
pub fn blend_color_lighten_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_lighten_darken(s1, s2, true) }
/// Original: `blend_color_darken_byte`.
pub fn blend_color_darken_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_lighten_darken(s1, s2, false) }
fn byte_lighten_darken(src1: [u8; 4], src2: [u8; 4], lighten: bool) -> [u8; 4] {
    if src2[3] == 0 { return src1; }
    let (t, mt) = (src2[3] as i32, 255 - src2[3] as i32);
    let ch = |i: usize| clamp_byte(divide_round_i(mt * src1[i] as i32
        + t * if lighten { src1[i].max(src2[i]) } else { src1[i].min(src2[i]) } as i32, 255));
    [ch(0), ch(1), ch(2), src1[3]]
}
/// Original: `blend_color_erase_alpha_byte`.
pub fn blend_color_erase_alpha_byte(src1: [u8; 4], src2: [u8; 4]) -> [u8; 4] {
    let mut d = src1;
    if src2[3] != 0 {
        d[3] = clamp_byte((src1[3] as i32
            - divide_round_i(src2[3] as i32 * src2[3] as i32, 255)).max(0));
    }
    d
}
/// Original: `blend_color_add_alpha_byte`.
pub fn blend_color_add_alpha_byte(src1: [u8; 4], src2: [u8; 4]) -> [u8; 4] {
    let mut d = src1;
    if src2[3] != 0 {
        d[3] = clamp_byte((src1[3] as i32
            + divide_round_i(src2[3] as i32 * src2[3] as i32, 255)).min(255));
    }
    d
}
/// Original: `blend_color_overlay_byte`.
pub fn blend_color_overlay_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_channels(s1, s2, |a, b| if a > 127 { 255 - (255 - 2 * (a - 127)) * (255 - b) / 255 }
                                  else { (2 * a * b) >> 8 }) }
/// Original: `blend_color_hardlight_byte`.
pub fn blend_color_hardlight_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_channels(s1, s2, |a, b| if b > 127 { 255 - (255 - 2 * (b - 127)) * (255 - a) / 255 }
                                  else { (2 * b * a) >> 8 }) }
/// Original: `blend_color_burn_byte`.
pub fn blend_color_burn_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_channels(s1, s2, |a, b| if b == 0 { 0 } else { (255 - (255 - a) * 255 / b).max(0) }) }
/// Original: `blend_color_linearburn_byte`.
pub fn blend_color_linearburn_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_channels(s1, s2, |a, b| (a + b - 255).max(0)) }
/// Original: `blend_color_dodge_byte`.
pub fn blend_color_dodge_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_channels(s1, s2, |a, b| if b == 255 { 255 } else { (a * 255 / (255 - b)).min(255) }) }
/// Original: `blend_color_screen_byte`.
pub fn blend_color_screen_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_channels(s1, s2, |a, b| (255 - (255 - a) * (255 - b) / 255).max(0)) }
/// Original: `blend_color_softlight_byte` (Pegtop formula).
pub fn blend_color_softlight_byte(src1: [u8; 4], src2: [u8; 4]) -> [u8; 4] {
    let fac = src2[3] as f32 / 255.0;
    if fac == 0.0 { return src1; }
    let mut dst = src1;
    for i in 0..3 {
        let (a, b) = (src1[i] as f32 / 255.0, src2[i] as f32 / 255.0);
        let screen = 1.0 - (1.0 - a) * (1.0 - b);
        let soft = ((1.0 - a) * b + screen) * a;
        dst[i] = ((a * (1.0 - fac) + soft * fac) * 255.0).round().clamp(0.0, 255.0) as u8;
    }
    dst
}
/// Original: `blend_color_pinlight_byte`.
pub fn blend_color_pinlight_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_channels(s1, s2, |a, b| if b > 127 { (2 * (b - 127)).max(a) } else { (2 * b).min(a) }) }
/// Original: `blend_color_linearlight_byte`.
pub fn blend_color_linearlight_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_channels(s1, s2, |a, b| if b > 127 { (a + 2 * (b - 127)).min(255) }
                                  else { (a + 2 * b - 255).max(0) }) }
/// Original: `blend_color_vividlight_byte`.
pub fn blend_color_vividlight_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_channels(s1, s2, |a, b| match b {
        255 => if a == 0 { 127 } else { 255 },
        0 => if a == 255 { 127 } else { 0 },
        128..=254 => (a * 255 / (2 * (255 - b))).min(255),
        _ => (255 - (255 - a) * 255 / (2 * b)).max(0),
    }) }
/// Original: `blend_color_difference_byte`.
pub fn blend_color_difference_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_channels(s1, s2, |a, b| (a - b).abs()) }
/// Original: `blend_color_exclusion_byte`.
pub fn blend_color_exclusion_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_channels(s1, s2, |a, b| 127 - ((2 * (a - 127) * (b - 127)) / 255).min(127)) }
/// Original: `blend_color_color_byte`.
pub fn blend_color_color_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_hsv(s1, s2, |a, b| (b.0, b.1, a.2)) }
/// Original: `blend_color_hue_byte`.
pub fn blend_color_hue_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_hsv(s1, s2, |a, b| (b.0, a.1, a.2)) }
/// Original: `blend_color_saturation_byte`.
pub fn blend_color_saturation_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_hsv(s1, s2, |a, b| (a.0, if a.1 > EPS_SATURATION { b.1 } else { a.1 }, a.2)) }
/// Original: `blend_color_luminosity_byte`.
pub fn blend_color_luminosity_byte(s1: [u8; 4], s2: [u8; 4]) -> [u8; 4] {
    byte_hsv(s1, s2, |a, b| (a.0, a.1, b.2)) }
/// Original: `blend_color_interpolate_byte` (pre-multiplied interpolation).
pub fn blend_color_interpolate_byte(src1: [u8; 4], src2: [u8; 4], ft: f32) -> [u8; 4] {
    let t = (255.0 * ft) as i32;
    let mt = 255 - t;
    let tmp = mt * src1[3] as i32 + t * src2[3] as i32;
    if tmp <= 0 { let mut d = src1; d[3] = 0; return d; }
    let ch = |i: usize| clamp_byte(divide_round_i(
        mt * src1[i] as i32 * src1[3] as i32 + t * src2[i] as i32 * src2[3] as i32, tmp));
    [ch(0), ch(1), ch(2), clamp_byte(divide_round_i(tmp, 255))]
}

/// Per-RGB-channel float blend mixed by src2 alpha (upstream pattern).
fn float_channels(src1: [f32; 4], src2: [f32; 4], temp: impl Fn(f32, f32) -> f32) -> [f32; 4] {
    let fac = src2[3];
    if fac == 0.0 { return src1; }
    let mut dst = src1;
    for i in 0..3 { dst[i] = temp(src1[i], src2[i]) * fac + src1[i] * (1.0 - fac); }
    dst
}
fn float_hsv(src1: [f32; 4], src2: [f32; 4],
             pick: impl Fn((f32,f32,f32),(f32,f32,f32)) -> (f32,f32,f32)) -> [f32; 4] {
    let fac = src2[3];
    if fac == 0.0 { return src1; }
    let a = rgb_to_hsv(src1[0], src1[1], src1[2]);
    let b = rgb_to_hsv(src2[0], src2[1], src2[2]);
    let (h, s, v) = pick(a, b);
    let (r, g, bl) = hsv_to_rgb(h, s, v);
    [r * fac + src1[0] * (1.0 - fac), g * fac + src1[1] * (1.0 - fac),
     bl * fac + src1[2] * (1.0 - fac), src1[3]]
}
/// Original: `blend_color_mix_float` (pre-multiplied "over").
pub fn blend_color_mix_float(src1: [f32; 4], src2: [f32; 4]) -> [f32; 4] {
    if src2[3] == 0.0 { return src1; }
    let mt = 1.0 - src2[3];
    [mt * src1[0] + src2[0], mt * src1[1] + src2[1], mt * src1[2] + src2[2],
     mt * src1[3] + src2[3]]
}
/// Original: `blend_color_add_float`.
pub fn blend_color_add_float(src1: [f32; 4], src2: [f32; 4]) -> [f32; 4] {
    if src2[3] == 0.0 { return src1; }
    [src1[0] + src2[0] * src1[3], src1[1] + src2[1] * src1[3],
     src1[2] + src2[2] * src1[3], src1[3]]
}
/// Original: `blend_color_sub_float`.
pub fn blend_color_sub_float(src1: [f32; 4], src2: [f32; 4]) -> [f32; 4] {
    if src2[3] == 0.0 { return src1; }
    [(src1[0] - src2[0] * src1[3]).max(0.0), (src1[1] - src2[1] * src1[3]).max(0.0),
     (src1[2] - src2[2] * src1[3]).max(0.0), src1[3]]
}
/// Original: `blend_color_mul_float`.
pub fn blend_color_mul_float(src1: [f32; 4], src2: [f32; 4]) -> [f32; 4] {
    if src2[3] == 0.0 { return src1; }
    let mt = 1.0 - src2[3];
    let ch = |i: usize| mt * src1[i] + src1[i] * src2[i] * src1[3];
    [ch(0), ch(1), ch(2), src1[3]]
}
fn float_lighten_darken(src1: [f32; 4], src2: [f32; 4], lighten: bool) -> [f32; 4] {
    if src2[3] == 0.0 { return src1; }
    let (t, mt) = (src2[3], 1.0 - src2[3]);
    let map = src1[3] / src2[3];
    let ch = |i: usize| mt * src1[i] + t * if lighten {
        src1[i].max(src2[i] * map) } else { src1[i].min(src2[i] * map) };
    [ch(0), ch(1), ch(2), src1[3]]
}
/// Original: `blend_color_lighten_float`.
pub fn blend_color_lighten_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_lighten_darken(s1, s2, true) }
/// Original: `blend_color_darken_float`.
pub fn blend_color_darken_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_lighten_darken(s1, s2, false) }
/// Original: `blend_color_erase_alpha_float`.
pub fn blend_color_erase_alpha_float(src1: [f32; 4], src2: [f32; 4]) -> [f32; 4] {
    if src2[3] == 0.0 || src1[3] <= 0.0 { return src1; }
    let mut alpha = (src1[3] - src2[3]).max(0.0);
    if alpha <= EPS_ALPHA { alpha = 0.0; }
    let map = alpha / src1[3];
    [src1[0] * map, src1[1] * map, src1[2] * map, alpha]
}
/// Original: `blend_color_add_alpha_float`.
pub fn blend_color_add_alpha_float(src1: [f32; 4], src2: [f32; 4]) -> [f32; 4] {
    if src2[3] == 0.0 || src1[3] >= 1.0 { return src1; }
    let mut alpha = (src1[3] + src2[3]).min(1.0);
    if alpha >= 1.0 - EPS_ALPHA { alpha = 1.0; }
    let map = if src1[3] > 0.0 { alpha / src1[3] } else { 1.0 };
    [src1[0] * map, src1[1] * map, src1[2] * map, alpha]
}
/// Original: `blend_color_overlay_float`.
pub fn blend_color_overlay_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_channels(s1, s2, |a, b| (if a > 0.5 { 1.0 - (1.0 - 2.0 * (a - 0.5)) * (1.0 - b) }
                                    else { 2.0 * a * b }).min(1.0)) }
/// Original: `blend_color_hardlight_float`.
pub fn blend_color_hardlight_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_channels(s1, s2, |a, b| (if b > 0.5 { 1.0 - (1.0 - 2.0 * (b - 0.5)) * (1.0 - a) }
                                    else { 2.0 * b * a }).min(1.0)) }
/// Original: `blend_color_burn_float`.
pub fn blend_color_burn_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_channels(s1, s2, |a, b| if b == 0.0 { 0.0 } else { (1.0 - (1.0 - a) / b).max(0.0) }) }
/// Original: `blend_color_linearburn_float`.
pub fn blend_color_linearburn_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_channels(s1, s2, |a, b| (a + b - 1.0).max(0.0)) }
/// Original: `blend_color_dodge_float`.
pub fn blend_color_dodge_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_channels(s1, s2, |a, b| if b >= 1.0 { 1.0 } else { (a / (1.0 - b)).min(1.0) }) }
/// Original: `blend_color_screen_float`.
pub fn blend_color_screen_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_channels(s1, s2, |a, b| (1.0 - (1.0 - a) * (1.0 - b)).max(0.0)) }
/// Original: `blend_color_softlight_float`.
pub fn blend_color_softlight_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_channels(s1, s2, |a, b| ((1.0 - a) * b + (1.0 - (1.0 - a) * (1.0 - b))) * a) }
/// Original: `blend_color_pinlight_float`.
pub fn blend_color_pinlight_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_channels(s1, s2, |a, b| if b > 0.5 { (2.0 * (b - 0.5)).max(a) } else { (2.0 * b).min(a) }) }
/// Original: `blend_color_linearlight_float`.
pub fn blend_color_linearlight_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_channels(s1, s2, |a, b| if b > 0.5 { (a + 2.0 * (b - 0.5)).min(1.0) }
                                   else { (a + 2.0 * b - 1.0).max(0.0) }) }
/// Original: `blend_color_vividlight_float`.
pub fn blend_color_vividlight_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_channels(s1, s2, |a, b| {
        if b == 1.0 { if a == 0.0 { 0.5 } else { 1.0 } }
        else if b == 0.0 { if a == 1.0 { 0.5 } else { 0.0 } }
        else if b > 0.5 { (a / (2.0 * (1.0 - b))).min(1.0) }
        else { (1.0 - (1.0 - a) / (2.0 * b)).max(0.0) }
    }) }
/// Original: `blend_color_difference_float`.
pub fn blend_color_difference_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_channels(s1, s2, |a, b| (a - b).abs()) }
/// Original: `blend_color_exclusion_float`.
pub fn blend_color_exclusion_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_channels(s1, s2, |a, b| 0.5 - 2.0 * (a - 0.5) * (b - 0.5)) }
/// Original: `blend_color_color_float`.
pub fn blend_color_color_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_hsv(s1, s2, |a, b| (b.0, b.1, a.2)) }
/// Original: `blend_color_hue_float`.
pub fn blend_color_hue_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_hsv(s1, s2, |a, b| (b.0, a.1, a.2)) }
/// Original: `blend_color_saturation_float`.
pub fn blend_color_saturation_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_hsv(s1, s2, |a, b| (a.0, if a.1 > EPS_SATURATION { b.1 } else { a.1 }, a.2)) }
/// Original: `blend_color_luminosity_float`.
pub fn blend_color_luminosity_float(s1: [f32; 4], s2: [f32; 4]) -> [f32; 4] {
    float_hsv(s1, s2, |a, b| (a.0, a.1, b.2)) }
/// Original: `blend_color_interpolate_float`.
pub fn blend_color_interpolate_float(src1: [f32; 4], src2: [f32; 4], t: f32) -> [f32; 4] {
    let mt = 1.0 - t;
    [mt * src1[0] + t * src2[0], mt * src1[1] + t * src2[1],
     mt * src1[2] + t * src2[2], mt * src1[3] + t * src2[3]]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn byte_modes() {
        assert_eq!(blend_color_mix_byte([0, 0, 0, 255], [255, 0, 0, 255]), [255, 0, 0, 255]);
        assert_eq!(blend_color_mix_byte([10, 20, 30, 40], [0, 0, 0, 0]), [10, 20, 30, 40]);
        assert_eq!(blend_color_add_byte([200, 0, 0, 255], [100, 0, 0, 255])[0], 255);
        assert_eq!(blend_color_difference_byte([10, 0, 0, 255], [30, 0, 0, 255])[0], 20);
        assert_eq!(blend_color_interpolate_byte([0,0,0,255], [255,255,255,255], 1.0),
                   [255, 255, 255, 255]);
    }
    #[test] fn float_modes() {
        assert_eq!(blend_color_mix_float([0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0]),
                   [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(blend_color_screen_float([0.0; 4], [0.5, 0.5, 0.5, 1.0])[0], 0.5);
        assert_eq!(blend_color_erase_alpha_float([0.5, 0.5, 0.5, 0.5], [0.0, 0.0, 0.0, 0.5])[3], 0.0);
    }
}
