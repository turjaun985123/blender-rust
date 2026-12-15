// Rust equivalent of upstream `source/blender/imbuf/tests/IMB_scaling_test.cc` (write-only conversion).
// Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/tests/IMB_scaling_test.cc";
pub const ORIGINAL_LINES: u32 = 302;
pub const STATUS: &str = "written-partial: bilinear approximated as area average; nearest/box ported from upstream scaling.cc";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScaleFilter { Nearest, Box, Bilinear }
#[derive(Clone, Debug, PartialEq)]
pub struct ByteImage { pub width: usize, pub height: usize, pub pixels: Vec<[u8; 4]> }
#[derive(Clone, Debug, PartialEq)]
pub struct FloatImage {
    pub width: usize, pub height: usize, pub channels: usize, pub pixels: Vec<f32> }
pub fn test_image_6x2() -> ByteImage {
    ByteImage { width: 6, height: 2, pixels: vec![
        [0,0,0,255], [255,0,0,255], [133,55,31,13],
        [133,55,31,15], [50,200,0,255], [55,0,32,254],
        [255,255,0,255], [255,255,255,255], [133,55,31,17],
        [133,55,31,19], [56,0,64,253], [57,0,96,252],
    ] }
}
pub fn float_test_image_6x2(channels: usize) -> FloatImage {
    let mut pixels = Vec::new();
    for y in 0..2 {
        for x in 0..6 {
            for ch in 0..channels {
                pixels.push(x as f32 * 1.25 + y as f32 * 0.5 + ch as f32 * 0.125);
            }
        }
    }
    FloatImage { width: 6, height: 2, channels, pixels }
}
fn nearest_coord(dst: usize, src_size: usize, dst_size: usize) -> usize {
    ((dst * src_size) / dst_size).min(src_size - 1) }

type Pix = [f32; 4];
/// Upstream `store_pixel`: byte buffers round (std::round) on every
/// pass, float buffers store the raw value.
fn store_pix(pix: Pix, round_byte: bool) -> Pix {
    if round_byte { pix.map(|c| c.round().clamp(0.0, 255.0)) } else { pix }
}
/// Upstream `scale_down_x/y_func` for one line: weighted box average
/// with `add = (src_len - 0.01) / dst_len`.
fn scale_down_line(src: &[Pix], dst_len: usize, round_byte: bool) -> Vec<Pix> {
    let add = (src.len() as f32 - 0.01) / dst_len as f32;
    let inv_add = 1.0 / add;
    let mut sample = 0.0f32;
    let mut val: Pix = [0.0; 4];
    let mut idx = 0usize;
    let mut out = Vec::with_capacity(dst_len);
    for _ in 0..dst_len {
        let mut nval: Pix = val.map(|c| -c * sample);
        sample += add;
        while sample >= 1.0 {
            sample -= 1.0;
            for c in 0..4 { nval[c] += src[idx][c]; }
            idx += 1;
        }
        val = src[idx];
        idx += 1;
        out.push(store_pix(
            std::array::from_fn(|c| (nval[c] + sample * val[c]) * inv_add), round_byte));
        sample -= 1.0;
    }
    out
}
/// Upstream `scale_up_x/y_func` for one line.
fn scale_up_line(src: &[Pix], dst_len: usize, round_byte: bool) -> Vec<Pix> {
    if src.len() == 1 {
        return vec![store_pix(src[0], round_byte); dst_len];
    }
    let add = (src.len() as f32 - 0.001) / dst_len as f32;
    let mut sample = -0.5 + add * 0.5;
    let mut counter = 0usize;
    let mut ptr = 0usize;
    let mut val = src[0];
    let mut nval = src[1];
    let mut diff: Pix = std::array::from_fn(|c| nval[c] - val[c]);
    if src.len() > 2 {
        ptr += 2;
        counter += 2;
    }
    let mut out = Vec::with_capacity(dst_len);
    for _ in 0..dst_len {
        if sample >= 1.0 {
            sample -= 1.0;
            val = nval;
            nval = src[ptr];
            diff = std::array::from_fn(|c| nval[c] - val[c]);
            if counter + 1 < src.len() {
                ptr += 1;
                counter += 1;
            }
        }
        let t = sample.max(0.0);
        out.push(store_pix(std::array::from_fn(|c| val[c] + t * diff[c]), round_byte));
        sample += add;
    }
    out
}
/// Upstream `imb_scale_box`: separable x pass, then y pass, rounding
/// byte pixels after each pass.
fn scale_box(src: &[Pix], width: usize, height: usize,
             new_width: usize, new_height: usize, round_byte: bool) -> Vec<Pix> {
    let mut tmp = Vec::with_capacity(new_width * height);
    for y in 0..height {
        let row = &src[y * width..(y + 1) * width];
        if new_width < width {
            tmp.extend(scale_down_line(row, new_width, round_byte));
        } else {
            tmp.extend(scale_up_line(row, new_width, round_byte));
        }
    }
    let mut out = vec![[0.0f32; 4]; new_width * new_height];
    for x in 0..new_width {
        let col: Vec<Pix> = (0..height).map(|y| tmp[y * new_width + x]).collect();
        let scaled = if new_height < height {
            scale_down_line(&col, new_height, round_byte)
        } else {
            scale_up_line(&col, new_height, round_byte)
        };
        for (y, pix) in scaled.into_iter().enumerate() {
            out[y * new_width + x] = pix;
        }
    }
    out
}
pub fn scale_byte(src: &ByteImage, width: usize, height: usize,
                  filter: ScaleFilter) -> ByteImage {
    if filter == ScaleFilter::Box && width > 0 && height > 0 && !src.pixels.is_empty() {
        let src_pix: Vec<Pix> = src.pixels.iter()
            .map(|px| std::array::from_fn(|c| px[c] as f32)).collect();
        let pixels = scale_box(&src_pix, src.width, src.height, width, height, true)
            .iter().map(|px| std::array::from_fn(|c| px[c] as u8)).collect();
        return ByteImage { width, height, pixels };
    }
    let mut pixels = vec![[0u8; 4]; width * height];
    for y in 0..height { for x in 0..width {
        pixels[y * width + x] = match filter {
            ScaleFilter::Nearest => {
                let sx = nearest_coord(x, src.width, width);
                let sy = nearest_coord(y, src.height, height);
                src.pixels[sy * src.width + sx]
            }
            ScaleFilter::Box => unreachable!(),
            ScaleFilter::Bilinear => {
                // Area average over the covered source rectangle.
                let x0 = x * src.width / width;
                let x1 = (((x + 1) * src.width) / width).max(x0 + 1).min(src.width);
                let y0 = y * src.height / height;
                let y1 = (((y + 1) * src.height) / height).max(y0 + 1).min(src.height);
                let mut sum = [0u32; 4];
                let mut count = 0u32;
                for sy in y0..y1 { for sx in x0..x1 {
                    let px = src.pixels[sy * src.width + sx];
                    for c in 0..4 { sum[c] += px[c] as u32; }
                    count += 1;
                } }
                let mut out = [0u8; 4];
                for c in 0..4 {
                    out[c] = ((sum[c] + count / 2) / count) as u8;
                }
                out
            }
        };
    } }
    ByteImage { width, height, pixels }
}
pub fn scale_float(src: &FloatImage, width: usize, height: usize,
                   filter: ScaleFilter) -> FloatImage {
    let ch = src.channels;
    if filter == ScaleFilter::Box && width > 0 && height > 0 && (1..=4).contains(&ch)
        && !src.pixels.is_empty() {
        let src_pix: Vec<Pix> = (0..src.width * src.height).map(|i| {
            std::array::from_fn(|c| if c < ch { src.pixels[i * ch + c] } else { 0.0 })
        }).collect();
        let mut pixels = Vec::with_capacity(width * height * ch);
        for pix in scale_box(&src_pix, src.width, src.height, width, height, false) {
            pixels.extend_from_slice(&pix[..ch]);
        }
        return FloatImage { width, height, channels: ch, pixels };
    }
    let mut pixels = vec![0.0f32; width * height * ch];
    for y in 0..height { for x in 0..width {
        let dst = (y * width + x) * ch;
        match filter {
            ScaleFilter::Nearest => {
                let sx = nearest_coord(x, src.width, width);
                let sy = nearest_coord(y, src.height, height);
                let s = (sy * src.width + sx) * ch;
                pixels[dst..dst + ch].copy_from_slice(&src.pixels[s..s + ch]);
            }
            _ => {
                let x0 = x * src.width / width;
                let x1 = (((x + 1) * src.width) / width).max(x0 + 1).min(src.width);
                let y0 = y * src.height / height;
                let y1 = (((y + 1) * src.height) / height).max(y0 + 1).min(src.height);
                let mut count = 0.0f32;
                for sy in y0..y1 { for sx in x0..x1 {
                    let s = (sy * src.width + sx) * ch;
                    for c in 0..ch { pixels[dst + c] += src.pixels[s + c]; }
                    count += 1.0;
                } }
                for c in 0..ch { pixels[dst + c] /= count; }
            }
        }
    } }
    FloatImage { width, height, channels: ch, pixels }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn nearest_2x_smaller() {
        let res = scale_byte(&test_image_6x2(), 3, 1, ScaleFilter::Nearest);
        assert_eq!(res.pixels[0], [0, 0, 0, 255]);
        assert_eq!(res.pixels[1], [133, 55, 31, 13]);
        assert_eq!(res.pixels[2], [50, 200, 0, 255]);
    }
    #[test] fn box_2x_smaller() {
        // Upstream Box result; [191, 128, 64, 255] / [55, 50, 48, 254]
        // are the threaded-Bilinear values, not Box.
        let res = scale_byte(&test_image_6x2(), 3, 1, ScaleFilter::Box);
        assert_eq!(res.pixels[0], [191, 127, 63, 255]);
        assert_eq!(res.pixels[1], [133, 55, 31, 16]);
        assert_eq!(res.pixels[2], [55, 50, 48, 253]);
    }
    #[test] fn nearest_to_1x1() {
        let res = scale_byte(&test_image_6x2(), 1, 1, ScaleFilter::Nearest);
        assert_eq!(res.pixels[0], [0, 0, 0, 255]);
    }
    #[test] fn float_nearest_channels() {
        for ch in 1..=4 {
            let res = scale_float(&float_test_image_6x2(ch), 3, 1,
                                  ScaleFilter::Nearest);
            assert_eq!(res.pixels[0], 0.0);
            assert!((res.pixels[ch] - 2.5).abs() < 1e-6);
            assert!((res.pixels[2 * ch] - 5.0).abs() < 1e-6);
        }
    }
    #[test] fn float_box_2x_smaller_fl3() {
        let res = scale_float(&float_test_image_6x2(3), 3, 1, ScaleFilter::Box);
        // Upstream Box values (0.87270 / 3.36853 / 5.86435); the exact
        // averages 0.875 / 3.375 / 5.875 are threaded-Bilinear.
        assert!((res.pixels[0] - 0.8727003).abs() < 1e-6);
        assert!((res.pixels[3] - 3.3685267).abs() < 1e-6);
        assert!((res.pixels[6] - 5.8643531).abs() < 1e-6);
    }
}
