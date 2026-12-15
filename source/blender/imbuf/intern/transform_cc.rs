//! Affine transform of an image onto another: the matrix maps
//! destination pixel space to source pixel space. Filters: nearest,
//! bilinear, cubic B-spline, cubic Mitchell, and a supersampling box
//! filter. Modes: regular, crop-source (with edge AA), wrap-repeat.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/transform.cc";
pub const ORIGINAL_LINES: u32 = 514;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum TransformMode { Regular = 0, CropSrc = 1, WrapRepeat = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum InterpolationFilter {
    Nearest = 0, Bilinear = 1, CubicBspline = 2, CubicMitchell = 3, Box = 4,
}

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub byte_data: Option<Vec<u8>>,
    pub float_data: Option<Vec<f32>>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RectF { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }

/// Column-major 3x3: columns are x-axis, y-axis, translation.
pub type Mat3 = [[f32; 3]; 3];

struct TransformContext {
    mode: TransformMode,
    start_uv: [f32; 2],
    add_x: [f32; 2],
    add_y: [f32; 2],
    src_corners: [[f32; 2]; 4],
    dst_x_range: (i32, i32),
    dst_y_range: (i32, i32),
    src_crop: RectF,
}

impl TransformContext {
    fn init(&mut self, m: &Mat3, dst: &ImBuf, has_crop: bool) -> bool {
        self.start_uv = [m[2][0], m[2][1]];
        self.add_x = [m[0][0], m[0][1]];
        self.add_y = [m[1][0], m[1][1]];
        if !has_crop {
            self.dst_x_range = (0, dst.x);
            self.dst_y_range = (0, dst.y);
            return true;
        }
        // Invert the 2x2 linear part; a singular transform covers nothing.
        let det = m[0][0] * m[1][1] - m[0][1] * m[1][0];
        if det.abs() < 1e-12 { return false; }
        let inv = [[m[1][1] / det, -m[0][1] / det],
                   [-m[1][0] / det, m[0][0] / det]];
        let apply_inv = |p: [f32; 2]| -> [f32; 2] {
            let d = [p[0] - m[2][0], p[1] - m[2][1]];
            [inv[0][0] * d[0] + inv[1][0] * d[1],
             inv[0][1] * d[0] + inv[1][1] * d[1]]
        };
        let c = self.src_crop;
        let src_coords = [[c.xmin, c.ymin], [c.xmax, c.ymin],
                          [c.xmax, c.ymax], [c.xmin, c.ymax]];
        let (mut xmin, mut ymin) = (i32::MAX, i32::MAX);
        let (mut xmax, mut ymax) = (i32::MIN, i32::MIN);
        for (i, co) in src_coords.iter().enumerate() {
            let dst_co = apply_inv(*co);
            self.src_corners[i] = dst_co;
            for margin in [-2i32, 2] {
                xmin = xmin.min(dst_co[0] as i32 + margin);
                ymin = ymin.min(dst_co[1] as i32 + margin);
                xmax = xmax.max(dst_co[0] as i32 + margin);
                ymax = ymax.max(dst_co[1] as i32 + margin);
            }
        }
        self.dst_x_range = (xmin.clamp(0, dst.x), xmax.clamp(0, dst.x));
        self.dst_y_range = (ymin.clamp(0, dst.y), ymax.clamp(0, dst.y));
        true
    }
}

fn should_discard(ctx: &TransformContext, uv: [f32; 2]) -> bool {
    uv[0] < ctx.src_crop.xmin || uv[0] >= ctx.src_crop.xmax
        || uv[1] < ctx.src_crop.ymin || uv[1] >= ctx.src_crop.ymax
}

fn wrap_uv(value: f32, size: i32) -> f32 {
    let mut x = value.floor() as i32;
    if x < 0 || x >= size {
        x %= size;
        if x < 0 { x += size; }
    }
    x as f32
}

/// Source pixel as RGBA floats; 1-channel reads as grey, missing
/// channels 0 with alpha 1. Out-of-bounds reads transparent black
/// (border behaviour), except wrap mode handled by the caller.
fn fetch(src: &ImBuf, x: i32, y: i32, use_float: bool) -> [f32; 4] {
    if x < 0 || y < 0 || x >= src.x || y >= src.y { return [0.0; 4]; }
    let idx = (y * src.x + x) as usize;
    if use_float {
        let data = src.float_data.as_ref().unwrap();
        let ch = src.channels.max(1) as usize;
        let mut px = [0.0, 0.0, 0.0, 1.0];
        for c in 0..ch.min(4) { px[c] = data[idx * ch + c]; }
        if ch == 1 { px[1] = px[0]; px[2] = px[0]; }
        px
    } else {
        let data = src.byte_data.as_ref().unwrap();
        [data[idx * 4] as f32 / 255.0, data[idx * 4 + 1] as f32 / 255.0,
         data[idx * 4 + 2] as f32 / 255.0, data[idx * 4 + 3] as f32 / 255.0]
    }
}

fn cubic_weight(t: f32, mitchell: bool) -> f32 {
    let t = t.abs();
    if mitchell {
        // Mitchell-Netravali B=C=1/3.
        if t < 1.0 { (7.0 * t * t * t - 12.0 * t * t + 16.0 / 3.0) / 6.0 }
        else if t < 2.0 {
            (-7.0 / 3.0 * t * t * t + 12.0 * t * t - 20.0 * t + 32.0 / 3.0) / 6.0
        } else { 0.0 }
    } else {
        // Cubic B-spline.
        if t < 1.0 { (4.0 - 6.0 * t * t + 3.0 * t * t * t) / 6.0 }
        else if t < 2.0 { let u = 2.0 - t; u * u * u / 6.0 }
        else { 0.0 }
    }
}

fn sample_image(src: &ImBuf, mut u: f32, mut v: f32, filter: InterpolationFilter,
                wrap: bool, use_float: bool) -> [f32; 4] {
    if wrap {
        u = wrap_uv(u, src.x);
        v = wrap_uv(v, src.y);
    }
    if filter != InterpolationFilter::Nearest {
        u -= 0.5;
        v -= 0.5;
    }
    match filter {
        InterpolationFilter::Nearest | InterpolationFilter::Box => {
            fetch(src, u.floor() as i32, v.floor() as i32, use_float)
        }
        InterpolationFilter::Bilinear => {
            let (x0, y0) = (u.floor(), v.floor());
            let (fx, fy) = (u - x0, v - y0);
            let p = [fetch(src, x0 as i32, y0 as i32, use_float),
                     fetch(src, x0 as i32 + 1, y0 as i32, use_float),
                     fetch(src, x0 as i32, y0 as i32 + 1, use_float),
                     fetch(src, x0 as i32 + 1, y0 as i32 + 1, use_float)];
            let mut out = [0.0; 4];
            for c in 0..4 {
                out[c] = (p[0][c] * (1.0 - fx) + p[1][c] * fx) * (1.0 - fy)
                       + (p[2][c] * (1.0 - fx) + p[3][c] * fx) * fy;
            }
            out
        }
        InterpolationFilter::CubicBspline | InterpolationFilter::CubicMitchell => {
            let mitchell = filter == InterpolationFilter::CubicMitchell;
            let (x0, y0) = (u.floor() as i32, v.floor() as i32);
            let (fx, fy) = (u - x0 as f32, v - y0 as f32);
            let mut out = [0.0; 4];
            for j in -1..=2 {
                let wy = cubic_weight(fy - j as f32, mitchell);
                for i in -1..=2 {
                    let w = cubic_weight(fx - i as f32, mitchell) * wy;
                    let px = fetch(src, x0 + i, y0 + j, use_float);
                    for c in 0..4 { out[c] += px[c] * w; }
                }
            }
            out
        }
    }
}

fn straight_to_premul(px: [f32; 4]) -> [f32; 4] {
    [px[0] * px[3], px[1] * px[3], px[2] * px[3], px[3]]
}
fn premul_to_straight_byte(px: [f32; 4]) -> [u8; 4] {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    if px[3] <= 0.0 { return [0, 0, 0, 0]; }
    [q(px[0] / px[3]), q(px[1] / px[3]), q(px[2] / px[3]), q(px[3])]
}

fn process_scanlines(ctx: &TransformContext, src: &ImBuf, dst: &mut ImBuf,
                     filter: InterpolationFilter, use_float: bool) {
    let crop = ctx.mode == TransformMode::CropSrc;
    let wrap = ctx.mode == TransformMode::WrapRepeat;
    let mut write_px = |dst: &mut ImBuf, x: i32, y: i32, px: [f32; 4]| {
        let idx = ((y * dst.x + x) * 4) as usize;
        if use_float {
            if let Some(data) = &mut dst.float_data {
                data[idx..idx + 4].copy_from_slice(&px);
            }
        } else if let Some(data) = &mut dst.byte_data {
            let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            data[idx] = q(px[0]); data[idx + 1] = q(px[1]);
            data[idx + 2] = q(px[2]); data[idx + 3] = q(px[3]);
        }
    };
    if filter == InterpolationFilter::Box {
        let len = |v: [f32; 2]| (v[0] * v[0] + v[1] * v[1]).sqrt();
        let sub_x = len(ctx.add_x).round().clamp(2.0, 100.0) as i32;
        let sub_y = len(ctx.add_y).round().clamp(2.0, 100.0) as i32;
        let inv_count = 1.0 / (sub_x * sub_y) as f32;
        let step_x = [ctx.add_x[0] / sub_x as f32, ctx.add_x[1] / sub_x as f32];
        let step_y = [ctx.add_y[0] / sub_y as f32, ctx.add_y[1] / sub_y as f32];
        for yi in ctx.dst_y_range.0..ctx.dst_y_range.1 {
            for xi in ctx.dst_x_range.0..ctx.dst_x_range.1 {
                let uv = [ctx.start_uv[0] + xi as f32 * ctx.add_x[0]
                              + yi as f32 * ctx.add_y[0],
                          ctx.start_uv[1] + xi as f32 * ctx.add_x[1]
                              + yi as f32 * ctx.add_y[1]];
                let mut sample = [0.0; 4];
                for sy in 0..sub_y {
                    for sx in 0..sub_x {
                        let sub_uv = [
                            uv[0] + (sx as f32 + 0.5) * step_x[0]
                                  + (sy as f32 + 0.5) * step_y[0],
                            uv[1] + (sx as f32 + 0.5) * step_x[1]
                                  + (sy as f32 + 0.5) * step_y[1],
                        ];
                        if !crop || !should_discard(ctx, sub_uv) {
                            let px = sample_image(src, sub_uv[0], sub_uv[1],
                                                  InterpolationFilter::Nearest,
                                                  wrap, use_float);
                            let premul = if use_float { px } else { straight_to_premul(px) };
                            for c in 0..4 { sample[c] += premul[c]; }
                        }
                    }
                }
                for c in 0..4 { sample[c] *= inv_count; }
                if use_float {
                    write_px(dst, xi, yi, sample);
                } else {
                    let idx = ((yi * dst.x + xi) * 4) as usize;
                    if let Some(data) = &mut dst.byte_data {
                        data[idx..idx + 4].copy_from_slice(&premul_to_straight_byte(sample));
                    }
                }
            }
        }
    } else {
        // Sample at pixel centres.
        let start = [ctx.start_uv[0] + 0.5 * ctx.add_x[0] + 0.5 * ctx.add_y[0],
                     ctx.start_uv[1] + 0.5 * ctx.add_x[1] + 0.5 * ctx.add_y[1]];
        for yi in ctx.dst_y_range.0..ctx.dst_y_range.1 {
            for xi in ctx.dst_x_range.0..ctx.dst_x_range.1 {
                let uv = [start[0] + xi as f32 * ctx.add_x[0] + yi as f32 * ctx.add_y[0],
                          start[1] + xi as f32 * ctx.add_x[1] + yi as f32 * ctx.add_y[1]];
                if !crop || !should_discard(ctx, uv) {
                    let px = sample_image(src, uv[0], uv[1], filter, wrap, use_float);
                    write_px(dst, xi, yi, px);
                }
            }
        }
    }
}

fn calc_coverage(pos: [f32; 2], ipos: [i32; 2], delta: [f32; 2], is_steep: bool) -> f32 {
    let mut cov = if is_steep {
        let c = (ipos[0] as f32 - pos[0]).abs();
        if delta[1] < 0.0 { 1.0 - c } else { c }
    } else {
        let c = (ipos[1] as f32 - pos[1]).abs();
        if delta[0] > 0.0 { 1.0 - c } else { c }
    };
    cov = cov.clamp(0.0, 1.0);
    cov * cov
}

fn edge_aa(ctx: &TransformContext, dst: &mut ImBuf) {
    for line in 0..4 {
        let a = ctx.src_corners[line];
        let b = ctx.src_corners[(line + 1) & 3];
        let mut delta = [b[0] - a[0], b[1] - a[1]];
        let abs_delta = [delta[0].abs(), delta[1].abs()];
        let length = abs_delta[0].max(abs_delta[1]);
        if length < 1.0 { continue; }
        let is_steep = length == abs_delta[1];
        const NO_ROTATION: f32 = 1.0e-6;
        const NO_AA_CONTRIB: f32 = 1.0e-2;
        if is_steep {
            if abs_delta[0] < NO_ROTATION && (a[0] - a[0].round()).abs() < NO_AA_CONTRIB {
                continue;
            }
        } else if abs_delta[1] < NO_ROTATION
            && (a[1] - a[1].round()).abs() < NO_AA_CONTRIB {
            continue;
        }
        delta = [delta[0] / length, delta[1] / length];
        for i in 0..length as i32 {
            let pos = [a[0] + i as f32 * delta[0], a[1] + i as f32 * delta[1]];
            let ipos = [pos[0] as i32, pos[1] as i32];
            if ipos[0] >= 0 && ipos[0] < dst.x && ipos[1] >= 0 && ipos[1] < dst.y {
                let cov = calc_coverage(pos, ipos, delta, is_steep);
                let idx = ((ipos[1] * dst.x + ipos[0]) * 4) as usize;
                if let Some(data) = &mut dst.float_data {
                    for c in 0..4 { data[idx + c] *= cov; }
                }
                if let Some(data) = &mut dst.byte_data {
                    data[idx + 3] = (data[idx + 3] as f32 * cov) as u8;
                }
            }
        }
    }
}

pub fn imb_transform(src: &ImBuf, dst: &mut ImBuf, mode: TransformMode,
                     filter: InterpolationFilter, transform_matrix: &Mat3,
                     src_crop: Option<RectF>) {
    assert!(mode != TransformMode::CropSrc || src_crop.is_some());
    assert_eq!(dst.channels, 4, "destination must have 4 channels");
    let crop = mode == TransformMode::CropSrc;
    let mut ctx = TransformContext {
        mode, start_uv: [0.0; 2], add_x: [0.0; 2], add_y: [0.0; 2],
        src_corners: [[0.0; 2]; 4], dst_x_range: (0, 0), dst_y_range: (0, 0),
        src_crop: src_crop.unwrap_or_default(),
    };
    if !ctx.init(transform_matrix, dst, crop) { return; }
    if dst.float_data.is_some() && src.float_data.is_some() {
        process_scanlines(&ctx, src, dst, filter, true);
    }
    if dst.byte_data.is_some() && src.byte_data.is_some() && src.channels == 4 {
        process_scanlines(&ctx, src, dst, filter, false);
    }
    if crop && filter != InterpolationFilter::Nearest {
        edge_aa(&ctx, dst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn img() -> ImBuf {
        ImBuf { x: 2, y: 2, channels: 4, byte_data: None,
                float_data: Some(vec![1.0,0.0,0.0,1.0, 0.0,1.0,0.0,1.0,
                                      0.0,0.0,1.0,1.0, 1.0,1.0,1.0,1.0]) }
    }
    #[test]
    fn identity_nearest() {
        let src = img();
        let mut dst = ImBuf { x: 2, y: 2, channels: 4, byte_data: None,
                              float_data: Some(vec![0.0; 16]) };
        let identity = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
        imb_transform(&src, &mut dst, TransformMode::Regular,
                      InterpolationFilter::Nearest, &identity, None);
        assert_eq!(dst.float_data.unwrap(), src.float_data.unwrap());
    }
    #[test]
    fn wrap_repeat() {
        let src = img();
        let mut dst = ImBuf { x: 4, y: 1, channels: 4, byte_data: None,
                              float_data: Some(vec![0.0; 16]) };
        let identity = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
        imb_transform(&src, &mut dst, TransformMode::WrapRepeat,
                      InterpolationFilter::Nearest, &identity, None);
        let d = dst.float_data.unwrap();
        assert_eq!(d[0], d[8]); // x=0 and x=2 wrap to same texel
    }
}
