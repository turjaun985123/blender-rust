// Rust equivalent of upstream `source/blender/imbuf/IMB_interp.hh` (Blender 7d892b4e), written from
// scratch; no upstream code copied. Self-contained: cross-module types are
// duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/IMB_interp.hh";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written";

// Pixel sampling over RGBA buffers: nearest / bilinear / cubic B-spline /
// cubic Mitchell, with border (clamp), wrap, and transparent-border modes.
// Coordinates are pixel-space (u, v) ranging (0,0)..(width,height);
// texel index is floor(u,v) (subtract 0.5 first for center-based filtering).

fn clampi(v: i32, hi: i32) -> usize { v.clamp(0, hi.max(0)) as usize }
fn wrapi(v: i32, n: i32) -> usize { v.rem_euclid(n.max(1)) as usize }

/// Nearest with transparent-black border: texel at trunc(u,v) (upstream
/// `int(u)`), outside the image is transparent black, not clamped.
pub fn interpolate_nearest_border_byte(data: &[u8], w: i32, h: i32, u: f32, v: f32) -> [u8; 4] {
    if w <= 0 || h <= 0 || data.len() < 4 { return [0; 4]; }
    let (x, y) = (u as i32, v as i32);
    if x < 0 || x >= w || y < 0 || y >= h { return [0; 4]; }
    let i = (y as usize * w as usize + x as usize) * 4;
    [data[i], data[i + 1], data[i + 2], data[i + 3]]
}
pub fn interpolate_nearest_border_fl(data: &[f32], w: i32, h: i32, u: f32, v: f32) -> [f32; 4] {
    if w <= 0 || h <= 0 || data.len() < 4 { return [0.0; 4]; }
    let (x, y) = (u as i32, v as i32);
    if x < 0 || x >= w || y < 0 || y >= h { return [0.0; 4]; }
    let i = (y as usize * w as usize + x as usize) * 4;
    [data[i], data[i + 1], data[i + 2], data[i + 3]]
}
pub fn interpolate_nearest_wrap_byte(data: &[u8], w: i32, h: i32, u: f32, v: f32) -> [u8; 4] {
    if w <= 0 || h <= 0 || data.len() < 4 { return [0; 4]; }
    let i = (wrapi(v.floor() as i32, h) * w as usize + wrapi(u.floor() as i32, w)) * 4;
    [data[i], data[i + 1], data[i + 2], data[i + 3]]
}
pub fn interpolate_nearest_wrap_fl(data: &[f32], w: i32, h: i32, u: f32, v: f32) -> [f32; 4] {
    if w <= 0 || h <= 0 || data.len() < 4 { return [0.0; 4]; }
    let i = (wrapi(v.floor() as i32, h) * w as usize + wrapi(u.floor() as i32, w)) * 4;
    [data[i], data[i + 1], data[i + 2], data[i + 3]]
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Edge { Clamp, Wrap, Transparent }

fn fetch_fl(data: &[f32], w: i32, h: i32, x: i32, y: i32, edge: Edge) -> [f32; 4] {
    if w <= 0 || h <= 0 { return [0.0; 4]; }
    let (x, y) = match edge {
        Edge::Clamp => (clampi(x, w - 1), clampi(y, h - 1)),
        Edge::Wrap => (wrapi(x, w), wrapi(y, h)),
        Edge::Transparent => {
            if x < 0 || y < 0 || x >= w || y >= h { return [0.0; 4]; }
            (x as usize, y as usize)
        }
    };
    let i = (y * w as usize + x) * 4;
    if i + 3 >= data.len() { return [0.0; 4]; }
    [data[i], data[i + 1], data[i + 2], data[i + 3]]
}
fn fetch_byte(data: &[u8], w: i32, h: i32, x: i32, y: i32, edge: Edge) -> [f32; 4] {
    if w <= 0 || h <= 0 { return [0.0; 4]; }
    let (x, y) = match edge {
        Edge::Clamp => (clampi(x, w - 1), clampi(y, h - 1)),
        Edge::Wrap => (wrapi(x, w), wrapi(y, h)),
        Edge::Transparent => {
            if x < 0 || y < 0 || x >= w || y >= h { return [0.0; 4]; }
            (x as usize, y as usize)
        }
    };
    let i = (y * w as usize + x) * 4;
    if i + 3 >= data.len() { return [0.0; 4]; }
    [data[i] as f32, data[i + 1] as f32, data[i + 2] as f32, data[i + 3] as f32]
}

fn bilinear_fl(data: &[f32], w: i32, h: i32, u: f32, v: f32, edge: Edge) -> [f32; 4] {
    let x0 = u.floor() as i32; let y0 = v.floor() as i32;
    let fx = u - x0 as f32; let fy = v - y0 as f32;
    let mut out = [0.0f32; 4];
    for (dx, dy, weight) in [(0,0,(1.0-fx)*(1.0-fy)),(1,0,fx*(1.0-fy)),
                             (0,1,(1.0-fx)*fy),(1,1,fx*fy)] {
        let p = fetch_fl(data, w, h, x0 + dx, y0 + dy, edge);
        for c in 0..4 { out[c] += p[c] * weight; }
    }
    out
}
fn bilinear_byte(data: &[u8], w: i32, h: i32, u: f32, v: f32, edge: Edge) -> [u8; 4] {
    let x0 = u.floor() as i32; let y0 = v.floor() as i32;
    let fx = u - x0 as f32; let fy = v - y0 as f32;
    let mut out = [0.0f32; 4];
    for (dx, dy, weight) in [(0,0,(1.0-fx)*(1.0-fy)),(1,0,fx*(1.0-fy)),
                             (0,1,(1.0-fx)*fy),(1,1,fx*fy)] {
        let p = fetch_byte(data, w, h, x0 + dx, y0 + dy, edge);
        for c in 0..4 { out[c] += p[c] * weight; }
    }
    out.map(|c| c.round().clamp(0.0, 255.0) as u8)
}

pub fn interpolate_bilinear_fl(d: &[f32], w: i32, h: i32, u: f32, v: f32) -> [f32; 4] {
    bilinear_fl(d, w, h, u, v, Edge::Clamp)
}
pub fn interpolate_bilinear_byte(d: &[u8], w: i32, h: i32, u: f32, v: f32) -> [u8; 4] {
    bilinear_byte(d, w, h, u, v, Edge::Clamp)
}
/// Bilinear where samples near the edge blend into transparency.
pub fn interpolate_bilinear_border_fl(d: &[f32], w: i32, h: i32, u: f32, v: f32) -> [f32; 4] {
    bilinear_fl(d, w, h, u, v, Edge::Transparent)
}
pub fn interpolate_bilinear_border_byte(d: &[u8], w: i32, h: i32, u: f32, v: f32) -> [u8; 4] {
    bilinear_byte(d, w, h, u, v, Edge::Transparent)
}
pub fn interpolate_bilinear_wrap_fl(d: &[f32], w: i32, h: i32, u: f32, v: f32) -> [f32; 4] {
    bilinear_fl(d, w, h, u, v, Edge::Wrap)
}
pub fn interpolate_bilinear_wrap_byte(d: &[u8], w: i32, h: i32, u: f32, v: f32) -> [u8; 4] {
    bilinear_byte(d, w, h, u, v, Edge::Wrap)
}

/// Cubic kernel weights for offsets -1..=2 (B, C family: B-spline B=1,C=0;
/// Mitchell B=C=1/3).
fn cubic_weights(t: f32, b: f32, c: f32) -> [f32; 4] {
    let mut w = [0.0f32; 4];
    for (i, slot) in w.iter_mut().enumerate() {
        let x = (t - (i as f32 - 1.0)).abs();
        *slot = if x < 1.0 {
            ((12.0 - 9.0 * b - 6.0 * c) * x.powi(3)
                + (-18.0 + 12.0 * b + 6.0 * c) * x.powi(2)
                + (6.0 - 2.0 * b)) / 6.0
        } else if x < 2.0 {
            ((-b - 6.0 * c) * x.powi(3) + (6.0 * b + 30.0 * c) * x.powi(2)
                + (-12.0 * b - 48.0 * c) * x + (8.0 * b + 24.0 * c)) / 6.0
        } else { 0.0 };
    }
    w
}
fn cubic_fl(data: &[f32], w: i32, h: i32, u: f32, v: f32, b: f32, c: f32,
            clamp_negative: bool) -> [f32; 4] {
    let x0 = u.floor() as i32; let y0 = v.floor() as i32;
    let wx = cubic_weights(u - x0 as f32, b, c);
    let wy = cubic_weights(v - y0 as f32, b, c);
    let mut out = [0.0f32; 4];
    for j in 0..4 { for i in 0..4 {
        let p = fetch_fl(data, w, h, x0 + i as i32 - 1, y0 + j as i32 - 1, Edge::Clamp);
        for ch in 0..4 { out[ch] += p[ch] * wx[i] * wy[j]; }
    } }
    if clamp_negative { for ch in &mut out { *ch = ch.max(0.0); } }
    out
}
fn cubic_byte(data: &[u8], w: i32, h: i32, u: f32, v: f32, b: f32, c: f32) -> [u8; 4] {
    let x0 = u.floor() as i32; let y0 = v.floor() as i32;
    let wx = cubic_weights(u - x0 as f32, b, c);
    let wy = cubic_weights(v - y0 as f32, b, c);
    let mut out = [0.0f32; 4];
    for j in 0..4 { for i in 0..4 {
        let p = fetch_byte(data, w, h, x0 + i as i32 - 1, y0 + j as i32 - 1, Edge::Clamp);
        for ch in 0..4 { out[ch] += p[ch] * wx[i] * wy[j]; }
    } }
    out.map(|v| v.round().clamp(0.0, 255.0) as u8)
}
pub fn interpolate_cubic_bspline_fl(d: &[f32], w: i32, h: i32, u: f32, v: f32) -> [f32; 4] {
    cubic_fl(d, w, h, u, v, 1.0, 0.0, false)
}
pub fn interpolate_cubic_bspline_byte(d: &[u8], w: i32, h: i32, u: f32, v: f32) -> [u8; 4] {
    cubic_byte(d, w, h, u, v, 1.0, 0.0)
}
pub fn interpolate_cubic_mitchell_fl(d: &[f32], w: i32, h: i32, u: f32, v: f32) -> [f32; 4] {
    cubic_fl(d, w, h, u, v, 1.0 / 3.0, 1.0 / 3.0, true)
}
pub fn interpolate_cubic_mitchell_byte(d: &[u8], w: i32, h: i32, u: f32, v: f32) -> [u8; 4] {
    cubic_byte(d, w, h, u, v, 1.0 / 3.0, 1.0 / 3.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sampling() {
        // 2x1: black, white.
        let d = [0u8,0,0,255, 255,255,255,255];
        assert_eq!(interpolate_nearest_border_byte(&d,2,1,0.4,0.0)[0], 0);
        assert_eq!(interpolate_nearest_wrap_byte(&d,2,1,2.0,0.0)[0], 0);
        assert_eq!(interpolate_bilinear_byte(&d,2,1,0.5,0.0)[0], 128);
        // Transparent border halves alpha outside.
        assert_eq!(interpolate_bilinear_border_byte(&d,2,1,-0.5,0.0)[3], 128);
        let f = [0.0f32,0.0,0.0,1.0, 1.0,1.0,1.0,1.0];
        // Mitchell (B=C=1/3) is not interpolating: at f=0 the weights are
        // [1/18, 8/9, 1/18, 0], so the white neighbour contributes 1/18.
        assert!((interpolate_cubic_mitchell_fl(&f,2,1,0.0,0.0)[0] - 1.0 / 18.0).abs() < 1e-6);
        assert!(interpolate_cubic_bspline_fl(&f,2,1,0.5,0.0)[0] > 0.4);
    }
}
