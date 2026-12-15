//! Image scaling: nearest, bilinear and box filters over byte/float
//! buffers. Box scaling is separable (horizontal then vertical pass),
//! each pass averaging the source span a destination pixel covers,
//! which makes it behave like bilinear when upscaling.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/scaling.cc";
pub const ORIGINAL_LINES: u32 = 602;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScaleFilter { Nearest, Bilinear, Box }

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub byte_data: Option<Vec<u8>>,
    pub float_data: Option<Vec<f32>>,
    pub metadata: Vec<(String, String)>,
}

fn load_pixel(src: &[f32], idx: usize, channels: usize) -> [f32; 4] {
    let mut px = [0.0, 0.0, 0.0, 1.0];
    for c in 0..channels.min(4) { px[c] = src[idx * channels + c]; }
    if channels == 1 { px[1] = px[0]; px[2] = px[0]; }
    px
}
fn load_pixel_byte(src: &[u8], idx: usize) -> [f32; 4] {
    [src[idx * 4] as f32 / 255.0, src[idx * 4 + 1] as f32 / 255.0,
     src[idx * 4 + 2] as f32 / 255.0, src[idx * 4 + 3] as f32 / 255.0]
}

fn scale_nearest<F: Fn(usize) -> [f32; 4]>(load: F, src: [usize; 2],
                                           dst: [usize; 2]) -> Vec<[f32; 4]> {
    let mut out = Vec::with_capacity(dst[0] * dst[1]);
    for y in 0..dst[1] {
        let sy = (((y as f32 + 0.5) * src[1] as f32 / dst[1] as f32) as usize).min(src[1] - 1);
        for x in 0..dst[0] {
            let sx = (((x as f32 + 0.5) * src[0] as f32 / dst[0] as f32) as usize).min(src[0] - 1);
            out.push(load(sy * src[0] + sx));
        }
    }
    out
}

fn scale_bilinear<F: Fn(usize) -> [f32; 4]>(load: F, src: [usize; 2],
                                            dst: [usize; 2]) -> Vec<[f32; 4]> {
    let mut out = Vec::with_capacity(dst[0] * dst[1]);
    for y in 0..dst[1] {
        let v = (y as f32 + 0.5) * src[1] as f32 / dst[1] as f32 - 0.5;
        let (y0, fy) = (v.floor(), v - v.floor());
        let ya = (y0 as i32).clamp(0, src[1] as i32 - 1) as usize;
        let yb = (y0 as i32 + 1).clamp(0, src[1] as i32 - 1) as usize;
        for x in 0..dst[0] {
            let u = (x as f32 + 0.5) * src[0] as f32 / dst[0] as f32 - 0.5;
            let (x0, fx) = (u.floor(), u - u.floor());
            let xa = (x0 as i32).clamp(0, src[0] as i32 - 1) as usize;
            let xb = (x0 as i32 + 1).clamp(0, src[0] as i32 - 1) as usize;
            let p = [load(ya * src[0] + xa), load(ya * src[0] + xb),
                     load(yb * src[0] + xa), load(yb * src[0] + xb)];
            let mut px = [0.0; 4];
            for c in 0..4 {
                px[c] = (p[0][c] * (1.0 - fx) + p[1][c] * fx) * (1.0 - fy)
                      + (p[2][c] * (1.0 - fx) + p[3][c] * fx) * fy;
            }
            out.push(px);
        }
    }
    out
}

fn scale_box_x(pixels: &[[f32; 4]], src_w: usize, h: usize, dw: usize) -> Vec<[f32; 4]> {
    if dw == src_w { return pixels.to_vec(); }
    if dw > src_w { return scale_bilinear(|i| pixels[i], [src_w, h], [dw, h]); }
    let mut dst = vec![[0.0; 4]; dw * h];
    let ratio = src_w as f32 / dw as f32;
    for y in 0..h {
        for x in 0..dw {
            let (start, end) = (x as f32 * ratio, (x + 1) as f32 * ratio);
            let mut acc = [0.0; 4];
            let mut sx = start.floor() as usize;
            while (sx as f32) < end && sx < src_w {
                let w = (end.min(sx as f32 + 1.0) - start.max(sx as f32)).max(0.0);
                let px = pixels[y * src_w + sx];
                for c in 0..4 { acc[c] += px[c] * w; }
                sx += 1;
            }
            for c in 0..4 { acc[c] /= ratio; }
            dst[y * dw + x] = acc;
        }
    }
    dst
}
fn scale_box_y(pixels: &[[f32; 4]], w: usize, src_h: usize, dh: usize) -> Vec<[f32; 4]> {
    if dh == src_h { return pixels.to_vec(); }
    if dh > src_h { return scale_bilinear(|i| pixels[i], [w, src_h], [w, dh]); }
    let mut dst = vec![[0.0; 4]; w * dh];
    let ratio = src_h as f32 / dh as f32;
    for y in 0..dh {
        let (start, end) = (y as f32 * ratio, (y + 1) as f32 * ratio);
        for x in 0..w {
            let mut acc = [0.0; 4];
            let mut sy = start.floor() as usize;
            while (sy as f32) < end && sy < src_h {
                let weight = (end.min(sy as f32 + 1.0) - start.max(sy as f32)).max(0.0);
                let px = pixels[sy * w + x];
                for c in 0..4 { acc[c] += px[c] * weight; }
                sy += 1;
            }
            for c in 0..4 { acc[c] /= ratio; }
            dst[y * w + x] = acc;
        }
    }
    dst
}

fn scale_pixels<F: Fn(usize) -> [f32; 4]>(load: F, src: [usize; 2], dst: [usize; 2],
                                          filter: ScaleFilter) -> Vec<[f32; 4]> {
    match filter {
        ScaleFilter::Nearest => scale_nearest(load, src, dst),
        ScaleFilter::Bilinear => scale_bilinear(load, src, dst),
        ScaleFilter::Box => {
            let pixels: Vec<[f32; 4]> = (0..src[0] * src[1]).map(&load).collect();
            let tmp = scale_box_x(&pixels, src[0], src[1], dst[0]);
            scale_box_y(&tmp, dst[0], src[1], dst[1])
        }
    }
}

pub fn imb_scale_box_float(src: &[f32], src_size: [i32; 2], channels: i32,
                           dst_size: [i32; 2], _threaded: bool, src_stride: i32) -> Vec<f32> {
    let ch = channels.max(1) as usize;
    let stride = if src_stride > 0 { src_stride as usize } else { src_size[0] as usize };
    let load = |i: usize| {
        let (x, y) = (i % src_size[0] as usize, i / src_size[0] as usize);
        load_pixel(src, y * stride + x, ch)
    };
    let px = scale_pixels(load, [src_size[0] as usize, src_size[1] as usize],
                          [dst_size[0] as usize, dst_size[1] as usize], ScaleFilter::Box);
    let mut out = Vec::with_capacity(px.len() * ch);
    for p in px { out.extend_from_slice(&p[..ch]); }
    out
}
pub fn imb_scale_box_byte(src: &[u8], src_size: [i32; 2], _channels: i32,
                          dst_size: [i32; 2], _threaded: bool, src_stride: i32) -> Vec<u8> {
    let stride = if src_stride > 0 { src_stride as usize } else { src_size[0] as usize };
    let load = |i: usize| {
        let (x, y) = (i % src_size[0] as usize, i / src_size[0] as usize);
        load_pixel_byte(src, y * stride + x)
    };
    let px = scale_pixels(load, [src_size[0] as usize, src_size[1] as usize],
                          [dst_size[0] as usize, dst_size[1] as usize], ScaleFilter::Box);
    let mut out = Vec::with_capacity(px.len() * 4);
    for p in px {
        for c in 0..4 { out.push((p[c].clamp(0.0, 1.0) * 255.0).round() as u8); }
    }
    out
}

fn scale_imbuf(ibuf: &ImBuf, new_size: [i32; 2], filter: ScaleFilter) -> ImBuf {
    let src_size = [ibuf.x as usize, ibuf.y as usize];
    let dst_size = [new_size[0] as usize, new_size[1] as usize];
    let mut dst = ImBuf { x: new_size[0], y: new_size[1], channels: ibuf.channels,
                          byte_data: None, float_data: None,
                          metadata: ibuf.metadata.clone() };
    if let Some(src) = &ibuf.float_data {
        let ch = ibuf.channels.max(1) as usize;
        let px = scale_pixels(|i| load_pixel(src, i, ch), src_size, dst_size, filter);
        let mut out = Vec::with_capacity(px.len() * ch);
        for p in px { out.extend_from_slice(&p[..ch]); }
        dst.float_data = Some(out);
    }
    if let Some(src) = &ibuf.byte_data {
        let px = scale_pixels(|i| load_pixel_byte(src, i), src_size, dst_size, filter);
        let mut out = Vec::with_capacity(px.len() * 4);
        for p in px {
            for c in 0..4 { out.push((p[c].clamp(0.0, 1.0) * 255.0).round() as u8); }
        }
        dst.byte_data = Some(out);
    }
    dst
}

/// Returns true if the image was modified.
pub fn imb_scale(ibuf: &mut ImBuf, new_size: [i32; 2], filter: ScaleFilter,
                 _threaded: bool) -> bool {
    assert!(new_size[0] > 0 && new_size[1] > 0);
    if [ibuf.x, ibuf.y] == new_size { return false; }
    *ibuf = scale_imbuf(ibuf, new_size, filter);
    true
}

pub fn imb_scale_into_new(ibuf: &ImBuf, new_size: [i32; 2], filter: ScaleFilter,
                          _threaded: bool) -> Option<ImBuf> {
    assert!(new_size[0] > 0 && new_size[1] > 0);
    if [ibuf.x, ibuf.y] == new_size { return Some(ibuf.clone()); }
    let dst = scale_imbuf(ibuf, new_size, filter);
    if dst.byte_data.is_none() && dst.float_data.is_none() { None } else { Some(dst) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nearest_and_box_downscale() {
        let mut img = ImBuf { x: 2, y: 2, channels: 4, byte_data: None,
            float_data: Some(vec![0.0,0.0,0.0,1.0, 1.0,1.0,1.0,1.0,
                                  1.0,1.0,1.0,1.0, 0.0,0.0,0.0,1.0]),
            metadata: vec![] };
        let out = imb_scale_into_new(&img, [1, 1], ScaleFilter::Box, false).unwrap();
        assert!((out.float_data.unwrap()[0] - 0.5).abs() < 1e-6);
        assert!(imb_scale(&mut img, [4, 4], ScaleFilter::Nearest, false));
        assert_eq!((img.x, img.y), (4, 4));
        assert!(!imb_scale(&mut img, [4, 4], ScaleFilter::Bilinear, false));
    }
}
