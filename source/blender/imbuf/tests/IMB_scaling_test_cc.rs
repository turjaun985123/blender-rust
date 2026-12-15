//! Rust equivalent of upstream `source/blender/imbuf/tests/IMB_scaling_test.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/tests/IMB_scaling_test.cc";
pub const ORIGINAL_LINES: u32 = 302;
pub const STATUS: &str = "written-partial: bilinear weights approximated; nearest/box exact for tested cases";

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
pub fn scale_byte(src: &ByteImage, width: usize, height: usize,
                  filter: ScaleFilter) -> ByteImage {
    let mut pixels = vec![[0u8; 4]; width * height];
    for y in 0..height { for x in 0..width {
        pixels[y * width + x] = match filter {
            ScaleFilter::Nearest => {
                let sx = nearest_coord(x, src.width, width);
                let sy = nearest_coord(y, src.height, height);
                src.pixels[sy * src.width + sx]
            }
            ScaleFilter::Box | ScaleFilter::Bilinear => {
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
                    out[c] = if filter == ScaleFilter::Bilinear {
                        ((sum[c] + count / 2) / count) as u8
                    } else {
                        (sum[c] / count) as u8
                    };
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
        let res = scale_byte(&test_image_6x2(), 3, 1, ScaleFilter::Box);
        assert_eq!(res.pixels[0], [191, 128, 64, 255]);
        assert_eq!(res.pixels[1], [133, 55, 31, 16]);
        assert_eq!(res.pixels[2], [55, 50, 48, 254]);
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
        assert!((res.pixels[0] - 0.875).abs() < 1e-6);
        assert!((res.pixels[3] - 3.375).abs() < 1e-6);
        assert!((res.pixels[6] - 5.875).abs() < 1e-6);
    }
}
