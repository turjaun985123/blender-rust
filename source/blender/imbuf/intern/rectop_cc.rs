// Rectangle operations: blending, cropping, clipping and filling.
// Self-contained port; `ImBuf` is a local pixel-buffer record.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/rectop.cc";
pub const ORIGINAL_LINES: u32 = 1329;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub byte_data: Option<Vec<u8>>,
    pub float_data: Option<Vec<f32>>,
}
impl ImBuf {
    pub fn new(x: i32, y: i32, channels: i32, byte: bool, float: bool) -> Self {
        let n = (x.max(0) * y.max(0)) as usize;
        Self { x, y, channels,
            byte_data: byte.then(|| vec![0; n * 4]),
            float_data: float.then(|| vec![0.0; n * channels.max(1) as usize]) }
    }
    pub fn pixel_count(&self) -> usize { (self.x.max(0) * self.y.max(0)) as usize }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BlendMode {
    Mix = 0, Add = 1, Sub = 2, Mul = 3, Lighten = 4, Darken = 5,
    EraseAlpha = 6, AddAlpha = 7, Overlay = 8, HardLight = 9,
    ColorBurn = 10, LinearBurn = 11, ColorDodge = 12, Screen = 13,
    SoftLight = 14, PinLight = 15, VividLight = 16, LinearLight = 17,
    Difference = 18, Exclusion = 19, Hue = 20, Saturation = 21,
    Luminosity = 22, Color = 23, Interpolate = 24,
    CopyRgb = 1001, CopyAlpha = 1002,
}

fn clamp01(v: f32) -> f32 { v.clamp(0.0, 1.0) }
fn lum(c: [f32; 3]) -> f32 { 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2] }
fn sat(c: [f32; 3]) -> f32 {
    c.iter().cloned().fold(f32::MIN, f32::max) - c.iter().cloned().fold(f32::MAX, f32::min)
}
fn clip_color(mut c: [f32; 3]) -> [f32; 3] {
    let l = lum(c);
    let mn = c.iter().cloned().fold(f32::MAX, f32::min);
    let mx = c.iter().cloned().fold(f32::MIN, f32::max);
    if mn < 0.0 && l > mn { for v in &mut c { *v = l + (*v - l) * l / (l - mn); } }
    if mx > 1.0 && mx > l { for v in &mut c { *v = l + (*v - l) * (1.0 - l) / (mx - l); } }
    c
}
fn set_lum(c: [f32; 3], l: f32) -> [f32; 3] {
    let d = l - lum(c);
    clip_color([c[0] + d, c[1] + d, c[2] + d])
}
fn set_sat(c: [f32; 3], s: f32) -> [f32; 3] {
    let mut idx = [0usize, 1, 2];
    idx.sort_by(|&a, &b| c[a].partial_cmp(&c[b]).unwrap_or(std::cmp::Ordering::Equal));
    let (mn, mid, mx) = (c[idx[0]], c[idx[1]], c[idx[2]]);
    let mut out = [0.0; 3];
    if mx > mn {
        out[idx[1]] = (mid - mn) * s / (mx - mn);
        out[idx[2]] = s;
    }
    out
}

fn blend_rgb(a: [f32; 3], b: [f32; 3], mode: BlendMode) -> [f32; 3] {
    use BlendMode::*;
    let chan = |x: f32, y: f32| -> f32 {
        match mode {
            Mul => x * y,
            Lighten => x.max(y),
            Darken => x.min(y),
            Overlay => if x < 0.5 { 2.0 * x * y } else { 1.0 - 2.0 * (1.0 - x) * (1.0 - y) },
            HardLight => if y < 0.5 { 2.0 * x * y } else { 1.0 - 2.0 * (1.0 - x) * (1.0 - y) },
            ColorBurn => if y <= 0.0 { 0.0 } else { 1.0 - (1.0 - x) / y },
            LinearBurn => x + y - 1.0,
            ColorDodge => if y >= 1.0 { 1.0 } else { x / (1.0 - y) },
            Screen => 1.0 - (1.0 - x) * (1.0 - y),
            SoftLight => if y < 0.5 { x - (1.0 - 2.0 * y) * x * (1.0 - x) }
                         else { x + (2.0 * y - 1.0) * (x.sqrt() - x) },
            PinLight => if y < 0.5 { x.min(2.0 * y) } else { x.max(2.0 * y - 1.0) },
            VividLight => {
                if y < 0.5 { if y <= 0.0 { 0.0 } else { 1.0 - (1.0 - x) / (2.0 * y) } }
                else if y >= 1.0 { 1.0 } else { x / (2.0 * (1.0 - y)) }
            }
            LinearLight => x + 2.0 * y - 1.0,
            Difference => (x - y).abs(),
            Exclusion => x + y - 2.0 * x * y,
            _ => y,
        }
    };
    match mode {
        Hue => set_lum(set_sat(b, sat(a)), lum(a)),
        Saturation => set_lum(set_sat(a, sat(b)), lum(a)),
        Color => set_lum(b, lum(a)),
        Luminosity => set_lum(a, lum(b)),
        _ => [chan(a[0], b[0]), chan(a[1], b[1]), chan(a[2], b[2])],
    }
}

pub fn imb_blend_color_float(src1: [f32; 4], src2: [f32; 4], mode: BlendMode) -> [f32; 4] {
    use BlendMode::*;
    if src2[3] == 0.0 && !matches!(mode, CopyRgb | CopyAlpha) { return src1; }
    let t = clamp01(src2[3]);
    match mode {
        Mix | Interpolate => {
            let out_a = t + src1[3] * (1.0 - t);
            if out_a <= 0.0 { return [0.0; 4]; }
            let mut out = [0.0; 4];
            for i in 0..3 {
                out[i] = (src2[i] * t + src1[i] * src1[3] * (1.0 - t)) / out_a;
            }
            out[3] = out_a;
            out
        }
        Add => [clamp01(src1[0] + src2[0] * t), clamp01(src1[1] + src2[1] * t),
                clamp01(src1[2] + src2[2] * t), src1[3]],
        Sub => [clamp01(src1[0] - src2[0] * t), clamp01(src1[1] - src2[1] * t),
                clamp01(src1[2] - src2[2] * t), src1[3]],
        EraseAlpha => [src1[0], src1[1], src1[2], clamp01(src1[3] - t * src2[3])],
        AddAlpha => [src1[0], src1[1], src1[2], clamp01(src1[3] + t * src2[3])],
        CopyRgb => [src2[0], src2[1], src2[2], src1[3]],
        CopyAlpha => [src1[0], src1[1], src1[2], src2[3]],
        _ => {
            let blended = blend_rgb([src1[0], src1[1], src1[2]],
                                    [src2[0], src2[1], src2[2]], mode);
            let mut out = [0.0; 4];
            for i in 0..3 { out[i] = clamp01(src1[i] * (1.0 - t) + blended[i] * t); }
            out[3] = src1[3];
            out
        }
    }
}

pub fn imb_blend_color_byte(src1: [u8; 4], src2: [u8; 4], mode: BlendMode) -> [u8; 4] {
    if src2[3] == 0 && !matches!(mode, BlendMode::CopyRgb | BlendMode::CopyAlpha) {
        return src1;
    }
    let f = |c: [u8; 4]| [c[0] as f32 / 255.0, c[1] as f32 / 255.0,
                           c[2] as f32 / 255.0, c[3] as f32 / 255.0];
    let out = imb_blend_color_float(f(src1), f(src2), mode);
    let q = |v: f32| (clamp01(v) * 255.0).round() as u8;
    [q(out[0]), q(out[1]), q(out[2]), q(out[3])]
}

pub fn imb_blend_color_float_span(dst: &mut [[f32; 4]], src1: &[[f32; 4]],
                                  src2: &[[f32; 4]], mode: BlendMode) {
    assert_eq!(dst.len(), src1.len());
    assert_eq!(dst.len(), src2.len());
    for i in 0..dst.len() { dst[i] = imb_blend_color_float(src1[i], src2[i], mode); }
}

fn copy_rows<T: Copy>(dst: &mut [T], dst_size: [i32; 2], src: &[T], src_size: [i32; 2],
                      stride: usize, src_pos: [i32; 2], dst_pos: [i32; 2], rect: [i32; 2]) {
    assert!(src_size[0] > 0 && src_size[1] > 0 && dst_size[0] > 0 && dst_size[1] > 0);
    assert!(rect[0] > 0 && rect[1] > 0);
    assert!(src_pos[0] >= 0 && src_pos[1] >= 0 && dst_pos[0] >= 0 && dst_pos[1] >= 0);
    assert!(src_pos[0] + rect[0] <= src_size[0] && src_pos[1] + rect[1] <= src_size[1]);
    assert!(dst_pos[0] + rect[0] <= dst_size[0] && dst_pos[1] + rect[1] <= dst_size[1]);
    let row = rect[0] as usize * stride;
    for y in 0..rect[1] as usize {
        let s = ((src_pos[1] as usize + y) * src_size[0] as usize + src_pos[0] as usize) * stride;
        let d = ((dst_pos[1] as usize + y) * dst_size[0] as usize + dst_pos[0] as usize) * stride;
        dst[d..d + row].copy_from_slice(&src[s..s + row]);
    }
}

pub fn imb_copy_rect_float(dst: &mut [f32], dst_size: [i32; 2], src: &[f32],
                           src_size: [i32; 2], channels: i32, src_pos: [i32; 2],
                           dst_pos: [i32; 2], rect: [i32; 2]) {
    let stride = if channels == 0 { 4 } else { channels } as usize;
    copy_rows(dst, dst_size, src, src_size, stride, src_pos, dst_pos, rect);
}
pub fn imb_copy_rect_byte(dst: &mut [u8], dst_size: [i32; 2], src: &[u8],
                          src_size: [i32; 2], src_pos: [i32; 2], dst_pos: [i32; 2],
                          rect: [i32; 2]) {
    copy_rows(dst, dst_size, src, src_size, 4, src_pos, dst_pos, rect);
}
pub fn imb_copy_rect(dst: &mut ImBuf, src: &ImBuf, src_pos: [i32; 2],
                     dst_pos: [i32; 2], rect: [i32; 2]) {
    if let (Some(d), Some(s)) = (&mut dst.byte_data, &src.byte_data) {
        imb_copy_rect_byte(d, [dst.x, dst.y], s, [src.x, src.y], src_pos, dst_pos, rect);
    }
    if let (Some(d), Some(s)) = (&mut dst.float_data, &src.float_data) {
        imb_copy_rect_float(d, [dst.x, dst.y], s, [src.x, src.y], src.channels,
                            src_pos, dst_pos, rect);
    }
}

pub fn imb_crop(ibuf: &mut ImBuf, rect_pos: [i32; 2], rect_size: [i32; 2]) {
    let src_size = [ibuf.x, ibuf.y];
    if src_size == rect_size { return; }
    if let Some(src) = ibuf.byte_data.take() {
        let mut dst = vec![0u8; (rect_size[0] * rect_size[1]) as usize * 4];
        imb_copy_rect_byte(&mut dst, rect_size, &src, src_size, rect_pos, [0, 0], rect_size);
        ibuf.byte_data = Some(dst);
    }
    if let Some(src) = ibuf.float_data.take() {
        let ch = if ibuf.channels == 0 { 4 } else { ibuf.channels } as usize;
        let mut dst = vec![0.0f32; (rect_size[0] * rect_size[1]) as usize * ch];
        imb_copy_rect_float(&mut dst, rect_size, &src, src_size, ibuf.channels,
                            rect_pos, [0, 0], rect_size);
        ibuf.float_data = Some(dst);
    }
    ibuf.x = rect_size[0];
    ibuf.y = rect_size[1];
}

pub fn imb_rect_size_set(ibuf: &mut ImBuf, size: [u32; 2]) {
    assert!(size[0] > 0 && size[1] > 0);
    if size[0] as i32 == ibuf.x && size[1] as i32 == ibuf.y { return; }
    ibuf.x = size[0] as i32;
    ibuf.y = size[1] as i32;
    let n = ibuf.pixel_count();
    if ibuf.float_data.is_some() {
        ibuf.float_data = Some(vec![0.0; n * ibuf.channels.max(1) as usize]);
    }
    if ibuf.byte_data.is_some() { ibuf.byte_data = Some(vec![0; n * 4]); }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectClip { pub dest: [i32; 2], pub src: [i32; 2], pub size: [i32; 2] }

pub fn imb_rectclip(dbuf: Option<&ImBuf>, sbuf: Option<&ImBuf>, c: &mut RectClip) {
    let Some(dbuf) = dbuf else { return };
    for axis in 0..2 {
        if c.dest[axis] < 0 {
            c.src[axis] -= c.dest[axis];
            c.size[axis] += c.dest[axis];
            c.dest[axis] = 0;
        }
        if c.src[axis] < 0 {
            c.dest[axis] -= c.src[axis];
            c.size[axis] += c.src[axis];
            c.src[axis] = 0;
        }
    }
    c.size[0] = c.size[0].min(dbuf.x - c.dest[0]);
    c.size[1] = c.size[1].min(dbuf.y - c.dest[1]);
    if let Some(s) = sbuf {
        c.size[0] = c.size[0].min(s.x - c.src[0]);
        c.size[1] = c.size[1].min(s.y - c.src[1]);
    }
    if c.size[0] <= 0 || c.size[1] <= 0 { c.size = [0, 0]; }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectClip3 {
    pub dest: [i32; 2], pub orig: [i32; 2], pub src: [i32; 2], pub size: [i32; 2],
}
pub fn imb_rectclip3(dbuf: Option<&ImBuf>, obuf: Option<&ImBuf>, sbuf: Option<&ImBuf>,
                     c: &mut RectClip3) {
    let Some(dbuf) = dbuf else { return };
    for axis in 0..2 {
        for which in 0..3 {
            let v = match which { 0 => c.dest[axis], 1 => c.orig[axis], _ => c.src[axis] };
            if v < 0 {
                if which != 0 { c.dest[axis] -= v; }
                if which != 1 { c.orig[axis] -= v; }
                if which != 2 { c.src[axis] -= v; }
                c.size[axis] += v;
                match which { 0 => c.dest[axis] = 0, 1 => c.orig[axis] = 0, _ => c.src[axis] = 0 }
            }
        }
    }
    c.size[0] = c.size[0].min(dbuf.x - c.dest[0]);
    c.size[1] = c.size[1].min(dbuf.y - c.dest[1]);
    if let Some(o) = obuf {
        c.size[0] = c.size[0].min(o.x - c.orig[0]);
        c.size[1] = c.size[1].min(o.y - c.orig[1]);
    }
    if let Some(s) = sbuf {
        c.size[0] = c.size[0].min(s.x - c.src[0]);
        c.size[1] = c.size[1].min(s.y - c.src[1]);
    }
    if c.size[0] <= 0 || c.size[1] <= 0 { c.size = [0, 0]; }
}

/// Blend `sbuf` over `obuf` into `dbuf` in the clipped rectangle.
/// Optional u16 masks scale effective top alpha by mask/mask_max;
/// `accumulate` adds the mask factor into `dmask`.
#[allow(clippy::too_many_arguments)]
pub fn imb_rectblend(dbuf: &mut ImBuf, obuf: &ImBuf, sbuf: Option<&ImBuf>,
                     dmask: Option<&mut [u16]>, curvemask: Option<&[u16]>,
                     texmask: Option<&[u16]>, mask_max: f32,
                     mut clip: RectClip3, mode: BlendMode, accumulate: bool) {
    let dims = ImBuf { x: dbuf.x, y: dbuf.y, ..Default::default() };
    imb_rectclip3(Some(&dims), Some(obuf), sbuf, &mut clip);
    if clip.size[0] == 0 || clip.size[1] == 0 { return; }
    if let Some(s) = sbuf { if s.channels != 4 && s.float_data.is_some() { return; } }
    if dbuf.channels != 4 && dbuf.float_data.is_some() { return; }
    let mask_factor = |x: i32, y: i32, buf_w: i32| -> f32 {
        let mut f = 1.0f32;
        let idx = (y * buf_w + x) as usize;
        for m in [curvemask, texmask].into_iter().flatten() {
            if let Some(&v) = m.get(idx) {
                f *= if mask_max > 0.0 { v as f32 / mask_max } else { 0.0 };
            }
        }
        f.clamp(0.0, 1.0)
    };
    if let (Some(ddata), Some(odata)) = (&mut dbuf.float_data, &obuf.float_data) {
        let sdata = sbuf.and_then(|s| s.float_data.as_ref());
        for row in 0..clip.size[1] {
            for col in 0..clip.size[0] {
                let di = (((clip.dest[1] + row) * dbuf.x + clip.dest[0] + col) * 4) as usize;
                let oi = (((clip.orig[1] + row) * obuf.x + clip.orig[0] + col) * 4) as usize;
                let base = [odata[oi], odata[oi + 1], odata[oi + 2], odata[oi + 3]];
                let mut top = base;
                if let (Some(sd), Some(s)) = (sdata, sbuf) {
                    let si = (((clip.src[1] + row) * s.x + clip.src[0] + col) * 4) as usize;
                    top = [sd[si], sd[si + 1], sd[si + 2], sd[si + 3]];
                }
                top[3] *= mask_factor(clip.dest[0] + col, clip.dest[1] + row, dbuf.x);
                let out = imb_blend_color_float(base, top, mode);
                ddata[di..di + 4].copy_from_slice(&out);
            }
        }
    }
    if let (Some(ddata), Some(odata)) = (&mut dbuf.byte_data, &obuf.byte_data) {
        let sdata = sbuf.and_then(|s| s.byte_data.as_ref());
        for row in 0..clip.size[1] {
            for col in 0..clip.size[0] {
                let di = (((clip.dest[1] + row) * dbuf.x + clip.dest[0] + col) * 4) as usize;
                let oi = (((clip.orig[1] + row) * obuf.x + clip.orig[0] + col) * 4) as usize;
                let base = [odata[oi], odata[oi + 1], odata[oi + 2], odata[oi + 3]];
                let mut top = base;
                if let (Some(sd), Some(s)) = (sdata, sbuf) {
                    let si = (((clip.src[1] + row) * s.x + clip.src[0] + col) * 4) as usize;
                    top = [sd[si], sd[si + 1], sd[si + 2], sd[si + 3]];
                }
                let f = mask_factor(clip.dest[0] + col, clip.dest[1] + row, dbuf.x);
                top[3] = (top[3] as f32 * f).round() as u8;
                let out = imb_blend_color_byte(base, top, mode);
                ddata[di..di + 4].copy_from_slice(&out);
            }
        }
    }
    if accumulate {
        if let Some(dm) = dmask {
            for row in 0..clip.size[1] {
                for col in 0..clip.size[0] {
                    let idx = ((clip.dest[1] + row) * dbuf.x + clip.dest[0] + col) as usize;
                    if let Some(v) = dm.get_mut(idx) {
                        let add = (mask_factor(clip.dest[0] + col,
                                                clip.dest[1] + row, dbuf.x) * 65535.0) as u32;
                        *v = (*v as u32 + add).min(65535) as u16;
                    }
                }
            }
        }
    }
}

/// Upstream splits rows into 16-row bands across threads; same result here.
#[allow(clippy::too_many_arguments)]
pub fn imb_rectblend_threaded(dbuf: &mut ImBuf, obuf: &ImBuf, sbuf: Option<&ImBuf>,
                              mask_max: f32, clip: RectClip3, mode: BlendMode,
                              accumulate: bool) {
    let mut y = 0;
    while y < clip.size[1] {
        let band = (clip.size[1] - y).min(16);
        let mut c = clip;
        c.dest[1] += y; c.orig[1] += y; c.src[1] += y; c.size[1] = band;
        imb_rectblend(dbuf, obuf, sbuf, None, None, None, mask_max, c, mode, accumulate);
        y += band;
    }
}

pub fn imb_rectfill(drect: &mut ImBuf, col: [f32; 4]) {
    if let Some(data) = &mut drect.byte_data {
        let q = |v: f32| (clamp01(v) * 255.0).round() as u8;
        let px = [q(col[0]), q(col[1]), q(col[2]), q(col[3])];
        for chunk in data.chunks_exact_mut(4) { chunk.copy_from_slice(&px); }
    }
    if let Some(data) = &mut drect.float_data {
        for chunk in data.chunks_exact_mut(4) { chunk.copy_from_slice(&col); }
    }
}

/// Alpha-composite a colour over a rectangle (byte buffer assumed
/// already in its display space; upstream colour-manages beforehand).
pub fn imb_rectfill_area(ibuf: &mut ImBuf, color: [f32; 4],
                         x1: i32, y1: i32, x2: i32, y2: i32) {
    let (w, h) = (ibuf.x, ibuf.y);
    if (ibuf.byte_data.is_none() && ibuf.float_data.is_none()) || color[3] == 0.0 { return; }
    let (mut x1, mut x2) = (x1.clamp(0, w), x2.clamp(0, w));
    let (mut y1, mut y2) = (y1.clamp(0, h), y2.clamp(0, h));
    if x1 > x2 { std::mem::swap(&mut x1, &mut x2); }
    if y1 > y2 { std::mem::swap(&mut y1, &mut y2); }
    if x1 == x2 || y1 == y2 { return; }
    let a = color[3];
    let ai = 1.0 - a;
    if let Some(data) = &mut ibuf.byte_data {
        let q = |v: f32| (clamp01(v) * 255.0).round() as u8;
        for y in y1..y2 {
            for x in x1..x2 {
                let i = ((y * w + x) * 4) as usize;
                if a == 1.0 {
                    data[i] = q(color[0]); data[i + 1] = q(color[1]);
                    data[i + 2] = q(color[2]); data[i + 3] = 255;
                } else {
                    for c in 0..3 {
                        data[i + c] = q(color[c] * a + data[i + c] as f32 / 255.0 * ai);
                    }
                    data[i + 3] = (data[i + 3] as i32 + q(a) as i32).min(255) as u8;
                }
            }
        }
    }
    if let Some(data) = &mut ibuf.float_data {
        for y in y1..y2 {
            for x in x1..x2 {
                let i = ((y * w + x) * 4) as usize;
                if a == 1.0 {
                    data[i] = color[0]; data[i + 1] = color[1];
                    data[i + 2] = color[2]; data[i + 3] = 1.0;
                } else {
                    for c in 0..3 { data[i + c] = color[c] * a + data[i + c] * ai; }
                    data[i + 3] = (data[i + 3] + a).min(1.0);
                }
            }
        }
    }
}

pub fn imb_rectfill_alpha(ibuf: &mut ImBuf, value: f32) {
    if ibuf.channels == 4 {
        if let Some(data) = &mut ibuf.float_data {
            for chunk in data.chunks_exact_mut(4) { chunk[3] = value; }
        }
    }
    if let Some(data) = &mut ibuf.byte_data {
        let cvalue = (value * 255.0) as u8;
        for chunk in data.chunks_exact_mut(4) { chunk[3] = cvalue; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blend_modes() {
        assert_eq!(imb_blend_color_byte([0, 0, 0, 255], [255, 0, 0, 255], BlendMode::Mix),
                   [255, 0, 0, 255]);
        assert_eq!(imb_blend_color_byte([10, 20, 30, 40], [1, 2, 3, 0], BlendMode::Add),
                   [10, 20, 30, 40]);
        let out = imb_blend_color_float([0.5; 4], [0.5, 0.5, 0.5, 1.0], BlendMode::Screen);
        assert!((out[0] - 0.75).abs() < 1e-6);
    }
    #[test]
    fn crop_and_clip() {
        let mut img = ImBuf::new(4, 4, 4, true, false);
        imb_rectfill(&mut img, [1.0, 0.0, 0.0, 1.0]);
        imb_crop(&mut img, [1, 1], [2, 2]);
        assert_eq!((img.x, img.y), (2, 2));
        // dest x=-1 shifts src x to 1 and shrinks width to 3; clipping
        // against the 2-wide dest gives 2, against src (2-1) gives 1.
        let mut c = RectClip { dest: [-1, 0], src: [0, 0], size: [4, 4] };
        imb_rectclip(Some(&img), Some(&img), &mut c);
        assert_eq!(c.dest, [0, 0]);
        assert_eq!(c.src, [1, 0]);
        assert_eq!(c.size, [1, 2]);
    }
    #[test]
    fn fill_area_alpha() {
        let mut img = ImBuf::new(2, 2, 4, false, true);
        imb_rectfill_area(&mut img, [1.0, 0.0, 0.0, 0.5], 0, 0, 2, 2);
        assert_eq!(img.float_data.as_ref().unwrap()[0], 0.5);
    }
}
