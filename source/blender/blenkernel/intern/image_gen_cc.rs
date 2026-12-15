//! Generated-image fills: solid colour, the grey UV checker with coloured
//! crosses, and the colour checker board (hue ramp, tint steps, grid, labels).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/image_gen.cc";
pub const ORIGINAL_LINES: u32 = 387;
pub const STATUS: &str = "written-partial: BLF glyph rasterisation of checker labels (label placement/sequence implemented, no font rendering); OCIO colour transforms approximated with sRGB/Rec.709 transfer functions";

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn rgba_float_to_uchar(color: [f32; 4]) -> [u8; 4] {
    let mut out = [0u8; 4];
    for i in 0..4 {
        out[i] = (color[i].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    }
    out
}

/// HSV (h in turns) to RGB, matching the usual hexcone conversion.
fn hsv_to_rgb(hsv: [f32; 3]) -> [f32; 3] {
    let (h, s, v) = (hsv[0].rem_euclid(1.0), hsv[1], hsv[2]);
    if s == 0.0 {
        return [v, v, v];
    }
    let sector = h * 6.0;
    let i = sector.floor();
    let f = sector - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i as i32 % 6 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

fn power_of_2_max_i(n: i32) -> i32 {
    if n <= 1 { return 1; }
    let mut p = 1;
    while p * 2 <= n { p *= 2; }
    p
}

pub fn bke_image_buf_fill_color(
    rect_byte: Option<&mut [u8]>,
    rect_float: Option<&mut [f32]>,
    width: usize,
    height: usize,
    color: [f32; 4],
) {
    let count = width * height;
    if let Some(dst) = rect_float {
        for px in dst.chunks_exact_mut(4).take(count) {
            px.copy_from_slice(&color);
        }
    }
    if let Some(dst) = rect_byte {
        let c = rgba_float_to_uchar(color);
        for px in dst.chunks_exact_mut(4).take(count) {
            px.copy_from_slice(&c);
        }
    }
}

fn fill_checker_slice(
    rect: Option<&mut [u8]>,
    rect_float: Option<&mut [f32]>,
    width: usize,
    height: usize,
    offset: usize,
) {
    const CHECKER: usize = 32;
    let dark_lin = srgb_to_linear(0.25);
    let bright_lin = srgb_to_linear(0.58);
    let mut rect = rect;
    let mut rect_float = rect_float;

    // Pass 1: grey checkers. Parity toggles at every checker boundary,
    // with the row's starting parity alternating every checker row.
    for row in 0..height {
        let y = offset + row;
        let mut dark: i32 = if (y / CHECKER) % 2 == 0 { 1 } else { -1 };
        for x in 0..width {
            if x % CHECKER == 0 {
                dark = -dark;
            }
            let idx = (row * width + x) * 4;
            if let Some(dst) = rect_float.as_deref_mut() {
                let v = if dark > 0 { dark_lin } else { bright_lin };
                dst[idx..idx + 3].fill(v);
                dst[idx + 3] = 1.0;
            } else if let Some(dst) = rect.as_deref_mut() {
                let v = if dark > 0 { 64 } else { 150 };
                dst[idx..idx + 3].fill(v);
                dst[idx + 3] = 255;
            }
        }
    }

    // Pass 2: coloured '+' marks near each checker centre. The 1px line
    // sits off-centre in the even-sized square; kept as upstream.
    for row in 0..height {
        let y = offset + row;
        let h_off = 0.125 * (y / CHECKER) as f32;
        for x in 0..width {
            let test_x = ((x % CHECKER) as i32 - (CHECKER / 2) as i32).abs();
            let test_y = ((y % CHECKER) as i32 - (CHECKER / 2) as i32).abs();
            if test_x < 4 && test_y < 4 && (test_x < 1 || test_y < 1) {
                let h = 0.125 * (x / CHECKER) as f32;
                let hue = (h - h_off).abs().rem_euclid(1.0);
                let rgb = hsv_to_rgb([hue, 0.9, 0.9]);
                let idx = (row * width + x) * 4;
                if let Some(dst) = rect.as_deref_mut() {
                    for i in 0..3 {
                        dst[idx + i] = (rgb[i] * 255.0) as u8;
                    }
                    dst[idx + 3] = 255;
                }
                if let Some(dst) = rect_float.as_deref_mut() {
                    for i in 0..3 {
                        dst[idx + i] = srgb_to_linear(rgb[i]);
                    }
                    dst[idx + 3] = 1.0;
                }
            }
        }
    }
}

pub fn bke_image_buf_fill_checker(
    rect: Option<&mut [u8]>,
    rect_float: Option<&mut [f32]>,
    width: usize,
    height: usize,
) {
    fill_checker_slice(rect, rect_float, width, height, 0);
}

fn blend_float(real: f32, add: f32) -> f32 {
    if real + add <= 1.0 { real + add } else { 1.0 }
}
fn blend_char(real: u8, add: f32) -> u8 {
    let v = real as i32 + (add * 255.0) as i32;
    if v <= 255 { v as u8 } else { 255 }
}

fn checker_color_fill(
    rect: &mut Option<&mut [u8]>,
    rect_float: &mut Option<&mut [f32]>,
    width: usize,
    height: usize,
    offset: usize,
    total_height: usize,
) {
    let hue_step = power_of_2_max_i((width / 8) as i32).max(8) as usize;
    for row in 0..height {
        let y = offset + row;
        let value = 0.1 + y as f32 * (0.4 / total_height as f32);
        for x in 0..width {
            let hue = ((x / hue_step) as f64 / width as f64 * hue_step as f64) as f32;
            let rgb = hsv_to_rgb([hue, 1.0, value]);
            let idx = (row * width + x) * 4;
            if let Some(dst) = rect.as_deref_mut() {
                for i in 0..3 {
                    dst[idx + i] = (rgb[i] * 255.0) as u8;
                }
                dst[idx + 3] = 255;
            }
            if let Some(dst) = rect_float.as_deref_mut() {
                for i in 0..3 {
                    dst[idx + i] = srgb_to_linear(rgb[i]);
                }
                dst[idx + 3] = 1.0;
            }
        }
    }
}

fn checker_color_tint(
    rect: &mut Option<&mut [u8]>,
    rect_float: &mut Option<&mut [f32]>,
    width: usize,
    height: usize,
    size: usize,
    blend: f32,
    offset: usize,
) {
    for row in 0..height {
        let y = offset + row;
        for x in 0..width {
            let same = (y / size) % 2 == (x / size) % 2;
            let amount = if same { blend } else { blend * 0.5 };
            let idx = (row * width + x) * 4;
            if let Some(dst) = rect.as_deref_mut() {
                for i in 0..3 {
                    dst[idx + i] = blend_char(dst[idx + i], amount);
                }
                dst[idx + 3] = 255;
            }
            if let Some(dst) = rect_float.as_deref_mut() {
                for i in 0..3 {
                    dst[idx + i] = blend_float(dst[idx + i], amount);
                }
                dst[idx + 3] = 1.0;
            }
        }
    }
}

fn checker_grid_fill(
    rect: &mut Option<&mut [u8]>,
    rect_float: &mut Option<&mut [f32]>,
    width: usize,
    height: usize,
    blend: f32,
    offset: usize,
) {
    for row in 0..height {
        let y = offset + row;
        for x in 0..width {
            if y % 32 == 0 || x % 32 == 0 {
                let idx = (row * width + x) * 4;
                if let Some(dst) = rect.as_deref_mut() {
                    for i in 0..3 {
                        dst[idx + i] = blend_char(dst[idx + i], blend);
                    }
                    dst[idx + 3] = 255;
                }
                if let Some(dst) = rect_float.as_deref_mut() {
                    for i in 0..3 {
                        dst[idx + i] = blend_float(dst[idx + i], blend);
                    }
                    dst[idx + 3] = 1.0;
                }
            }
        }
    }
}

/// One checker-board label: two characters and the pen position where the
/// (omitted) font renderer would draw them with an outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckerLabel {
    pub text: [u8; 2],
    pub pen_x: usize,
    pub pen_y: usize,
    pub outline: usize,
}

pub fn checker_board_labels(width: usize, height: usize, step: usize, outline: usize) -> Vec<CheckerLabel> {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut labels = Vec::new();
    let mut first = 0usize;
    let mut y = 0;
    while y < height {
        let mut second = 27usize;
        let mut x = 0;
        while x < width {
            labels.push(CheckerLabel {
                text: [CHARS[first], CHARS[second]],
                pen_x: x + 33,
                pen_y: y + 44,
                outline,
            });
            second = (second + 1) % CHARS.len();
            x += step;
        }
        first = (first + 1) % CHARS.len();
        y += step;
    }
    labels
}

pub fn bke_image_buf_fill_checker_color(
    rect: Option<&mut [u8]>,
    rect_float: Option<&mut [f32]>,
    width: usize,
    height: usize,
) -> Vec<CheckerLabel> {
    let mut rect = rect;
    let mut rect_float = rect_float;
    checker_color_fill(&mut rect, &mut rect_float, width, height, 0, height);
    checker_color_tint(&mut rect, &mut rect_float, width, height, 1, 0.03, 0);
    checker_color_tint(&mut rect, &mut rect_float, width, height, 4, 0.05, 0);
    checker_color_tint(&mut rect, &mut rect_float, width, height, 32, 0.07, 0);
    checker_color_tint(&mut rect, &mut rect_float, width, height, 128, 0.15, 0);
    checker_grid_fill(&mut rect, &mut rect_float, width, height, 0.25, 0);
    let labels = checker_board_labels(width, height, 128, 2);
    // The float buffer is authored in sRGB-ish space and linearized last.
    if let Some(dst) = rect_float.as_deref_mut() {
        for px in dst.chunks_exact_mut(4).take(width * height) {
            for i in 0..3 {
                px[i] = srgb_to_linear(px[i].clamp(0.0, 1.0));
            }
        }
    }
    labels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_color_both_buffers() {
        let mut bytes = vec![0u8; 2 * 2 * 4];
        let mut floats = vec![0f32; 2 * 2 * 4];
        bke_image_buf_fill_color(Some(&mut bytes), Some(&mut floats), 2, 2, [1.0, 0.5, 0.0, 1.0]);
        assert_eq!(&bytes[0..4], &[255, 128, 0, 255]);
        assert_eq!(&floats[0..4], &[1.0, 0.5, 0.0, 1.0]);
        assert!(bytes.chunks(4).all(|p| p == [255, 128, 0, 255]));
    }

    #[test]
    fn checker_parity_and_cross() {
        let (w, h) = (64, 64);
        let mut bytes = vec![0u8; w * h * 4];
        bke_image_buf_fill_checker(Some(&mut bytes), None, w, h);
        let px = |x: usize, y: usize| bytes[(y * w + x) * 4];
        // Row 0 starts bright after the first toggle, dark in next checker.
        assert_eq!(px(0, 0), 150);
        assert_eq!(px(32, 0), 64);
        assert_eq!(px(0, 32), 64);
        // Centre of first checker carries the coloured cross, not grey.
        let c = (16 * w + 16) * 4;
        assert!(bytes[c] != bytes[c + 1] || bytes[c + 1] != bytes[c + 2]);
        assert_eq!(bytes[c + 3], 255);
    }

    #[test]
    fn checker_float_alpha_and_levels() {
        let mut floats = vec![0f32; 64 * 64 * 4];
        bke_image_buf_fill_checker(None, Some(&mut floats), 64, 64);
        assert!((floats[0] - srgb_to_linear(0.58)).abs() < 1e-6);
        assert!(floats.chunks(4).all(|p| p[3] == 1.0));
    }

    #[test]
    fn checker_color_labels_and_grid() {
        let (w, h) = (256, 256);
        let mut bytes = vec![0u8; w * h * 4];
        let labels = bke_image_buf_fill_checker_color(Some(&mut bytes), None, w, h);
        assert_eq!(labels.len(), 4);
        assert_eq!(&labels[0].text, b"A1");
        assert_eq!(&labels[1].text, b"A2");
        assert_eq!(&labels[2].text, b"B1");
        assert_eq!((labels[0].pen_x, labels[0].pen_y), (33, 44));
        assert!(bytes.chunks(4).all(|p| p[3] == 255));
    }

    #[test]
    fn hsv_primaries() {
        assert_eq!(hsv_to_rgb([0.0, 1.0, 1.0]), [1.0, 0.0, 0.0]);
        assert_eq!(hsv_to_rgb([1.0 / 3.0, 1.0, 1.0]), [0.0, 1.0, 0.0]);
        assert_eq!(hsv_to_rgb([0.5, 0.0, 0.25]), [0.25, 0.25, 0.25]);
    }
}
