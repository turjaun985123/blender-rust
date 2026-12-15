//! Rust equivalent of upstream `source/blender/imbuf/tests/IMB_transform_test.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/tests/IMB_transform_test.cc";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written-partial: cubic filters approximated by bilinear weights";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformFilter { Nearest, Box, Bilinear, CubicBspline, CubicMitchell }
#[derive(Clone, Debug, PartialEq)]
pub struct ByteImage { pub width: usize, pub height: usize, pub pixels: Vec<[u8; 4]> }
pub fn test_image_6x2() -> ByteImage {
    ByteImage { width: 6, height: 2, pixels: vec![
        [0,0,0,255], [255,0,0,255], [133,55,31,13],
        [133,55,31,15], [50,200,0,255], [55,0,32,254],
        [255,255,0,255], [255,255,255,255], [133,55,31,17],
        [133,55,31,19], [56,0,64,253], [57,0,96,252],
    ] }
}
/// Transform with a 3x3 matrix mapping destination to source coordinates
/// (pixel centers). Out-of-bounds samples are transparent black.
pub fn transform(src: &ByteImage, width: usize, height: usize,
                 filter: TransformFilter, matrix: &[[f32; 3]; 3]) -> ByteImage {
    let mut pixels = vec![[0u8; 4]; width * height];
    for y in 0..height { for x in 0..width {
        let cx = x as f32 + 0.5;
        let cy = y as f32 + 0.5;
        let sx = matrix[0][0] * cx + matrix[0][1] * cy + matrix[0][2] - 0.5;
        let sy = matrix[1][0] * cx + matrix[1][1] * cy + matrix[1][2] - 0.5;
        pixels[y * width + x] = sample(src, sx, sy, filter, matrix);
    } }
    ByteImage { width, height, pixels }
}
fn sample(src: &ByteImage, sx: f32, sy: f32,
          filter: TransformFilter, matrix: &[[f32; 3]; 3]) -> [u8; 4] {
    match filter {
        TransformFilter::Nearest => {
            let ix = (sx + 0.5).floor() as i32;
            let iy = (sy + 0.5).floor() as i32;
            if ix < 0 || iy < 0 || ix >= src.width as i32 || iy >= src.height as i32 {
                [0, 0, 0, 0]
            } else {
                src.pixels[iy as usize * src.width + ix as usize]
            }
        }
        TransformFilter::Box => {
            // Average the source footprint implied by the matrix scale.
            let scale_x = matrix[0][0].abs().max(1.0);
            let scale_y = matrix[1][1].abs().max(1.0);
            let x0 = (sx - scale_x / 2.0 + 0.5).floor() as i32;
            let x1 = (sx + scale_x / 2.0 + 0.5).floor() as i32;
            let y0 = (sy - scale_y / 2.0 + 0.5).floor() as i32;
            let y1 = (sy + scale_y / 2.0 + 0.5).floor() as i32;
            let mut sum = [0u32; 4];
            let mut count = 0u32;
            for iy in y0..y1 { for ix in x0..x1 {
                if ix >= 0 && iy >= 0
                    && ix < src.width as i32 && iy < src.height as i32 {
                    let px = src.pixels[iy as usize * src.width + ix as usize];
                    for c in 0..4 { sum[c] += px[c] as u32; }
                    count += 1;
                }
            } }
            if count == 0 { return [0, 0, 0, 0]; }
            let mut out = [0u8; 4];
            for c in 0..4 { out[c] = ((sum[c] + count / 2) / count) as u8; }
            out
        }
        _ => {
            // Bilinear (also used for cubic approximations).
            let x0 = sx.floor() as i32;
            let y0 = sy.floor() as i32;
            let fx = sx - x0 as f32;
            let fy = sy - y0 as f32;
            let mut acc = [0.0f32; 4];
            for (dy, wy) in [(0, 1.0 - fy), (1, fy)] {
                for (dx, wx) in [(0, 1.0 - fx), (1, fx)] {
                    let ix = x0 + dx;
                    let iy = y0 + dy;
                    if ix >= 0 && iy >= 0
                        && ix < src.width as i32 && iy < src.height as i32 {
                        let px = src.pixels[iy as usize * src.width + ix as usize];
                        for c in 0..4 { acc[c] += px[c] as f32 * wx * wy; }
                    }
                }
            }
            let mut out = [0u8; 4];
            for c in 0..4 { out[c] = acc[c].round().clamp(0.0, 255.0) as u8; }
            out
        }
    }
}
pub fn scale_matrix(sx: f32, sy: f32) -> [[f32; 3]; 3] {
    [[sx, 0.0, 0.0], [0.0, sy, 0.0], [0.0, 0.0, 1.0]] }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn nearest_2x_smaller() {
        let res = transform(&test_image_6x2(), 3, 1,
                            TransformFilter::Nearest, &scale_matrix(2.0, 2.0));
        assert_eq!(res.pixels[0], [255, 255, 255, 255]);
        assert_eq!(res.pixels[1], [133, 55, 31, 19]);
        assert_eq!(res.pixels[2], [57, 0, 96, 252]);
    }
    #[test] fn box_2x_smaller() {
        let res = transform(&test_image_6x2(), 3, 1,
                            TransformFilter::Box, &scale_matrix(2.0, 2.0));
        assert_eq!(res.pixels[0], [191, 128, 64, 255]);
        assert_eq!(res.pixels[1], [133, 55, 31, 16]);
    }
    #[test] fn fractional_larger_dimensions() {
        let res = transform(&test_image_6x2(), 9, 7,
                            TransformFilter::Bilinear,
                            &scale_matrix(6.0 / 9.0, 2.0 / 7.0));
        assert_eq!(res.pixels.len(), 63);
    }
    #[test] fn out_of_bounds_transparent() {
        let mut m = scale_matrix(1.0, 1.0);
        m[0][2] = 100.0;
        let res = transform(&test_image_6x2(), 2, 1,
                            TransformFilter::Nearest, &m);
        assert_eq!(res.pixels[0], [0, 0, 0, 0]);
    }
}
