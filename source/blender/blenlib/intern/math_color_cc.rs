//! Rust equivalent of upstream Blender `source/blender/blenlib/intern/math_color.cc`
//! (commit 7d892b4e). Out-pointer APIs return tuples/arrays; `*_compat` variants
//! take and return the previous HSV/HSL value. SIMD sRGB paths are scalar
//! equivalents (exact `powf` instead of the fast approximations).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_color.cc";
pub const ORIGINAL_LINES: u32 = 1016;
pub const STATUS: &str = "written";

pub const BLI_YCC_ITU_BT601: i32 = 0;
pub const BLI_YCC_ITU_BT709: i32 = 1;
pub const BLI_YCC_JFIF_0_255: i32 = 2;
pub const BLI_YUV_ITU_BT601: i32 = 0;
pub const BLI_YUV_ITU_BT709: i32 = 1;

fn hue_rgb(h: f32) -> (f32, f32, f32) {
    (((h * 6.0 - 3.0).abs() - 1.0).clamp(0.0, 1.0),
     (2.0 - (h * 6.0 - 2.0).abs()).clamp(0.0, 1.0),
     (2.0 - (h * 6.0 - 4.0).abs()).clamp(0.0, 1.0))
}
/// Original: `hsv_to_rgb`.
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let (nr, ng, nb) = hue_rgb(h);
    (((nr - 1.0) * s + 1.0) * v, ((ng - 1.0) * s + 1.0) * v, ((nb - 1.0) * s + 1.0) * v)
}
/// Original: `hsl_to_rgb`.
pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    let (nr, ng, nb) = hue_rgb(h);
    let chroma = (1.0 - (2.0 * l - 1.0).abs()) * s;
    ((nr - 0.5) * chroma + l, (ng - 0.5) * chroma + l, (nb - 0.5) * chroma + l)
}
/// Original: `hsv_to_rgb_v`.
pub fn hsv_to_rgb_v(hsv: [f32; 3]) -> [f32; 3] {
    let (r, g, b) = hsv_to_rgb(hsv[0], hsv[1], hsv[2]); [r, g, b] }
/// Original: `hsl_to_rgb_v`.
pub fn hsl_to_rgb_v(hsl: [f32; 3]) -> [f32; 3] {
    let (r, g, b) = hsl_to_rgb(hsl[0], hsl[1], hsl[2]); [r, g, b] }
/// Original: `rgb_to_yuv`.
pub fn rgb_to_yuv(r: f32, g: f32, b: f32, colorspace: i32) -> (f32, f32, f32) {
    if colorspace == BLI_YUV_ITU_BT601 {
        (0.299 * r + 0.587 * g + 0.114 * b,
         -0.147 * r - 0.289 * g + 0.436 * b,
         0.615 * r - 0.515 * g - 0.100 * b)
    } else {
        (0.2126 * r + 0.7152 * g + 0.0722 * b,
         -0.09991 * r - 0.33609 * g + 0.436 * b,
         0.615 * r - 0.55861 * g - 0.05639 * b)
    }
}
/// Original: `yuv_to_rgb`.
pub fn yuv_to_rgb(y: f32, u: f32, v: f32, colorspace: i32) -> (f32, f32, f32) {
    if colorspace == BLI_YUV_ITU_BT601 {
        (y + 1.140 * v, y - 0.394 * u - 0.581 * v, y + 2.032 * u)
    } else {
        (y + 1.28033 * v, y - 0.21482 * u - 0.38059 * v, y + 2.12798 * u)
    }
}
/// Original: `rgb_to_ycc` — returns (y, cb, cr) in 0..255-ish range.
pub fn rgb_to_ycc(r: f32, g: f32, b: f32, colorspace: i32) -> (f32, f32, f32) {
    let (sr, sg, sb) = (255.0 * r, 255.0 * g, 255.0 * b);
    match colorspace {
        BLI_YCC_ITU_BT601 => (0.257 * sr + 0.504 * sg + 0.098 * sb + 16.0,
                              -0.148 * sr - 0.291 * sg + 0.439 * sb + 128.0,
                              0.439 * sr - 0.368 * sg - 0.071 * sb + 128.0),
        BLI_YCC_ITU_BT709 => (0.183 * sr + 0.614 * sg + 0.062 * sb + 16.0,
                              -0.101 * sr - 0.338 * sg + 0.439 * sb + 128.0,
                              0.439 * sr - 0.399 * sg - 0.040 * sb + 128.0),
        BLI_YCC_JFIF_0_255 => (0.299 * sr + 0.587 * sg + 0.114 * sb,
                               -0.16874 * sr - 0.33126 * sg + 0.5 * sb + 128.0,
                               0.5 * sr - 0.41869 * sg - 0.08131 * sb + 128.0),
        _ => (128.0, 128.0, 128.0),
    }
}
/// Original: `ycc_to_rgb`.
pub fn ycc_to_rgb(y: f32, cb: f32, cr: f32, colorspace: i32) -> (f32, f32, f32) {
    let (r, g, b) = match colorspace {
        BLI_YCC_ITU_BT601 => (1.164 * (y - 16.0) + 1.596 * (cr - 128.0),
                              1.164 * (y - 16.0) - 0.813 * (cr - 128.0) - 0.392 * (cb - 128.0),
                              1.164 * (y - 16.0) + 2.017 * (cb - 128.0)),
        BLI_YCC_ITU_BT709 => (1.164 * (y - 16.0) + 1.793 * (cr - 128.0),
                              1.164 * (y - 16.0) - 0.534 * (cr - 128.0) - 0.213 * (cb - 128.0),
                              1.164 * (y - 16.0) + 2.115 * (cb - 128.0)),
        BLI_YCC_JFIF_0_255 => (y + 1.402 * cr - 179.456,
                               y - 0.34414 * cb - 0.71414 * cr + 135.45984,
                               y + 1.772 * cb - 226.816),
        _ => (128.0, 128.0, 128.0),
    };
    (r / 255.0, g / 255.0, b / 255.0)
}
/// Original: `hex_to_rgba`. Returns `(r, g, b, Option<a>)`, `None` on parse failure.
pub fn hex_to_rgba(hexcol: &str) -> Option<(f32, f32, f32, Option<f32>)> {
    let s = hexcol.strip_prefix('#').unwrap_or(hexcol);
    let digits: Vec<u32> = s.chars().map(|ch| ch.to_digit(16)).collect::<Option<_>>()?;
    let pair = |i: usize| digits[i] * 16 + digits[i + 1];
    let dup = |i: usize| digits[i] * 16 + digits[i];
    let (r, g, b, a) = match digits.len() {
        8 => (pair(0), pair(2), pair(4), Some(pair(6))),
        7 => (pair(0), pair(2), pair(4), Some(digits[6] << 4)),
        6 => (pair(0), pair(2), pair(4), None),
        5 => (dup(0), dup(1), dup(2), Some(pair(3))),
        4 => (dup(0), dup(1), dup(2), Some(dup(3))),
        3 => (dup(0), dup(1), dup(2), None),
        2 => { let v = pair(0); (v, v, v, None) }
        1 => { let v = dup(0); (v, v, v, None) }
        _ => return None,
    };
    let scale = 1.0 / 255.0;
    Some(((r as f32 * scale).clamp(0.0, 1.0), (g as f32 * scale).clamp(0.0, 1.0),
          (b as f32 * scale).clamp(0.0, 1.0),
          a.map(|a| (a as f32 * scale).clamp(0.0, 1.0))))
}
/// Original: `hex_to_rgb` (unchanged-output-on-failure becomes `None`).
pub fn hex_to_rgb(hexcol: &str) -> Option<(f32, f32, f32)> {
    hex_to_rgba(hexcol).map(|(r, g, b, _)| (r, g, b))
}
/// Original: `rgb_to_hsv`.
pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let (mut r, mut g, mut b) = (r, g, b);
    let mut k = 0.0f32;
    if g < b { std::mem::swap(&mut g, &mut b); k = -1.0; }
    let mut min_gb = b;
    if r < g {
        std::mem::swap(&mut r, &mut g);
        k = -2.0 / 6.0 - k;
        min_gb = g.min(b);
    }
    let chroma = r - min_gb;
    ((k + (g - b) / (6.0 * chroma + 1e-20)).abs(), chroma / (r + 1e-20), r)
}
/// Original: `rgb_to_hsv_v`.
pub fn rgb_to_hsv_v(rgb: [f32; 3]) -> [f32; 3] {
    let (h, s, v) = rgb_to_hsv(rgb[0], rgb[1], rgb[2]); [h, s, v] }
/// Original: `rgb_to_hsl`.
pub fn rgb_to_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let cmax = r.max(g).max(b);
    let cmin = r.min(g).min(b);
    let l = ((cmax + cmin) / 2.0).min(1.0);
    if cmax == cmin { return (0.0, 0.0, l); }
    let d = cmax - cmin;
    let s = if l > 0.5 { d / (2.0 - cmax - cmin) } else { d / (cmax + cmin) };
    let h = if cmax == r { (g - b) / d + if g < b { 6.0 } else { 0.0 } }
            else if cmax == g { (b - r) / d + 2.0 }
            else { (r - g) / d + 4.0 };
    (h / 6.0, s, l)
}
/// Original: `rgb_to_hsl_v`.
pub fn rgb_to_hsl_v(rgb: [f32; 3]) -> [f32; 3] {
    let (h, s, l) = rgb_to_hsl(rgb[0], rgb[1], rgb[2]); [h, s, l] }
fn compat_hue(h: f32, orig_h: f32) -> f32 {
    let threshold = 1e-5;
    if h.abs() <= threshold && (orig_h - 1.0).abs() <= threshold { 1.0 }
    else if (h - 1.0).abs() <= threshold && orig_h.abs() <= threshold { 0.0 }
    else { h }
}
/// Original: `rgb_to_hsl_compat` (previous HSL passed in/out).
pub fn rgb_to_hsl_compat(r: f32, g: f32, b: f32, prev: [f32; 3]) -> [f32; 3] {
    let (mut h, mut s, l) = rgb_to_hsl(r, g, b);
    if l <= 1e-5 || s <= 1e-5 { h = prev[0]; s = prev[1]; }
    [compat_hue(h, prev[0]), s, l]
}
/// Original: `rgb_to_hsl_compat_v`.
pub fn rgb_to_hsl_compat_v(rgb: [f32; 3], prev: [f32; 3]) -> [f32; 3] {
    rgb_to_hsl_compat(rgb[0], rgb[1], rgb[2], prev) }
/// Original: `rgb_to_hsv_compat`.
pub fn rgb_to_hsv_compat(r: f32, g: f32, b: f32, prev: [f32; 3]) -> [f32; 3] {
    let (mut h, mut s, v) = rgb_to_hsv(r, g, b);
    if v <= 1e-5 { h = prev[0]; s = prev[1]; }
    else if s <= 1e-5 { h = prev[0]; }
    [compat_hue(h, prev[0]), s, v]
}
/// Original: `rgb_to_hsv_compat_v`.
pub fn rgb_to_hsv_compat_v(rgb: [f32; 3], prev: [f32; 3]) -> [f32; 3] {
    rgb_to_hsv_compat(rgb[0], rgb[1], rgb[2], prev) }
/// Original: `hsv_clamp_v`.
pub fn hsv_clamp_v(hsv: &mut [f32; 3], v_max: f32) {
    if hsv[0] < 0.0 || hsv[0] > 1.0 { hsv[0] -= hsv[0].floor(); }
    hsv[1] = hsv[1].clamp(0.0, 1.0);
    hsv[2] = hsv[2].clamp(0.0, v_max);
}
/// Original: `hsv_to_cpack`.
pub fn hsv_to_cpack(h: f32, s: f32, v: f32) -> u32 {
    let (rf, gf, bf) = hsv_to_rgb(h, s, v);
    (rf * 255.0) as u32 + (gf * 255.0) as u32 * 256 + (bf * 255.0) as u32 * 256 * 256
}
/// Original: `rgb_to_cpack`.
pub fn rgb_to_cpack(r: f32, g: f32, b: f32) -> u32 {
    let c = |x: f32| ((255.0 * x.max(0.0)).floor() as u32).min(255);
    c(r) + c(g) * 256 + c(b) * 256 * 256
}
/// Original: `cpack_to_rgb`.
pub fn cpack_to_rgb(col: u32) -> (f32, f32, f32) {
    ((col & 0xFF) as f32 / 255.0, ((col >> 8) & 0xFF) as f32 / 255.0,
     ((col >> 16) & 0xFF) as f32 / 255.0)
}
/// Original: `srgb_to_linearrgb`.
pub fn srgb_to_linearrgb(c: f32) -> f32 {
    if c < 0.04045 { if c < 0.0 { 0.0 } else { c / 12.92 } }
    else { ((c + 0.055) / 1.055).powf(2.4) }
}
/// Original: `linearrgb_to_srgb`.
pub fn linearrgb_to_srgb(c: f32) -> f32 {
    if c < 0.0031308 { if c < 0.0 { 0.0 } else { c * 12.92 } }
    else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}
/// Original: `srgb_to_linearrgb_v3_v3`.
pub fn srgb_to_linearrgb_v3_v3(srgb: [f32; 3]) -> [f32; 3] { srgb.map(srgb_to_linearrgb) }
/// Original: `linearrgb_to_srgb_v3_v3`.
pub fn linearrgb_to_srgb_v3_v3(linear: [f32; 3]) -> [f32; 3] { linear.map(linearrgb_to_srgb) }
/// Original: `linearrgb_to_srgb_uchar4_n` (optional 3x3 matrix, column-major).
pub fn linearrgb_to_srgb_uchar4_n(linear: &[[f32; 4]], matrix: Option<[[f32; 3]; 3]>)
    -> Vec<[u8; 4]> {
    linear.iter().map(|px| {
        let mut rgb = [px[0], px[1], px[2]];
        if let Some(m) = matrix {
            rgb = [m[0][0] * px[0] + m[1][0] * px[1] + m[2][0] * px[2],
                   m[0][1] * px[0] + m[1][1] * px[1] + m[2][1] * px[2],
                   m[0][2] * px[0] + m[1][2] * px[1] + m[2][2] * px[2]];
        }
        let s = linearrgb_to_srgb_v3_v3(rgb);
        let to_byte = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        [to_byte(s[0]), to_byte(s[1]), to_byte(s[2]), to_byte(px[3])]
    }).collect()
}
/// Original: `rgb_float_set_hue_float_offset`.
pub fn rgb_float_set_hue_float_offset(rgb: &mut [f32; 3], hue_offset: f32) {
    let mut hsv = rgb_to_hsv_v(*rgb);
    hsv[0] += hue_offset;
    if hsv[0] > 1.0 { hsv[0] -= 1.0; } else if hsv[0] < 0.0 { hsv[0] += 1.0; }
    *rgb = hsv_to_rgb_v(hsv);
}
/// Original: `rgb_byte_set_hue_float_offset`.
pub fn rgb_byte_set_hue_float_offset(rgb: &mut [u8; 3], hue_offset: f32) {
    let mut f = [rgb[0] as f32 / 255.0, rgb[1] as f32 / 255.0, rgb[2] as f32 / 255.0];
    rgb_float_set_hue_float_offset(&mut f, hue_offset);
    for i in 0..3 { rgb[i] = (f[i].clamp(0.0, 1.0) * 255.0 + 0.5) as u8; }
}
/// Original: `BLI_color_from_srgb_table` + `BLI_init_srgb_conversion`
/// (computed on demand instead of a mutable global).
pub fn bli_color_from_srgb_table() -> [f32; 256] {
    let mut table = [0.0f32; 256];
    for (b, slot) in table.iter_mut().enumerate() {
        *slot = srgb_to_linearrgb(b as f32 / 255.0);
    }
    table
}

/// Original: `math::locus_entry_t` + Planckian locus table.
#[derive(Clone, Copy)]
struct LocusEntry { mired: f32, uv: [f32; 2], t: f32 }
impl LocusEntry {
    fn dist(&self, p: [f32; 2]) -> f32 { (p[1] - self.uv[1]) - self.t * (p[0] - self.uv[0]) }
}
const PLANCK_LOCUS: [LocusEntry; 31] = [
    LocusEntry { mired: 0.0, uv: [0.18006, 0.26352], t: -0.24341 },
    LocusEntry { mired: 10.0, uv: [0.18066, 0.26589], t: -0.25479 },
    LocusEntry { mired: 20.0, uv: [0.18133, 0.26846], t: -0.26876 },
    LocusEntry { mired: 30.0, uv: [0.18208, 0.27119], t: -0.28539 },
    LocusEntry { mired: 40.0, uv: [0.18293, 0.27407], t: -0.30470 },
    LocusEntry { mired: 50.0, uv: [0.18388, 0.27709], t: -0.32675 },
    LocusEntry { mired: 60.0, uv: [0.18494, 0.28021], t: -0.35156 },
    LocusEntry { mired: 70.0, uv: [0.18611, 0.28342], t: -0.37915 },
    LocusEntry { mired: 80.0, uv: [0.18740, 0.28668], t: -0.40955 },
    LocusEntry { mired: 90.0, uv: [0.18880, 0.28997], t: -0.44278 },
    LocusEntry { mired: 100.0, uv: [0.19032, 0.29326], t: -0.47888 },
    LocusEntry { mired: 125.0, uv: [0.19462, 0.30141], t: -0.58204 },
    LocusEntry { mired: 150.0, uv: [0.19962, 0.30921], t: -0.70471 },
    LocusEntry { mired: 175.0, uv: [0.20525, 0.31647], t: -0.84901 },
    LocusEntry { mired: 200.0, uv: [0.21142, 0.32312], t: -1.0182 },
    LocusEntry { mired: 225.0, uv: [0.21807, 0.32909], t: -1.2168 },
    LocusEntry { mired: 250.0, uv: [0.22511, 0.33439], t: -1.4512 },
    LocusEntry { mired: 275.0, uv: [0.23247, 0.33904], t: -1.7298 },
    LocusEntry { mired: 300.0, uv: [0.24010, 0.34308], t: -2.0637 },
    LocusEntry { mired: 325.0, uv: [0.24792, 0.34655], t: -2.4681 },
    LocusEntry { mired: 350.0, uv: [0.25591, 0.34951], t: -2.9641 },
    LocusEntry { mired: 375.0, uv: [0.26400, 0.35200], t: -3.5814 },
    LocusEntry { mired: 400.0, uv: [0.27218, 0.35407], t: -4.3633 },
    LocusEntry { mired: 425.0, uv: [0.28039, 0.35577], t: -5.3762 },
    LocusEntry { mired: 450.0, uv: [0.28863, 0.35714], t: -6.7262 },
    LocusEntry { mired: 475.0, uv: [0.29685, 0.35823], t: -8.5955 },
    LocusEntry { mired: 500.0, uv: [0.30505, 0.35907], t: -11.324 },
    LocusEntry { mired: 525.0, uv: [0.31320, 0.35968], t: -15.628 },
    LocusEntry { mired: 550.0, uv: [0.32129, 0.36011], t: -23.325 },
    LocusEntry { mired: 575.0, uv: [0.32931, 0.36038], t: -40.770 },
    LocusEntry { mired: 600.0, uv: [0.33724, 0.36051], t: -116.45 },
];
fn lerp(a: f32, b: f32, f: f32) -> f32 { a * (1.0 - f) + b * f }
/// Original: `math::whitepoint_to_temp_tint` — `None` replaces `false`.
pub fn whitepoint_to_temp_tint(white: [f32; 3]) -> Option<(f32, f32)> {
    let denom = white[0] + 15.0 * white[1] + 3.0 * white[2];
    let uv = [4.0 * white[0] / denom, 6.0 * white[1] / denom];
    let i = PLANCK_LOCUS.iter().position(|e| e.dist(uv) < 0.0)?;
    if i == 0 { return None; }
    let (low, high) = (PLANCK_LOCUS[i - 1], PLANCK_LOCUS[i]);
    let d_low = low.dist(uv) / (1.0 + low.t * low.t).sqrt();
    let d_high = high.dist(uv) / (1.0 + high.t * high.t).sqrt();
    let f = d_low / (d_low - d_high);
    let uv_temp = [lerp(low.uv[0], high.uv[0], f), lerp(low.uv[1], high.uv[1], f)];
    let abs_tint = ((uv[0] - uv_temp[0]).powi(2) + (uv[1] - uv_temp[1]).powi(2)).sqrt() * 3000.0;
    if abs_tint > 150.0 { return None; }
    let temperature = 1e6 / lerp(low.mired, high.mired, f);
    let tint = abs_tint * if uv[0] < uv_temp[0] { 1.0 } else { -1.0 };
    Some((temperature, tint))
}
/// Original: `math::whitepoint_from_temp_tint` (XYZ, Y = 1).
pub fn whitepoint_from_temp_tint(temperature: f32, tint: f32) -> [f32; 3] {
    let mired = (1e6 / temperature).clamp(PLANCK_LOCUS[0].mired, PLANCK_LOCUS[30].mired);
    let i = PLANCK_LOCUS.iter().position(|e| e.mired >= mired).unwrap_or(30).max(1);
    let (low, high) = (PLANCK_LOCUS[i - 1], PLANCK_LOCUS[i]);
    let f = (mired - low.mired) / (high.mired - low.mired);
    let mut uv = [lerp(low.uv[0], high.uv[0], f), lerp(low.uv[1], high.uv[1], f)];
    let norm = |v: [f32; 2]| { let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
                               [v[0] / l, v[1] / l] };
    let iso = norm([lerp(norm([1.0, low.t])[0], norm([1.0, high.t])[0], f),
                    lerp(norm([1.0, low.t])[1], norm([1.0, high.t])[1], f)]);
    uv[0] -= iso[0] * tint / 3000.0;
    uv[1] -= iso[1] * tint / 3000.0;
    let denom = 2.0 * uv[0] - 8.0 * uv[1] + 4.0;
    let (x, y) = (3.0 * uv[0] / denom, 2.0 * uv[1] / denom);
    [x / y, 1.0, (1.0 - x - y) / y]
}
/// Original: `math::chromatic_adaption_matrix` (Bradford), column-major 3x3.
pub fn chromatic_adaption_matrix(from_xyz: [f32; 3], to_xyz: [f32; 3]) -> [[f32; 3]; 3] {
    let bradford = [[0.8951, -0.7502, 0.0389],
                    [0.2664, 1.7135, -0.0685],
                    [-0.1614, 0.0367, 1.0296]];
    let mul_vec = |m: [[f32; 3]; 3], v: [f32; 3]| {
        [m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
         m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
         m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2]]
    };
    let from_lms = mul_vec(bradford, from_xyz).map(|x| x / from_xyz[1]);
    let to_lms = mul_vec(bradford, to_xyz).map(|x| x / to_xyz[1]);
    let scale = [to_lms[0] / from_lms[0], to_lms[1] / from_lms[1], to_lms[2] / from_lms[2]];
    // invert(bradford) * diag(scale) * bradford
    let inv = invert3(bradford);
    let mut scaled = bradford;
    for c in 0..3 { for r in 0..3 { scaled[c][r] *= scale[r]; } }
    let mut out = [[0.0f32; 3]; 3];
    for c in 0..3 { out[c] = mul_vec(inv, scaled[c]); }
    out
}
fn invert3(m: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let (a, b, c) = (m[0], m[1], m[2]);
    let det = a[0] * (b[1] * c[2] - b[2] * c[1])
            - b[0] * (a[1] * c[2] - a[2] * c[1])
            + c[0] * (a[1] * b[2] - a[2] * b[1]);
    let inv_det = 1.0 / det;
    [[(b[1] * c[2] - b[2] * c[1]) * inv_det,
      (a[2] * c[1] - a[1] * c[2]) * inv_det,
      (a[1] * b[2] - a[2] * b[1]) * inv_det],
     [(b[2] * c[0] - b[0] * c[2]) * inv_det,
      (a[0] * c[2] - a[2] * c[0]) * inv_det,
      (a[2] * b[0] - a[0] * b[2]) * inv_det],
     [(b[0] * c[1] - b[1] * c[0]) * inv_det,
      (a[1] * c[0] - a[0] * c[1]) * inv_det,
      (a[0] * b[1] - a[1] * b[0]) * inv_det]]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn hsv_round_trip() {
        let rgb = hsv_to_rgb_v([0.0, 1.0, 1.0]);
        assert_eq!(rgb, [1.0, 0.0, 0.0]);
        assert_eq!(rgb_to_hsv_v(rgb), [0.0, 1.0, 1.0]);
        let hsl = rgb_to_hsl_v([1.0, 0.0, 0.0]);
        assert_eq!(hsl_to_rgb_v(hsl), [1.0, 0.0, 0.0]);
    }
    #[test] fn hex_and_srgb() {
        assert_eq!(hex_to_rgb("#f00"), Some((1.0, 0.0, 0.0)));
        assert_eq!(hex_to_rgba("#ff000080").unwrap().3, Some(128.0 / 255.0));
        assert_eq!(hex_to_rgb("xyz"), None);
        assert!((linearrgb_to_srgb(srgb_to_linearrgb(0.5)) - 0.5).abs() < 1e-6);
        assert_eq!(bli_color_from_srgb_table()[255], 1.0);
    }
    #[test] fn whitepoint_round_trip() {
        let white = whitepoint_from_temp_tint(6500.0, 0.0);
        let (temp, tint) = whitepoint_to_temp_tint(white).unwrap();
        assert!((temp - 6500.0).abs() < 50.0, "temp {temp}");
        assert!(tint.abs() < 5.0, "tint {tint}");
        let m = chromatic_adaption_matrix(white, white);
        for i in 0..3 { assert!((m[i][i] - 1.0).abs() < 1e-5); }
    }
}
