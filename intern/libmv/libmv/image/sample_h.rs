//! Rust port of upstream Blender file `intern/libmv/libmv/image/sample.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/image/sample.h";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written";
/// Stand-in for libmv `Array3D<T>` / `FloatImage`: row-major, channel-interleaved.
#[derive(Clone, Debug, PartialEq)]
pub struct FloatImage {
    pub width: usize, pub height: usize, pub channels: usize, pub data: Vec<f32>,
}
impl FloatImage {
    pub fn new(height: usize, width: usize, channels: usize) -> Self {
        Self { width, height, channels, data: vec![0.0; width*height*channels] }
    }
    pub fn at(&self, y: usize, x: usize, c: usize) -> f32 {
        self.data[(y*self.width+x)*self.channels+c]
    }
    pub fn set(&mut self, y: usize, x: usize, c: usize, v: f32) {
        let i = (y*self.width+x)*self.channels+c; self.data[i] = v;
    }
}

/// Nearest-neighbour sample at (y, x), channel v. Rounds like upstream
/// (round-half-away-from-zero via f32::round). Out-of-range clamps to the
/// border instead of upstream's unchecked indexing.
pub fn sample_nearest(image: &FloatImage, y: f32, x: f32, v: usize) -> f32 {
    let i = (y.round() as i32).clamp(0, image.height as i32 - 1) as usize;
    let j = (x.round() as i32).clamp(0, image.width as i32 - 1) as usize;
    image.at(i, j, v)
}
/// Axis setup for bilinear sampling; returns (x1, x2, dx) where dx is the
/// weight of x1. Matches upstream LinearInitAxis exactly, including the
/// border behaviour (both indices pinned, dx = 1).
pub fn linear_init_axis(x: f32, size: i32) -> (i32, i32, f32) {
    let ix = x as i32; // truncation toward zero, as upstream static_cast<int>
    if ix < 0 {
        (0, 0, 1.0)
    } else if ix > size - 2 {
        (size - 1, size - 1, 1.0)
    } else {
        (ix, ix + 1, (ix + 1) as f32 - x)
    }
}
/// Bilinear sample of one channel.
pub fn sample_linear(image: &FloatImage, y: f32, x: f32, v: usize) -> f32 {
    let (y1, y2, dy) = linear_init_axis(y, image.height as i32);
    let (x1, x2, dx) = linear_init_axis(x, image.width as i32);
    let (y1, y2, x1, x2) = (y1 as usize, y2 as usize, x1 as usize, x2 as usize);
    let im11 = image.at(y1, x1, v);
    let im12 = image.at(y1, x2, v);
    let im21 = image.at(y2, x1, v);
    let im22 = image.at(y2, x2, v);
    dy * (dx * im11 + (1.0 - dx) * im12)
        + (1.0 - dy) * (dx * im21 + (1.0 - dx) * im22)
}
/// Bilinear sample of every channel into `sample`.
pub fn sample_linear_all(image: &FloatImage, y: f32, x: f32, sample: &mut [f32]) {
    for i in 0..image.channels.min(sample.len()) {
        sample[i] = sample_linear(image, y, x, i);
    }
}
/// 2x box downsample of every channel; output size is floor(h/2) x floor(w/2),
/// exactly as upstream (odd trailing row/column dropped).
pub fn downsample_channels_by_2(input: &FloatImage) -> FloatImage {
    let height = input.height / 2;
    let width = input.width / 2;
    let mut out = FloatImage::new(height, width, input.channels);
    for r in 0..height { for c in 0..width { for k in 0..input.channels {
        let v = (input.at(2*r, 2*c, k) + input.at(2*r+1, 2*c, k)
               + input.at(2*r, 2*c+1, k) + input.at(2*r+1, 2*c+1, k)) / 4.0;
        out.set(r, c, k, v);
    } } }
    out
}
/// Sample a (2*half_width+1)^2 patch centred at (x, y) with bilinear
/// interpolation, `channels` deep.
pub fn sample_pattern(image: &FloatImage, x: f64, y: f64,
                      half_width: i32, channels: usize) -> FloatImage {
    let size = (2 * half_width + 1) as usize;
    let mut sampled = FloatImage::new(size, size, channels);
    for r in -half_width..=half_width {
        for c in -half_width..=half_width {
            for i in 0..channels {
                let v = sample_linear(image, (y + r as f64) as f32,
                                      (x + c as f64) as f32, i);
                sampled.set((r + half_width) as usize,
                            (c + half_width) as usize, i, v);
            }
        }
    }
    sampled
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ramp() -> FloatImage {
        let mut im = FloatImage::new(4, 4, 1);
        for y in 0..4 { for x in 0..4 { im.set(y, x, 0, (y*4+x) as f32); } }
        im
    }
    #[test] fn nearest_rounds() {
        let im = ramp();
        assert_eq!(sample_nearest(&im, 1.4, 2.6, 0), im.at(1, 3, 0));
    }
    #[test] fn linear_at_centre() {
        let im = ramp();
        assert!((sample_linear(&im, 0.5, 0.5, 0) - 2.5).abs() < 1e-6);
    }
    #[test] fn linear_border_pinned() {
        let im = ramp();
        assert_eq!(sample_linear(&im, -3.0, -3.0, 0), im.at(0, 0, 0));
        assert_eq!(sample_linear(&im, 99.0, 99.0, 0), im.at(3, 3, 0));
    }
    #[test] fn downsample_averages() {
        let out = downsample_channels_by_2(&ramp());
        assert_eq!((out.height, out.width), (2, 2));
        assert!((out.at(0,0,0) - 2.5).abs() < 1e-6);
    }
    #[test] fn pattern_size_and_centre() {
        let im = ramp();
        let p = sample_pattern(&im, 1.0, 1.0, 1, 1);
        assert_eq!((p.height, p.width), (3, 3));
        assert!((p.at(1,1,0) - im.at(1,1,0)).abs() < 1e-6);
    }
}
