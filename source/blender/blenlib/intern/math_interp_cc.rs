//! Rust equivalent of upstream Blender `source/blender/blenlib/intern/math_interp.cc`
//! (commit 7d892b4e), namespace `blender::math`. Buffers are row-major RGBA
//! (or `components`-channel) slices; coordinates are in texel space.
//! Deviations: SSE paths replaced by scalar code with identical math; the
//! 256-entry EWA weight table is evaluated from its defining formula.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_interp.cc";
pub const ORIGINAL_LINES: u32 = 749;
pub const STATUS: &str = "written";

/// Original: `InterpWrapMode` (from BLI_math_interp.hh).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpWrapMode { Extend, Repeat, Border }
/// Original: `eCubicFilter`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CubicFilter { BSpline, Mitchell }

/// Original: `wrap_coord(u, size, wrap)`; -1 for border samples.
pub fn wrap_coord(u: f32, size: i32, wrap: InterpWrapMode) -> i32 {
    if u >= 0.0 {
        if u < size as f32 { return u as i32; }
        match wrap {
            InterpWrapMode::Extend => size - 1,
            InterpWrapMode::Repeat => (u as u32 % size as u32) as i32,
            InterpWrapMode::Border => -1,
        }
    } else {
        match wrap {
            InterpWrapMode::Extend => 0,
            InterpWrapMode::Repeat => {
                let x = ((-u.floor()) as u32 % size as u32) as i32;
                if x != 0 { size - x } else { 0 }
            }
            InterpWrapMode::Border => -1,
        }
    }
}
/// Original: `cubic_filter_coefficients<filter>(f)` for samples at -1,0,+1,+2.
pub fn cubic_filter_coefficients(filter: CubicFilter, f: f32) -> [f32; 4] {
    let (f2, f3) = (f * f, f * f * f);
    match filter {
        CubicFilter::BSpline => {
            let w3 = f3 / 6.0;
            let w0 = -w3 + f2 * 0.5 - f * 0.5 + 1.0 / 6.0;
            let w1 = f3 * 0.5 - f2 + 2.0 / 3.0;
            [w0, w1, 1.0 - w0 - w1 - w3, w3]
        }
        CubicFilter::Mitchell => [
            -7.0 / 18.0 * f3 + 5.0 / 6.0 * f2 - 0.5 * f + 1.0 / 18.0,
            7.0 / 6.0 * f3 - 2.0 * f2 + 8.0 / 9.0,
            -7.0 / 6.0 * f3 + 1.5 * f2 + 0.5 * f + 1.0 / 18.0,
            7.0 / 18.0 * f3 - f2 / 3.0,
        ],
    }
}
fn bicubic_f32(buffer: &[f32], width: usize, height: usize, components: usize,
               u: f32, v: f32, wrap_u: InterpWrapMode, wrap_v: InterpWrapMode,
               filter: CubicFilter) -> [f32; 4] {
    let wx = cubic_filter_coefficients(filter, u - u.floor());
    let wy = cubic_filter_coefficients(filter, v - v.floor());
    let mut out = [0.0f32; 4];
    for n in 0..4 {
        let y = wrap_coord(v - 1.0 + n as f32, height as i32, wrap_v);
        if y < 0 { continue; }
        for m in 0..4 {
            let x = wrap_coord(u - 1.0 + m as f32, width as i32, wrap_u);
            if x < 0 { continue; }
            let w = wx[m] * wy[n];
            let base = (width * y as usize + x as usize) * components;
            for c in 0..components { out[c] += buffer[base + c] * w; }
        }
    }
    if filter == CubicFilter::Mitchell {
        for c in 0..components { out[c] = out[c].max(0.0); }
    }
    out
}
fn bicubic_byte(buffer: &[u8], width: usize, height: usize, u: f32, v: f32,
                filter: CubicFilter) -> [u8; 4] {
    let wx = cubic_filter_coefficients(filter, u - u.floor());
    let wy = cubic_filter_coefficients(filter, v - v.floor());
    let mut out = [0.0f32; 4];
    for n in 0..4 {
        let y = wrap_coord(v - 1.0 + n as f32, height as i32, InterpWrapMode::Extend) as usize;
        for m in 0..4 {
            let x = wrap_coord(u - 1.0 + m as f32, width as i32, InterpWrapMode::Extend) as usize;
            let w = wx[m] * wy[n];
            let base = (width * y + x) * 4;
            for c in 0..4 { out[c] += buffer[base + c] as f32 * w; }
        }
    }
    if filter == CubicFilter::Mitchell {
        for c in 0..4 { out[c] = out[c].clamp(0.0, 255.0); }
    }
    out.map(|v| (v + 0.5).clamp(0.0, 255.0) as u8)
}
fn bilinear_f32(buffer: &[f32], width: usize, height: usize, components: usize,
                u: f32, v: f32, wrap_u: InterpWrapMode, wrap_v: InterpWrapMode) -> [f32; 4] {
    let x1 = wrap_coord(u, width as i32, wrap_u);
    let x2 = wrap_coord(u + 1.0, width as i32, wrap_u);
    let y1 = wrap_coord(v, height as i32, wrap_v);
    let y2 = wrap_coord(v + 1.0, height as i32, wrap_v);
    let (a, b) = (u - u.floor(), v - v.floor());
    let weights = [(x1, y1, (1.0 - a) * (1.0 - b)), (x2, y1, a * (1.0 - b)),
                   (x1, y2, (1.0 - a) * b), (x2, y2, a * b)];
    let mut out = [0.0f32; 4];
    for (x, y, w) in weights {
        if x < 0 || y < 0 { continue; }
        let base = (width * y as usize + x as usize) * components;
        for c in 0..components { out[c] += buffer[base + c] * w; }
    }
    out
}
fn bilinear_byte(buffer: &[u8], width: usize, height: usize, u: f32, v: f32,
                 mode: InterpWrapMode) -> [u8; 4] {
    if mode == InterpWrapMode::Border {
        let (x1, y1) = (u.floor() as i32, v.floor() as i32);
        if x1 + 1 < 0 || x1 >= width as i32 || y1 + 1 < 0 || y1 >= height as i32 {
            return [0; 4];
        }
    }
    let x1 = wrap_coord(u, width as i32, mode);
    let x2 = wrap_coord(u + 1.0, width as i32, mode);
    let y1 = wrap_coord(v, height as i32, mode);
    let y2 = wrap_coord(v + 1.0, height as i32, mode);
    let (a, b) = (u - u.floor(), v - v.floor());
    let weights = [(x1, y1, (1.0 - a) * (1.0 - b)), (x2, y1, a * (1.0 - b)),
                   (x1, y2, (1.0 - a) * b), (x2, y2, a * b)];
    let mut out = [0.0f32; 4];
    for (x, y, w) in weights {
        if x < 0 || y < 0 { continue; }
        let base = (width * y as usize + x as usize) * 4;
        for c in 0..4 { out[c] += buffer[base + c] as f32 * w; }
    }
    out.map(|v| (v + 0.5).clamp(0.0, 255.0) as u8)
}

/// Original: `interpolate_bilinear_border_byte`.
pub fn interpolate_bilinear_border_byte(b: &[u8], w: usize, h: usize, u: f32, v: f32) -> [u8; 4] {
    bilinear_byte(b, w, h, u, v, InterpWrapMode::Border) }
/// Original: `interpolate_bilinear_byte` (extend).
pub fn interpolate_bilinear_byte(b: &[u8], w: usize, h: usize, u: f32, v: f32) -> [u8; 4] {
    bilinear_byte(b, w, h, u, v, InterpWrapMode::Extend) }
/// Original: `interpolate_bilinear_wrap_byte` (repeat).
pub fn interpolate_bilinear_wrap_byte(b: &[u8], w: usize, h: usize, u: f32, v: f32) -> [u8; 4] {
    bilinear_byte(b, w, h, u, v, InterpWrapMode::Repeat) }
/// Original: `interpolate_bilinear_border_fl`.
pub fn interpolate_bilinear_border_fl(b: &[f32], w: usize, h: usize, u: f32, v: f32) -> [f32; 4] {
    bilinear_f32(b, w, h, 4, u, v, InterpWrapMode::Border, InterpWrapMode::Border) }
/// Original: `interpolate_bilinear_fl` (extend), 4-channel.
pub fn interpolate_bilinear_fl(b: &[f32], w: usize, h: usize, u: f32, v: f32) -> [f32; 4] {
    bilinear_f32(b, w, h, 4, u, v, InterpWrapMode::Extend, InterpWrapMode::Extend) }
/// Original: `interpolate_bilinear_fl` with component count, writing to `output`.
pub fn interpolate_bilinear_fl_components(b: &[f32], output: &mut [f32], w: usize, h: usize,
                                         components: usize, u: f32, v: f32) {
    let r = bilinear_f32(b, w, h, components, u, v,
                         InterpWrapMode::Extend, InterpWrapMode::Extend);
    output[..components].copy_from_slice(&r[..components]);
}
/// Original: `interpolate_bilinear_border_fl` with component count.
pub fn interpolate_bilinear_border_fl_components(b: &[f32], output: &mut [f32], w: usize,
                                                h: usize, components: usize, u: f32, v: f32) {
    let r = bilinear_f32(b, w, h, components, u, v,
                         InterpWrapMode::Border, InterpWrapMode::Border);
    output[..components].copy_from_slice(&r[..components]);
}
/// Original: `interpolate_bilinear_wrap_fl` (repeat).
pub fn interpolate_bilinear_wrap_fl(b: &[f32], w: usize, h: usize, u: f32, v: f32) -> [f32; 4] {
    bilinear_f32(b, w, h, 4, u, v, InterpWrapMode::Repeat, InterpWrapMode::Repeat) }
/// Original: `interpolate_cubic_bspline_byte`.
pub fn interpolate_cubic_bspline_byte(b: &[u8], w: usize, h: usize, u: f32, v: f32) -> [u8; 4] {
    bicubic_byte(b, w, h, u, v, CubicFilter::BSpline) }
/// Original: `interpolate_cubic_bspline_fl`.
pub fn interpolate_cubic_bspline_fl(b: &[f32], w: usize, h: usize, u: f32, v: f32) -> [f32; 4] {
    bicubic_f32(b, w, h, 4, u, v, InterpWrapMode::Extend, InterpWrapMode::Extend,
                CubicFilter::BSpline) }
/// Original: `interpolate_cubic_bspline_fl` with component count.
pub fn interpolate_cubic_bspline_fl_components(b: &[f32], output: &mut [f32], w: usize,
                                               h: usize, components: usize, u: f32, v: f32) {
    let r = bicubic_f32(b, w, h, components, u, v, InterpWrapMode::Extend,
                        InterpWrapMode::Extend, CubicFilter::BSpline);
    output[..components].copy_from_slice(&r[..components]);
}
/// Original: `interpolate_cubic_bspline_wrapmode_fl`.
pub fn interpolate_cubic_bspline_wrapmode_fl(b: &[f32], output: &mut [f32], w: usize, h: usize,
                                             components: usize, u: f32, v: f32,
                                             wrap_u: InterpWrapMode, wrap_v: InterpWrapMode) {
    let r = bicubic_f32(b, w, h, components, u, v, wrap_u, wrap_v, CubicFilter::BSpline);
    output[..components].copy_from_slice(&r[..components]);
}
/// Original: `interpolate_cubic_mitchell_byte`.
pub fn interpolate_cubic_mitchell_byte(b: &[u8], w: usize, h: usize, u: f32, v: f32) -> [u8; 4] {
    bicubic_byte(b, w, h, u, v, CubicFilter::Mitchell) }
/// Original: `interpolate_cubic_mitchell_fl`.
pub fn interpolate_cubic_mitchell_fl(b: &[f32], w: usize, h: usize, u: f32, v: f32) -> [f32; 4] {
    bicubic_f32(b, w, h, 4, u, v, InterpWrapMode::Extend, InterpWrapMode::Extend,
                CubicFilter::Mitchell) }
/// Original: `interpolate_cubic_mitchell_fl` with component count.
pub fn interpolate_cubic_mitchell_fl_components(b: &[f32], output: &mut [f32], w: usize,
                                                h: usize, components: usize, u: f32, v: f32) {
    let r = bicubic_f32(b, w, h, components, u, v, InterpWrapMode::Extend,
                        InterpWrapMode::Extend, CubicFilter::Mitchell);
    output[..components].copy_from_slice(&r[..components]);
}

/// Original: `radangle2imp`.
fn radangle2imp(a2: f32, b2: f32, th: f32) -> (f32, f32, f32, f32) {
    let mut ct2 = th.cos();
    let st2 = 1.0 - ct2 * ct2;
    ct2 *= ct2;
    (a2 * st2 + b2 * ct2, (b2 - a2) * (2.0 * th).sin(), a2 * ct2 + b2 * st2, a2 * b2)
}
/// Original: `BLI_ewa_imp2radangle` — returns (a, b, th, ecc).
pub fn bli_ewa_imp2radangle(a_: f32, b_: f32, c_: f32, f_: f32) -> (f32, f32, f32, f32) {
    if f_ <= 1e-5 {
        (a_.max(c_).sqrt(), 0.0, 0.5 * (b_.atan2(a_ - c_) + std::f32::consts::PI), 1e10)
    } else {
        let (amc, apc, f2) = (a_ - c_, a_ + c_, f_ * 2.0);
        let r = (amc * amc + b_ * b_).sqrt();
        let d = apc - r;
        let a = if d <= 0.0 { a_.max(c_).sqrt() } else { (f2 / d).sqrt() };
        let d = apc + r;
        let (b, ecc) = if d <= 0.0 { (0.0, 1e10) } else {
            let b = (f2 / d).sqrt(); (b, a / b) };
        (a, b, 0.5 * (b_.atan2(amc) + std::f32::consts::PI), ecc)
    }
}
const EWA_MAXIDX: i32 = 255;
fn ewa_weight(q: f32) -> f32 {
    // Table entry i is (exp(-2*i/256) - exp(-2)) / (1 - exp(-2)).
    let i = if q < 0.0 { 0 } else { q as i32 };
    let r = i as f32 / (EWA_MAXIDX + 1) as f32;
    ((-2.0 * r).exp() - (-2.0f32).exp()) / (1.0 - (-2.0f32).exp())
}
/// Original: `BLI_ewa_filter`. `read_pixel(u, v)` returns RGBA.
pub fn bli_ewa_filter(width: i32, height: i32, intpol: bool, use_alpha: bool,
                      uv: [f32; 2], du: [f32; 2], dv: [f32; 2],
                      read_pixel: &dyn Fn(i32, i32) -> [f32; 4], clip: bool) -> [f32; 4] {
    let ff2 = width as f32;
    let ff = ff2.sqrt();
    let q = height as f32 / ff;
    let (ux, vx, uy, vy) = (du[0] * ff, du[1] * q, dv[0] * ff, dv[1] * q);
    let (mut a_, mut b_, mut c_) = (vx * vx + vy * vy, -2.0 * (ux * vx + uy * vy),
                                    ux * ux + uy * uy);
    let mut f_ = a_ * c_ - b_ * b_ * 0.25;
    let rmin = (if intpol { 1.5625 } else { 0.765625 }) / ff2;
    let (a, b, th, _ecc) = bli_ewa_imp2radangle(a_, b_, c_, f_);
    let (a2, mut b2) = (a * a, b * b);
    if b2 < rmin {
        if a2 < rmin {
            b_ = 0.0; a_ = rmin; c_ = rmin; f_ = a_ * c_;
        } else {
            b2 = rmin;
            let (na, nb, nc, nf) = radangle2imp(a2, b2, th);
            a_ = na; b_ = nb; c_ = nc; f_ = nf;
        }
    }
    let ue = ff * c_.sqrt();
    let ve = ff * a_.sqrt();
    let d_scale = (EWA_MAXIDX + 1) as f32 / (f_ * ff2);
    a_ *= d_scale; b_ *= d_scale; c_ *= d_scale;
    let (mut u0, mut v0) = (uv[0] * width as f32, uv[1] * height as f32);
    let (mut u1, mut u2) = ((u0 - ue).floor() as i32, (u0 + ue).ceil() as i32);
    let (mut v1, mut v2) = ((v0 - ve).floor() as i32, (v0 + ve).ceil() as i32);
    if u0 - u1 as f32 > EWA_MAXIDX as f32 { u1 = u0 as i32 - EWA_MAXIDX; }
    if u2 as f32 - u0 > EWA_MAXIDX as f32 { u2 = u0 as i32 + EWA_MAXIDX; }
    if v0 - v1 as f32 > EWA_MAXIDX as f32 { v1 = v0 as i32 - EWA_MAXIDX; }
    if v2 as f32 - v0 > EWA_MAXIDX as f32 { v2 = v0 as i32 + EWA_MAXIDX; }
    if clip && (u2 < 0 || u1 >= width || v2 < 0 || v1 >= height) { return [0.0; 4]; }
    u0 -= 0.5; v0 -= 0.5;
    let ddq = 2.0 * a_;
    let u_off = u1 as f32 - u0;
    let ac1 = a_ * (2.0 * u_off + 1.0);
    let ac2 = a_ * u_off * u_off;
    let bu = b_ * u_off;
    let mut result = [0.0f32; 4];
    let mut d = 0.0f32;
    for v in v1..=v2 {
        let vv = v as f32 - v0;
        let mut dq = ac1 + b_ * vv;
        let mut qq = (c_ * vv + bu) * vv + ac2;
        for u in u1..=u2 {
            if qq < (EWA_MAXIDX + 1) as f32 {
                let wt = ewa_weight(qq);
                let tc = read_pixel(u, v);
                for c in 0..3 { result[c] += tc[c] * wt; }
                if use_alpha { result[3] += tc[3] * wt; }
                d += wt;
            }
            qq += dq;
            dq += ddq;
        }
    }
    let inv = 1.0 / d;
    for c in 0..3 { result[c] *= inv; }
    result[3] = if use_alpha { result[3] * inv } else { 1.0 };
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bilinear_and_wrap() {
        // 2x1 image: black, white.
        let img: Vec<u8> = vec![0, 0, 0, 255, 255, 255, 255, 255];
        assert_eq!(interpolate_bilinear_byte(&img, 2, 1, 0.0, 0.0)[0], 0);
        assert_eq!(interpolate_bilinear_byte(&img, 2, 1, 0.5, 0.0)[0], 128);
        assert_eq!(interpolate_bilinear_wrap_byte(&img, 2, 1, 1.5, 0.0)[0], 128);
        assert_eq!(interpolate_bilinear_border_byte(&img, 2, 1, -5.0, 0.0), [0; 4]);
        assert_eq!(wrap_coord(-0.5, 4, InterpWrapMode::Repeat), 3);
    }
    #[test] fn cubic_constant_image() {
        let img = vec![0.5f32; 4 * 4 * 4];
        let r = interpolate_cubic_bspline_fl(&img, 4, 4, 1.3, 2.7);
        assert!((r[0] - 0.5).abs() < 1e-6);
        let w = cubic_filter_coefficients(CubicFilter::Mitchell, 0.25);
        assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-6);
    }
    #[test] fn ewa_constant() {
        let r = bli_ewa_filter(8, 8, true, false, [0.5, 0.5], [0.01, 0.0], [0.0, 0.01],
                               &|_, _| [0.25, 0.5, 0.75, 1.0], false);
        assert!((r[0] - 0.25).abs() < 1e-5 && (r[3] - 1.0).abs() < 1e-6);
    }
}
